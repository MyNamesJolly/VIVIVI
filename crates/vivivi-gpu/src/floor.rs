//! A priority floor for the holders of three of the layer's locks: the table of the streamed
//! geometry's pieces (`crate::pieces`), the texture registry's lock (`crate::texevents`) and
//! the mip handles' (`crate::mips`), plus D3D12MA texture placement (`d3d12ma/shim.cpp`).
//!
//! `VIVIVI_FLOOR_ONCE=1`: one raise for a whole call into the layer ([`call`]) instead of one
//! per lock hold; nested holds cost a thread-local counter increment.
//!
//! `VIVIVI_FLOOR_BASE_CACHE` (default ON when `VIVIVI_FLOOR_ONCE=1`, `=0` off): caches the
//! thread's base priority for 64 raises instead of calling `GetThreadPriority` on every raise.
//!
//! `VIVIVI_FLOOR_LINGER_US` (default 150 µs when `VIVIVI_FLOOR_ONCE=1`, `=0` off): keeps a
//! raised thread at `THREAD_PRIORITY_HIGHEST` across back-to-back calls so a burst pays one
//! raise and one lowering instead of thousands of `SetThreadPriority` kernel transitions and
//! immediate preemptions. A watcher thread lowers threads idle for `> linger_us`, and
//! `VIVIVI_FLOOR_LINGER_MAX_US` (default 4000 µs) bounds any continuous burst.

use std::cell::Cell;
use std::sync::atomic::{AtomicI32, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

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

#[derive(Clone, Copy, Debug)]
struct Policy {
    once: bool,
    cache: bool,
    linger: u64,
    most: u64,
    period_us: u64,
}

impl Policy {
    fn new(once: bool, cache: bool, linger_us: u64, most_us: u64) -> Policy {
        let f = qpf();
        Policy {
            once: once || cache || linger_us > 0,
            cache,
            linger: linger_us * f / 1_000_000,
            most: most_us * f / 1_000_000,
            period_us: (linger_us / 2).max(250),
        }
    }
}

fn policy() -> &'static Policy {
    static P: OnceLock<Policy> = OnceLock::new();
    P.get_or_init(|| {
        let once = !std::env::var("VIVIVI_FLOOR_ONCE")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"));
        let cache = match std::env::var("VIVIVI_FLOOR_BASE_CACHE").ok().as_deref().map(str::trim) {
            Some("0" | "off" | "false") => false,
            Some("1" | "on" | "true") => true,
            _ => once,
        };
        let us = |name: &str| std::env::var(name).ok().and_then(|v| v.trim().parse::<u64>().ok());
        let linger_us = match us("VIVIVI_FLOOR_LINGER_US") {
            Some(v) => v.min(100_000),
            None => if once { 150 } else { 0 },
        };
        let most_us = us("VIVIVI_FLOOR_LINGER_MAX_US")
            .unwrap_or(4_000)
            .clamp(linger_us.max(1), 1_000_000);
        let p = Policy::new(once, cache, linger_us, most_us);
        if p.once {
            tracing::info!(
                cache = p.cache,
                linger_us,
                most_us,
                "perf: priority floor policy (VIVIVI_FLOOR_ONCE / VIVIVI_FLOOR_LINGER_US / VIVIVI_FLOOR_BASE_CACHE)"
            );
        }
        p
    })
}

fn qpf() -> u64 {
    static F: OnceLock<u64> = OnceLock::new();
    *F.get_or_init(|| {
        let mut f = 0i64;
        // SAFETY: writes the frequency.
        unsafe { windows_sys::Win32::System::Performance::QueryPerformanceFrequency(&mut f) };
        f.max(1) as u64
    })
}

#[inline(always)]
fn qpc() -> u64 {
    let mut t = 0i64;
    // SAFETY: writes the counter.
    unsafe { windows_sys::Win32::System::Performance::QueryPerformanceCounter(&mut t) };
    t as u64
}

thread_local! {
    /// Raises alive on this thread: one inside another costs nothing but this count.
    static DEPTH: Cell<u32> = const { Cell::new(0) };
    /// 0: not looked at yet; 1: at the floor or above when first looked at (never raised);
    /// 2: below it then.
    static KIND: Cell<u8> = const { Cell::new(0) };
    /// A thread pinned below the floor ([`pin`]): the priority it goes back to.
    static BASE: Cell<i32> = const { Cell::new(UNKNOWN) };
    /// Cached base priority and raises since last read (`Policy::cache`).
    static CACHED: Cell<(i32, u32)> = const { Cell::new((UNKNOWN, 0)) };
    /// Lingering floor slot for this thread (`Policy::linger`).
    static SLOT: Cell<Option<&'static Slot>> = const { Cell::new(None) };
}

