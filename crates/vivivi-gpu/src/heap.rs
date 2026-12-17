//! The process's Rust allocator with the `mimalloc` feature ([`Heap`], the
//! `vivivi` binary's global allocator): mimalloc v3 (larpcity/larp feb3edc)
//! where `VIVIVI_MIMALLOC` says, the system's heap everywhere else.
//!
//! `VIVIVI_MIMALLOC` ([`configure`], read once by `main`):
//! - `all`: every block of ours from
//!   mimalloc, as feb3edc. Its cold hold was 1.37 times as fast on this PC
//!   (374 -> 273 s), at +1.1 to +1.3 GB of commit in the world (ag-port2,
//!   8 Dec);
//! - `translate` (the default, the user's choice, 9 Dec): only the blocks made inside a shader translation
//!   ([`translating`]), the work of the cold hold; the title's blocks
//!   (`XMemAllocDefault` takes them with `std::alloc::alloc`), the
//!   recorders' and the rest stay on the system's heap. Nothing long-lived
//!   is made in a translation (the cache keeps the encoded entry, which is
//!   read back outside it), so the pages go back once the translations end
//!   ([`translations_ended`]). Cold starts (ag-cold, 9 Dec, one run each):
//!   world 483 s -> 407 s with an empty cache (mimalloc for all: 411 s), held
//!   370 -> 280 s with the lists kept. World-mean commit against ours with an
//!   empty cache: +0.1 to +0.7 GB over five runs (run-to-run noise about
//!   +-0.25 GB; all: +1.4 GB); none seen with the lists kept;
//! - `off`: the system's heap only.
//!
//! A block is always freed and grown by the allocator it came from, whatever
//! the thread and whatever the mode: mimalloc's page map says whether a
//! pointer is one of its blocks (`mi_is_in_heap_region`, a two-level table
//! lookup; false before mimalloc made anything). Blocks may cross threads:
//! mimalloc frees another thread's block itself, and the system's heap is
//! one for the process.
//!
//! `VIVIVI_MIMALLOC_LEAN=1`: mimalloc's options set through its option API
//! (not the environment) before it makes anything: freed pages decommitted
//! at once (`purge_delay` 0, not 1000 ms), arenas never committed eagerly,
//! no large OS pages, no full pages retained per size class.

#![cfg_attr(not(feature = "mimalloc"), allow(dead_code))]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

/// Nothing from mimalloc (also before `main` set the mode).
const OFF: u8 = 0;
/// Blocks made inside a translation from mimalloc.
const TRANSLATE: u8 = 1;
/// Every block from mimalloc.
const ALL: u8 = 2;

static MODE: AtomicU8 = AtomicU8::new(OFF);

thread_local! {
    /// Inside a translation ([`translating`]) on this thread. Const-made, with
    /// no destructor: the allocator may read it at any time, at thread exit
    /// too.
    static INSIDE: Cell<bool> = const { Cell::new(false) };
    /// This thread made a block in mimalloc ([`translating`]), and the last
    /// collect epoch it answered ([`collect_if_asked`]).
    static USED: Cell<bool> = const { Cell::new(false) };
    static ANSWERED: Cell<u64> = const { Cell::new(0) };
}

/// Raised at the end of a burst of translations ([`translations_ended`]): every
/// thread that made blocks in mimalloc then gives its free pages back
/// ([`collect_if_asked`]).
static COLLECT_EPOCH: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// `VIVIVI_MIMALLOC_COLLECT=0`: no collect at the end of a burst (measuring).
fn collect_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VIVIVI_MIMALLOC_COLLECT").map_or(true, |v| v.trim() != "0"))
}

