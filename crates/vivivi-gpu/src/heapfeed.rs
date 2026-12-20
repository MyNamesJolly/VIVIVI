//! The title's graphics heap as one buffer in the card's memory, fed from
//! title memory at the moments the title states a range of it written.
//!
//! Title memory stays what the title reads and writes. The heap's title
//! buffer (the title's resource over its transient pool, frame heaps and
//! pools) gets one buffer in the card's memory, which shaders bind and
//! which is the layer's only copy of it (`crate::shadow`, the fed heap).
//! Its whole range goes up once when it is made ([`fill`]). After that the
//! title-side hooks call [`written`] with each range the title announces:
//! the bytes are taken from title memory into upload memory at once, on the
//! caller's thread, and a copy of them into the card buffer is queued.
//! Ahead of every host submission the copies queued so far go to the copy
//! queue (`crate::host`, `Host::copy_send`), and the submission's queue
//! waits for them (`Host::behind_copies`). Nothing comes back from the card
//! and nothing is compared: the card's own writes live in the card buffer
//! alone, and the ranges the card alone writes (the title's frame heaps 4
//! and 5, [`cards_own`]) are never a copy's destination.
//!
//! The feed knows nothing of the title's structures: the hooks turn the
//! title's calls into byte ranges.
//!
//! The feed's lock protects what the feed holds; upload memory is made with
//! no lock held, since every submission takes the lock, and the range it
//! was made for is worked out again under the lock before it is cut
//! (`Feed`).
//!
//! `VIVIVI_FEED_DIRECT=1` (from MrEikka/jaxe v2026.12.08.4, GPL-3.0), with the
//! heap mapped (`VIVIVI_FED_GPU_UPLOAD=1`): an announcement writes its bytes
//! into the mapping without the feed's lock ([`written_direct`]). It holds the
//! card's own ranges as they are ([`CARDS_OWN`], read-locked) and the locks of
//! the 64 KiB stripes its range covers, taken in ascending order, so two
//! announcements whose ranges share a byte still write one after the other
//! and the later holds the later bytes. Where the bytes become visible to the
//! card is unchanged from `VIVIVI_FED_GPU_UPLOAD`: at the announcement. What
//! goes is one order of all announcements, also of ranges apart. No reader
//! could rely on that order: a list submitted while one announcement held the
//! lock found its range half written under the lock too.
//!
//! Diagnostics builds, `VIVIVI_HEAP_CHECK=1`: the feed keeps a model in
//! the PC's memory of every byte it queued, the first fill's included, and
//! at each flip ([`flipped`]) compares title memory with it over the heap's
//! range but the transient pool ([`transient_pool`]), whose pages of
//! contexts still recording differ rightly. A difference is a CPU write no
//! announcement carried; one in the card's own ranges is a CPU write where
//! the design has the CPU write nothing. And at each list's submission
//! ([`Reads`]) it compares title memory with the model over the ranges of
//! the heap the list's binds read, the transient pool's included: a
//! difference there is bytes a list is sent to read that had not gone up
//! as they are, announced after the list or written after their
//! announcement.
//!
//! Such a difference is one of three things, which the submission alone
//! cannot tell apart: bytes the title wrote for the list's frame and
//! announced only after the submission (the card is stale for the list);
//! bytes inside a wide view that no shader of the list reads; bytes the
//! title already wrote for a later frame, or a list submitted late (a part
//! a queue held behind a wait). So each differing range is said with the
//! list's host queue, whether it is a released part, how many frame-heap
//! flips lie between the recording of its binds and its submission, the
//! program whose bind asked and the runs of differing bytes in it (where in
//! a view they lie); and it is followed ([`Follow`]) to the announcements
//! that cover its runs afterwards: which announcement, before the list's
//! flight landed or by which flip, and whether it carried the bytes the
//! list was sent beside, or never within [`FOLLOW_FLIPS`] flips.

use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::ID3D12Resource;

use crate::host::{CopyClass, CopyUp};
use crate::shadow::Shadow;
use crate::staging::{Made, Piece, Staging, Want};

/// What the title's announcement was (for the counts only).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A cache write-back of cached heap memory.
    WriteBack,
    /// The frame heaps' flip: what was allocated after the write-back job.
    Flip,
    /// A transient page released.
    TransientRelease,
    /// A kept transient page at a kick, up to its cursor.
    TransientKick,
    /// A transient page its context retired and still holds, at the enqueue
    /// of lists that read it.
    TransientRetired,
    /// The material constants pool.
    Material,
    /// The record pool.
    RecordPool,
    /// The instance lists a view's finish job fills (frame heap 5).
    InstanceLists,
    /// A write of the layer's own into title memory ([`layer_wrote`]).
    Layer,
}

#[cfg(feature = "diagnostics")]
impl Event {
    /// The announcement in words, for the check's lines.
    fn words(self) -> &'static str {
        match self {
            Event::WriteBack => "a cache write-back",
            Event::Flip => "the frame heaps' flip",
            Event::TransientRelease => "a transient release",
            Event::TransientKick => "a transient kick",
            Event::TransientRetired => "a retired transient page at an enqueue",
            Event::Material => "the material constants",
            Event::RecordPool => "the record pool",
            Event::InstanceLists => "a view's instance lists",
            Event::Layer => "a write of ours",
        }
    }
}

/// How many [`Event`]s there are.
const EVENTS: usize = 9;

/// Whether the title-side hooks are all in ([`hooked`]).
static HOOKED: AtomicBool = AtomicBool::new(false);

/// Whether the heap is not fed: said once, at the first ask for its title
/// buffer that finds it cannot be ([`feeding`], [`refused`]).
static NOT_FED: AtomicBool = AtomicBool::new(false);

/// The title-side hooks are all in: announcements will come. Without this
/// the heap is not fed.
pub fn hooked() {
    HOOKED.store(true, Ordering::Relaxed);
}

/// Whether the heap is fed here (or is to be, once its title buffer is
/// asked for): otherwise a hook has nothing to tell.
pub fn on() -> bool {
    HOOKED.load(Ordering::Relaxed) && !NOT_FED.load(Ordering::Acquire)
}

/// A title buffer `[start, start + len)` of the graphics heap is asked for
/// a copy (`crate::shadow`): whether the heap is fed. Says once why not.
pub(crate) fn feeding(start: u64, len: u64) -> bool {
    if NOT_FED.load(Ordering::Acquire) {
        return false;
    }
    if made() {
        return true;
    }
    if !HOOKED.load(Ordering::Relaxed) {
        refused(
            start,
            len,
            "the heap events' hooks, the title's statements that a range of the heap is written, are not all in \
             for this build (`apps/vivivi` `heap_events`)",
        );
        return false;
    }
    if !crate::titleviews::shown(start as usize, len as usize) {
        refused(start, len, "the runtime's views do not show all of its memory");
        return false;
    }
    true
}

/// The heap is not fed from now on, for `why`: each title buffer in it has
/// a host copy of its own, as other title memory (said once).
pub(crate) fn refused(start: u64, len: u64, why: &str) {
    if !NOT_FED.swap(true, Ordering::AcqRel) {
        tracing::warn!("the title's graphics heap {start:#x}+{len:#x} is not fed, its buffers have host copies of their own: {why}");
    }
}

/// Whether the card buffer is made ([`fill`]).
pub(crate) fn made() -> bool {
    RANGE[1].load(Ordering::Acquire) != 0
}

/// A title buffer `[start, start + len)` of the graphics heap that the fed
/// heap does not hold has a host copy of its own beside it (said once: the
/// heap has one title buffer over all of it, and that is what is fed).
pub(crate) fn beside(start: u64, len: u64) {
    static SAID: std::sync::Once = std::sync::Once::new();
    SAID.call_once(|| {
        tracing::warn!(
            "the title's graphics heap: a title buffer {start:#x}+{len:#x} outside the fed heap's range has a host copy of its own (said once)"
        )
    });
}

/// A named part of the heap's title memory, `[from, to)`, for the check's
/// report ([`regions`]).
#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub name: &'static str,
    pub from: usize,
    pub to: usize,
}

/// A copy queued: `len` bytes from `offset` of upload buffer `buffer` (cut
/// from arena `arena`, `crate::staging::Piece`), to offset `at` of the card
/// buffer.
pub(crate) struct Queued {
    pub(crate) buffer: ID3D12Resource,
    pub(crate) offset: u64,
    pub(crate) arena: Option<usize>,
    pub(crate) at: u64,
    pub(crate) len: u64,
}

/// The card buffer and what it is of.
struct Heap {
    /// Title memory `[start, end)`: the heap's title buffer.
    start: usize,
    end: usize,
    /// Its copy, the fed heap (`Shadow::fed`), which holds the card buffer.
    shadow: Arc<Shadow>,
    /// The CPU mapping of the card buffer, where the title's bytes are written
    /// straight into the card's memory (`VIVIVI_FED_GPU_UPLOAD`, larp-amd #832;
    /// 0: not mapped, and every announcement is staged through upload arenas
    /// and copied up the copy queue).
    mapped: usize,
}


/// What the feed holds, under one lock: an announcement takes its bytes and
/// queues its copy under it, so the copies are queued in the order the
/// bytes were taken, whatever threads announce.
///
/// The lock protects what the feed holds; the host's calls that make memory
/// (upload memory, `crate::staging`) are made with no lock held, since every
/// submission takes this lock ([`send`]). Where a range needs upload memory
/// not yet made, the announcement lets the lock go, has it made, takes the
/// lock again and goes on from that range ([`written`], [`fill`]).
struct Feed {
    heap: Option<Heap>,
    queued: Vec<Queued>,
    /// The queued copies whose bytes are taken with the lock let go
    /// ([`Feed::reserve`]), until a send has seen to them ([`filled`]).
    filling: Vec<Arc<Fill>>,
    staging: Staging,
    /// The ranges the card alone writes, `[from, to)`, sorted and apart
    /// ([`cards_own`]).
    cards_own: Vec<(usize, usize)>,
    /// The heap's named parts ([`regions`]), for the check's report.
    #[cfg(feature = "diagnostics")]
    regions: Vec<Region>,
    /// With the check ([`check_on`]): the heap's bytes as the feed queued
    /// them, from the heap's start.
    #[cfg(feature = "diagnostics")]
    model: Option<Vec<u8>>,
    /// With the check: the differing ranges of lists' reads being followed
    /// to the announcements that cover them.
    #[cfg(feature = "diagnostics")]
    follow: Follow,
    /// With the check and `VIVIVI_FEED_DIRECT`: the ranges lists in flight read.
    #[cfg(feature = "diagnostics")]
    flying: Flying,
}

static FEED: Mutex<Feed> = Mutex::new(Feed {
    heap: None,
    queued: Vec::new(),
    filling: Vec::new(),
    staging: Staging::new("upload memory of the fed graphics heap", uploads_made),
    cards_own: Vec::new(),
    #[cfg(feature = "diagnostics")]
    regions: Vec::new(),
    #[cfg(feature = "diagnostics")]
    model: None,
    #[cfg(feature = "diagnostics")]
    follow: Follow::new(),
    #[cfg(feature = "diagnostics")]
    flying: Flying::new(),
});

/// The transient pool's title range `[from, to)` ([`transient_pool`]).
static TRANSIENT: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// The title's transient pool is `[range.0, range.1)` of title memory: the
/// check leaves it out ([`flipped`]).
pub fn transient_pool(range: (usize, usize)) {
    TRANSIENT[0].store(range.0 as u64, Ordering::Relaxed);
    TRANSIENT[1].store(range.1 as u64, Ordering::Relaxed);
}

/// `VIVIVI_HEAP_CHECK=1` (diagnostics builds): the check of what went up
/// against title memory, at each flip and at each list's submission.
#[cfg(feature = "diagnostics")]
pub(crate) fn check_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VIVIVI_HEAP_CHECK").is_some_and(|v| v == "1"))
}

fn feed() -> std::sync::MutexGuard<'static, Feed> {
    let spin = spin_ns();
    if spin != 0 {
        // `VIVIVI_FEED_SPIN`: the lock is held for about a microsecond at a time by
        // thousands of announcements a frame from the title's recording threads; a
        // waiter that parks wakes tens of microseconds later. Try for a while first.
        let began = std::time::Instant::now();
        let mut round = 0u32;
        loop {
            match FEED.try_lock() {
                Ok(feed) => return feed,
                Err(std::sync::TryLockError::Poisoned(e)) => return e.into_inner(),
                Err(std::sync::TryLockError::WouldBlock) => {}
            }
            for _ in 0..16 {
                std::hint::spin_loop();
            }
            round += 1;
            if round % 32 == 0 && began.elapsed().as_nanos() as u64 >= spin {
                break;
            }
        }
    }
    FEED.lock().unwrap_or_else(|e| e.into_inner())
}

/// `VIVIVI_FEED_SPIN=<us>`: how long a thread tries the feed's lock before it waits
/// parked ([`feed`]); unset or 0, as before (the lock's own short spin, then parked).
fn spin_ns() -> u64 {
    static NS: OnceLock<u64> = OnceLock::new();
    *NS.get_or_init(|| {
        let us = std::env::var("VIVIVI_FEED_SPIN").ok().and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(0).min(1000);
        if us != 0 {
            tracing::info!(us, "perf: the fed heap's lock is tried this long before a parked wait (VIVIVI_FEED_SPIN)");
        }
        us * 1000
    })
}

pub(crate) fn trim_uploads(finished: u64, now: u64) {
    let released = match FEED.try_lock() {
        Ok(mut feed) => feed.staging.trim(finished, now),
        Err(_) => return,
    };
    if !released.is_empty() {
        tracing::debug!(arenas = released.len(), "fed graphics heap: released idle upload arenas");
    }
}

/// The heap's title range `[start, end)` once its card buffer is made (0, 0
/// before): asked with no lock. Set once, under the feed's lock.
static RANGE: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// Whether copies are queued (asked at every submission).
static QUEUED: AtomicBool = AtomicBool::new(false);

/// Since the last frame line: per [`Event`], copies queued and their bytes;
/// then ranges refused (in the card's own memory) and their bytes; ranges
/// dropped before the card buffer was made and their bytes; reads of title
/// memory that faulted and went through the kernel; microseconds the
/// feed's lock was held by announcements.
static COUNTS: [AtomicU64; 2 * EVENTS + 6] = [const { AtomicU64::new(0) }; 2 * EVENTS + 6];
const REFUSED: usize = 2 * EVENTS;
const DROPPED: usize = 2 * EVENTS + 2;
const FAULTED: usize = 2 * EVENTS + 4;
const HELD_US: usize = 2 * EVENTS + 5;

struct TlsCounts {
    vals: [u64; 2 * EVENTS + 6],
    direct_writes: u64,
    pending: u32,
}

impl TlsCounts {
    #[inline]
    fn flush(&mut self) {
        for (i, v) in self.vals.iter_mut().enumerate() {
            if *v != 0 {
                COUNTS[i].fetch_add(*v, Ordering::Relaxed);
                *v = 0;
            }
        }
        if self.direct_writes != 0 {
            DIRECT_COUNTS[0].fetch_add(self.direct_writes, Ordering::Relaxed);
            self.direct_writes = 0;
        }
        self.pending = 0;
    }
}

impl Drop for TlsCounts {
    fn drop(&mut self) {
        self.flush();
    }
}

thread_local! {
    static TLS_COUNTS: std::cell::RefCell<TlsCounts> = const {
        std::cell::RefCell::new(TlsCounts { vals: [0; 2 * EVENTS + 6], direct_writes: 0, pending: 0 })
    };
}

#[inline]
fn count(at: usize, n: u64) {
    if !(cfg!(feature = "diagnostics") || crate::cardzones::times()) {
        return;
    }
    // Batch per-thread counter increments in TLS and flush every 512 calls to avoid
    // cross-core atomic cache-line bounces on `COUNTS` and `DIRECT_COUNTS[0]`.
    TLS_COUNTS.with(|cell| {
        let mut tls = cell.borrow_mut();
        tls.vals[at] += n;
        tls.pending += 1;
        if tls.pending >= 512 {
            tls.flush();
        }
    });
}

#[inline]
fn count_event(event: Event, bytes: usize) {
    if !(cfg!(feature = "diagnostics") || crate::cardzones::times()) {
        return;
    }
    TLS_COUNTS.with(|cell| {
        let mut tls = cell.borrow_mut();
        tls.vals[2 * event as usize] += 1;
        tls.vals[2 * event as usize + 1] += bytes as u64;
        tls.pending += 1;
        if tls.pending >= 512 {
            tls.flush();
        }
    });
}

#[inline]
fn count_direct_event(event: Event, bytes: usize) {
    if !(cfg!(feature = "diagnostics") || crate::cardzones::times()) {
        return;
    }
    TLS_COUNTS.with(|cell| {
        let mut tls = cell.borrow_mut();
        tls.vals[2 * event as usize] += 1;
        tls.vals[2 * event as usize + 1] += bytes as u64;
        tls.direct_writes += 1;
        tls.pending += 1;
        if tls.pending >= 512 {
            tls.flush();
        }
    });
}

