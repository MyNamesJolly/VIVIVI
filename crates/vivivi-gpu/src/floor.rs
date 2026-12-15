//! A priority floor for the holders of three of the layer's locks: the table of the streamed
//! geometry's pieces (`crate::pieces`), the texture registry's lock (`crate::texevents`) and
//! the mip handles' (`crate::mips`).
//!
//! The title's streaming threads (priorities down to idle) and the layer's storage workers
//! (normal priority) take those locks for every piece and every texture event. On a processor
//! the frame's threads keep full they lose it while they hold one, and whoever needs the lock
//! next waits for a thread that is not running: the recording threads at their draws, the
//! submitting thread at its sends. In a drive of the user's (12 December, s12) the pieces'
//! table was held for a millisecond or more 2,197 times in four minutes, up to 32 ms, most of
//! it with little work under the lock, and 8 of the 14 longest mip sends were a wait of 15 to
//! 27 ms for the registry's or the handles' lock with 1 to 13 uploads to send.
//!
//! So a thread below highest priority is raised to it from before it asks for one of these
//! locks until it has let it go. The same drive with the floors (s13): 15 such holds, none
//! over 7 ms, the waits gone from the sends' longest; frames over 40 ms 34 in 1,000 against
//! 72, 1% low 19.1 against 17.0 fps (one drive each). About 660 raises a frame for the pieces
//! on those threads. A thread at highest or above pays one thread-local load.
//!
//! On unless `VIVIVI_PIECES_FLOOR=0` (the pieces' table) or `VIVIVI_LOCK_FLOOR=0` (the two
//! texture locks).
//!
//! `VIVIVI_FLOOR_ONCE=1` (14 December; off unless set): one raise for a whole call into the
//! layer ([`call`], at the pieces' and the texture events' entry points) instead of one for each
//! hold of a lock in it; holds inside it cost a thread-local add. The user's city drive (s26,
//! sampled): the title's streaming loop thread (the one that plans a texture batch a pass) spent
//! about a fifth of its samples in these raises and the lowerings after them (a lowered thread
//! gives the processor up at once on a full processor), several a piece, and planned two to four
//! batches a second where the boat gets one a frame.

use std::cell::Cell;
use std::sync::OnceLock;

use windows_sys::Win32::System::Threading::{GetCurrentThread, GetThreadPriority, SetThreadPriority};

/// `THREAD_PRIORITY_HIGHEST`.
const FLOOR: i32 = 2;
/// `THREAD_PRIORITY_ERROR_RETURN`.
const UNKNOWN: i32 = 0x7fff_ffff;

fn switch(name: &'static str, what: &'static str) -> bool {
    let on = !std::env::var(name).is_ok_and(|v| matches!(v.trim(), "0" | "off" | "false"));
    tracing::info!(on, "perf: a thread below highest priority is raised to it while it holds {what} ({name})");
    on
}

fn pieces_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| switch("VIVIVI_PIECES_FLOOR", "the streamed geometry's table"))
}

fn locks_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| switch("VIVIVI_LOCK_FLOOR", "the texture registry's or the mip handles' lock"))
}

fn once_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("VIVIVI_FLOOR_ONCE").is_ok_and(|v| v.trim() == "1");
        if on {
            tracing::info!("perf: one priority raise for a whole call into the layer (VIVIVI_FLOOR_ONCE)");
        }
        on
    })
}

thread_local! {
    /// Raises alive on this thread ([`VIVIVI_FLOOR_ONCE`](once_on)): one inside another costs
    /// nothing but this count.
    static DEPTH: Cell<u32> = const { Cell::new(0) };
    /// 0: not looked at yet; 1: at the floor or above when first looked at (never raised);
    /// 2: below it then (its priority is read again at every raise).
    static KIND: Cell<u8> = const { Cell::new(0) };
    /// A thread pinned below the floor ([`pin`]): the priority it goes back to, known without
    /// asking the host (UNKNOWN: asked at every raise).
    static BASE: Cell<i32> = const { Cell::new(UNKNOWN) };
}

/// What a raise gives: the thread goes back to its priority when it drops (and, with
/// `VIVIVI_FLOOR_ONCE`, whether it counts in [`DEPTH`]).
pub struct Raised(Option<i32>, bool);

/// For a holder of the pieces' table: declare it before the lock's guard, so that it drops
/// after it.
pub(crate) fn pieces() -> Raised {
    raise_if(pieces_on())
}

/// For a holder of the texture registry's or the mip handles' lock; as [`pieces`].
pub(crate) fn locks() -> Raised {
    raise_if(locks_on())
}

/// For a whole call into the layer that takes these locks (`VIVIVI_FLOOR_ONCE=1`; nothing
/// otherwise): the holds inside it find the thread raised. Also at the title hooks that reach
/// several of them in one call (the view writers, the pager's map hand-outs and releases), so
/// that such a call pays one raise, not one per hold.
pub fn call() -> Raised {
    if !once_on() {
        return Raised(None, false);
    }
    raise_if(pieces_on() || locks_on())
}

/// The calling thread is at the floor at least until the guard drops. A raise inside another
/// finds the thread at the floor and does nothing, so the outer one alone lowers it.
fn raise_if(on: bool) -> Raised {
    if !on {
        return Raised(None, false);
    }
    if once_on() {
        let depth = DEPTH.get();
        DEPTH.set(depth + 1);
        if depth > 0 {
            return Raised(None, true);
        }
        let Raised(was, _) = raise_now();
        return Raised(was, true);
    }
    raise_now()
}

/// `VIVIVI_STREAM_PRIORITY` (15 December; off unless set): the calling thread (the title's
/// streaming loop thread, `apps/vivivi` `model_times`) goes to `level` for good. At highest every
/// floor on it costs one thread-local load and it is never lowered; below it its raises go back to
/// `level` without asking the host for its priority first. False if the host refused (the thread
/// keeps its priority and its floors as they were).
pub fn pin(level: i32) -> bool {
    // SAFETY: the calling thread's pseudo handle; its own priority only.
    let done = unsafe { SetThreadPriority(GetCurrentThread(), level) } != 0;
    if done {
        if level >= FLOOR {
            KIND.set(1);
            BASE.set(UNKNOWN);
        } else {
            KIND.set(2);
            BASE.set(level);
        }
    }
    done
}

fn raise_now() -> Raised {
    let mut kind = KIND.get();
    // SAFETY (both blocks): the calling thread's pseudo handle; its own priority only.
    if kind == 0 {
        let now = unsafe { GetThreadPriority(GetCurrentThread()) };
        kind = if now != UNKNOWN && now < FLOOR { 2 } else { 1 };
        KIND.set(kind);
    }
    if kind != 2 {
        return Raised(None, false);
    }
    unsafe {
        let base = BASE.get();
        let now = if base != UNKNOWN { base } else { GetThreadPriority(GetCurrentThread()) };
        if now == UNKNOWN || now >= FLOOR || SetThreadPriority(GetCurrentThread(), FLOOR) == 0 {
            return Raised(None, false);
        }
        Raised(Some(now), false)
    }
}

impl Drop for Raised {
    fn drop(&mut self) {
        if self.1 {
            DEPTH.set(DEPTH.get().saturating_sub(1));
        }
        if let Some(was) = self.0 {
            // SAFETY: the calling thread's pseudo handle; back to what it was at the raise.
            unsafe { SetThreadPriority(GetCurrentThread(), was) };
        }
    }
}