/// What a raise gives: the thread goes back to its priority (or enters idle
/// linger) when it drops.
pub struct Raised {
    was: Option<i32>,
    counted: bool,
    linger: Option<&'static Policy>,
}

impl Raised {
    const NONE: Raised = Raised { was: None, counted: false, linger: None };
}

/// For a holder of the pieces' table: declare it before the lock's guard, so that it drops
/// after it.
pub(crate) fn pieces() -> Raised {
    raise_if(policy(), pieces_on())
}

/// For a holder of the texture registry's or the mip handles' lock; as [`pieces`].
pub(crate) fn locks() -> Raised {
    raise_if(policy(), locks_on())
}

/// For a whole call into the layer that takes these locks (`VIVIVI_FLOOR_ONCE=1`; nothing
/// otherwise): the holds inside it find the thread raised.
pub fn call() -> Raised {
    let p = policy();
    if !p.once {
        return Raised::NONE;
    }
    raise_if(p, pieces_on() || locks_on())
}

/// FFI entry for `d3d12ma/shim.cpp` (`struct Floor`): participates in the
/// same once/linger floor as Rust callers instead of issuing raw
/// `GetThreadPriority`/`SetThreadPriority` syscalls per texture placement.
///
/// Returned token encoding:
/// - `0`: no-op (already at/above floor or nested inside `DEPTH > 0`)
/// - `1`: counted nested (`DEPTH` only)
/// - `2`: counted + linger
/// - `0x10000 | (was as i16 as u16 as u32)` (+ `0x20000` if counted): restore `was` on leave
#[unsafe(no_mangle)]
pub extern "C" fn vivivi_floor_tex_enter() -> u32 {
    let p = policy();
    let r = raise_if(p, true);
    let token = if let Some(was) = r.was {
        let base = 0x1_0000u32 | ((was as i16) as u16 as u32);
        if r.counted { base | 0x2_0000 } else { base }
    } else if r.linger.is_some() {
        2
    } else if r.counted {
        1
    } else {
        0
    };
    // Prevent Drop; `vivivi_floor_tex_leave` performs the matching drop.
    std::mem::forget(r);
    token
}

/// FFI exit paired with [`vivivi_floor_tex_enter`].
#[unsafe(no_mangle)]
pub extern "C" fn vivivi_floor_tex_leave(token: u32) {
    if token == 0 {
        return;
    }
    if token == 1 {
        let depth = DEPTH.get().saturating_sub(1);
        DEPTH.set(depth);
        return;
    }
    if token == 2 {
        let depth = DEPTH.get().saturating_sub(1);
        DEPTH.set(depth);
        if depth == 0 {
            linger_leave(policy());
        }
        return;
    }
    if token & 0x2_0000 != 0 {
        let depth = DEPTH.get().saturating_sub(1);
        DEPTH.set(depth);
    }
    if token & 0x1_0000 != 0 {
        let was = (token as u16 as i16) as i32;
        // SAFETY: the calling thread's pseudo handle; restoring prior priority.
        unsafe { SetThreadPriority(GetCurrentThread(), was) };
    }
}

fn raise_if(p: &'static Policy, on: bool) -> Raised {
    if !on {
        return Raised::NONE;
    }
    if p.once {
        let depth = DEPTH.get();
        DEPTH.set(depth + 1);
        if depth > 0 {
            return Raised { counted: true, ..Raised::NONE };
        }
        if p.linger > 0 {
            let linger = linger_enter(p).then_some(p);
            return Raised { counted: true, linger, ..Raised::NONE };
        }
        // Without linger: raise below-normal background threads only to NORMAL (0)
        // so streaming bursts never preempt HIGHEST (+2) render workers.
        if kind() == 2 {
            let base = base_now(p);
            if base != UNKNOWN && base < 0 {
                // SAFETY: calling thread's pseudo handle.
                let was = (unsafe { SetThreadPriority(GetCurrentThread(), 0) } != 0).then_some(base);
                return Raised { was, counted: true, ..Raised::NONE };
            }
        }
        return Raised { was: raise_now(p), counted: true, ..Raised::NONE };
    }
    Raised { was: raise_now(p), ..Raised::NONE }
}