/// Upload buffers made for the feed since the start: arenas, buffers of
/// their own; and their bytes.
static MADE: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

/// [`Staging`]'s note of an upload buffer made.
fn uploads_made(arena: bool, bytes: u64) {
    let i = usize::from(!arena);
    MADE[i].fetch_add(1, Ordering::Relaxed);
    MADE[2 + i].fetch_add(bytes, Ordering::Relaxed);
}

/// Copies `len` bytes of title memory at `src` into `dst` (upload memory
/// of ours). The source lies in the heap's range, which the runtime's views
/// showed whole when the card buffer was made and which stays reserved for
/// the run, so it is read where it is; a fault all the same goes to the
/// kernel's read, and a range the kernel cannot read either is zeros.
fn take(src: usize, dst: *mut u8, len: usize) {
    if crate::safecopy::copy_known(src as *const u8, dst, len) {
        return;
    }
    take_fallback(src, dst, len);
}

/// Like [`take`], skipping `safecopy::install()`'s `Once` check.
///
/// # Safety
/// [`crate::safecopy::install`] must have already completed.
#[inline]
unsafe fn take_installed(src: usize, dst: *mut u8, len: usize) {
    // SAFETY: caller guarantees `safecopy::install()` ran; `dst` is writable upload memory.
    if unsafe { crate::safecopy::copy_known_installed(dst, src as *const u8, len) } {
        return;
    }
    take_fallback(src, dst, len);
}

#[cold]
fn take_fallback(src: usize, dst: *mut u8, len: usize) {
    count(FAULTED, 1);
    // SAFETY: `dst` is mapped upload memory of `len` bytes, written only
    // by this thread under the feed's lock (or, with `VIVIVI_FEED_DIRECT`,
    // under the locks of the stripes that cover it).
    let into = unsafe { std::slice::from_raw_parts_mut(dst, len) };
    if !crate::host::read_title(src as *const u8, into) {
        into.fill(0);
    }
}

impl Feed {
    /// Title bytes `[from, to)` of the heap into upload memory, and their
    /// copy queued, in this one section of the feed's lock. `made`: upload
    /// memory made for this range's [`Want`] with the lock let go, taken
    /// first; what of it is not used stays there for the caller to drop
    /// with the lock let go. `Err`: the range needs upload memory not yet
    /// made, and nothing was taken or queued.
    /// Title bytes `[from, to)` of the heap written straight into the card's
    /// memory where the shaders read them, when the heap is mapped
    /// (`VIVIVI_FED_GPU_UPLOAD`): no copy is queued and nothing waits on the
    /// copy queue; the stores are drained before the next submission reads
    /// them. `None`: the heap is not mapped, and the bytes are staged and
    /// copied up as before.
    fn write_mapped(&mut self, from: usize, to: usize) -> Option<()> {
        let heap = self.heap.as_ref()?;
        if heap.mapped == 0 {
            return None;
        }
        let offset = from.checked_sub(heap.start)?;
        if to > heap.end || to < from {
            return None;
        }
        let dst = heap.mapped.checked_add(offset)? as *mut u8;
        // With the check: into the model first, then from there into the
        // mapping (write-combined memory is never read back).
        #[cfg(feature = "diagnostics")]
        if let Some(model) = &mut self.model {
            let beside = &mut model[offset..offset + (to - from)];
            take(from, beside.as_mut_ptr(), to - from);
            // SAFETY: `dst` is `to - from` bytes of the heap's mapping, apart
            // from the model, written under the feed's lock.
            unsafe { std::ptr::copy_nonoverlapping(beside.as_ptr(), dst, to - from) };
            crate::host::drain_write_combined();
            return Some(());
        }
        // (`dst` is `to - from` bytes of the heap's mapping, written by this
        // thread under the feed's lock, as every announcement of the heap is.)
        take(from, dst, to - from);
        crate::host::drain_write_combined();
        Some(())
    }

    fn queue(&mut self, start: usize, from: usize, to: usize, made: &mut Option<Made>) -> Result<(), Want> {
        let len = (to - from) as u64;
        let Piece { buffer, offset, data, arena } = self.staging.cut_from(len, made)?;
        // With the check: taken into the model, and from there into the
        // upload memory (write-combined: not read back).
        #[cfg(feature = "diagnostics")]
        if let Some(model) = &mut self.model {
            let beside = &mut model[from - start..to - start];
            take(from, beside.as_mut_ptr(), to - from);
            // SAFETY: `data` is mapped upload memory of `to - from` bytes,
            // apart from the model.
            unsafe { std::ptr::copy_nonoverlapping(beside.as_ptr(), data, to - from) };
            self.queued.push(Queued { buffer, offset, arena, at: (from - start) as u64, len });
            QUEUED.store(true, Ordering::Release);
            return Ok(());
        }
        take(from, data, to - from);
        self.queued.push(Queued { buffer, offset, arena, at: (from - start) as u64, len });
        QUEUED.store(true, Ordering::Release);
        Ok(())
    }

    /// [`Feed::queue`], but for a range of at least `VIVIVI_FEED_OUTSIDE` bytes the
    /// copy is queued and its upload memory cut here while its bytes are taken after
    /// the lock is let go ([`Fill::run`]): `Some`, for the caller to run. It stands in
    /// `filling` too, and a send that takes the copy sees to its bytes first ([`filled`]).
    fn reserve(&mut self, start: usize, from: usize, to: usize, made: &mut Option<Made>) -> Result<Option<Arc<Fill>>, Want> {
        let len = (to - from) as u64;
        let outside = outside_bytes();
        #[cfg(feature = "diagnostics")]
        let outside = if self.model.is_some() { 0 } else { outside };
        if outside == 0 || (to - from) < outside {
            return self.queue(start, from, to, made).map(|()| None);
        }
        let Piece { buffer, offset, data, arena } = self.staging.cut_from(len, made)?;
        self.queued.push(Queued { buffer, offset, arena, at: (from - start) as u64, len });
        QUEUED.store(true, Ordering::Release);
        let fill = Arc::new(Fill { from, data: data as usize, len: to - from, state: std::sync::atomic::AtomicU8::new(Fill::WAITING) });
        // (Fills a send never met, in a stretch with no submissions: the taken ones go.)
        if self.filling.len() >= 4096 {
            self.filling.retain(|f| f.state.load(Ordering::Acquire) != Fill::TAKEN);
        }
        self.filling.push(fill.clone());
        Ok(Some(fill))
    }
}

/// A queued copy whose bytes are still to be taken, with the feed's lock let go
/// ([`Feed::reserve`]): by the thread that announced them, right after it lets the lock
/// go, or by a send that takes the copy before that thread has begun (it may have lost
/// the processor between the two: the first form of this, where a send waited under the
/// lock for a count of fills to reach zero, stalled the submitting thread behind
/// threads that were not running, 9 December). Whoever begins takes them all; the
/// other waits only while that copy is under way.
struct Fill {
    from: usize,
    /// Upload memory of `len` bytes cut for this copy alone (its address).
    data: usize,
    len: usize,
    state: std::sync::atomic::AtomicU8,
}

impl Fill {
    const WAITING: u8 = 0;
    const TAKING: u8 = 1;
    const TAKEN: u8 = 2;

    /// Takes the bytes if nobody has begun to; whether this call did.
    fn run(&self) -> bool {
        if self.state.compare_exchange(Self::WAITING, Self::TAKING, Ordering::AcqRel, Ordering::Acquire).is_err() {
            return false;
        }
        take(self.from, self.data as *mut u8, self.len);
        self.state.store(Self::TAKEN, Ordering::Release);
        true
    }

    /// The bytes are in when this returns: taken here, or waited for while another
    /// thread's copy of them is under way. `by`: who asks (0 the announcer, 1 a send),
    /// for the counts ([`FILLS`]).
    ///
    /// The announcer calls this too, before it returns to the title: the bytes are so
    /// always read inside the announcement's own call, as they are under the lock
    /// without the switch (the announcing thread writes nothing meanwhile; what other
    /// threads write meanwhile they write under either).
    fn finish(&self, by: usize) {
        if self.run() {
            FILLS[by].fetch_add(1, Ordering::Relaxed);
            return;
        }
        FILLS[2 + by].fetch_add(1, Ordering::Relaxed);
        let mut round = 0u32;
        while self.state.load(Ordering::Acquire) != Self::TAKEN {
            round += 1;
            if round < 256 {
                std::hint::spin_loop();
            } else {
                std::thread::yield_now();
            }
        }
    }
}

/// Since the last frame line: reserved copies whose bytes the announcer took, a send
/// took, and those the announcer or a send found begun or done by the other.
static FILLS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

/// After a send has taken the queued copies and let the lock go: the bytes of those
/// reserved are in (`filling` as it stood when the copies were taken; a copy reserved
/// later is a later send's).
fn filled(filling: Vec<Arc<Fill>>) {
    for fill in filling {
        fill.finish(1);
    }
}

/// A measurement, where a report is printed (`VIVIVI_CARD_TIMES`): how much of a released
/// transient page goes up again as it went up at the page's release before.
///
/// A released page with no mark goes up whole (about 73 pages of 128 KiB a frame, 9.6 MB,
/// in a play session of 8 December), though the title fills a page from its top down and
/// may have used a part of it only: what lies below its last cursor is left from the page's
/// lifetime before. That cursor is not known at the release. So one page in eight (by its
/// address) is read in blocks of 8 KiB, each block's hash kept, and at the page's next
/// release the blocks are counted that hash as they did: all of them, and those in an
/// unbroken run from the page's bottom (what sending from the last cursor up would leave
/// out). Counts since the last line: pages sampled, blocks, blocks as before, blocks as
/// before from the bottom.
static RELEASED: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
static RELEASED_BEFORE: Mutex<Option<std::collections::HashMap<usize, Vec<u64>>>> = Mutex::new(None);
const RELEASED_BLOCK: usize = 8 << 10;

/// `VIVIVI_RELEASE_SAMPLE=1` (with `VIVIVI_CARD_TIMES`): the sampling is asked for by
/// name. It copies and hashes about eleven pages a frame on the threads that release
/// them, which showed as a frame's cost in a bisect (11 December: it was on wherever the
/// card's times were, the user's play included, for three hours).
fn release_sampled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| crate::cardzones::times() && std::env::var("VIVIVI_RELEASE_SAMPLE").is_ok_and(|v| v.trim() == "1"))
}

fn sample_release(address: usize, len: usize) {
    // (Whole pages of the pool's size as it has been in every run; one in eight.)
    if len != 128 << 10 || (address >> 17) % 8 != 0 {
        return;
    }
    thread_local! {
        static PAGE: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    let hashes: Option<Vec<u64>> = PAGE.with_borrow_mut(|page| {
        page.resize(len, 0);
        // (Read as the feed reads it: a fault is the failure return, and the page is skipped.)
        if !crate::safecopy::copy_known(address as *const u8, page.as_mut_ptr(), len) {
            return None;
        }
        Some(
            page.chunks_exact(RELEASED_BLOCK)
                .map(|block| {
                    block.chunks_exact(8).fold(0x9E37_79B9_7F4A_7C15u64, |h, w| {
                        (h ^ u64::from_le_bytes(w.try_into().unwrap())).wrapping_mul(0x0000_0100_0000_01B3).rotate_left(23)
                    })
                })
                .collect(),
        )
    });
    let Some(hashes) = hashes else { return };
    let mut before = RELEASED_BEFORE.lock().unwrap_or_else(|e| e.into_inner());
    let before = before.get_or_insert_with(Default::default);
    if let Some(old) = before.get(&address).filter(|old| old.len() == hashes.len()) {
        let same = hashes.iter().zip(old).filter(|(a, b)| a == b).count();
        let from_bottom = hashes.iter().zip(old).take_while(|(a, b)| a == b).count();
        RELEASED[0].fetch_add(1, Ordering::Relaxed);
        RELEASED[1].fetch_add(hashes.len() as u64, Ordering::Relaxed);
        RELEASED[2].fetch_add(same as u64, Ordering::Relaxed);
        RELEASED[3].fetch_add(from_bottom as u64, Ordering::Relaxed);
    }
    before.insert(address, hashes);
}

/// [`sample_release`]'s line, per frame.
fn released_line(frames: f64) {
    if !release_sampled() {
        return;
    }
    let [pages, blocks, same, bottom] = [0, 1, 2, 3].map(|i| RELEASED[i].swap(0, Ordering::Relaxed) as f64);
    if blocks == 0.0 {
        return;
    }
    tracing::info!(
        "released transient pages sampled (one in eight, VIVIVI_CARD_TIMES), per frame: {:.1} pages of {:.0} blocks of 8 KiB; \
         {:.0}% of the blocks hold what they held at the page's release before, {:.0}% in an unbroken run from the \
         page's bottom (below the title's last cursor)",
        pages / frames,
        blocks / pages.max(1.0),
        100.0 * same / blocks,
        100.0 * bottom / blocks,
    );
}

/// Transient pages sent from their floor (`VIVIVI_TRANSIENT_FLOOR`, the front end's
/// `heap_events`), since the last line: pages cut, bytes left out, pages sent whole for
/// want of a floor, floors out of their page's range (sent whole); and with the check
/// (diagnostics builds, `VIVIVI_HEAP_CHECK=1`): bytes left out that were compared with
/// what went up before, and those that differ (must be none).
static FLOORS: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];

/// A transient page goes up without its `len` bytes from `address`, which lie below its
/// floor. With the check: title memory there is compared with the model (what went up
/// before): a byte that differs was written in this lifetime of the page, below a floor
/// that is then wrong.
pub fn floor_cut(address: usize, len: usize) {
    FLOORS[0].fetch_add(1, Ordering::Relaxed);
    FLOORS[1].fetch_add(len as u64, Ordering::Relaxed);
    #[cfg(feature = "diagnostics")]
    if check_on() && len != 0 {
        let feed = feed();
        let (Some(heap), Some(model)) = (&feed.heap, &feed.model) else { return };
        if address < heap.start || address + len > heap.end {
            return;
        }
        let mut now = vec![0u8; len];
        take(address, now.as_mut_ptr(), len);
        let was = &model[address - heap.start..address - heap.start + len];
        let differing = now.iter().zip(was).filter(|(a, b)| a != b).count() as u64;
        let first = now.iter().zip(was).position(|(a, b)| a != b).unwrap_or(0);
        drop(feed);
        FLOORS[4].fetch_add(len as u64, Ordering::Relaxed);
        if differing != 0 {
            let before = FLOORS[5].fetch_add(differing, Ordering::Relaxed);
            static SAID: AtomicU64 = AtomicU64::new(0);
            if SAID.fetch_add(1, Ordering::Relaxed) < 16 {
                tracing::error!(
                    address = format_args!("{address:#x}"),
                    len,
                    differing,
                    first,
                    before,
                    "transient floor check: bytes below a page's floor differ from what went up before (the floor is \
                     wrong; the first 16 are said)"
                );
            }
        }
    }
}

/// A transient page went up whole though the switch is on: it had no floor, or
/// (`out_of_range`) one outside the page's sent range.
pub fn floor_whole(out_of_range: bool) {
    FLOORS[2 + usize::from(out_of_range)].fetch_add(1, Ordering::Relaxed);
}

/// [`FLOORS`]' line, per frame (release builds too).
fn floors_line(frames: f64) {
    let c: [u64; 6] = std::array::from_fn(|i| FLOORS[i].swap(0, Ordering::Relaxed));
    if c[0] + c[2] + c[3] == 0 {
        return;
    }
    let n = |v: u64| v as f64 / frames;
    tracing::info!(
        "transient pages sent from their floor (VIVIVI_TRANSIENT_FLOOR), per frame: {:.1} sends cut by {:.2} MB in all, \
         {:.1} whole for want of a floor, {:.2} with a floor outside their range (whole); the check \
         (diagnostics, VIVIVI_HEAP_CHECK=1): {:.2} MB left out compared with what went up before, {} bytes differing \
         since the last line (must be 0)",
        n(c[0]),
        n(c[1]) / 1e6,
        n(c[2]),
        n(c[3]),
        n(c[4]) / 1e6,
        c[5],
    );
}

/// `VIVIVI_FEED_OUTSIDE`'s line, per frame (release builds too).
fn fills_line(frames: f64) {
    if outside_bytes() == 0 {
        return;
    }
    let [announcer, send, found_by_announcer, found_by_send] = [0, 1, 2, 3].map(|i| FILLS[i].swap(0, Ordering::Relaxed) as f64 / frames);
    tracing::info!(
        "the fed graphics heap's copies taken with its lock let go (VIVIVI_FEED_OUTSIDE), per frame: {announcer:.1} by their \
         announcer, {send:.1} by a send that took them first, {found_by_announcer:.1} an announcer found a send at, \
         {found_by_send:.1} a send found their announcer at or done with"
    );
}

