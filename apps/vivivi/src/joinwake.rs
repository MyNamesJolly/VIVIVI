//! `VIVIVI_JOIN_WAKE=report|1` (off unless set): when the title's main
//! thread enters a task-graph join (`taskgraph_wait_and_reset`,
//! title+0x5098940) with the graph not done, the job workers asleep while
//! work sits queued in pools 0 and 1 are woken by the title's own wake loop
//! (`job_pool_wake_workers`, title+0x4DA4240), instead of waiting for
//! whatever next signals them.
//!
//! Why: the title's wake rule (`job_wake`, title+0x4DA4200) asks for
//! `ceil(weight / 16)` workers and counts every worker whose busy flag is
//! set, and the flag is set when the worker is signalled, before its thread
//! runs. A signalled worker that has not run yet stands for queued work
//! while others sleep, and nothing looks again while the main thread waits.
//!
//! - `report`: nothing is woken; a line every 5 s counts the joins, how many
//!   had work queued while a worker slept, the workers found asleep, how
//!   many `1` would ask for, and how long the main thread waited in joins.
//! - `1`: at such a join, each of pools 0 and 1 asks the wake loop for
//!   `min(busy + queued, workers)` workers (it signals that many minus the
//!   busy ones), and the line also counts the busy flags raised.
//!
//! No job runs that would not and no order changes: only when the same
//! workers wake. Every byte used is compared first with the table's
//! (`vivivi_game::hooks::JoinWake`); anything else and nothing is placed.
//!
//! Ported from jaxe (`crates/jaxe-hle/src/joinwake.rs`, the same title
//! build; jaxe says it came from another fork of the same layer, which
//! measured the joins). One change: jaxe times the join with an entry hook
//! at the join's end (+0x5098990). That place is inside the function's
//! frame, where the hook's thunk would call our routine with the stack
//! eight bytes off its 16-byte alignment, and a branch lands on it. Here
//! the join's call of its wait (+0x5098988) calls ours, which times the
//! wait the title makes there and makes it the same way. jaxe's `all` mode
//! is not carried.

use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize};
use std::time::{Duration, Instant};

use vivivi_loader::callhook::{self, Regs};

/// Off, `report`, `1`.
static MODE: AtomicU32 = AtomicU32::new(0);
const REPORT: u32 = 1;
const WAKE: u32 = 2;

/// The title's places, in the mapped image (set once at install).
static POOLS: AtomicUsize = AtomicUsize::new(0);
static POOL_STRIDE: AtomicUsize = AtomicUsize::new(0);
static WAKE_AT: AtomicUsize = AtomicUsize::new(0);
static WAIT_AT: AtomicUsize = AtomicUsize::new(0);
/// The return address of the join's call of its wait, the place the wait
/// spin's counters name the join's waits by.
static JOIN_RETURN: AtomicUsize = AtomicUsize::new(0);
static MAIN_RETURN: AtomicUsize = AtomicUsize::new(0);
static COUNT_AT: AtomicUsize = AtomicUsize::new(0);
static NODES_AT: AtomicUsize = AtomicUsize::new(0);
/// The main thread's id, once its world join has been seen (0 before).
static MAIN_TID: AtomicU32 = AtomicU32::new(0);

/// How often the counters are printed.
const REPORT_EVERY: Duration = Duration::from_secs(5);
/// Join waits longer than this are counted apart.
const LONG_WAIT_US: u64 = 12_000;

/// The counters, since the start (indexes into [`COUNTS`]).
const ENTERED: usize = 0;
const JOINS: usize = 1;
const QUEUED_ASLEEP: usize = 2;
const ASLEEP: usize = 3;
const ASKED: usize = 4;
const WAKE_CALLS: usize = 5;
const RAISED: usize = 6;
const WAITS: usize = 7;
const WAIT_US: usize = 8;
const LONG_WAITS: usize = 9;
/// Joins entered on every thread; main-thread joins with the graph not
/// done; of them, those with work queued in a pool while one of its workers
/// slept; workers found asleep in pools 0 and 1 at those joins; workers
/// asked for beyond the busy ones (in `report`, what `1` would ask); wake
/// calls; busy flags raised across the wake calls; the main thread's join
/// waits, their microseconds, and those over [`LONG_WAIT_US`].
static COUNTS: [AtomicU64; 10] = [const { AtomicU64::new(0) }; 10];