#[inline]
fn kind() -> u8 {
    let k = KIND.get();
    if k != 0 {
        return k;
    }
    // SAFETY: the calling thread's pseudo handle; its own priority only.
    let now = unsafe { GetThreadPriority(GetCurrentThread()) };
    let k = if now != UNKNOWN && now < FLOOR { 2 } else { 1 };
    KIND.set(k);
    k
}

fn base_now(p: &Policy) -> i32 {
    let b = BASE.get();
    if b != UNKNOWN {
        return b;
    }
    if p.cache {
        let (v, n) = CACHED.get();
        if v != UNKNOWN && n % 64 != 0 {
            CACHED.set((v, n + 1));
            return v;
        }
        // SAFETY: the calling thread's pseudo handle.
        let v = unsafe { GetThreadPriority(GetCurrentThread()) };
        CACHED.set((v, 1));
        return v;
    }
    // SAFETY: the calling thread's pseudo handle.
    unsafe { GetThreadPriority(GetCurrentThread()) }
}

/// `VIVIVI_STREAM_PRIORITY` (15 December; off unless set): pins the calling thread to `level`.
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

fn raise_now(p: &Policy) -> Option<i32> {
    if kind() != 2 {
        return None;
    }
    let now = base_now(p);
    // SAFETY: the calling thread's pseudo handle; its own priority only.
    if now == UNKNOWN || now >= FLOOR || unsafe { SetThreadPriority(GetCurrentThread(), FLOOR) } == 0 {
        return None;
    }
    Some(now)
}

impl Drop for Raised {
    #[inline]
    fn drop(&mut self) {
        if self.counted {
            let depth = DEPTH.get().saturating_sub(1);
            DEPTH.set(depth);
            if depth == 0
                && let Some(p) = self.linger
            {
                linger_leave(p);
            }
        }
        if let Some(was) = self.was {
            // SAFETY: the calling thread's pseudo handle; back to what it was at the raise.
            unsafe { SetThreadPriority(GetCurrentThread(), was) };
        }
    }
}

// ---- the lingering floor (`VIVIVI_FLOOR_LINGER_US`)

const LOW: u8 = 0;
const BUSY: u8 = 1;
const IDLE: u8 = 2;
const LOWERING: u8 = 3;

#[repr(align(64))]
struct Slot {
    state: AtomicU8,
    since: AtomicU64,
    raised_at: AtomicU64,
    base: AtomicI32,
    handle: usize,
}

static SLOTS: Mutex<Vec<&'static Slot>> = Mutex::new(Vec::new());
static SLOTS_LEN: AtomicUsize = AtomicUsize::new(0);
static RAISED: AtomicU32 = AtomicU32::new(0);
static WATCHER: OnceLock<std::thread::Thread> = OnceLock::new();

fn slot(p: &'static Policy) -> Option<&'static Slot> {
    if let Some(s) = SLOT.get() {
        return Some(s);
    }
    use windows_sys::Win32::Foundation::DuplicateHandle;
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, THREAD_QUERY_LIMITED_INFORMATION, THREAD_SET_INFORMATION,
    };
    let mut handle = std::ptr::null_mut();
    // SAFETY: a handle of the calling thread for this process, kept for the run.
    let ok = unsafe {
        DuplicateHandle(
            GetCurrentProcess(),
            GetCurrentThread(),
            GetCurrentProcess(),
            &mut handle,
            THREAD_SET_INFORMATION | THREAD_QUERY_LIMITED_INFORMATION,
            0,
            0,
        )
    } != 0;
    if !ok {
        return None;
    }
    let s: &'static Slot = Box::leak(Box::new(Slot {
        state: AtomicU8::new(LOW),
        since: AtomicU64::new(0),
        raised_at: AtomicU64::new(0),
        base: AtomicI32::new(UNKNOWN),
        handle: handle as usize,
    }));
    {
        let mut slots = SLOTS.lock().unwrap_or_else(|e| e.into_inner());
        slots.push(s);
        SLOTS_LEN.store(slots.len(), Ordering::Release);
    }
    SLOT.set(Some(s));
    start_watcher(p);
    Some(s)
}