/// `VIVIVI_FEED_OUTSIDE=<KiB>`: announced ranges of at least this size have their bytes
/// taken with the feed's lock let go ([`Feed::reserve`]); unset or 0, under it, as before.
fn outside_bytes() -> usize {
    static BYTES: OnceLock<usize> = OnceLock::new();
    *BYTES.get_or_init(|| {
        let kib = std::env::var("VIVIVI_FEED_OUTSIDE").ok().and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(0);
        if kib != 0 {
            tracing::info!(kib, "perf: the fed heap's large announced ranges are taken with its lock let go (VIVIVI_FEED_OUTSIDE)");
        }
        kib * 1024
    })
}

/// No upload memory could be made for a range of the heap: it did not go
/// up (said once).
fn no_upload_memory() {
    static SAID: std::sync::Once = std::sync::Once::new();
    SAID.call_once(|| tracing::warn!("the fed graphics heap: no upload memory; a range did not go up (said once)"));
}

/// The fed heap `shadow` (`Shadow::fed`) is made: it is registered, and its
/// whole range goes up from title memory, under the feed's lock (an
/// announcement is then either before it, and inside it, or after it, and
/// queued). Its upload memory is made first with no lock held
/// ([`Feed`]); the lock is then taken again, and if another fill came first
/// what was made is dropped with the lock let go. False if no upload memory
/// could be had for it (the heap is then not fed), or if another fill came
/// first.
pub(crate) fn fill(shadow: &Arc<Shadow>) -> bool {
    let (start, len) = shadow.span();
    let (start, end) = (start as usize, (start + len) as usize);
    let mapped = shadow.fed_mapped().map_or(0, |d| d as usize);
    let mut made: Option<Made> = None;
    loop {
        let mut feed = feed();
        if feed.heap.is_some() {
            drop(feed);
            drop(made);
            return false;
        }
        #[cfg(feature = "diagnostics")]
        if check_on() {
            feed.model = Some(vec![0; end - start]);
        }
        let queued = if mapped != 0 {
            // The mapping of the heap's whole buffer, `end - start` bytes,
            // written under the feed's lock before the range is announced.
            take(start, mapped as *mut u8, end - start);
            crate::host::drain_write_combined();
            #[cfg(feature = "diagnostics")]
            if let Some(model) = &mut feed.model {
                take(start, model.as_mut_ptr(), end - start);
            }
            Ok(())
        } else {
            feed.queue(start, start, end, &mut made)
        };
        if let Err(want) = queued {
            #[cfg(feature = "diagnostics")]
            {
                feed.model = None;
            }
            drop(feed);
            drop(made.take());
            match want.make() {
                Some(m) => {
                    made = Some(m);
                    continue;
                }
                None => {
                    no_upload_memory();
                    return false;
                }
            }
        }
        #[cfg(feature = "diagnostics")]
        if check_on() {
            tracing::debug!(
                "the fed graphics heap's check (VIVIVI_HEAP_CHECK=1): title memory against what went up, at each flip and at \
                 each list's submission over the ranges its binds read"
            );
        }
        feed.heap = Some(Heap { start, end, shadow: shadow.clone(), mapped });
        // (Before the range: a caller that finds the range finds the copy.)
        let _ = FED.set(shadow.clone());
        RANGE[0].store(start as u64, Ordering::Release);
        RANGE[1].store(end as u64, Ordering::Release);
        // `VIVIVI_FEED_DIRECT`: from here on announcements write the mapping
        // without this lock. Set under it, after the whole range is written:
        // an announcement that waited for the lock finds it set ([`written`]).
        let direct = mapped != 0 && direct_asked();
        if direct {
            // Guarantee the VEH handler is installed before any direct write calls `copy_known_installed`.
            crate::safecopy::install();
            DIRECT.store(mapped, Ordering::Release);
        }
        drop(feed);
        drop(made);
        if direct {
            tracing::info!(
                "perf: the title's graphics heap {start:#x}+{len:#x} is written into its mapping at the title's announcements \
                 without the feed's lock, under 64 KiB stripe locks (VIVIVI_FEED_DIRECT)"
            );
        } else if direct_asked() {
            tracing::info!(
                "the fed graphics heap: VIVIVI_FEED_DIRECT asked for, but the heap is not mapped (it needs \
                 VIVIVI_FED_GPU_UPLOAD=1 and GPU upload heaps); fed under the feed's lock as before"
            );
        }
        if mapped != 0 {
            tracing::info!(
                "the title's graphics heap {start:#x}+{len:#x}: one buffer in the card's memory, written by the CPU where \
                 the shaders read it at the title's announcements (VIVIVI_FED_GPU_UPLOAD); no copies, nothing compared, \
                 nothing fetched back"
            );
        } else {
            tracing::info!(
                "the title's graphics heap {start:#x}+{len:#x}: one buffer in the card's memory, fed from title memory at the \
                 title's announcements through the copy queue; nothing compared, nothing fetched back, no guards"
            );
        }
        return true;
    }
}

/// The fed heap, if it holds title memory `[start, start + len)`: another
/// title buffer inside the heap's shares its copy.
pub(crate) fn holding(start: u64, len: u64) -> Option<Arc<Shadow>> {
    holds(start, len).then(|| feed().heap.as_ref().map(|h| h.shadow.clone())).flatten()
}

/// Whether title memory `[at, at + len)` lies in the fed heap (two loads).
pub(crate) fn holds(at: u64, len: u64) -> bool {
    let end = RANGE[1].load(Ordering::Acquire);
    end != 0 && at >= RANGE[0].load(Ordering::Acquire) && at.saturating_add(len) <= end
}

/// The fed heap's copy once its card buffer is made, with no lock: it is
/// made once and never let go (the feed holds it for the run), so what
/// is made on its buffer or answers with it needs no count of its own.
static FED: OnceLock<Arc<Shadow>> = OnceLock::new();

/// [`FED`], if title memory `[at, at + len)` lies in the fed heap.
pub(crate) fn copy_holding(at: u64, len: u64) -> Option<&'static Arc<Shadow>> {
    if !holds(at, len) {
        return None;
    }
    FED.get()
}

/// The card buffer, with the title range it is of (start, bytes), once it
/// is made.
pub(crate) fn card_buffer() -> Option<(ID3D12Resource, u64, u64)> {
    let feed = feed();
    let heap = feed.heap.as_ref()?;
    Some((heap.shadow.buffer.clone(), heap.start as u64, (heap.end - heap.start) as u64))
}

/// Calls `f(a, b)` for each subrange of `[from, to)` outside `skip` (sorted and apart),
/// in order, with zero heap allocations (fast-path returns immediately when `skip` has no overlap).
#[inline]
fn for_each_outside(from: usize, to: usize, skip: &[(usize, usize)], mut f: impl FnMut(usize, usize) -> bool) {
    let mut at = from;
    for &(a, b) in skip {
        if b <= from {
            continue;
        }
        if a >= to {
            break;
        }
        if a > at && !f(at, a) {
            return;
        }
        at = at.max(b);
    }
    if at < to {
        let _ = f(at, to);
    }
}

/// These bytes of title memory, `[address, address + len)`, are final now
/// (`event`: what the title's announcement was). Cut to the heap's range:
/// their copy into the card buffer is queued, with the bytes as they are
/// now, ahead of the next host submission; what lies in the card's own
/// ranges ([`cards_own`]) is refused (counted). Before the card buffer is
/// made they are dropped (counted): its first fill carries them. Called
/// from any title thread.
///
/// Where a range needs upload memory not yet made, the feed's lock is let
/// go while it is made ([`Feed`]) and the announcement goes on from that
/// range with the lock taken again, the ranges worked out again with the
/// card's own ranges as they are then. Each range's bytes are taken and
/// its copy queued in one section of the lock, so a later copy of the same
/// bytes holds later bytes.
pub fn written(address: usize, len: usize, event: Event) {
    if len == 0 || !on() {
        return;
    }
    let end = address.saturating_add(len);
    // Outside the heap, once its range is known: no lock.
    let (start, stop) = (RANGE[0].load(Ordering::Acquire) as usize, RANGE[1].load(Ordering::Acquire) as usize);
    if stop != 0 && (address >= stop || end <= start) {
        return;
    }
    if event == Event::TransientRelease && release_sampled() {
        sample_release(address, len);
    }
    // `VIVIVI_FEED_DIRECT`: into the mapping, without the feed's lock.
    if let Some(base) = direct() {
        let (hs, he) = if stop != 0 {
            (start, stop)
        } else {
            (RANGE[0].load(Ordering::Acquire) as usize, RANGE[1].load(Ordering::Acquire) as usize)
        };
        written_direct(address, end, event, base, hs, he);
        return;
    }
    // Where the bytes not yet queued begin, and upload memory made for the
    // range there.
    let mut at = address;
    let mut made: Option<Made> = None;
    // Whether this announcement is counted among those refused in part.
    let mut refused = false;
    loop {
        let mut feed = feed();
        // Set while this thread waited for the lock (by [`fill`], under it):
        // the mapping is written under the stripes alone from now on, never
        // under this lock beside them.
        if let Some(base) = direct() {
            drop(feed);
            drop(made);
            let (hs, he) = if stop != 0 {
                (start, stop)
            } else {
                (RANGE[0].load(Ordering::Acquire) as usize, RANGE[1].load(Ordering::Acquire) as usize)
            };
            written_direct(at, end, event, base, hs, he);
            return;
        }
        let held = std::time::Instant::now();
        let Some(heap) = &feed.heap else {
            drop(feed);
            drop(made);
            count(DROPPED, 1);
            count(DROPPED + 1, len as u64);
            return;
        };
        let (start, from, to) = (heap.start, at.max(heap.start), end.min(heap.end));
        // The range that wants upload memory, and where it begins.
        let mut wanted: Option<(Want, usize)> = None;
        let mut fills: Vec<Arc<Fill>> = Vec::new();
        if from < to {
            let mut kept = 0;
            let mut process_piece = |feed: &mut Feed, a: usize, b: usize| -> bool {
                // Mapped: the bytes go where the shaders read them, with no
                // copy queued and nothing for the copy queue to wait for.
                if feed.write_mapped(a, b).is_some() {
                    kept += b - a;
                    count(2 * event as usize, 1);
                    count(2 * event as usize + 1, (b - a) as u64);
                    // With the check: the differing runs this covers are stated.
                    #[cfg(feature = "diagnostics")]
                    if let Feed { follow, model: Some(model), .. } = feed {
                        follow.stated(a, b, event, model, start);
                    }
                    return true;
                }
                match feed.reserve(start, a, b, &mut made) {
                    Ok(fill) => {
                        fills.extend(fill);
                        kept += b - a;
                        count(2 * event as usize, 1);
                        count(2 * event as usize + 1, (b - a) as u64);
                        // With the check: the differing runs this covers are stated.
                        #[cfg(feature = "diagnostics")]
                        if let Feed { follow, model: Some(model), .. } = feed {
                            follow.stated(a, b, event, model, start);
                        }
                        true
                    }
                    Err(want) => {
                        wanted = Some((want, a));
                        false
                    }
                }
            };
            // Fast path (zero allocations): common case where `cards_own` has no overlap with `[from, to)`.
            let has_overlap = feed.cards_own.iter().any(|&(a, b)| a < to && b > from);
            if !has_overlap {
                let _ = process_piece(&mut feed, from, to);
            } else {
                let skip = feed.cards_own.clone();
                for_each_outside(from, to, &skip, |a, b| process_piece(&mut feed, a, b));
            }
            // The card's own bytes passed over in this section.
            let passed = wanted.as_ref().map_or(to, |w| w.1) - from;
            if kept < passed {
                if !refused {
                    count(REFUSED, 1);
                    refused = true;
                }
                count(REFUSED + 1, (passed - kept) as u64);
            }
        }
        drop(feed);
        count(HELD_US, held.elapsed().as_micros() as u64);
        // With the lock let go, and before the title goes on (a send that takes these copies
        // first takes their bytes itself, and this thread waits for that copy).
        for fill in fills {
            fill.finish(0);
        }
        // Made for a range that came out otherwise: dropped unlocked.
        drop(made.take());
        let Some((want, a)) = wanted else { return };
        match want.make() {
            Some(m) => made = Some(m),
            None => {
                no_upload_memory();
                return;
            }
        }
        at = a;
    }
}

/// The layer itself wrote title memory `[at, at + len)` on the CPU (a value
/// a title list writes when it has run, what a card wrote put back, a title
/// copy carried out in memory: `crate::watch::our_write`,
/// `crate::queue::Written`): what of it lies in the fed heap goes up to the
/// card buffer as an announcement does, since title memory is the truth of
/// every byte the CPU writes there.
pub(crate) fn layer_wrote(at: usize, len: usize) {
    let (start, end) = (RANGE[0].load(Ordering::Acquire) as usize, RANGE[1].load(Ordering::Acquire) as usize);
    if end != 0 && at < end && at.saturating_add(len) > start {
        written(at, len, Event::Layer);
    }
}

/// The set of title address ranges `[from, to)` the card alone writes (the
/// title's frame heaps 4 and 5) is now `ranges`: what an announcement holds
/// there is refused ([`written`]). The hooks tell it at each frame flip.
pub fn cards_own(ranges: &[(usize, usize)]) {
    let mut own: Vec<(usize, usize)> = ranges.iter().copied().filter(|&(a, b)| a < b).collect();
    own.sort_unstable();
    let mut joined: Vec<(usize, usize)> = Vec::with_capacity(own.len());
    for (a, b) in own {
        match joined.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => joined.push((a, b)),
        }
    }
    // Early-return if unchanged — eliminates frame-flip write locks after frame 1.
    if feed().cards_own == joined {
        return;
    }
    // `VIVIVI_FEED_DIRECT`: the copy direct writes hold while they write (its
    // write lock let go before the feed's lock is taken).
    if direct_asked() {
        CARDS_OWN.write_clone(&joined);
    }
    feed().cards_own = joined;
}

/// `VIVIVI_FEED_DIRECT`'s value: on for `1`, `on` or `true`.
fn direct_switch(value: Option<&str>) -> bool {
    value.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true"))
}

/// `VIVIVI_FEED_DIRECT=1`: the mapped heap is written at announcements without
/// the feed's lock ([`written_direct`]); unset, under it, as before (avoids
/// stripe-lock contention across 8 recording threads sharing the transient ring).
fn direct_asked() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| direct_switch(std::env::var("VIVIVI_FEED_DIRECT").ok().as_deref()))
}

/// The mapping of the heap's card buffer once [`fill`] has written all of it
/// with `VIVIVI_FEED_DIRECT` asked for (0: not, and announcements take the
/// feed's lock).
static DIRECT: AtomicUsize = AtomicUsize::new(0);

fn direct() -> Option<usize> {
    match DIRECT.load(Ordering::Acquire) {
        0 => None,
        at => Some(at),
    }
}

/// Cache-line-aligned futex stripe lock (`0` = unlocked, `1` = locked no waiters,
/// `2` = locked with waiters). On x86-64, releasing via `AtomicU32::swap(0, Release)`
/// compiles to `XCHG` (implicit `LOCK`), which drains write-combining buffers per
/// AMD APM Vol. 2 §7.4.2 without a separate `_mm_sfence()`.
#[repr(align(64))]
struct PaddedStripeLock(AtomicU32);

struct StripeGuard<'a>(&'a AtomicU32);

impl PaddedStripeLock {
    const fn new() -> Self {
        Self(AtomicU32::new(0))
    }

    #[inline]
    fn try_lock(&self) -> Option<StripeGuard<'_>> {
        if self.0.compare_exchange(0, 1, Ordering::SeqCst, Ordering::Relaxed).is_ok() {
            Some(StripeGuard(&self.0))
        } else {
            None
        }
    }

    #[inline]
    fn lock(&self) -> StripeGuard<'_> {
        if let Some(g) = self.try_lock() {
            return g;
        }
        for _ in 0..256 {
            std::hint::spin_loop();
            if self.0.load(Ordering::Relaxed) == 0
                && self.0.compare_exchange(0, 1, Ordering::SeqCst, Ordering::Relaxed).is_ok()
            {
                return StripeGuard(&self.0);
            }
        }
        self.lock_slow()
    }

    #[cold]
    fn lock_slow(&self) -> StripeGuard<'_> {
        loop {
            if self.0.swap(2, Ordering::SeqCst) == 0 {
                return StripeGuard(&self.0);
            }
            wait_on_u32(&self.0, 2);
        }
    }

    /// Passively wait until the lock is observed unlocked (`state == 0`),
    /// without ever acquiring it. Small writers call this instead of locking
    /// and immediately dropping a coarse lock, eliminating coarse-lock convoys.
    #[cold]
    fn wait_until_unlocked(&self) {
        for _ in 0..512 {
            if self.0.load(Ordering::SeqCst) == 0 {
                return;
            }
            std::hint::spin_loop();
        }
        loop {
            let s = self.0.load(Ordering::SeqCst);
            if s == 0 {
                return;
            }
            if s == 1
                && self
                    .0
                    .compare_exchange(1, 2, Ordering::SeqCst, Ordering::Relaxed)
                    .is_err()
            {
                continue;
            }
            wait_on_u32(&self.0, 2);
        }
    }
}

