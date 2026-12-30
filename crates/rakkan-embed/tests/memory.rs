//! How much heap each embedding uses beyond the image it is given, at three image sizes.
//!
//! A global allocator counts the allocations, the bytes allocated and the most bytes held at
//! once while one call runs. The counts depend only on the input, so they are pinned exactly
//! rather than timed. Comparing three sizes is what catches an extra allocation that grows
//! with the image (O(n)): a constant one shows the same peak at every size.
//!
//! What is counted is the optimized test build (`[profile.test]` in the root `Cargo.toml`): an
//! allocation whose memory is never used can be removed by the compiler and is then not seen.
//! Such an allocation costs nothing in that build either.
//!
//! The counters are global, so this file holds a single test: two tests in one binary would
//! run on two threads and count each other's allocations.

use rakkan_embed::internals::{texture_amplitudes, Masking};
use rakkan_embed::{embed_level, embed_uniform};
use rakkan_format::{Channel, Code, Key, Level, Pattern};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static COUNT: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is passed to `System` unchanged; the counters only observe.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller's contract for `alloc` is passed on as it is.
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            COUNT.fetch_add(1, Relaxed);
            BYTES.fetch_add(layout.size(), Relaxed);
            let now = LIVE.fetch_add(layout.size(), Relaxed) + layout.size();
            PEAK.fetch_max(now, Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        // SAFETY: the caller's contract for `dealloc` is passed on as it is.
        unsafe { System.dealloc(p, layout) };
        LIVE.fetch_sub(layout.size(), Relaxed);
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// What one call used: allocations, bytes allocated in all, and the most bytes held at once
/// above what was held when it started.
#[derive(Debug, PartialEq, Eq)]
struct Use {
    allocations: usize,
    bytes: usize,
    peak: usize,
}

fn measure(f: impl FnOnce()) -> Use {
    let base = LIVE.load(Relaxed);
    PEAK.store(base, Relaxed);
    let (c, b) = (COUNT.load(Relaxed), BYTES.load(Relaxed));
    f();
    Use {
        allocations: COUNT.load(Relaxed) - c,
        bytes: BYTES.load(Relaxed) - b,
        peak: PEAK.load(Relaxed) - base,
    }
}

const SIZES: [(usize, usize); 3] = [(256, 256), (512, 512), (1024, 1024)];
const RGBA: usize = 4;
const NONE: Use = Use {
    allocations: 0,
    bytes: 0,
    peak: 0,
};

#[test]
fn heap_use_of_the_embedding_is_pinned_at_three_sizes() {
    let key = Key::poc();
    for (w, h) in SIZES {
        let mut px = vec![128u8; w * h * RGBA];
        let pattern = Pattern {
            chip: 1,
            channel: Channel::Luma,
        };
        let uniform = measure(|| {
            embed_uniform(&key, 7, Code::Parity, 384, pattern, &mut px, w, h, RGBA).unwrap();
        });
        assert_eq!(uniform, NONE, "embed_uniform at {w}x{h}");
        for level in [Level::L, Level::M, Level::H] {
            let used = measure(|| embed_level(&key, 7, level, &mut px, w, h, RGBA));
            assert_eq!(used, NONE, "embed_level {level:?} at {w}x{h}");
        }
        // The answer is one amplitude per pixel: the only heap is that vector, sized once.
        let plane = vec![128u8; w * h];
        let mut amplitudes = Vec::new();
        let used = measure(|| {
            amplitudes = texture_amplitudes(&plane, w, h, 2, Masking { knee: 29, max: 8 })
        });
        let answer = Use {
            allocations: 1,
            bytes: w * h,
            peak: w * h,
        };
        assert_eq!(used, answer, "texture_amplitudes at {w}x{h}");
    }
}
