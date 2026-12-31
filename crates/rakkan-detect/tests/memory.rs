//! The most heap a detection holds at once beyond the image it is given, at several image sizes.
//!
//! A global allocator tracks the bytes held while one call runs. For levels `L` and `M` that
//! peak depends only on the size of the image, so it is pinned exactly rather than timed. The
//! one of level `H` depends on the content (which maps are estimated, and how far they
//! enlarge the image), so it has upper limits instead, two of them for the cases that need
//! the most per pixel: a marked image that was scaled down, and a short side just over 1536.
//!
//! The pixel counts are not powers of two, because a vector that grows by doubling ends with
//! no spare room at a power of two and the waste would not be seen there.
//!
//! What is measured is the optimized test build (`[profile.test]` in the root `Cargo.toml`).
//! The counters belong to the thread that allocates, because the test harness allocates on its own
//! thread while the test runs. A detection runs on the thread that calls it; if it ever used
//! others, what they hold would not be counted here.

use rakkan_detect::{Decision, LevelDetector};
use rakkan_format::internals::{position, signs_coded};
use rakkan_format::{Key, Level};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counting;
thread_local! {
    /// Bytes allocated minus bytes freed by this thread: below 0 if it frees what another
    /// one allocated.
    static LIVE: Cell<isize> = const { Cell::new(0) };
    static PEAK: Cell<isize> = const { Cell::new(0) };
}

// SAFETY: every call is passed to `System` unchanged; the counters only observe.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller's contract for `alloc` is passed on as it is.
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            let now = LIVE.get() + layout.size() as isize;
            LIVE.set(now);
            PEAK.set(PEAK.get().max(now));
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        // SAFETY: the caller's contract for `dealloc` is passed on as it is.
        unsafe { System.dealloc(p, layout) };
        LIVE.set(LIVE.get() - layout.size() as isize);
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// The most bytes this thread held at once while `f` ran, above what it held at the start.
fn peak(f: impl FnOnce()) -> usize {
    let base = LIVE.get();
    PEAK.set(base);
    f();
    (PEAK.get() - base) as usize
}

/// The plane that is read (1 byte per pixel); the sums of the filter and one filtered row (16 and
/// 8 bytes per column); for each of the `chip` vertical offsets, two vectors that hold nine rows
/// of block sums (8 bytes per block) for each of the `chip` horizontal ones; and the 2 · 64 sums
/// of each of the `(8 · chip)²` hypotheses.
fn detection_peak(level: Level, w: usize, h: usize) -> usize {
    let chip = level.pattern().chip;
    let vector = 3 * size_of::<usize>();
    let rows_of_blocks = chip * (2 * vector + 9 * chip * (w / chip) * 8);
    w * h + 24 * w + rows_of_blocks + (8 * chip) * (8 * chip) * 128 * 8
}

/// Bytes of a fixed xorshift sequence.
fn noise(n: usize) -> Vec<u8> {
    let mut x = 0x2545_F491u32;
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            (x >> 24) as u8
        })
        .collect()
}

/// Grey noise that carries the pattern of level `H` as it is after scaling to 50 %: every chip
/// covers half as many pixels on a side.
fn marked_at_half_size(key: &Key, id: u32, w: usize, h: usize, channels: usize) -> Vec<u8> {
    let signs = signs_coded(key, id, Level::H.code());
    let chip = Level::H.pattern().chip / 2;
    noise(w * h)
        .iter()
        .enumerate()
        .flat_map(|(i, n)| {
            let sign = signs[position(i % w, i / w, chip)];
            std::iter::repeat_n((124 + (n % 8) as i16 + 4 * sign) as u8, channels)
        })
        .collect()
}

#[test]
fn peak_heap_of_the_detection_is_pinned() {
    const RGBA: usize = 4;
    let key = Key::poc();
    // Width, height, and the limit for level `H` in bytes.
    for (w, h, limit) in [
        (270, 300, 7_900_000),
        (540, 600, 30_500_000),
        (1080, 1200, 32_500_000),
    ] {
        for (content, px) in [
            ("flat", vec![128u8; w * h * RGBA]),
            ("noise", noise(w * h * RGBA)),
        ] {
            for level in [Level::L, Level::M] {
                let det = LevelDetector::new(level);
                let used = peak(|| drop(det.detect(&key, &px, w, h, RGBA)));
                assert_eq!(
                    used,
                    detection_peak(level, w, h),
                    "{level:?} {content} {w}x{h}"
                );
            }
            let det = LevelDetector::new(Level::H);
            let used = peak(|| drop(det.detect(&key, &px, w, h, RGBA)));
            assert!(used <= limit, "H {content} {w}x{h}: {used} bytes");
        }
    }

    // A long thin image, where what is held per column counts most, and one that is less than a
    // tile of level `M` high, for which nothing beyond the plane is held.
    let w = 10_000;
    for (h, expected) in [(64, detection_peak(Level::M, w, 64)), (31, w * 31)] {
        let px = noise(w * h * RGBA);
        let det = LevelDetector::new(Level::M);
        let used = peak(|| drop(det.detect(&key, &px, w, h, RGBA)));
        assert_eq!(used, expected, "M {w}x{h}");
    }

    // Level `H` warps this image back to twice its width and height, and searches that.
    let (w, h) = (1080, 1200);
    let px = marked_at_half_size(&key, 7, w, h, RGBA);
    let det = LevelDetector::new(Level::H);
    let mut found = None;
    let used = peak(|| found = Some(det.detect(&key, &px, w, h, RGBA).decide(0.0)));
    assert_eq!(found, Some(Decision::Detected(7)), "the map must be found");
    assert!(used <= 53_000_000, "H at half size: {used} bytes");

    // The windows of the homography, half of this side, just miss a transform of 1024.
    let (w, h) = (1540, 1540);
    let px = noise(w * h * RGBA);
    let used = peak(|| drop(det.detect(&key, &px, w, h, RGBA)));
    assert!(used <= 117_000_000, "H {w}x{h}: {used} bytes");
}