impl Drop for StripeGuard<'_> {
    #[inline]
    fn drop(&mut self) {
        if self.0.swap(0, Ordering::Release) == 2 {
            wake_all_u32(self.0);
        }
    }
}

#[cfg(windows)]
#[inline]
fn wait_on_u32(addr: &AtomicU32, expected: u32) {
    // SAFETY: `addr` is valid for 4 bytes and `INFINITE` waits until woken or value changes.
    unsafe {
        windows_sys::Win32::System::Threading::WaitOnAddress(
            std::ptr::from_ref(addr).cast(),
            std::ptr::from_ref(&expected).cast(),
            4,
            windows_sys::Win32::System::Threading::INFINITE,
        );
    }
}

#[cfg(not(windows))]
#[inline]
fn wait_on_u32(_addr: &AtomicU32, _expected: u32) {
    std::thread::yield_now();
}

#[cfg(windows)]
#[inline]
fn wake_all_u32(addr: &AtomicU32) {
    // SAFETY: `addr` is a valid address used with `WaitOnAddress`.
    unsafe {
        windows_sys::Win32::System::Threading::WakeByAddressAll(std::ptr::from_ref(addr).cast());
    }
}

#[cfg(not(windows))]
#[inline]
fn wake_all_u32(_addr: &AtomicU32) {}

#[cfg(windows)]
#[inline]
fn flush_process_write_buffers() {
    // SAFETY: kernel32 export with no parameters; waits for every core to drain write buffers.
    unsafe { windows_sys::Win32::System::Threading::FlushProcessWriteBuffers() };
}

#[cfg(not(windows))]
#[inline]
fn flush_process_write_buffers() {
    std::sync::atomic::fence(Ordering::SeqCst);
}

/// Asymmetric epoch-based reader-writer guard for `CARDS_OWN`:
/// - Readers (~10k+/frame across 13 threads) perform ZERO atomic RMWs, ZERO `LOCK`
///   prefixes, and ZERO write-combining drains — just a relaxed store of `epoch | 1`
///   to their exclusive cache-line-aligned slot, a compiler fence, and a pointer load.
/// - Writers (rare: only when `cards_own` actually changes) swap the heap-allocated
///   vector, bump the even `epoch`, call `FlushProcessWriteBuffers()`, and wait for
///   any active reader holding an older odd epoch to finish before freeing the old vector.
const MAX_READER_SLOTS: usize = 128;

#[repr(align(64))]
struct PaddedReaderSlot(AtomicUsize);

static EMPTY_CARDS_OWN: Vec<(usize, usize)> = Vec::new();
static READER_SLOT_BITS: [AtomicU64; MAX_READER_SLOTS / 64] = [const { AtomicU64::new(0) }; MAX_READER_SLOTS / 64];

struct ReaderSlotGuard(usize);

impl ReaderSlotGuard {
    fn alloc() -> Self {
        for (word_idx, word) in READER_SLOT_BITS.iter().enumerate() {
            loop {
                let cur = word.load(Ordering::Relaxed);
                if cur == u64::MAX {
                    break;
                }
                let bit = cur.trailing_ones() as usize;
                let mask = 1u64 << bit;
                if word
                    .compare_exchange_weak(cur, cur | mask, Ordering::Acquire, Ordering::Relaxed)
                    .is_ok()
                {
                    return Self(word_idx * 64 + bit);
                }
            }
        }
        Self(usize::MAX)
    }
}

impl Drop for ReaderSlotGuard {
    fn drop(&mut self) {
        if self.0 < MAX_READER_SLOTS {
            let word = &READER_SLOT_BITS[self.0 / 64];
            let mask = 1u64 << (self.0 % 64);
            word.fetch_and(!mask, Ordering::Release);
        }
    }
}

struct ShardedCardsOwn {
    slots: [PaddedReaderSlot; MAX_READER_SLOTS],
    /// Always even, starts at 2, incremented by 2 on every write.
    epoch: AtomicUsize,
    /// Never null: points either to `EMPTY_CARDS_OWN` or a `Box::into_raw` allocation.
    active: AtomicPtr<Vec<(usize, usize)>>,
    writer: Mutex<()>,
    /// Fallback lock for threads beyond `MAX_READER_SLOTS` or recursive reads.
    fallback: std::sync::RwLock<()>,
}

// SAFETY: `active` is only swapped under `writer`; old allocations are freed only after
// `FlushProcessWriteBuffers()`, draining every reader slot observing an older epoch, and
// acquiring/dropping `fallback.write()`.
unsafe impl Sync for ShardedCardsOwn {}

impl ShardedCardsOwn {
    const fn new() -> Self {
        Self {
            slots: [const { PaddedReaderSlot(AtomicUsize::new(0)) }; MAX_READER_SLOTS],
            epoch: AtomicUsize::new(2),
            active: AtomicPtr::new(std::ptr::addr_of!(EMPTY_CARDS_OWN) as *mut Vec<(usize, usize)>),
            writer: Mutex::new(()),
            fallback: std::sync::RwLock::new(()),
        }
    }

    #[inline]
    fn reader_slot() -> usize {
        thread_local! {
            static SLOT: ReaderSlotGuard = ReaderSlotGuard::alloc();
        }
        SLOT.with(|s| s.0)
    }

    #[inline]
    fn read(&self) -> ShardedOwnGuard<'_> {
        let idx = Self::reader_slot();
        if idx < MAX_READER_SLOTS {
            let slot = &self.slots[idx].0;
            // Guard against re-entrant `read()` on the same thread/slot.
            if slot.load(Ordering::Relaxed) == 0 {
                let e = self.epoch.load(Ordering::Relaxed);
                slot.store(e | 1, Ordering::Relaxed);
                std::sync::atomic::compiler_fence(Ordering::SeqCst);
                let data = self.active.load(Ordering::Relaxed);
                return ShardedOwnGuard {
                    _kind: OwnGuardKind::Slot(slot),
                    data,
                };
            }
        }
        let guard = self.fallback.read().unwrap_or_else(|e| e.into_inner());
        let data = self.active.load(Ordering::Acquire);
        ShardedOwnGuard {
            _kind: OwnGuardKind::Fallback(guard),
            data,
        }
    }

    fn write_clone(&self, src: &[(usize, usize)]) {
        let _w = self.writer.lock().unwrap_or_else(|e| e.into_inner());
        let new_box = Box::into_raw(Box::new(src.to_vec()));
        let old = self.active.swap(new_box, Ordering::Release);
        let new_epoch = self.epoch.fetch_add(2, Ordering::SeqCst).wrapping_add(2);
        flush_process_write_buffers();
        for slot in &self.slots {
            let mut spins = 0u32;
            loop {
                let v = slot.0.load(Ordering::Acquire);
                if v == 0 || (v & 1) == 0 || (v.wrapping_sub(new_epoch) as isize) >= 0 {
                    break;
                }
                spins += 1;
                if spins < 64 {
                    std::hint::spin_loop();
                } else {
                    std::thread::yield_now();
                }
            }
        }
        // Wait for any fallback readers holding `old`.
        drop(self.fallback.write().unwrap_or_else(|e| e.into_inner()));
        if !std::ptr::eq(old, std::ptr::addr_of!(EMPTY_CARDS_OWN)) {
            // SAFETY: no active slot or fallback reader can still reference `old`.
            drop(unsafe { Box::from_raw(old) });
        }
    }
}

enum OwnGuardKind<'a> {
    Slot(&'a AtomicUsize),
    Fallback(std::sync::RwLockReadGuard<'a, ()>),
}

struct ShardedOwnGuard<'a> {
    _kind: OwnGuardKind<'a>,
    data: *const Vec<(usize, usize)>,
}

impl Drop for ShardedOwnGuard<'_> {
    #[inline]
    fn drop(&mut self) {
        if let OwnGuardKind::Slot(slot) = self._kind {
            std::sync::atomic::compiler_fence(Ordering::Release);
            slot.store(0, Ordering::Relaxed);
        }
    }
}

impl std::ops::Deref for ShardedOwnGuard<'_> {
    type Target = [(usize, usize)];
    #[inline]
    fn deref(&self) -> &Self::Target {
        // SAFETY: `_kind` keeps the pointed-to `Vec` alive until drop.
        unsafe { (*self.data).as_slice() }
    }
}

/// With `VIVIVI_FEED_DIRECT`: the card's own ranges as [`cards_own`] last set
/// them. A direct write holds a lock-free reader epoch guard from its cut to
/// its last byte, so a flip cannot free or replace the range list while a write
/// into it is under way, as the feed's lock keeps it otherwise.
static CARDS_OWN: ShardedCardsOwn = ShardedCardsOwn::new();

/// The heap's bytes in stripes of 512 B from its start, stripe `i` locked by
/// `STRIPES[i % STRIPE_COUNT]`, each padded to a 64-byte cache line (1 MiB
/// static, 8 MiB wrap).
const STRIPE_COUNT: usize = 16384;
const STRIPE_SHIFT: u32 = 9;
static STRIPES: [PaddedStripeLock; STRIPE_COUNT] = [const { PaddedStripeLock::new() }; STRIPE_COUNT];

/// Hierarchical coarse locks covering `2^COARSE_SHIFT = 64` consecutive 512 B
/// stripes (32 KiB per lock, 2048 locks = 128 KiB static BSS, 64 MiB wrap) for
/// large (`> 8 KiB`) writes in [`written_direct`].
///
/// Protocol (Dekker exclusion with `SeqCst` ordering on both sides):
/// - Small writes (`direct_write`) acquire their 512 B stripe lock(s) (`SeqCst`
///   RMW) and then check the covering `COARSE_LOCKS[c]` (indexed by unwrapped
///   global stripe `(g >> COARSE_SHIFT) % COARSE_COUNT`) with a plain `SeqCst`
///   load (just an L1 `mov` on x86-64: zero extra `LOCK`/`XCHG` instructions!).
///   If non-zero, they release their stripe lock(s), passively wait until
///   `COARSE_LOCKS[c]` reads `0` via [`PaddedStripeLock::wait_until_unlocked`]
///   (exact waiter-bit-`2` wakeup with `WakeByAddressAll`, never acquiring the
///   coarse lock), and retry.
/// - Large writes (`> 8 KiB`, 1 coarse 32 KiB block per chunk) acquire
///   `COARSE_LOCKS[c]`, wait until every covered `STRIPES[k]` reads `0`
///   (plain L1 `mov` loads, zero `LOCK CMPXCHG`/`XCHG`), perform the chunk copy
///   in one `take_installed`, and release the coarse lock (`XCHG` WC drain +
///   exact `WakeByAddressAll` wakeup).
const COARSE_SHIFT: u32 = 6;
const COARSE_STRIPES: usize = 1 << COARSE_SHIFT;
const COARSE_COUNT: usize = 2048;
static COARSE_LOCKS: [PaddedStripeLock; COARSE_COUNT] = [const { PaddedStripeLock::new() }; COARSE_COUNT];

#[cold]
fn wait_stripe_zero(addr: &AtomicU32, total_held: &mut u64, total_wait_us: &mut u64) {
    *total_held += 1;
    let began = std::time::Instant::now();
    let mut spins = 0u32;
    while addr.load(Ordering::SeqCst) != 0 {
        spins += 1;
        if spins < 64 {
            std::hint::spin_loop();
        } else {
            std::thread::yield_now();
        }
    }
    *total_wait_us += began.elapsed().as_micros() as u64;
}

/// The locks of the stripes covering heap offsets `[a, b)` (`a < b`), as a set
/// of [`STRIPE_COUNT`] bits: all of them for a range of that many stripes.
#[cfg(test)]
fn stripes(a: usize, b: usize) -> [u64; STRIPE_COUNT / 64] {
    let (first, last) = (a >> STRIPE_SHIFT, (b - 1) >> STRIPE_SHIFT);
    if last - first + 1 >= STRIPE_COUNT {
        return [!0; STRIPE_COUNT / 64];
    }
    let mut set = [0u64; STRIPE_COUNT / 64];
    for g in first..=last {
        let i = g % STRIPE_COUNT;
        set[i / 64] |= 1 << (i % 64);
    }
    set
}

/// The locks of a set from [`stripes`], in ascending order.
#[cfg(test)]
fn stripe_order(set: [u64; STRIPE_COUNT / 64]) -> impl Iterator<Item = usize> {
    set.into_iter().enumerate().flat_map(|(w, mut bits)| {
        std::iter::from_fn(move || {
            (bits != 0).then(|| {
                let i = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                w * 64 + i
            })
        })
    })
}

/// Since the last frame line, with `VIVIVI_FEED_DIRECT`: ranges written into
/// the mapping without the feed's lock; those that found a stripe's lock held;
/// microseconds they waited for it.
static DIRECT_COUNTS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

/// TLS-batched increment for `DIRECT_COUNTS[0]` (fused with `COUNTS` in `TLS_COUNTS`).
#[inline]
fn direct_count_write() {
    if !(cfg!(feature = "diagnostics") || crate::cardzones::times()) {
        return;
    }
    TLS_COUNTS.with(|cell| {
        let mut tls = cell.borrow_mut();
        tls.direct_writes += 1;
        tls.pending += 1;
        if tls.pending >= 512 {
            tls.flush();
        }
    });
}

/// `write(dst)` writes heap offsets `[a, b)` of the mapping at `base` (`dst`
/// is `base + a`), under the locks of the stripes that cover them; the
/// write-combining buffers are drained before they are let go (implicitly by
/// `XCHG` unlock on x86-64, explicitly elsewhere), so the next writer of those
/// bytes and every submission after the announcement find them whole.
fn direct_write(base: usize, a: usize, b: usize, write: impl FnOnce(*mut u8)) {
    direct_write_counted(base, a, b, true, write);
}

fn direct_write_counted(base: usize, a: usize, b: usize, count_write: bool, write: impl FnOnce(*mut u8)) {
    let (first, last) = (a >> STRIPE_SHIFT, (b - 1) >> STRIPE_SHIFT);
    // Fast path (~99% of writes): 1 or 2 stripes.
    if first == last {
        let idx = first % STRIPE_COUNT;
        let c = (first >> COARSE_SHIFT) % COARSE_COUNT;
        let mut waited: Option<std::time::Instant> = None;
        let guard = loop {
            let guard = match STRIPES[idx].try_lock() {
                Some(g) => g,
                None => {
                    waited.get_or_insert_with(std::time::Instant::now);
                    STRIPES[idx].lock()
                }
            };
            if COARSE_LOCKS[c].0.load(Ordering::SeqCst) == 0 {
                break guard;
            }
            drop(guard);
            waited.get_or_insert_with(std::time::Instant::now);
            COARSE_LOCKS[c].wait_until_unlocked();
        };
        if count_write {
            direct_count_write();
        }
        if let Some(began) = waited {
            DIRECT_COUNTS[1].fetch_add(1, Ordering::Relaxed);
            DIRECT_COUNTS[2].fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
        }
        write((base + a) as *mut u8);
        #[cfg(not(target_arch = "x86_64"))]
        crate::host::drain_write_combined();
        drop(guard);
        return;
    }
    if first + 1 == last {
        let i0 = first % STRIPE_COUNT;
        let i1 = last % STRIPE_COUNT;
        let (lo, hi) = if i0 < i1 { (i0, i1) } else { (i1, i0) };
        let c0 = (first >> COARSE_SHIFT) % COARSE_COUNT;
        let c1 = (last >> COARSE_SHIFT) % COARSE_COUNT;
        let mut waited: Option<std::time::Instant> = None;
        let (g0, g1) = loop {
            let g0 = match STRIPES[lo].try_lock() {
                Some(g) => g,
                None => {
                    waited.get_or_insert_with(std::time::Instant::now);
                    STRIPES[lo].lock()
                }
            };
            let g1 = match STRIPES[hi].try_lock() {
                Some(g) => g,
                None => {
                    waited.get_or_insert_with(std::time::Instant::now);
                    STRIPES[hi].lock()
                }
            };
            let blocked = if COARSE_LOCKS[c0].0.load(Ordering::SeqCst) != 0 {
                Some(c0)
            } else if c1 != c0 && COARSE_LOCKS[c1].0.load(Ordering::SeqCst) != 0 {
                Some(c1)
            } else {
                None
            };
            match blocked {
                None => break (g0, g1),
                Some(c) => {
                    drop(g1);
                    drop(g0);
                    waited.get_or_insert_with(std::time::Instant::now);
                    COARSE_LOCKS[c].wait_until_unlocked();
                }
            }
        };
        if count_write {
            direct_count_write();
        }
        if let Some(began) = waited {
            DIRECT_COUNTS[1].fetch_add(1, Ordering::Relaxed);
            DIRECT_COUNTS[2].fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
        }
        write((base + a) as *mut u8);
        #[cfg(not(target_arch = "x86_64"))]
        crate::host::drain_write_combined();
        drop(g1);
        drop(g0);
        return;
    }
    // Contiguous stripe range as 1 slice (or 2 disjoint ascending slices on wraparound)
    // — avoids zeroing and scanning a 1 KiB `[u64; 128]` stack bitset.
    let span = last - first + 1;
    let (r0, r1) = if span >= STRIPE_COUNT {
        (0..STRIPE_COUNT, 0..0)
    } else {
        let start_idx = first % STRIPE_COUNT;
        let end_idx = last % STRIPE_COUNT;
        if start_idx <= end_idx {
            (start_idx..end_idx + 1, 0..0)
        } else {
            (0..end_idx + 1, start_idx..STRIPE_COUNT)
        }
    };
    let count = r0.len() + r1.len();
    let mut inline: [Option<StripeGuard<'static>>; 16] = [const { None }; 16];
    let mut overflow: Vec<StripeGuard<'static>> = if count > inline.len() {
        Vec::with_capacity(count - inline.len())
    } else {
        Vec::new()
    };
    let mut waited: Option<std::time::Instant> = None;
    let (inline, overflow) = loop {
        let mut inline_len = 0usize;
        for i in r0.clone().chain(r1.clone()) {
            let guard = match STRIPES[i].try_lock() {
                Some(guard) => guard,
                None => {
                    waited.get_or_insert_with(std::time::Instant::now);
                    STRIPES[i].lock()
                }
            };
            if inline_len < inline.len() {
                inline[inline_len] = Some(guard);
                inline_len += 1;
            } else {
                overflow.push(guard);
            }
        }
        let c_first = first >> COARSE_SHIFT;
        let c_last = last >> COARSE_SHIFT;
        let mut blocked = None;
        if c_last - c_first + 1 >= COARSE_COUNT {
            for c in 0..COARSE_COUNT {
                if COARSE_LOCKS[c].0.load(Ordering::SeqCst) != 0 {
                    blocked = Some(c);
                    break;
                }
            }
        } else {
            for cg in c_first..=c_last {
                let c = cg % COARSE_COUNT;
                if COARSE_LOCKS[c].0.load(Ordering::SeqCst) != 0 {
                    blocked = Some(c);
                    break;
                }
            }
        }
        match blocked {
            None => break (inline, overflow),
            Some(c) => {
                overflow.clear();
                for slot in inline.iter_mut() {
                    drop(slot.take());
                }
                waited.get_or_insert_with(std::time::Instant::now);
                COARSE_LOCKS[c].wait_until_unlocked();
            }
        }
    };
    if count_write {
        direct_count_write();
    }
    if let Some(began) = waited {
        DIRECT_COUNTS[1].fetch_add(1, Ordering::Relaxed);
        DIRECT_COUNTS[2].fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
    }
    write((base + a) as *mut u8);
    #[cfg(not(target_arch = "x86_64"))]
    crate::host::drain_write_combined();
    drop(overflow);
    drop(inline);
}