fn count(which: usize, n: u64) {
    COUNTS[which].fetch_add(n, Relaxed);
}

fn thread_id() -> u32 {
    // SAFETY: a plain query.
    unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() }
}

/// Pool `i`: its workers, their busy flags set, and the jobs queued in all
/// its levels; `None` while it is not made or does not look as the title
/// makes it.
fn pool(i: usize) -> Option<(u32, u32, u32)> {
    let p = POOLS.load(Relaxed) + i * POOL_STRIDE.load(Relaxed);
    // SAFETY: the pools are objects in the image's data (the layout's code
    // compared at install). `job_pool_create` writes the pool's number,
    // worker count and highest level first, then stores each array's
    // pointer once the array is allocated (the queues' after they are set
    // up); neither is freed. A worker's flag read before the pool sets it
    // is bounded by `min(1)`.
    unsafe {
        let workers = (p as *const usize).read_volatile();
        let queues = ((p + 8) as *const usize).read_volatile();
        let number = ((p + 0x10) as *const u32).read_volatile();
        let n = ((p + 0x14) as *const u32).read_volatile();
        let levels = ((p + 0x18) as *const i32).read_volatile();
        if workers == 0 || queues == 0 || number as usize != i || !(1..=64).contains(&n) || !(0..16).contains(&levels) {
            return None;
        }
        let busy = busy_flags(workers, n);
        let queued = (0..=levels as usize)
            .map(|level| {
                let q = queues + level * 0x6008;
                let (push, pop) = ((q as *const u32).read_volatile(), ((q + 4) as *const u32).read_volatile());
                push.wrapping_sub(pop)
            })
            // A cursor read in the middle of a move (the ring holds 2048).
            .filter(|&d| d <= 2048)
            .sum();
        Some((n, busy, queued))
    }
}

/// The busy flags set among the `n` workers at `workers`.
///
/// # Safety
/// `workers` is a pool's worker array of `n` entries.
unsafe fn busy_flags(workers: usize, n: u32) -> u32 {
    // SAFETY: the caller's array; +0x10 of each 0x40-byte worker is its flag.
    (0..n as usize).map(|k| unsafe { ((workers + k * 0x40 + 0x10) as *const u32).read_volatile() }.min(1)).sum()
}