/// A thread that made blocks in mimalloc and has not answered the latest end of a
/// burst ([`translations_ended`]) collects its heap now (`mi_collect(true)`: its free
/// pages back to the arenas, and the arenas' free memory decommitted). The pipeline
/// workers call it when they wake with nothing to do, the translation threads
/// before they end. Cheap when nothing is asked.
pub fn collect_if_asked() {
    #[cfg(feature = "mimalloc")]
    {
        let epoch = COLLECT_EPOCH.load(Relaxed);
        if epoch != 0 && USED.get() && ANSWERED.get() != epoch {
            ANSWERED.set(epoch);
            // SAFETY: a plain call on this thread's own heap.
            unsafe { mi::mi_collect(true) };
        }
    }
}

#[cfg(feature = "mimalloc")]
mod mi {
    use std::ffi::{c_long, c_void};

    // mimalloc v3's option numbers (libmimalloc-sys 0.1.49, c_src/mimalloc/v3/include/mimalloc.h,
    // `mi_option_e`; its `_mi_option_last` is 47, as the crate's extended.rs says).
    pub(super) const ARENA_EAGER_COMMIT: i32 = 4;
    pub(super) const ALLOW_LARGE_OS_PAGES: i32 = 6;
    pub(super) const PURGE_DELAY: i32 = 15;
    pub(super) const PAGE_FULL_RETAIN: i32 = 36;

    // In the static library libmimalloc-sys builds (the `mimalloc` crate's
    // own), declared here as the crate declares them only with its
    // `extended` feature.
    unsafe extern "C" {
        pub(super) fn mi_is_in_heap_region(p: *const c_void) -> bool;
        pub(super) fn mi_option_get(option: i32) -> c_long;
        pub(super) fn mi_option_set(option: i32, value: c_long);
        pub(super) fn mi_collect(force: bool);
        pub(super) fn mi_process_info(
            elapsed_msecs: *mut usize,
            user_msecs: *mut usize,
            system_msecs: *mut usize,
            current_rss: *mut usize,
            peak_rss: *mut usize,
            current_commit: *mut usize,
            peak_commit: *mut usize,
            page_faults: *mut usize,
        );
    }
}

/// The mode `value` names (`VIVIVI_MIMALLOC`), `None` for one it does not.
fn parse_mode(value: Option<&str>) -> Option<u8> {
    match value.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        Some("all" | "1") => Some(ALL),
        None | Some("") | Some("translate" | "translations") => Some(TRANSLATE),
        Some("off" | "0" | "system") => Some(OFF),
        Some(_) => None,
    }
}

/// Reads `VIVIVI_MIMALLOC` and `VIVIVI_MIMALLOC_LEAN` (module docs) and puts
/// them in effect. Called once, early in `main`, before any thread of ours:
/// until then every block comes from the system's heap. Without the
/// `mimalloc` feature it does nothing.
pub fn configure() {
    #[cfg(feature = "mimalloc")]
    {
        let asked = std::env::var("VIVIVI_MIMALLOC").ok();
        let mode = parse_mode(asked.as_deref()).unwrap_or_else(|| {
            tracing::warn!(value = ?asked, "VIVIVI_MIMALLOC: not all, translate or off; translate is kept");
            TRANSLATE
        });
        let lean = std::env::var("VIVIVI_MIMALLOC_LEAN").is_ok_and(|v| v.trim() == "1");
        if lean {
            // SAFETY: plain calls into mimalloc, before it made anything for us.
            unsafe {
                // The bundled v3's default, so the numbers above are its.
                let delay = mi::mi_option_get(mi::PURGE_DELAY);
                if delay == 1000 {
                    mi::mi_option_set(mi::PURGE_DELAY, 0);
                    mi::mi_option_set(mi::ARENA_EAGER_COMMIT, 0);
                    mi::mi_option_set(mi::ALLOW_LARGE_OS_PAGES, 0);
                    mi::mi_option_set(mi::PAGE_FULL_RETAIN, 0);
                } else {
                    tracing::warn!(delay, "VIVIVI_MIMALLOC_LEAN: purge_delay is not mimalloc v3's 1000; options left");
                }
            }
        }
        MODE.store(mode, Relaxed);
        tracing::info!(
            mode = ["off", "translate", "all"][mode as usize],
            lean,
            "allocator: mimalloc (VIVIVI_MIMALLOC, VIVIVI_MIMALLOC_LEAN)"
        );
    }
}