/// [`written`] with `VIVIVI_FEED_DIRECT`: title memory `[address, end)`, cut to
/// the heap's range `[hs, he)` and without the card's own ranges, is written
/// into the mapping at `base` under the stripes' locks, not the feed's;
/// refused bytes are counted as there. With the check (diagnostics,
/// `VIVIVI_HEAP_CHECK=1`) the feed's lock is taken all the same, for the model:
/// the bytes go into the model and from there into the mapping, as
/// [`Feed::write_mapped`] does.
fn written_direct(address: usize, end: usize, event: Event, base: usize, hs: usize, he: usize) {
    let (from, to) = (address.max(hs), end.min(he));
    if from >= to {
        return;
    }
    let own = CARDS_OWN.read();
    #[cfg(feature = "diagnostics")]
    let mut checked = if check_on() { Some(feed()) } else { None };
    let mut kept = 0;
    for_each_outside(from, to, &own, |a, b| {
        kept += b - a;
        #[cfg(feature = "diagnostics")]
        if let Some(Feed { model: Some(model), follow, flying, .. }) = checked.as_deref_mut() {
            count_direct_event(event, b - a);
            let mut now = vec![0u8; b - a];
            take(a, now.as_mut_ptr(), b - a);
            let beside = &mut model[a - hs..b - hs];
            flying.met(a, beside, &now, event);
            beside.copy_from_slice(&now);
            // SAFETY: `[a, b)` lies in `[hs, he)`, inside the mapping, apart from `now`.
            direct_write_counted(base, a - hs, b - hs, false, |dst| unsafe { std::ptr::copy_nonoverlapping(now.as_ptr(), dst, b - a) });
            follow.stated(a, b, event, model, hs);
            return true;
        }
        #[cfg(feature = "diagnostics")]
        if verify_on() {
            count_event(event, b - a);
            direct_verified(base, hs, a, b);
            return true;
        }
        count_direct_event(event, b - a);
        // Chunk large writes (>8 KiB) under 1 covering 32 KiB coarse lock per chunk
        // while keeping 512 B stripe granularity for small writes.
        const CHUNK_THRESHOLD: usize = 8192;
        if b - a > CHUNK_THRESHOLD {
            let mut pos = a;
            let mut total_held = 0u64;
            let mut total_wait_us = 0u64;
            while pos < b {
                let off = pos - hs;
                let first_g = off >> STRIPE_SHIFT;
                let last_g = (b - 1 - hs) >> STRIPE_SHIFT;
                let span = last_g - first_g + 1;
                let idx = first_g % STRIPE_COUNT;
                let c = (first_g >> COARSE_SHIFT) % COARSE_COUNT;
                let in_coarse = idx & (COARSE_STRIPES - 1);
                let count = span.min(COARSE_STRIPES - in_coarse);
                let chunk_bytes = (count << STRIPE_SHIFT) - (off & ((1 << STRIPE_SHIFT) - 1));
                let chunk_end = pos.saturating_add(chunk_bytes).min(b);
                let coarse_guard = match COARSE_LOCKS[c].try_lock() {
                    Some(g) => g,
                    None => {
                        total_held += 1;
                        let began = std::time::Instant::now();
                        let g = COARSE_LOCKS[c].lock();
                        total_wait_us += began.elapsed().as_micros() as u64;
                        g
                    }
                };
                for stripe in &STRIPES[idx..idx + count] {
                    if stripe.0.load(Ordering::SeqCst) != 0 {
                        wait_stripe_zero(&stripe.0, &mut total_held, &mut total_wait_us);
                    }
                }
                // SAFETY: `fill()` installed the VEH handler before storing non-zero `DIRECT`.
                unsafe { take_installed(pos, (base + off) as *mut u8, chunk_end - pos) };
                #[cfg(not(target_arch = "x86_64"))]
                crate::host::drain_write_combined();
                drop(coarse_guard);
                pos = chunk_end;
            }
            if total_held > 0 {
                DIRECT_COUNTS[1].fetch_add(1, Ordering::Relaxed);
                DIRECT_COUNTS[2].fetch_add(total_wait_us, Ordering::Relaxed);
            }
        } else {
            // SAFETY: `fill()` installed the VEH handler before storing non-zero `DIRECT`.
            direct_write_counted(base, a - hs, b - hs, false, |dst| unsafe { take_installed(a, dst, b - a) });
        }
        true
    });
    if kept < to - from {
        count(REFUSED, 1);
        count(REFUSED + 1, (to - from - kept) as u64);
    }
    #[cfg(feature = "diagnostics")]
    drop(checked);
    drop(own);
}

/// `VIVIVI_FEED_DIRECT`'s line, per frame (release builds too).
fn direct_line(frames: f64) {
    let [writes, held, waited] = DIRECT_COUNTS.each_ref().map(|c| c.swap(0, Ordering::Relaxed) as f64 / frames);
    if direct().is_none() {
        return;
    }
    tracing::info!(
        "the fed graphics heap written without the feed's lock (VIVIVI_FEED_DIRECT), per frame: {writes:.0} ranges, \
         {held:.1} of them found a stripe's lock held and waited {waited:.0} microseconds for it in all"
    );
    #[cfg(feature = "diagnostics")]
    if verify_on() {
        let [ranges, bytes, differing] = VERIFIED.each_ref().map(|c| c.swap(0, Ordering::Relaxed));
        tracing::info!(
            "the fed graphics heap's direct writes read back (VIVIVI_FEED_DIRECT_VERIFY) since the last line: {ranges} of \
             {:.2} MB, {differing} bytes differing from what was written (must be 0)",
            bytes as f64 / 1e6,
        );
    }
}

/// `VIVIVI_FEED_DIRECT_VERIFY=1` (diagnostics builds, without the check): each
/// direct write is taken into memory of ours first, written into the mapping,
/// and read back from it under the same stripes ([`direct_verified`]).
#[cfg(feature = "diagnostics")]
fn verify_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = direct_switch(std::env::var("VIVIVI_FEED_DIRECT_VERIFY").ok().as_deref());
        if on {
            tracing::info!("the fed graphics heap: each direct write is read back from the mapping (VIVIVI_FEED_DIRECT_VERIFY)");
        }
        on
    })
}

/// Since the last report, with `VIVIVI_FEED_DIRECT_VERIFY`: ranges read back,
/// their bytes, and the bytes that differ from what was written (must be 0).
#[cfg(feature = "diagnostics")]
static VERIFIED: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

/// A direct write of title memory `[a, b)` (the heap's from `hs`, its mapping
/// at `base`) with the stripes alone, as without the check, and the mapping
/// read back before they are let go: a byte that differs is one another
/// writer put there while this one held the stripes, one the card wrote
/// meanwhile, or one the write did not land. It cannot see a wrong place: the
/// read is from where the write went.
#[cfg(feature = "diagnostics")]
fn direct_verified(base: usize, hs: usize, a: usize, b: usize) {
    let mut now = vec![0u8; b - a];
    let mut back = vec![0u8; b - a];
    direct_write(base, a - hs, b - hs, |dst| {
        // Title memory read under the stripes, as without the switch: of two
        // writers of these bytes the later reads the later bytes.
        take(a, now.as_mut_ptr(), b - a);
        // SAFETY: `dst` is `b - a` bytes of the mapping, apart from both
        // vectors, under the stripes; the read-back is of the bytes just written.
        unsafe {
            std::ptr::copy_nonoverlapping(now.as_ptr(), dst, b - a);
            crate::host::drain_write_combined();
            std::ptr::copy_nonoverlapping(dst.cast_const(), back.as_mut_ptr(), b - a);
        }
    });
    let differing = now.iter().zip(&back).filter(|(x, y)| x != y).count() as u64;
    VERIFIED[0].fetch_add(1, Ordering::Relaxed);
    VERIFIED[1].fetch_add((b - a) as u64, Ordering::Relaxed);
    if differing != 0 {
        let before = VERIFIED[2].fetch_add(differing, Ordering::Relaxed);
        static SAID: AtomicU64 = AtomicU64::new(0);
        if SAID.fetch_add(1, Ordering::Relaxed) < 16 {
            tracing::error!(
                address = format_args!("{a:#x}"),
                len = b - a,
                differing,
                before,
                "the fed graphics heap: a direct write read back from the mapping differs from what was written \
                 (VIVIVI_FEED_DIRECT_VERIFY; the first 16 are said)"
            );
        }
    }
}

/// With the check and `VIVIVI_FEED_DIRECT`: the ranges of the fed heap that
/// lists read (as [`Reads`] compares them at their submission), kept until
/// their submission has finished (`crate::host::finished`). A direct write that
/// changes a byte of one is counted and the first are said ([`Flying::met`]):
/// the card may run that list after the write and read the new byte where the
/// console's card, less far behind, would more likely have read the old one.
/// It may also have read it already, or not read that byte at all (a view
/// wider than the shader's reads): each is a place to look, not a wrong byte
/// shown. Nothing without `VIVIVI_FEED_DIRECT` (the copy queue's copies are
/// not ordered behind earlier lists either, but are not watched here).
#[cfg(feature = "diagnostics")]
struct Flying {
    /// By first address (and a number keeping equal ones apart): the end, who
    /// asked, and the list's submission.
    ranges: std::collections::BTreeMap<(usize, u64), (usize, Asker, u64)>,
    /// The keys in the order added, with their submission.
    order: std::collections::VecDeque<(u64, (usize, u64))>,
    next: u64,
}

/// The ranges [`Flying`] keeps at most; the oldest go first.
#[cfg(feature = "diagnostics")]
const FLYING_MOST: usize = 1 << 17;

/// Since the last report: direct writes' meetings with ranges lists in flight
/// read where they changed bytes, the bytes changed, and ranges let go for
/// [`FLYING_MOST`] before their submission had finished.
#[cfg(feature = "diagnostics")]
static FLEW: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

#[cfg(feature = "diagnostics")]
impl Flying {
    const fn new() -> Flying {
        Flying { ranges: std::collections::BTreeMap::new(), order: std::collections::VecDeque::new(), next: 0 }
    }

    /// Lets go of the ranges of submissions up to `finished`.
    fn landed(&mut self, finished: u64) {
        while let Some(&(number, key)) = self.order.front() {
            if number > finished && self.order.len() <= FLYING_MOST {
                break;
            }
            if number > finished {
                FLEW[2].fetch_add(1, Ordering::Relaxed);
            }
            self.order.pop_front();
            self.ranges.remove(&key);
        }
    }

    /// A list of submission `number` reads `[a, b)` (at most [`reads::WIDEST`]
    /// bytes), asked by `asker`.
    fn add(&mut self, a: usize, b: usize, asker: Asker, number: u64) {
        let key = (a, self.next);
        self.next += 1;
        self.ranges.insert(key, (b, asker, number));
        self.order.push_back((number, key));
        self.landed(crate::host::finished());
    }

    /// A direct write of `[a, a + now.len())`: `was` the bytes there before
    /// (the model's), `now` the bytes written.
    fn met(&mut self, a: usize, was: &[u8], now: &[u8], event: Event) {
        if self.ranges.is_empty() {
            return;
        }
        let finished = crate::host::finished();
        self.landed(finished);
        let b = a + now.len();
        let low = a.saturating_sub(reads::WIDEST as usize);
        for (&(s, _), &(e, asker, number)) in self.ranges.range((low, 0)..(b, 0)) {
            if e <= a || number <= finished {
                continue;
            }
            let (x, y) = (s.max(a) - a, e.min(b) - a);
            let differing = was[x..y].iter().zip(&now[x..y]).filter(|(p, q)| p != q).count() as u64;
            if differing == 0 {
                continue;
            }
            FLEW[0].fetch_add(1, Ordering::Relaxed);
            FLEW[1].fetch_add(differing, Ordering::Relaxed);
            static SAID: AtomicU64 = AtomicU64::new(0);
            if SAID.fetch_add(1, Ordering::Relaxed) < 16 {
                tracing::warn!(
                    "the fed graphics heap (VIVIVI_FEED_DIRECT): {} changed {differing} bytes at {:#x} of {:#x} bytes at {s:#x} \
                     that a {} of {} reads in submission {number}, not finished (the last finished: {finished}); the first \
                     16 are said",
                    event.words(),
                    s.max(a),
                    e - s,
                    asker.0,
                    program_words(asker.1),
                );
            }
        }
    }
}

/// The heap's named parts are now `named` (the title's frame heaps' buffers
/// and pools, as the hooks know them): the check reports the bytes that
/// differ by them. The hooks tell it at each frame flip.
pub fn regions(named: &[Region]) {
    #[cfg(feature = "diagnostics")]
    if check_on() {
        let mut feed = feed();
        if feed.regions.len() != named.len() || feed.regions.iter().zip(named).any(|(a, b)| (a.from, a.to) != (b.from, b.to)) {
            feed.regions = named.to_vec();
        }
    }
    #[cfg(not(feature = "diagnostics"))]
    let _ = named;
}

/// The title's frame heaps flipped (after the flip's own [`written`]
/// calls): with the check, title memory is compared with what went up, the
/// flip is counted ([`FLIPS`]), and the differing ranges of lists' reads
/// that are followed far enough are settled ([`Follow::flipped`]).
pub fn flipped() {
    #[cfg(feature = "diagnostics")]
    crate::passrec::flip();
    #[cfg(feature = "diagnostics")]
    if check_on() && on() {
        check();
        let flips = FLIPS.fetch_add(1, Ordering::Relaxed) + 1;
        let lines = feed().follow.flipped(flips);
        for line in lines {
            tracing::debug!("{line}");
        }
    }
}

/// The check's counts since the last report: flips checked, bytes that
/// differed, the 4 KiB pages they lay in, and of the bytes those in the
/// card's own ranges.
#[cfg(feature = "diagnostics")]
static CHECKED: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