/// At the join's entry (the title's registers, all kept): on the main
/// thread, with the graph not done, looks at pools 0 and 1 and, in `1`,
/// asks the wake loop for the workers the queued work wants.
unsafe extern "C" fn entered(regs: *mut Regs) {
    // SAFETY: `callhook`'s saved registers.
    let (graph, ret) = unsafe { ((*regs).rcx as usize, (*regs).ret as usize) };
    count(ENTERED, 1);
    if graph == 0 {
        return;
    }
    let tid = thread_id();
    match MAIN_TID.load(Relaxed) {
        0 => {
            if ret != MAIN_RETURN.load(Relaxed) {
                return;
            }
            if MAIN_TID.compare_exchange(0, tid, Relaxed, Relaxed).is_ok() {
                tracing::info!("join wake: the main thread is thread {tid} (its world join seen)");
            } else if MAIN_TID.load(Relaxed) != tid {
                return;
            }
        }
        main if main != tid => return,
        _ => {}
    }
    // SAFETY: the graph the title is about to read the count of; the node
    // count lies in the same object (it is 0xC2 bytes or more: the join
    // writes its +0xC1).
    let (pending, nodes) = unsafe {
        (
            ((graph + COUNT_AT.load(Relaxed)) as *const u32).read_volatile(),
            ((graph + NODES_AT.load(Relaxed)) as *const u32).read_volatile(),
        )
    };
    if pending == 0 || nodes == 0 {
        return;
    }
    count(JOINS, 1);
    let wake = MODE.load(Relaxed) == WAKE;
    let mut queued_asleep = false;
    for i in 0..2 {
        let Some((n, busy, queued)) = pool(i) else { continue };
        count(ASLEEP, u64::from(n - busy));
        if queued > 0 && busy < n {
            queued_asleep = true;
        }
        let ask = (busy + queued).min(n);
        if ask <= busy {
            continue;
        }
        count(ASKED, u64::from(ask - busy));
        if !wake {
            continue;
        }
        let p = POOLS.load(Relaxed) + i * POOL_STRIDE.load(Relaxed);
        type Wake = unsafe extern "system" fn(usize, u32);
        // SAFETY: the wake loop, compared whole at install, on a pool just
        // read as made; the title calls it from its workers at any time.
        unsafe {
            let wake_workers: Wake = std::mem::transmute::<usize, Wake>(WAKE_AT.load(Relaxed));
            wake_workers(p, ask);
        }
        count(WAKE_CALLS, 1);
        // SAFETY: the pool's worker array, as read above.
        let after = unsafe { busy_flags((p as *const usize).read_volatile(), n) };
        count(RAISED, u64::from(after.saturating_sub(busy)));
    }
    if queued_asleep {
        count(QUEUED_ASLEEP, 1);
    }
}

/// In place of the join's call of `wait_infinite(event)`: the same wait,
/// through the title's own function (so `VIVIVI_WAIT_SPIN_US` spins it as
/// before, and its counters name it by the join's call, not by this code),
/// timed on the main thread.
extern "system" fn join_waited(event: usize) -> u32 {
    // SAFETY: the title's `wait_infinite`, compared at install; it takes the
    // event the join passes.
    let wait: extern "system" fn(usize) -> u32 = unsafe { std::mem::transmute(WAIT_AT.load(Relaxed)) };
    let wait = || vivivi_hle::modules::waits::wait_for_title(JOIN_RETURN.load(Relaxed), || wait(event));
    let main = MAIN_TID.load(Relaxed);
    if main == 0 || main != thread_id() {
        return wait();
    }
    let start = Instant::now();
    let result = wait();
    let us = start.elapsed().as_micros() as u64;
    count(WAITS, 1);
    count(WAIT_US, us);
    if us >= LONG_WAIT_US {
        count(LONG_WAITS, 1);
    }
    result
}