/// Runs `f` as a shader translation: with `VIVIVI_MIMALLOC=translate` its
/// blocks come from mimalloc; the thread is marked as one to collect at the
/// end of the burst ([`collect_if_asked`]).
pub fn translating<R>(f: impl FnOnce() -> R) -> R {
    struct Leave(bool);
    impl Drop for Leave {
        fn drop(&mut self) {
            INSIDE.set(self.0);
        }
    }
    if MODE.load(Relaxed) != OFF {
        USED.set(true);
    }
    let _leave = Leave(INSIDE.replace(true));
    f()
}

/// `value`, made inside a translation and kept past it, on the system's heap
/// with `VIVIVI_MIMALLOC=translate` (a copy made outside the translation;
/// the one made inside goes back to mimalloc), so no long-lived block keeps
/// a mimalloc page; as it is otherwise.
pub fn kept<T: Clone>(value: T) -> T {
    if MODE.load(Relaxed) == TRANSLATE && !INSIDE.get() { value.clone() } else { value }
}

/// A burst of translations is over (the hold's, the later lane's, the workers
/// running out after a batch): every thread that made blocks in mimalloc is
/// asked to give its free pages back ([`collect_if_asked`]; the caller wakes
/// the idle workers), this one does now, and mimalloc's freed memory is
/// decommitted process-wide; the process's commit before and after (as
/// mimalloc reads it) is logged. `what` names the moment.
/// `VIVIVI_MIMALLOC_COLLECT=0` leaves it out.
pub fn translations_ended(what: &str) {
    #[cfg(feature = "mimalloc")]
    if MODE.load(Relaxed) != OFF && collect_on() {
        // Mid-session `mi_collect(true)` decommits all mimalloc arena pages,
        // causing 9k-19k demand-zero page-fault storms when the next pipeline
        // batch translates. Keep the big startup/hold collection, and skip
        // mid-session forced decommits while >= 4 GiB physical RAM is free.
        let is_startup = what.contains("hold") || what.contains("startup") || what.contains("earlier");
        if !is_startup {
            use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
            let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
            status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
            if unsafe { GlobalMemoryStatusEx(&mut status) } != 0 && status.ullAvailPhys >= (4u64 << 30) {
                return;
            }
        }
        COLLECT_EPOCH.fetch_add(1, Relaxed);
        let before = mimalloc_commit_mb();
        collect_if_asked();
        // SAFETY: a plain call; with `force` it purges the arenas process-wide.
        unsafe { mi::mi_collect(true) };
        tracing::info!(
            what,
            process_commit_mb_before = before.0,
            process_commit_mb = mimalloc_commit_mb().0,
            process_peak_commit_mb = before.1,
            "allocator: mimalloc collected"
        );
    }
    #[cfg(not(feature = "mimalloc"))]
    let _ = what;
}

/// The process's commit now and at its peak, in MB, as `mi_process_info` reads it
/// (not mimalloc's own share).
#[cfg(feature = "mimalloc")]
fn mimalloc_commit_mb() -> (usize, usize) {
    let mut v = [0usize; 8];
    let [a, b, c, d, e, f, g, h] = &mut v;
    // SAFETY: eight places for mimalloc to write.
    unsafe { mi::mi_process_info(a, b, c, d, e, f, g, h) };
    (v[5] >> 20, v[6] >> 20)
}

/// The global allocator of a build with the `mimalloc` feature (module docs).
pub struct Heap;

#[cfg(feature = "mimalloc")]
impl Heap {
    #[inline]
    fn mimalloc_now() -> bool {
        match MODE.load(Relaxed) {
            OFF => false,
            ALL => true,
            _ => INSIDE.try_with(Cell::get).unwrap_or(false),
        }
    }

    #[inline]
    fn is_mimalloc(ptr: *mut u8) -> bool {
        // SAFETY: a lookup in mimalloc's page map; any pointer may be asked.
        unsafe { mi::mi_is_in_heap_region(ptr.cast()) }
    }
}