/// At a flip, with the check: title memory over the heap's range but the
/// transient pool against the model, under the feed's lock (no announcement
/// changes either meanwhile). One line when something differs: the bytes,
/// the 4 KiB pages they lie in, those in the card's own ranges, and the
/// first sixteen differing bytes with what went up and what is there now.
#[cfg(feature = "diagnostics")]
fn check() {
    const CHUNK: usize = 1 << 20;
    let feed = feed();
    let (Some(heap), Some(model)) = (&feed.heap, &feed.model) else { return };
    let transient = (TRANSIENT[0].load(Ordering::Relaxed) as usize, TRANSIENT[1].load(Ordering::Relaxed) as usize);
    // Not before the transient pool is known: its pages would be compared.
    if transient.0 >= transient.1 {
        return;
    }
    let skip = [transient];
    // The bytes that differ, by named part; the last count is of those in
    // none.
    let mut by_part = vec![0u64; feed.regions.len() + 1];
    let own = |at: usize| {
        let i = feed.cards_own.partition_point(|&(_, b)| b <= at);
        feed.cards_own.get(i).is_some_and(|&(a, _)| a <= at)
    };
    let mut now = vec![0u8; CHUNK];
    let (mut bytes, mut pages, mut in_own, mut unread) = (0u64, 0u64, 0u64, 0u64);
    let mut last_page = usize::MAX;
    // The first differing bytes: the address, what went up, what title
    // memory holds.
    let mut first: Vec<(usize, u8, u8)> = Vec::new();
    for (a, b) in outside(heap.start, heap.end, &skip) {
        let mut at = a;
        while at < b {
            let n = (b - at).min(CHUNK);
            let now = &mut now[..n];
            if !crate::safecopy::copy_known(at as *const u8, now.as_mut_ptr(), n) && !crate::host::read_title(at as *const u8, now) {
                unread += n as u64;
                at += n;
                continue;
            }
            let was = &model[at - heap.start..at - heap.start + n];
            if now != was {
                for (i, (&is, &went)) in now.iter().zip(was).enumerate().filter(|(_, (x, y))| x != y) {
                    let address = at + i;
                    bytes += 1;
                    if address >> 12 != last_page {
                        last_page = address >> 12;
                        pages += 1;
                    }
                    in_own += u64::from(own(address));
                    let part = feed.regions.iter().position(|r| (r.from..r.to).contains(&address));
                    by_part[part.unwrap_or(feed.regions.len())] += 1;
                    if first.len() < 16 {
                        first.push((address, went, is));
                    }
                }
            }
            at += n;
        }
    }
    let parts: Vec<String> = by_part
        .iter()
        .enumerate()
        .filter(|(_, n)| **n > 0)
        .map(|(i, n)| format!("{} {n}", feed.regions.get(i).map_or("elsewhere in the heap", |r| r.name)))
        .collect();
    drop(feed);
    for (c, v) in CHECKED.iter().zip([1, bytes, pages, in_own]) {
        c.fetch_add(v, Ordering::Relaxed);
    }
    if bytes > 0 || unread > 0 {
        let first: Vec<String> = first.iter().map(|(a, went, is)| format!("{a:#x} {went:02x}>{is:02x}")).collect();
        tracing::debug!(
            "the fed graphics heap at the flip: {bytes} bytes of title memory differ from what went up, in {pages} pages \
             of 4 KiB, {in_own} of them in the card's own ranges; by part: {}; the first (address, the byte that went \
             up > the byte there now) {}; {unread} bytes could not be read",
            parts.join(", "),
            first.join(", ")
        );
    }
}

/// The frame heaps' flips since the check began ([`flipped`]): the clock
/// the check measures lists and announcements by. The title records the
/// lists of frame k between the flip that begins k and the next one, and
/// states frame k's frame-heap bytes final at its write-back job (after
/// the first flip) and at the next flip's ranges.
#[cfg(feature = "diagnostics")]
static FLIPS: AtomicU64 = AtomicU64::new(0);

/// A program whose bind asked for a range: its stage and the first 8 bytes
/// of its hash, as other lines print programs.
#[cfg(feature = "diagnostics")]
#[derive(Clone, Copy, PartialEq, Eq)]
struct Program {
    stage: &'static str,
    hash: u64,
}

#[cfg(feature = "diagnostics")]
fn program_words(program: Option<Program>) -> String {
    match program {
        Some(p) => format!("{} {:016x}", p.stage, p.hash),
        None => "no program (a bind outside a stage's roots and tables)".to_owned(),
    }
}

#[cfg(feature = "diagnostics")]
thread_local! {
    /// With the check: the program whose stage this thread binds
    /// ([`Binding`]).
    static PROGRAM: std::cell::Cell<Option<Program>> = const { std::cell::Cell::new(None) };
    /// With the check: the submission this thread prepares: its host
    /// queue ([`Submitting`], `usize::MAX` none), and whether its lists are
    /// a part a queue held behind a wait and released ([`Released`]).
    static SUBMITTING: std::cell::Cell<(usize, bool)> = const { std::cell::Cell::new((usize::MAX, false)) };
}

/// With the check, while a stage of a draw or dispatch is bound
/// (`crate::draw`, `State::bind`): the asks of the fed heap this thread
/// makes meanwhile are that stage's program's. Nothing without the check.
#[cfg(feature = "diagnostics")]
#[must_use]
pub(crate) struct Binding(Option<Option<Program>>);

#[cfg(feature = "diagnostics")]
impl Binding {
    /// The stage `stage` of the program whose hash is `hash` (as logged).
    pub(crate) fn stage(stage: &'static str, hash: &str) -> Binding {
        if !check_on() {
            return Binding(None);
        }
        let hash = hash.get(..16).and_then(|h| u64::from_str_radix(h, 16).ok()).unwrap_or(0);
        Binding(Some(PROGRAM.replace(Some(Program { stage, hash }))))
    }
}

#[cfg(feature = "diagnostics")]
impl Drop for Binding {
    fn drop(&mut self) {
        if let Some(before) = self.0.take() {
            PROGRAM.set(before);
        }
    }
}

/// With the check, while `Host::submit` prepares a submission on this
/// thread: the host queue its lists go to (`crate::queues`).
#[cfg(feature = "diagnostics")]
#[must_use]
pub(crate) struct Submitting(Option<usize>);

#[cfg(feature = "diagnostics")]
impl Submitting {
    pub(crate) fn to(queue: usize) -> Submitting {
        if !check_on() {
            return Submitting(None);
        }
        let (before, held) = SUBMITTING.get();
        SUBMITTING.set((queue, held));
        Submitting(Some(before))
    }
}

#[cfg(feature = "diagnostics")]
impl Drop for Submitting {
    fn drop(&mut self) {
        if let Some(before) = self.0.take() {
            SUBMITTING.set((before, SUBMITTING.get().1));
        }
    }
}

/// With the check, while a part a queue held behind a wait is submitted
/// (`crate::queue::release_held`): its lists are such a part.
#[cfg(feature = "diagnostics")]
#[must_use]
pub(crate) struct Released(Option<bool>);

#[cfg(feature = "diagnostics")]
impl Released {
    pub(crate) fn part() -> Released {
        if !check_on() {
            return Released(None);
        }
        let (queue, before) = SUBMITTING.get();
        SUBMITTING.set((queue, true));
        Released(Some(before))
    }
}

#[cfg(feature = "diagnostics")]
impl Drop for Released {
    fn drop(&mut self) {
        if let Some(before) = self.0.take() {
            SUBMITTING.set((SUBMITTING.get().0, before));
        }
    }
}