/// Places the join's hooks for `VIVIVI_JOIN_WAKE`, if it is set and the
/// build is one the table has them for, with every byte as the table says.
/// Call before the title runs.
pub fn install(blake3_hex: &str, base: usize) {
    let mode = match std::env::var("VIVIVI_JOIN_WAKE").ok().as_deref().map(str::trim) {
        None | Some("" | "0" | "off") => return,
        Some("report") => REPORT,
        Some("1" | "on") => WAKE,
        Some(other) => {
            tracing::warn!("join wake (VIVIVI_JOIN_WAKE={other}): not report or 1; nothing placed");
            return;
        }
    };
    let refused = |why: String| tracing::warn!("join wake (VIVIVI_JOIN_WAKE): refused: {why}; nothing placed");
    let Some(j) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.join_wake.as_ref()) else {
        return refused("no table for this build".into());
    };
    let call = &j.join_wait.bytes[..];
    let checks: [(&str, usize, &[u8]); 5] = [
        ("the pool maker", j.create_pool, j.create_pool_bytes),
        ("the queue-empty test", j.queue_empty, j.queue_empty_bytes),
        ("the wake loop", j.wake, j.wake_bytes),
        ("the event wait", j.wait_infinite, j.wait_infinite_bytes),
        ("the join's wait call", j.join_wait.rva, call),
    ];
    for (what, at, want) in checks {
        // SAFETY: the table is for this exact image (its hash), mapped at
        // `base`; a read of its code.
        let found = unsafe { std::slice::from_raw_parts((base + at) as *const u8, want.len()) };
        if found != want {
            return refused(format!("{what} at title+{at:#x} is {found:02x?}, not the table's bytes"));
        }
    }
    POOLS.store(base + j.pools, Relaxed);
    POOL_STRIDE.store(j.pool_stride, Relaxed);
    WAKE_AT.store(base + j.wake, Relaxed);
    WAIT_AT.store(base + j.wait_infinite, Relaxed);
    JOIN_RETURN.store(base + j.join_wait.rva + j.join_wait.bytes.len(), Relaxed);
    MAIN_RETURN.store(base + j.main_join_return, Relaxed);
    COUNT_AT.store(j.count_at, Relaxed);
    NODES_AT.store(j.nodes_at, Relaxed);
    MODE.store(mode, Relaxed);
    let f = &j.join;
    // SAFETY: the table is for this exact image, mapped at `base`, and no
    // title code runs yet; `hook_entry` compares the prologue, which is
    // whole instructions with no relative operand, at the function's entry
    // (where the thunk keeps the stack's alignment), and no branch enters
    // it but at its start.
    if let Err(e) = unsafe { callhook::hook_entry(base + f.rva, f.entry, entered) } {
        MODE.store(0, Relaxed);
        return refused(format!("the join's entry at title+{:#x} not hooked ({e})", f.rva));
    }
    // SAFETY: a direct call of this exact image, compared above; the hook
    // takes what `wait_infinite` takes and returns what it returns, and the
    // join reads nothing of the call's but the registers a call keeps; no
    // title code runs yet.
    let timed = unsafe { vivivi_loader::call_site(base + j.join_wait.rva, &j.join_wait.bytes, join_waited as *const () as usize) };
    if let Err(e) = &timed {
        tracing::warn!("join wake: the join's wait at title+{:#x} not timed ({e}); join waits not counted", j.join_wait.rva);
    }
    tracing::info!(
        "join wake (VIVIVI_JOIN_WAKE={}): placed at the title's task-graph join (title+{:#x}); a line every 5 s",
        if mode == WAKE { "1" } else { "report" },
        f.rva
    );
    let spawned = std::thread::Builder::new().name("vivivi-join-wake".into()).spawn(move || {
        let mut before = [0u64; 10];
        loop {
            std::thread::sleep(REPORT_EVERY);
            let now: [u64; 10] = std::array::from_fn(|i| COUNTS[i].load(Relaxed));
            let d: [u64; 10] = std::array::from_fn(|i| now[i].wrapping_sub(before[i]));
            before = now;
            let woken = if mode == WAKE {
                format!("asked {} beyond the busy ones in {} wake calls, busy flags raised {}", d[ASKED], d[WAKE_CALLS], d[RAISED])
            } else {
                format!("1 would ask {} beyond the busy ones", d[ASKED])
            };
            let main = match MAIN_TID.load(Relaxed) {
                0 => " (the main thread's world join not seen yet)".to_owned(),
                tid => format!(" (main thread {tid})"),
            };
            tracing::info!(
                "join wake: last {} s, joins entered {} (all threads); main-thread joins with the graph not done {}, \
                 work queued while a worker slept in {}; workers found asleep {}; {woken}; main-thread join waits {}, \
                 mean {:.2} ms, over 12 ms {}{main}",
                REPORT_EVERY.as_secs(),
                d[ENTERED],
                d[JOINS],
                d[QUEUED_ASLEEP],
                d[ASLEEP],
                d[WAITS],
                if d[WAITS] > 0 { d[WAIT_US] as f64 / d[WAITS] as f64 / 1000.0 } else { 0.0 },
                d[LONG_WAITS],
            );
        }
    });
    if let Err(e) = spawned {
        tracing::warn!("join wake: the counters' thread did not start ({e}): no lines");
    }
}