fn linger_enter(p: &'static Policy) -> bool {
    if kind() != 2 {
        return false;
    }
    let Some(s) = slot(p) else { return false };
    loop {
        match s.state.compare_exchange(IDLE, BUSY, Ordering::Acquire, Ordering::Relaxed) {
            Ok(_) | Err(BUSY) => return true,
            Err(LOWERING) => std::hint::spin_loop(),
            Err(_) => break,
        }
    }
    let base = base_now(p);
    // Below-normal background threads (`dstorage`, `mip textures ahead`, `vivivi-reaper`)
    // linger at NORMAL (0) instead of HIGHEST (+2): eliminates per-call `SetThreadPriority`
    // storms without ever preempting HIGHEST (+2) render workers on 6C/12T CPUs.
    let target = if base < 0 { 0 } else { FLOOR };
    // SAFETY: calling thread's pseudo handle.
    if base == UNKNOWN || base >= target || unsafe { SetThreadPriority(GetCurrentThread(), target) } == 0 {
        return false;
    }
    s.base.store(base, Ordering::Relaxed);
    s.raised_at.store(qpc(), Ordering::Relaxed);
    s.state.store(BUSY, Ordering::Release);
    if RAISED.fetch_add(1, Ordering::AcqRel) == 0
        && let Some(w) = WATCHER.get()
    {
        w.unpark();
    }
    true
}

fn linger_leave(p: &Policy) {
    let Some(s) = SLOT.get() else { return };
    if s.state.load(Ordering::Relaxed) != BUSY {
        return;
    }
    let now = qpc();
    if now.saturating_sub(s.raised_at.load(Ordering::Relaxed)) > p.most {
        // SAFETY: calling thread's pseudo handle.
        unsafe { SetThreadPriority(GetCurrentThread(), s.base.load(Ordering::Relaxed)) };
        s.state.store(LOW, Ordering::Release);
        RAISED.fetch_sub(1, Ordering::AcqRel);
        return;
    }
    s.since.store(now, Ordering::Relaxed);
    s.state.store(IDLE, Ordering::Release);
}

fn start_watcher(p: &'static Policy) {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        let made = std::thread::Builder::new()
            .name("vivivi-floor-watch".to_owned())
            .spawn(move || watch(p));
        match made {
            Ok(h) => {
                let _ = WATCHER.set(h.thread().clone());
            }
            Err(e) => tracing::warn!(
                error = %e,
                "floor: no watcher thread; lingering threads lower themselves at their next call's end"
            ),
        }
    });
}

fn watch(p: &'static Policy) {
    use windows_sys::Win32::System::Threading::{
        CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateWaitableTimerExW, INFINITE, SetWaitableTimer,
        THREAD_PRIORITY_TIME_CRITICAL, WaitForSingleObject,
    };
    // SAFETY: this thread's own priority; a timer of its own.
    let timer = unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
        CreateWaitableTimerExW(
            std::ptr::null(),
            std::ptr::null(),
            CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
            0x001F_0003,
        )
    };
    let period_100ns = (p.period_us * 10) as i64;
    let mut seen: Vec<&'static Slot> = Vec::new();
    loop {
        if RAISED.load(Ordering::Acquire) == 0 {
            std::thread::park_timeout(std::time::Duration::from_millis(100));
            continue;
        }
        if timer.is_null() {
            std::thread::sleep(std::time::Duration::from_micros(p.period_us));
        } else {
            let due = -period_100ns;
            // SAFETY: the timer made above; a relative due time, no routine.
            unsafe {
                SetWaitableTimer(timer, &due, 0, None, std::ptr::null(), 0);
                WaitForSingleObject(timer, INFINITE);
            }
        }
        if SLOTS_LEN.load(Ordering::Acquire) != seen.len() {
            let slots = SLOTS.lock().unwrap_or_else(|e| e.into_inner());
            seen.clone_from(&slots);
        }
        let now = qpc();
        for s in &seen {
            if s.state.load(Ordering::Acquire) != IDLE
                || now.saturating_sub(s.since.load(Ordering::Relaxed)) <= p.linger
            {
                continue;
            }
            if s.state
                .compare_exchange(IDLE, LOWERING, Ordering::Acquire, Ordering::Relaxed)
                .is_err()
            {
                continue;
            }
            // SAFETY: the lingering thread's handle, kept for the run; IDLE was claimed so it is
            // outside any floor call.
            unsafe { SetThreadPriority(s.handle as _, s.base.load(Ordering::Relaxed)) };
            s.state.store(LOW, Ordering::Release);
            RAISED.fetch_sub(1, Ordering::AcqRel);
        }
    }
}