/// Who asked for a range: the bind's kind (`crate::askwhy`), and the
/// program whose bind it was.
#[cfg(feature = "diagnostics")]
type Asker = (&'static str, Option<Program>);

/// With the check: the ranges of the fed heap a list's binds read (each
/// ask of the fed heap's copy, `Shadow::refresh`), each once, compared with
/// the model at the list's submission ([`Reads::check`]). Left out: asks
/// that declare no size, asks of what the card writes (unordered views, a
/// copy's destination), asks spanning a whole copy, and asks of more than
/// [`reads::WIDEST`] bytes (a view of a pool, a frame heap or the heap
/// itself that its stage reads a part of by an index: most of it is other
/// lists' memory, some still being written), each counted. A range asked
/// for twice in a list is its first asker's.
#[cfg(feature = "diagnostics")]
#[derive(Default)]
pub(crate) struct Reads {
    /// The first address, the bytes, and who asked.
    ranges: Vec<(u64, u64, Asker)>,
    seen: std::collections::HashSet<(u64, u64)>,
    /// [`FLIPS`] when the first range was noted: the frame the list's
    /// binds were recorded in.
    recorded: u64,
}

/// The reads' counts since the last report: ranges compared and their
/// bytes; ranges that differed, their differing bytes, and of the ranges
/// those in the transient pool; asks left out for no size, for their kind;
/// ranges cut for the card's own memory; ranges that could not be read;
/// asks left out for their width.
#[cfg(feature = "diagnostics")]
static READS: [AtomicU64; 10] = [const { AtomicU64::new(0) }; 10];
#[cfg(feature = "diagnostics")]
mod reads {
    pub(super) const RANGES: usize = 0;
    pub(super) const BYTES: usize = 1;
    pub(super) const DIFFER: usize = 2;
    pub(super) const DIFFER_BYTES: usize = 3;
    pub(super) const DIFFER_TRANSIENT: usize = 4;
    pub(super) const NO_SIZE: usize = 5;
    pub(super) const KIND: usize = 6;
    pub(super) const OWN: usize = 7;
    pub(super) const UNREAD: usize = 8;
    pub(super) const WIDE: usize = 9;
    /// The bytes of the widest ask compared.
    pub(super) const WIDEST: u64 = 1 << 20;
    /// The differing ranges said in full between two reports, at most:
    /// this many for each part of the heap, none of them said before (the
    /// ranges of a run's start do not use up the world's).
    pub(super) const SAID_MOST: u32 = 8;
    /// And in a whole run, at most: each differing range is looked for
    /// among those said.
    pub(super) const SAID_IN_ALL: usize = 1024;
    /// The readers the report names, the most differing ranges first.
    pub(super) const READERS_SAID: usize = 16;
}

/// The list being submitted, for the check ([`Reads::check`]): its host
/// queue (`usize::MAX`: not known), whether it is a part a queue held and
/// released, its submission's number (`crate::host::started`), and
/// [`FLIPS`] when its binds were recorded.
#[cfg(feature = "diagnostics")]
#[derive(Clone, Copy)]
struct Sent {
    queue: usize,
    held: bool,
    number: u64,
    recorded: u64,
}

/// A reader of a differing range in the tally: who asked, the heap's part,
/// the host queue, whether the list was a released part, and whether it was
/// submitted after a flip that followed the recording of its binds.
#[cfg(feature = "diagnostics")]
type ReaderKey = (Asker, &'static str, usize, bool, bool);

/// The differing ranges and their differing bytes since the last report, by
/// reader.
#[cfg(feature = "diagnostics")]
static READS_BY: Mutex<Vec<(ReaderKey, (u64, u64))>> = Mutex::new(Vec::new());

/// The differing ranges said in full so far (their first address and
/// bytes), and how many of each part of the heap since the last report
/// ([`reads::SAID_MOST`]).
#[cfg(feature = "diagnostics")]
type Said = (Vec<(usize, usize)>, Vec<(&'static str, u32)>);
#[cfg(feature = "diagnostics")]
static READS_SAID: Mutex<Said> = Mutex::new((Vec::new(), Vec::new()));

/// Whether the differing range `[a, b)` in `part` is to be said in full:
/// not said before, and its part's count not full.
#[cfg(feature = "diagnostics")]
fn say(a: usize, b: usize, part: &'static str) -> bool {
    let mut said = READS_SAID.lock().unwrap_or_else(|e| e.into_inner());
    let (ranges, parts) = &mut *said;
    if ranges.len() >= reads::SAID_IN_ALL || ranges.contains(&(a, b - a)) {
        return false;
    }
    let at = match parts.iter().position(|(p, _)| *p == part) {
        Some(at) => at,
        None => {
            parts.push((part, 0));
            parts.len() - 1
        }
    };
    if parts[at].1 >= reads::SAID_MOST {
        return false;
    }
    parts[at].1 += 1;
    ranges.push((a, b - a));
    true
}

#[cfg(feature = "diagnostics")]
impl Reads {
    /// A bind asks for `len` bytes at title address `address` of the fed
    /// heap (cut to the heap's end), by `ask`, for the program this thread
    /// binds ([`Binding`]).
    pub(crate) fn note(&mut self, address: u64, len: u64, ask: crate::askwhy::Ask) {
        use crate::askwhy::Who;
        if matches!(ask.who(), Who::RootUav | Who::TableUav | Who::CopyDest | Who::HeapViews | Who::RtWhole) {
            READS[reads::KIND].fetch_add(1, Ordering::Relaxed);
            return;
        }
        let Some(declared) = ask.declared() else {
            READS[reads::NO_SIZE].fetch_add(1, Ordering::Relaxed);
            return;
        };
        let len = len.min(declared);
        if len > reads::WIDEST {
            READS[reads::WIDE].fetch_add(1, Ordering::Relaxed);
            return;
        }
        if len != 0 && self.seen.insert((address, len)) {
            if self.ranges.is_empty() {
                self.recorded = FLIPS.load(Ordering::Relaxed);
            }
            self.ranges.push((address, len, (ask.who_words(), PROGRAM.get())));
        }
    }

    /// At the list's submission, before the copies queued are sent: each
    /// range's bytes in title memory against the model, the submission
    /// as this thread prepares it ([`Submitting`], [`Released`]).
    pub(crate) fn check(&mut self) {
        if !self.ranges.is_empty() {
            let (queue, held) = SUBMITTING.get();
            compare(&self.ranges, Sent { queue, held, number: crate::host::started(), recorded: self.recorded });
        }
        self.ranges.clear();
        self.seen.clear();
    }

    /// At the list's reset.
    pub(crate) fn reuse(&mut self) {
        use crate::host::Reuse;
        self.ranges.reuse();
        self.seen.reuse();
    }
}

/// Differing bytes less than this far apart are one run.
#[cfg(feature = "diagnostics")]
const RUN_GAP: usize = 16;
/// The runs of a differing range said and followed, at most: its first.
#[cfg(feature = "diagnostics")]
const RUNS: usize = 8;
/// The bytes of title memory kept from a run's start at the submission,
/// against which an announcement's are held ([`Stated::same`]).
#[cfg(feature = "diagnostics")]
const SAMPLE: usize = 16;
/// The flips after a submission over which its differing ranges are
/// followed: as many as a frame heap has buffers at most, so a range of a
/// frame heap is not followed into its buffer's next frame.
#[cfg(feature = "diagnostics")]
const FOLLOW_FLIPS: u64 = 3;
/// The differing ranges followed at once, at most; more are counted.
#[cfg(feature = "diagnostics")]
const FOLLOW_MOST: usize = 4096;

/// An announcement ([`written`]) that covered the first byte of a run of
/// differing bytes after the list's submission.
#[cfg(feature = "diagnostics")]
#[derive(Clone, Copy)]
struct Stated {
    event: Event,
    /// Whether the list's flight had landed (`crate::host::finished`).
    landed: bool,
    /// Flips between the submission and the announcement.
    flips: u64,
    /// Whether the announcement carried, from the run's start, the bytes
    /// title memory held at the submission: the bytes the list was sent
    /// beside are the ones the title stated final then.
    same: bool,
}

/// A run of differing bytes of a followed range: title memory `[from, to)`,
/// the first [`SAMPLE`] bytes from `from` at the submission (`n` of them),
/// and the first announcement that covered `from`.
#[cfg(feature = "diagnostics")]
struct Run {
    from: usize,
    to: usize,
    now: [u8; SAMPLE],
    n: u8,
    stated: Option<Stated>,
}

/// A differing range of a list's reads, followed from the list's
/// submission until each of its runs is stated or [`FOLLOW_FLIPS`] flips
/// have passed.
#[cfg(feature = "diagnostics")]
struct Followed {
    /// Its number in the lines.
    id: u64,
    /// Whether the range was said in full: its outcome is said too.
    said: bool,
    /// Title memory `[at, at + len)`, in the heap's part `part`.
    at: usize,
    len: usize,
    part: &'static str,
    asker: Asker,
    sent: Sent,
    /// [`FLIPS`] at the submission.
    flip: u64,
    runs: Vec<Run>,
    /// The range's runs beyond those followed.
    more: u32,
}

#[cfg(feature = "diagnostics")]
impl Followed {
    /// The line said when a range said in full is settled.
    fn line(&self) -> String {
        let stated = self.runs.iter().filter(|r| r.stated.is_some()).count();
        let runs: Vec<String> = self
            .runs
            .iter()
            .map(|r| {
                let place = format!("+{:#x} ({} bytes)", r.from - self.at, r.to - r.from);
                match r.stated {
                    None => format!("{place}: not stated"),
                    Some(s) => format!(
                        "{place}: {} {} {} flips after the submission, {} bytes",
                        s.event.words(),
                        if s.landed { "after its flight landed," } else { "before its flight landed," },
                        s.flips,
                        if s.same { "the same" } else { "other" },
                    ),
                }
            })
            .collect();
        format!(
            "the fed graphics heap's range {} ({:#x} bytes at {:#x} in {}, read by a {} of {}, submission {}) followed to the \
             title's statements: {stated} of its first {} runs of differing bytes (of {}) stated by the flip {FOLLOW_FLIPS} \
             after the submission: {}",
            self.id,
            self.len,
            self.at,
            self.part,
            self.asker.0,
            program_words(self.asker.1),
            self.sent.number,
            self.runs.len(),
            self.runs.len() + self.more as usize,
            runs.join(", "),
        )
    }
}

/// The outcome of a settled range, by its first run: stated before the
/// list's flight landed (the same bytes, other bytes), after it landed and
/// before the next flip (same, other), by flip [`FOLLOW_FLIPS`] (same,
/// other), or not by then.
#[cfg(feature = "diagnostics")]
const OUTCOMES: usize = 7;

#[cfg(feature = "diagnostics")]
fn outcome(stated: Option<Stated>) -> usize {
    match stated {
        Some(s) if !s.landed => usize::from(!s.same),
        Some(s) if s.flips == 0 => 2 + usize::from(!s.same),
        Some(s) => 4 + usize::from(!s.same),
        None => 6,
    }
}

/// The ranges settled since the last report, by the heap's part, whether
/// the list was submitted after a flip that followed its recording, and
/// whether it was a released part ([`outcome`]); and the differing ranges
/// not followed ([`FOLLOW_MOST`]).
#[cfg(feature = "diagnostics")]
type OutcomeKey = (&'static str, bool, bool);
#[cfg(feature = "diagnostics")]
static SETTLED: Mutex<Vec<(OutcomeKey, [u64; OUTCOMES])>> = Mutex::new(Vec::new());
#[cfg(feature = "diagnostics")]
static UNFOLLOWED: AtomicU64 = AtomicU64::new(0);

/// The differing ranges being followed, under the feed's lock: a range is
/// added at its list's submission ([`compare`]), every announcement queued
/// marks the runs whose first byte it covers ([`Follow::stated`]), and at
/// each flip the ranges whose runs are all stated, or whose
/// [`FOLLOW_FLIPS`] flips have passed, are settled ([`Follow::flipped`]).
#[cfg(feature = "diagnostics")]
struct Follow {
    ranges: Vec<Followed>,
    /// Each followed run's first byte, its range's place in `ranges` and
    /// its place in that range's runs; sorted by the first byte when
    /// `sorted`.
    index: Vec<(usize, u32, u8)>,
    sorted: bool,
    next: u64,
}

#[cfg(feature = "diagnostics")]
impl Follow {
    const fn new() -> Follow {
        Follow { ranges: Vec::new(), index: Vec::new(), sorted: true, next: 0 }
    }

    /// A differing range `[at, at + now.len())` of a list's reads at its
    /// submission: `runs` its first runs of differing bytes (offsets from
    /// `at`), `more` the others, `now` title memory over it. Its number,
    /// unless [`FOLLOW_MOST`] are followed already.
    #[allow(clippy::too_many_arguments)]
    fn add(
        &mut self,
        at: usize,
        now: &[u8],
        part: &'static str,
        asker: Asker,
        sent: Sent,
        runs: &[(usize, usize)],
        more: u32,
        said: bool,
    ) -> Option<u64> {
        if self.ranges.len() >= FOLLOW_MOST {
            UNFOLLOWED.fetch_add(1, Ordering::Relaxed);
            return None;
        }
        let id = self.next;
        self.next += 1;
        let place = self.ranges.len() as u32;
        let index = &mut self.index;
        let runs = runs
            .iter()
            .enumerate()
            .map(|(k, &(from, to))| {
                let n = SAMPLE.min(now.len() - from);
                let mut sample = [0; SAMPLE];
                sample[..n].copy_from_slice(&now[from..from + n]);
                index.push((at + from, place, k as u8));
                Run { from: at + from, to: at + to, now: sample, n: n as u8, stated: None }
            })
            .collect();
        self.sorted = false;
        self.ranges.push(Followed {
            id,
            said,
            at,
            len: now.len(),
            part,
            asker,
            sent,
            flip: FLIPS.load(Ordering::Relaxed),
            runs,
            more,
        });
        Some(id)
    }

    /// An announcement `event` of `[from, to)` was queued, its bytes now in
    /// `model` (the heap's from `start`): each followed run whose first
    /// byte it covers and that nothing stated yet is stated by it.
    fn stated(&mut self, from: usize, to: usize, event: Event, model: &[u8], start: usize) {
        if self.index.is_empty() {
            return;
        }
        if !self.sorted {
            self.index.sort_unstable_by_key(|r| r.0);
            self.sorted = true;
        }
        let Follow { ranges, index, .. } = self;
        let (flips, finished) = (FLIPS.load(Ordering::Relaxed), crate::host::finished());
        let first = index.partition_point(|r| r.0 < from);
        for &(at, place, k) in index[first..].iter().take_while(|r| r.0 < to) {
            let range = &mut ranges[place as usize];
            let run = &mut range.runs[usize::from(k)];
            if run.stated.is_some() {
                continue;
            }
            let n = usize::from(run.n).min(to - at);
            run.stated = Some(Stated {
                event,
                landed: finished >= range.sent.number,
                flips: flips.saturating_sub(range.flip),
                same: model[at - start..at - start + n] == run.now[..n],
            });
        }
    }

    /// Flip `now` ([`FLIPS`]): the ranges whose runs are all stated, or
    /// whose [`FOLLOW_FLIPS`] flips have passed, are settled and counted;
    /// the lines of those said in full come back.
    fn flipped(&mut self, now: u64) -> Vec<String> {
        let mut lines = Vec::new();
        let before = self.ranges.len();
        let mut settled = SETTLED.lock().unwrap_or_else(|e| e.into_inner());
        self.ranges.retain(|r| {
            if now < r.flip + FOLLOW_FLIPS && r.runs.iter().any(|run| run.stated.is_none()) {
                return true;
            }
            let key = (r.part, r.flip > r.sent.recorded, r.sent.held);
            let at = match settled.iter().position(|(k, _)| *k == key) {
                Some(at) => at,
                None => {
                    settled.push((key, [0; OUTCOMES]));
                    settled.len() - 1
                }
            };
            settled[at].1[outcome(r.runs.first().and_then(|run| run.stated))] += 1;
            if r.said {
                lines.push(r.line());
            }
            false
        });
        if self.ranges.len() != before {
            self.index.clear();
            for (place, r) in self.ranges.iter().enumerate() {
                for (k, run) in r.runs.iter().enumerate() {
                    self.index.push((run.from, place as u32, k as u8));
                }
            }
            self.sorted = false;
        }
        lines
    }
}

/// The ranges a list being submitted reads in the fed heap (the first
/// address, the bytes, who asked), outside the card's own: title memory now
/// against the model, under the feed's lock (every announcement so far is
/// in the model, and its copy goes ahead of the submission). A range that
/// differs is counted by its reader ([`ReaderKey`]), followed ([`Follow`]),
/// and the first [`reads::SAID_MOST`] apart ones of each part since the
/// last report are said with
/// the list's submission, the runs of differing bytes, and sixteen bytes of
/// both from the first that differs.
#[cfg(feature = "diagnostics")]
fn compare(ranges: &[(u64, u64, Asker)], sent: Sent) {
    let add = |at: usize, n: u64| {
        READS[at].fetch_add(n, Ordering::Relaxed);
    };
    let mut feed = feed();
    let Feed { heap, model, follow, cards_own, regions, flying, .. } = &mut *feed;
    let (Some(heap), Some(model)) = (heap.as_ref(), model.as_ref()) else { return };
    // `VIVIVI_FEED_DIRECT`: the ranges are kept until the submission has finished.
    let direct = direct().is_some();
    let transient = (TRANSIENT[0].load(Ordering::Relaxed) as usize, TRANSIENT[1].load(Ordering::Relaxed) as usize);
    let late = FLIPS.load(Ordering::Relaxed).saturating_sub(sent.recorded);
    let mut now: Vec<u8> = Vec::new();
    for &(address, len, asker) in ranges {
        let (from, to) = ((address as usize).max(heap.start), (address.saturating_add(len) as usize).min(heap.end));
        if from >= to {
            continue;
        }
        let pieces = outside(from, to, cards_own.as_slice());
        if pieces.iter().map(|&(a, b)| b - a).sum::<usize>() < to - from {
            add(reads::OWN, 1);
        }
        for (a, b) in pieces {
            now.resize(b - a, 0);
            if !crate::safecopy::copy_known(a as *const u8, now.as_mut_ptr(), b - a) && !crate::host::read_title(a as *const u8, &mut now) {
                add(reads::UNREAD, 1);
                continue;
            }
            add(reads::RANGES, 1);
            add(reads::BYTES, (b - a) as u64);
            if direct {
                flying.add(a, b, asker, sent.number);
            }
            let went = &model[a - heap.start..b - heap.start];
            if now.as_slice() == went {
                continue;
            }
            // The differing bytes, and their runs (offsets from `a`): the
            // first [`RUNS`] kept, the others counted.
            let mut runs: Vec<(usize, usize)> = Vec::new();
            let (mut differing, mut more, mut end, mut kept) = (0u64, 0u32, None::<usize>, false);
            for (i, _) in now.iter().zip(went).enumerate().filter(|(_, (x, y))| x != y) {
                differing += 1;
                if end.is_some_and(|e| i < e + RUN_GAP) {
                    if kept && let Some(run) = runs.last_mut() {
                        run.1 = i + 1;
                    }
                } else {
                    kept = runs.len() < RUNS;
                    if kept {
                        runs.push((i, i + 1));
                    } else {
                        more += 1;
                    }
                }
                end = Some(i + 1);
            }
            let first = runs.first().map_or(0, |r| r.0);
            let in_transient = (transient.0..transient.1).contains(&a);
            let part = if in_transient {
                "the transient pool"
            } else {
                regions.iter().find(|r| (r.from..r.to).contains(&a)).map_or("elsewhere in the heap", |r| r.name)
            };
            add(reads::DIFFER, 1);
            add(reads::DIFFER_BYTES, differing);
            add(reads::DIFFER_TRANSIENT, u64::from(in_transient));
            {
                let key = (asker, part, sent.queue, sent.held, late > 0);
                let mut by = READS_BY.lock().unwrap_or_else(|e| e.into_inner());
                match by.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, n)) => {
                        n.0 += 1;
                        n.1 += differing;
                    }
                    None => by.push((key, (1, differing))),
                }
            }
            let said = say(a, b, part);
            let id = follow.add(a, &now, part, asker, sent, &runs, more, said);
            if said {
                let hex = |bytes: &[u8]| bytes[first..bytes.len().min(first + 16)].iter().map(|b| format!("{b:02x}")).collect::<String>();
                let places: Vec<String> = runs.iter().map(|&(x, y)| format!("+{x:#x} ({} bytes)", y - x)).collect();
                tracing::warn!(
                    "the fed graphics heap at a list's submission (frame {}, submission {} to the {} queue{}, {late} flips after \
                     its binds were recorded): the {:#x} bytes at {a:#x} in {part} that a {} of {} reads differ from what \
                     went up in {differing} bytes, in {} runs (bytes under {RUN_GAP} apart are one run), the first {}; at \
                     +{first:#x}: went up {}, there now {}; the ask was {len:#x} bytes at {address:#x}; {}",
                    crate::frame::current(),
                    sent.number,
                    queue_words(sent.queue),
                    if sent.held { ", a part held behind a wait and released" } else { "" },
                    b - a,
                    asker.0,
                    program_words(asker.1),
                    runs.len() + more as usize,
                    places.join(", "),
                    hex(went),
                    hex(&now),
                    match id {
                        Some(id) => format!("followed as range {id}"),
                        None => format!("not followed ({FOLLOW_MOST} are)"),
                    },
                );
            }
        }
    }
}

/// A host queue's name for the check's lines.
#[cfg(feature = "diagnostics")]
fn queue_words(queue: usize) -> &'static str {
    if queue == usize::MAX { "unknown" } else { crate::queues::name(queue) }
}

/// The diagnostics report's lines of the check ([`CHECKED`], [`READS`],
/// [`SETTLED`]), per frame.
#[cfg(feature = "diagnostics")]
pub(crate) fn report(frames: f64) {
    if !check_on() {
        return;
    }
    let [flips, bytes, pages, own] = CHECKED.each_ref().map(|c| c.swap(0, Ordering::Relaxed) as f64 / frames);
    tracing::debug!(
        "the fed graphics heap's check per frame: {flips:.2} flips checked, {bytes:.0} bytes of title memory differing \
         from what went up, in {pages:.1} pages of 4 KiB, {own:.0} of the bytes in the card's own ranges"
    );
    let r = READS.each_ref().map(|c| c.swap(0, Ordering::Relaxed) as f64 / frames);
    let mut by = std::mem::take(&mut *READS_BY.lock().unwrap_or_else(|e| e.into_inner()));
    by.sort_unstable_by_key(|&(_, (ranges, _))| std::cmp::Reverse(ranges));
    let (named, rest) = by.split_at(by.len().min(reads::READERS_SAID));
    let mut readers: Vec<String> = named
        .iter()
        .map(|&(((who, program), part, queue, held, late), (ranges, bytes))| {
            format!(
                "a {who} of {} in {part}, {} queue{}{}: {ranges} ({bytes} bytes)",
                program_words(program),
                queue_words(queue),
                if held { ", released parts" } else { "" },
                if late { ", submitted after a flip since their recording" } else { "" },
            )
        })
        .collect();
    if !rest.is_empty() {
        readers.push(format!(
            "{} other readers: {} ({} bytes)",
            rest.len(),
            rest.iter().map(|(_, (n, _))| n).sum::<u64>(),
            rest.iter().map(|(_, (_, b))| b).sum::<u64>()
        ));
    }
    tracing::debug!(
        "the fed graphics heap's reads at lists' submissions per frame: {:.1} ranges ({:.2} MB) of binds compared with \
         what went up, {:.2} differing ({:.1} bytes), {:.2} of them in the transient pool; not compared: {:.1} asks with \
         no size, {:.1} of what the card writes or of a whole copy, {:.1} wider than {} bytes, {:.2} ranges cut for the \
         card's own memory, {:.2} not readable; differing since the last line, by reader (ranges, not per frame): [{}]; \
         said in full since the start {} (at most {} apart ones of each part between two lines)",
        r[reads::RANGES],
        r[reads::BYTES] / 1e6,
        r[reads::DIFFER],
        r[reads::DIFFER_BYTES],
        r[reads::DIFFER_TRANSIENT],
        r[reads::NO_SIZE],
        r[reads::KIND],
        r[reads::WIDE],
        reads::WIDEST,
        r[reads::OWN],
        r[reads::UNREAD],
        readers.join(", "),
        READS_SAID.lock().unwrap_or_else(|e| e.into_inner()).0.len(),
        reads::SAID_MOST,
    );
    READS_SAID.lock().unwrap_or_else(|e| e.into_inner()).1.clear();
    let settled = std::mem::take(&mut *SETTLED.lock().unwrap_or_else(|e| e.into_inner()));
    let settled: Vec<String> = settled
        .iter()
        .map(|&((part, late, held), n)| {
            format!(
                "{part}, lists submitted {}{}: before their flights landed {}/{}, after and before the next flip {}/{}, by \
                 flip {FOLLOW_FLIPS} {}/{}, not stated {}",
                if late { "after a flip since their recording" } else { "in the frame they were recorded in" },
                if held { ", released parts" } else { "" },
                n[0],
                n[1],
                n[2],
                n[3],
                n[4],
                n[5],
                n[6],
            )
        })
        .collect();
    if direct().is_some() {
        let [met, changed, let_go] = FLEW.each_ref().map(|c| c.swap(0, Ordering::Relaxed));
        tracing::debug!(
            "the fed graphics heap written without the feed's lock (VIVIVI_FEED_DIRECT) since the last line: {met} times a \
             direct write changed bytes a list in flight reads (submitted, not finished), {changed} bytes; {let_go} ranges \
             of lists in flight let go unwatched ({FLYING_MOST} are kept)"
        );
    }
    tracing::debug!(
        "the fed graphics heap's differing ranges settled since the last line (ranges, not per frame), by the first \
         announcement after the submission that covered the first byte of their first run of differing bytes, the \
         same/other bytes as title memory held there at the submission: [{}]; {} differing ranges not followed",
        settled.join("; "),
        UNFOLLOWED.swap(0, Ordering::Relaxed),
    );
}

/// For the frame line, when the heap is fed: per frame, the copies queued
/// and their megabytes by [`Event`], the ranges refused and dropped, and
/// the microseconds announcements held the feed's lock. (What the copy
/// queue was sent, and the submissions put behind it: `crate::host`
/// `copy_line`.)
pub(crate) fn line(frames: f64) {
    let c: [u64; 2 * EVENTS + 6] = std::array::from_fn(|i| COUNTS[i].swap(0, Ordering::Relaxed));
    if !made() {
        return;
    }
    fills_line(frames);
    direct_line(frames);
    released_line(frames);
    floors_line(frames);
    let n = |v: u64| v as f64 / frames;
    let mb = |v: u64| v as f64 / 1e6 / frames;
    let e = |event: Event| (n(c[2 * event as usize]), mb(c[2 * event as usize + 1]));
    let [w, f, r, k, t, m, p, i, l] = [
        Event::WriteBack,
        Event::Flip,
        Event::TransientRelease,
        Event::TransientKick,
        Event::TransientRetired,
        Event::Material,
        Event::RecordPool,
        Event::InstanceLists,
        Event::Layer,
    ]
    .map(e);
    tracing::debug!(
        "the fed graphics heap per frame: copies queued (MB) at cache write-backs {:.1} ({:.2}), the frame heaps' flip \
         {:.1} ({:.2}), transient releases {:.1} ({:.2}), transient kicks {:.1} ({:.2}), retired transient pages still held at an \
         enqueue {:.1} ({:.2}), the material constants {:.1} \
         ({:.2}), the record pool {:.1} ({:.2}), views' instance lists {:.1} ({:.2}), writes of ours {:.1} ({:.2}); ranges refused in the card's own \
         memory {:.2} ({:.3} MB), dropped before \
         the card buffer was made {:.2} ({:.3} MB); the feed's lock held by announcements {:.0} microseconds; reads of \
         title memory that faulted {:.2}",
        w.0,
        w.1,
        f.0,
        f.1,
        r.0,
        r.1,
        k.0,
        k.1,
        t.0,
        t.1,
        m.0,
        m.1,
        p.0,
        p.1,
        i.0,
        i.1,
        l.0,
        l.1,
        n(c[REFUSED]),
        mb(c[REFUSED + 1]),
        n(c[DROPPED]),
        mb(c[DROPPED + 1]),
        n(c[HELD_US]),
        n(c[FAULTED]),
    );
    lie_line(frames);
}

/// How the copies of the sends since the last line lie in the card buffer
/// ([`lie`]): sends, their copies; of the copies, sorted by where they go
/// in their send and each held against the furthest byte those before it
/// reach, those that begin before it, at it (and of these, those whose
/// upload piece also begins where that copy's ends), within [`LIE_NEAR`]
/// bytes behind it and those bytes, within [`LIE_CLOSE`] and those bytes,
/// and further.
static LIE: [AtomicU64; 10] = [const { AtomicU64::new(0) }; 10];
const LIE_NEAR: u64 = 64;
const LIE_CLOSE: u64 = 4096;

/// Counts how the copies of one send lie in the card buffer ([`LIE`]), for
/// what fewer and larger copies could be: copies that touch are one copy
/// if their upload pieces touch as well; copies with a gap between are one
/// only by a copy that writes the gap too.
fn lie(queued: &[Queued]) {
    let mut order: Vec<&Queued> = queued.iter().collect();
    order.sort_unstable_by_key(|q| q.at);
    let mut counts = [0u64; 10];
    (counts[0], counts[1]) = (1, order.len() as u64);
    // The copy before that reaches furthest.
    let mut reach: Option<&Queued> = None;
    for q in order {
        if let Some(r) = reach {
            let end = r.at + r.len;
            match q.at.checked_sub(end) {
                None => counts[2] += 1,
                Some(0) => {
                    counts[3] += 1;
                    counts[4] += u64::from(q.buffer == r.buffer && q.offset == r.offset + r.len);
                }
                Some(gap) if gap <= LIE_NEAR => (counts[5], counts[6]) = (counts[5] + 1, counts[6] + gap),
                Some(gap) if gap <= LIE_CLOSE => (counts[7], counts[8]) = (counts[7] + 1, counts[8] + gap),
                Some(_) => counts[9] += 1,
            }
            if q.at + q.len <= end {
                continue;
            }
        }
        reach = Some(q);
    }
    for (sum, n) in LIE.iter().zip(counts) {
        sum.fetch_add(n, Ordering::Relaxed);
    }
}

/// Behind [`line`], where sends were counted ([`lie`]).
fn lie_line(frames: f64) {
    let c = LIE.each_ref().map(|c| c.swap(0, Ordering::Relaxed) as f64 / frames);
    if c[0] == 0.0 {
        return;
    }
    tracing::info!(
        "the fed graphics heap's copies by where they lie (VIVIVI_CARD_TIMES), per frame: {:.1} sends of {:.1} copies; sorted by where they go in their send, each against the furthest byte those before it reach: {:.1} begin          before it, {:.1} at it ({:.1} of them with their upload pieces touching too), {:.1} within {LIE_NEAR} bytes          behind it ({:.0} bytes between), {:.1} within {LIE_CLOSE} ({:.1} KB between), {:.1} further; the first of          each send and those further make {:.1} blocks",
        c[0],
        c[1],
        c[2],
        c[3],
        c[4],
        c[5],
        c[6],
        c[7],
        c[8] / 1e3,
        c[9],
        c[0] + c[9],
    );
}

/// Whether copies wait for a submission ([`send`]).
pub(crate) fn queued() -> bool {
    QUEUED.load(Ordering::Acquire)
}

/// Drains queued fed-heap copies for submission `number` so `Host::submit`
/// can batch them with disjoint `small_send` copies in one `copy_send` call.
pub(crate) fn take_for_send(number: u64) -> Option<(Vec<Queued>, ID3D12Resource)> {
    let (queued, buffer, filling) = {
        let mut feed = feed();
        QUEUED.store(false, Ordering::Release);
        let queued = std::mem::take(&mut feed.queued);
        let filling = std::mem::take(&mut feed.filling);
        for q in &queued {
            feed.staging.taken(q.arena, number);
        }
        let buffer = feed.heap.as_ref().map(|heap| heap.shadow.buffer.clone());
        (queued, buffer, filling)
    };
    filled(filling);
    let buffer = buffer?;
    if queued.is_empty() {
        return None;
    }
    if crate::cardzones::times() {
        lie(&queued);
    }
    Some((queued, buffer))
}

/// Ahead of host submission `number`'s lists: every copy queued so far goes
/// to the copy queue (`Host::copy_send`), in the order queued, the staging
/// pieces taken by `number`. The submission's queue goes behind them where
/// its lists are sent (`Host::behind_copies`).
pub(crate) fn send(host: &crate::host::Host, number: u64) {
    let (queued, buffer, filling) = {
        let mut feed = feed();
        QUEUED.store(false, Ordering::Release);
        let queued = std::mem::take(&mut feed.queued);
        let filling = std::mem::take(&mut feed.filling);
        for q in &queued {
            feed.staging.taken(q.arena, number);
        }
        let buffer = feed.heap.as_ref().map(|heap| heap.shadow.buffer.clone());
        (queued, buffer, filling)
    };
    filled(filling);
    let Some(buffer) = buffer else { return };
    if queued.is_empty() {
        return;
    }
    if crate::cardzones::times() {
        lie(&queued);
    }
    let copies: Vec<CopyUp> = queued
        .iter()
        .map(|q| CopyUp {
            class: CopyClass::Heap,
            to: buffer.clone(),
            from: q.buffer.clone(),
            keep: None,
            offset: q.offset,
            at: q.at,
            len: q.len,
        })
        .collect();
    host.copy_send(number, &copies);
    // A buffer of its own is kept until this submission has finished (its
    // queue ran behind the copy); an arena's piece by its arena.
    for q in queued {
        if q.arena.is_none() {
            crate::host::retire(q.buffer);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heapfeed_direct_switch() {
        for on in ["1", "on", "ON", "true", " TRUE "] {
            assert!(direct_switch(Some(on)), "{on}");
        }
        for off in ["0", "", "off", "yes", "2"] {
            assert!(!direct_switch(Some(off)), "{off}");
        }
        assert!(!direct_switch(None));
    }

    fn set_of(a: usize, b: usize) -> Vec<usize> {
        stripe_order(stripes(a, b)).collect()
    }

    #[test]
    fn heapfeed_stripes_cover_their_range() {
        let k = 1usize << STRIPE_SHIFT;
        assert_eq!(set_of(0, 1), vec![0]);
        assert_eq!(set_of(0, k), vec![0]);
        assert_eq!(set_of(k - 1, k + 1), vec![0, 1]);
        assert_eq!(set_of(3 * k + 5, 5 * k), vec![3, 4]);
        // Stripe STRIPE_COUNT is lock 0 again: in ascending order of the locks.
        assert_eq!(set_of((STRIPE_COUNT - 1) * k, (STRIPE_COUNT + 1) * k), vec![0, STRIPE_COUNT - 1]);
        // A range of STRIPE_COUNT stripes or more takes every lock.
        assert_eq!(set_of(7, 7 + STRIPE_COUNT * k), (0..STRIPE_COUNT).collect::<Vec<_>>());
        assert_eq!(set_of(k, (STRIPE_COUNT + 1) * k), (0..STRIPE_COUNT).collect::<Vec<_>>());
    }

    #[test]
    fn heapfeed_overlapping_ranges_share_a_stripe() {
        // Ranges from a fixed sequence over 40 MB of heap: any two that share
        // a byte share a lock, and each set is in ascending order.
        let mut x = 0x2545_f491_4f6c_dd1du64;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let mut ranges = Vec::new();
        for _ in 0..400 {
            let a = (next() % (40 << 20)) as usize;
            let len = 1 + (next() % (if next() % 4 == 0 { 20 << 20 } else { 200 << 10 })) as usize;
            ranges.push((a, a + len));
        }
        for &(a, b) in &ranges {
            let set = set_of(a, b);
            assert!(set.windows(2).all(|w| w[0] < w[1]));
        }
        for (i, &(a, b)) in ranges.iter().enumerate() {
            for &(c, d) in &ranges[i + 1..] {
                if a < d && c < b {
                    let (p, q) = (stripes(a, b), stripes(c, d));
                    assert!(p.iter().zip(&q).any(|(x, y)| x & y != 0), "{a:#x}..{b:#x} and {c:#x}..{d:#x}");
                }
            }
        }
    }

    #[test]
    fn heapfeed_direct_writes_of_shared_bytes_do_not_interleave() {
        // Eight threads write overlapping ranges of plain memory, each range
        // whole with its own byte, and look at the range again before the
        // stripes are let go: a byte of another writer there is a writer that
        // got in meanwhile.
        const LEN: usize = 3 << 20;
        let mut memory = vec![0u8; LEN];
        let base = memory.as_mut_ptr() as usize;
        let interleaved = AtomicU64::new(0);
        std::thread::scope(|scope| {
            for t in 0..8u8 {
                let interleaved = &interleaved;
                scope.spawn(move || {
                    let mut x = 0x9e37_79b9_7f4a_7c15u64 ^ u64::from(t + 1);
                    for _ in 0..300 {
                        x ^= x << 13;
                        x ^= x >> 7;
                        x ^= x << 17;
                        let a = (x % (LEN as u64 - (300 << 10))) as usize;
                        let b = a + 1 + ((x >> 32) % (300 << 10)) as usize;
                        let mark = t + 1;
                        direct_write(base, a, b, |dst| {
                            // SAFETY: `dst` is `b - a` bytes of `memory`,
                            // written by threads under the stripes alone.
                            let range = unsafe { std::slice::from_raw_parts_mut(dst, b - a) };
                            for (i, byte) in range.iter_mut().enumerate() {
                                // SAFETY: as above, one byte at a time, so a writer
                                // that got in meanwhile would leave its own.
                                unsafe { std::ptr::write_volatile(byte, mark) };
                                if i % 4096 == 0 {
                                    std::hint::spin_loop();
                                }
                            }
                            std::thread::yield_now();
                            let other = range.iter().filter(|&&v| v != mark).count() as u64;
                            interleaved.fetch_add(other, Ordering::Relaxed);
                        });
                    }
                });
            }
        });
        assert_eq!(interleaved.load(Ordering::Relaxed), 0);
        drop(memory);
    }

    #[test]
    fn asymmetric_cards_own_stress() {
        let own = ShardedCardsOwn::new();
        let done = AtomicBool::new(false);
        let start = std::sync::Barrier::new(9);
        const UPDATES: usize = 2000;
        std::thread::scope(|scope| {
            let own = &own;
            let done = &done;
            let start = &start;
            for _ in 0..8 {
                scope.spawn(move || {
                    start.wait();
                    let mut reads = 0u64;
                    while !done.load(Ordering::Acquire) {
                        let g = own.read();
                        if !g.is_empty() {
                            // Every writer snapshot contains consecutive identical pairs `(v, v + 100)`
                            // strictly sorted, with length 1..=8.
                            assert!(g.len() <= 8);
                            let base = g[0].0;
                            for (i, &(a, b)) in g.iter().enumerate() {
                                assert_eq!(a, base + i * 16);
                                assert_eq!(b, a + 100);
                            }
                        }
                        reads += 1;
                    }
                    assert!(reads > 0);
                });
            }
            start.wait();
            for step in 1..=UPDATES {
                let len = (step % 8) + 1;
                let base = step * 1000;
                let ranges: Vec<(usize, usize)> = (0..len).map(|i| (base + i * 16, base + i * 16 + 100)).collect();
                own.write_clone(&ranges);
                if step % 64 == 0 {
                    std::thread::yield_now();
                }
            }
            done.store(true, Ordering::Release);
        });
        let final_view = own.read();
        assert_eq!(final_view.len(), (UPDATES % 8) + 1);
    }

    #[test]
    fn heapfeed_coarse_and_small_writes_do_not_interleave() {
        // Mix small 1-2 stripe `direct_write`s with large 128 KiB+ coarse-locked chunk writes
        // across 8 threads over a shared 512 KiB buffer: no chunk may observe another writer's byte.
        const LEN: usize = 512 << 10;
        let mut memory = vec![0u8; LEN];
        let base = memory.as_mut_ptr() as usize;
        let interleaved = AtomicU64::new(0);
        std::thread::scope(|scope| {
            for t in 0..8u8 {
                let interleaved = &interleaved;
                scope.spawn(move || {
                    let mut x = 0xD1B5_4A32_D192_ED03u64 ^ u64::from(t + 1);
                    for iter in 0..400u32 {
                        x ^= x << 13;
                        x ^= x >> 7;
                        x ^= x << 17;
                        let mark = t + 1;
                        if iter % 3 == 0 {
                            // Large coarse-locked chunk write (16 KiB ..= 256 KiB).
                            let len = (16 << 10) + ((x >> 16) as usize % (240 << 10));
                            let a = (x as usize) % (LEN - len);
                            let b = a + len;
                            let mut pos = a;
                            while pos < b {
                                let first_g = pos >> STRIPE_SHIFT;
                                let last_g = (b - 1) >> STRIPE_SHIFT;
                                let idx = first_g % STRIPE_COUNT;
                                let c = (first_g >> COARSE_SHIFT) % COARSE_COUNT;
                                let in_coarse = idx & (COARSE_STRIPES - 1);
                                let count = (last_g - first_g + 1).min(COARSE_STRIPES - in_coarse);
                                let batch_bytes = (count << STRIPE_SHIFT) - (pos & ((1 << STRIPE_SHIFT) - 1));
                                let chunk_end = pos.saturating_add(batch_bytes).min(b);
                                let coarse_guard = COARSE_LOCKS[c].lock();
                                let mut held = 0u64;
                                let mut wait_us = 0u64;
                                for stripe in &STRIPES[idx..idx + count] {
                                    if stripe.0.load(Ordering::SeqCst) != 0 {
                                        wait_stripe_zero(&stripe.0, &mut held, &mut wait_us);
                                    }
                                }
                                let range = unsafe { std::slice::from_raw_parts_mut((base + pos) as *mut u8, chunk_end - pos) };
                                for byte in range.iter_mut() {
                                    unsafe { std::ptr::write_volatile(byte, mark) };
                                }
                                std::thread::yield_now();
                                let other = range.iter().filter(|&&v| v != mark).count() as u64;
                                interleaved.fetch_add(other, Ordering::Relaxed);
                                drop(coarse_guard);
                                pos = chunk_end;
                            }
                        } else {
                            // Small 1..=1024 B direct write (1..=3 stripes).
                            let len = 1 + ((x >> 32) as usize % 1024);
                            let a = (x as usize) % (LEN - len);
                            let b = a + len;
                            direct_write(base, a, b, |dst| {
                                let range = unsafe { std::slice::from_raw_parts_mut(dst, len) };
                                for byte in range.iter_mut() {
                                    unsafe { std::ptr::write_volatile(byte, mark) };
                                }
                                std::hint::spin_loop();
                                let other = range.iter().filter(|&&v| v != mark).count() as u64;
                                interleaved.fetch_add(other, Ordering::Relaxed);
                            });
                        }
                    }
                });
            }
        });
        assert_eq!(interleaved.load(Ordering::Relaxed), 0);
        drop(memory);
    }
}
