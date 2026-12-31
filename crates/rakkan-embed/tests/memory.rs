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
//! The counters belong to the thread that allocates, because the test harness allocates on its own
//! thread while the test runs. An embedding runs on the thread that calls it; if it ever used
//! others, what they allocate would not be counted here.

use rakkan_embed::internals::{texture_amplitudes, Masking};
use rakkan_embed::{embed_level, embed_uniform};
use rakkan_format::{Channel, Code, Key, Level, Pattern};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counting;
thread_local! {
    /// Bytes allocated minus bytes freed by this thread: below 0 if it frees what another
    /// one allocated.
    static LIVE: Cell<isize> = const { Cell::new(0) };
    static PEAK: Cell<isize> = const { Cell::new(0) };
    static COUNT: Cell<usize> = const { Cell::new(0) };
    static BYTES: Cell<usize> = const { Cell::new(0) };
}

// SAFETY: every call is passed to `System` unchanged; the counters only observe.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller's contract for `alloc` is passed on as it is.
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            COUNT.set(COUNT.get() + 1);
            BYTES.set(BYTES.get() + layout.size());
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

/// What one call used on its thread: allocations, bytes allocated in all, and the most bytes
/// held at once above what was held when it started.
#[derive(Debug, PartialEq, Eq)]
struct Use {
    allocations: usize,
    bytes: usize,
    peak: usize,
}

fn measure(f: impl FnOnce()) -> Use {
    let base = LIVE.get();
    PEAK.set(base);
    let (c, b) = (COUNT.get(), BYTES.get());
    f();
    Use {
        allocations: COUNT.get() - c,
        bytes: BYTES.get() - b,
        peak: (PEAK.get() - base) as usize,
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