// SAFETY: every block is made by one of the two allocators and freed or
// grown by the one whose it is (`is_mimalloc`), each under its own contract.
#[cfg(feature = "mimalloc")]
unsafe impl GlobalAlloc for Heap {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller's contract, passed on.
        unsafe {
            if Self::mimalloc_now() { mimalloc::MiMalloc.alloc(layout) } else { System.alloc(layout) }
        }
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: as above.
        unsafe {
            if Self::mimalloc_now() { mimalloc::MiMalloc.alloc_zeroed(layout) } else { System.alloc_zeroed(layout) }
        }
    }

    #[inline]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` is a live block of the allocator it is given back to.
        unsafe {
            if Self::is_mimalloc(ptr) { mimalloc::MiMalloc.dealloc(ptr, layout) } else { System.dealloc(ptr, layout) }
        }
    }

    #[inline]
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: as above; a block stays with its allocator when it grows.
        unsafe {
            if Self::is_mimalloc(ptr) {
                mimalloc::MiMalloc.realloc(ptr, layout, new_size)
            } else {
                System.realloc(ptr, layout, new_size)
            }
        }
    }
}

/// Without the feature: the system's heap (a binary without the feature
/// does not make it its allocator; this keeps the name).
#[cfg(not(feature = "mimalloc"))]
// SAFETY: the system's heap, unchanged.
unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller's contract, passed on.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: as above.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_are_read_from_the_switch() {
        assert_eq!(parse_mode(None), Some(TRANSLATE));
        assert_eq!(parse_mode(Some("translate")), Some(TRANSLATE));
        assert_eq!(parse_mode(Some(" OFF ")), Some(OFF));
        assert_eq!(parse_mode(Some("all")), Some(ALL));
        assert_eq!(parse_mode(Some("half")), None);
    }

    #[test]
    fn a_translation_scope_nests_and_ends() {
        assert!(!INSIDE.get());
        let inner = translating(|| translating(|| INSIDE.get()) && INSIDE.get());
        assert!(inner);
        assert!(!INSIDE.get());
        let _ = std::panic::catch_unwind(|| translating(|| panic!("left by a panic")));
        assert!(!INSIDE.get());
    }

    /// Blocks made inside and outside a translation, freed and grown on
    /// other threads and in the other scope, each by its own allocator.
    #[cfg(feature = "mimalloc")]
    #[test]
    fn blocks_go_back_to_their_own_allocator() {
        let heap = Heap;
        let layout = Layout::from_size_align(100, 8).unwrap();
        let big = Layout::from_size_align(3 << 20, 64).unwrap();
        let old = MODE.swap(TRANSLATE, Relaxed);
        // SAFETY: blocks of `heap`, used within their layouts.
        unsafe {
            let sys = heap.alloc(layout);
            let mi = translating(|| heap.alloc(layout));
            let mi_big = translating(|| heap.alloc_zeroed(big));
            assert!(!Heap::is_mimalloc(sys));
            assert!(Heap::is_mimalloc(mi) && Heap::is_mimalloc(mi_big));
            assert_eq!(*mi_big.add((3 << 20) - 1), 0);
            // Grown in the other scope: each stays with its own.
            let sys = translating(|| heap.realloc(sys, layout, 5000));
            let mi = heap.realloc(mi, layout, 5000);
            assert!(!Heap::is_mimalloc(sys) && Heap::is_mimalloc(mi));
            let grown = Layout::from_size_align(5000, 8).unwrap();
            let (sys, mi, mi_big) = (sys as usize, mi as usize, mi_big as usize);
            std::thread::spawn(move || {
                heap.dealloc(sys as *mut u8, grown);
                translating(|| heap.dealloc(mi as *mut u8, grown));
                heap.dealloc(mi_big as *mut u8, big);
            })
            .join()
            .unwrap();
        }
        translations_ended("test");
        MODE.store(old, Relaxed);
    }
}
