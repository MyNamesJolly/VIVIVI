//! The title's render phases as they run in a frame, and the order its
//! recording workers take them in.
//!
//! The title's render thread walks the frame's phases in a fixed order. A
//! phase the workers record becomes a task on a ring the workers take from,
//! first in first out; a phase the render thread records itself first waits
//! for every task put so far. A task's place in the tasks' own array is the
//! order its lists are sent in, so the order the workers *record* in is
//! free: nothing of what the card runs follows from it.
//!
//! With eight workers and some twenty tasks in the frame's large group, the
//! frame ends when the longest task ends, and that task (lighting, one job
//! on one worker) is put about twelfth: it starts when a worker frees and
//! then runs on alone while the others stand half idle (board, 7 Dec: head
//! 3.8 ms, queue until lighting is taken 16.1 ms, lighting alone 14.0 ms,
//! tail 3.0 ms).
//!
//! - `VIVIVI_PHASE_TIMES=1`: measures. Every report it says, per frame, when
//!   each phase began and ended, which worker phase ended last and how busy
//!   the other workers were under it.
//! - `VIVIVI_PHASE_ORDER=<number>[,<number>[,<number>]]`: whenever the
//!   render thread puts a task, the tasks of these phases that still wait
//!   on the ring go to its front, in the order named (`1` is lighting, `11`
//!   the scene's water); the rest keep the title's order. Unset: the
//!   title's order.
//!
//! Why three at most, and no "longest first" for all: the title deals a
//! frame's command-buffer chunks to its tasks by their rank among the
//! unfinished ones, and a task that has used its share waits for an earlier
//! task to end (`cmdbuf_chunk_budget_wait`; none in a steady frame, some on
//! entering the world). A task taken ahead of its turn can wait there for
//! tasks nobody took yet. With every worker so waiting the frame never
//! ends: all tasks by length did exactly that one second into the world
//! (11 Dec, twice). With three ahead at most, five workers take the rest in
//! the title's order, so the earliest unfinished task always runs.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// The phase that begins a frame's draws, on the render thread.
pub const BEGIN_OF_DRAWS: u32 = 62;

/// The order asked for the tasks that wait.
/// Maximum number of phases listed in `VIVIVI_PHASE_ORDER`.
const MAX_ORDER: usize = 16;
/// Maximum tasks moved ahead in a single ring scan (with 8 recording workers,
/// leaving >=2 workers in title order guarantees chunk-budget deadlock freedom).
const MAX_AHEAD: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// The title's.
    Title,
    /// These phases' tasks first, in this order (256: none), the rest as
    /// the title put them. Up to 16 phases listed; at most 6 promoted per
    /// ring scan so >=2 of 8 workers always make title-order chunk-budget progress.
    First([u32; MAX_ORDER]),
}

/// What `VIVIVI_PHASE_ORDER` says.
pub fn order() -> Order {
    static ORDER: OnceLock<Order> = OnceLock::new();
    *ORDER.get_or_init(|| {
        let asked = std::env::var("VIVIVI_PHASE_ORDER").unwrap_or_default();
        let order = parse_order(&asked);
        if order == Order::Title && !asked.trim().is_empty() {
            tracing::warn!("VIVIVI_PHASE_ORDER: not one to sixteen phase numbers by commas, the title's order stays");
        }
        if order != Order::Title {
            tracing::info!(
                ?order,
                "render phases: the tasks that wait for a recording worker are put in another order than the title's \
                 (VIVIVI_PHASE_ORDER); the order their lists are sent in stays the title's"
            );
        }
        order
    })
}

/// `VIVIVI_PHASE_ORDER`'s value read: one to sixteen different phase numbers.
fn parse_order(asked: &str) -> Order {
    let mut first = [256u32; MAX_ORDER];
    let mut n = 0;
    for part in asked.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        match part.parse::<u32>() {
            Ok(id) if id < 256 && n < MAX_ORDER && !first.contains(&id) => {
                first[n] = id;
                n += 1;
            }
            _ => return Order::Title,
        }
    }
    if n == 0 { Order::Title } else { Order::First(first) }
}

/// Whether the phases are timed: `VIVIVI_PHASE_TIMES=1`, or another order
/// than the title's (its report says what the order did).
pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("VIVIVI_PHASE_TIMES").is_ok_and(|v| v.trim() == "1") || order() != Order::Title
    })
}

/// Whether the report line is wanted (`VIVIVI_PHASE_TIMES=1`).
fn reported() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("VIVIVI_PHASE_TIMES").is_ok_and(|v| v.trim() == "1"))
}

fn now() -> u64 {
    static FROM: OnceLock<Instant> = OnceLock::new();
    FROM.get_or_init(Instant::now).elapsed().as_nanos() as u64
}

/// One run of a phase.
#[derive(Clone, Copy)]
struct Run {
    frame: u64,
    id: u32,
    thread: u32,
    began: u64,
    ended: u64,
    /// The thread's cycles on the processor over the run.
    cycles: u64,
}

/// The frames' draws begun so far (phase 62 on the render thread).
static FRAME: AtomicU64 = AtomicU64::new(0);
/// The runs since the last report.
static RUNS: Mutex<Vec<Run>> = Mutex::new(Vec::new());
/// Our names for the phases' numbers.
static NAMES: OnceLock<Vec<(u32, &'static str)>> = OnceLock::new();
/// Times the waiting tasks were looked at, times their order was changed,
/// and tasks moved ahead in all, since the last report.
static LOOKS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

/// Waits for command-buffer chunks since the last report: their count and
/// their time in nanoseconds; and the time by the phase that waited.
static WAITS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
static WAITED_BY: [AtomicU64; 256] = [const { AtomicU64::new(0) }; 256];
/// Where the title keeps its chunks' size and count (addresses; 0: not told).
static POOL: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

thread_local! {
    /// The phase this thread records now (256: none).
    static RECORDING: std::cell::Cell<u32> = const { std::cell::Cell::new(256) };
}

/// Tells the report where the title keeps its chunks' size and count.
pub fn set_pool(size_at: usize, count_at: usize) {
    POOL[0].store(size_at as u64, Relaxed);
    POOL[1].store(count_at as u64, Relaxed);
}

/// A wait for command-buffer chunks on this thread took `ns`.
pub fn waited(ns: u64) {
    WAITS[0].fetch_add(1, Relaxed);
    WAITS[1].fetch_add(ns, Relaxed);
    if let Some(by) = WAITED_BY.get(RECORDING.get() as usize) {
        by.fetch_add(ns, Relaxed);
    }
}

/// Gives the report the names of the phases' numbers.
pub fn set_names(names: &[(u32, &'static str)]) {
    let _ = NAMES.set(names.to_vec());
}

fn name(id: u32) -> &'static str {
    NAMES.get().and_then(|n| n.iter().find(|(i, _)| *i == id)).map_or("", |(_, name)| name)
}

fn thread() -> u32 {
    // SAFETY: no preconditions.
    unsafe { windows::Win32::System::Threading::GetCurrentThreadId() }
}

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn QueryThreadCycleTime(thread: isize, cycles: *mut u64) -> i32;
    fn GetCurrentThread() -> isize;
}

/// This thread's cycles on the processor so far (the system counts them at each switch).
fn cycles() -> u64 {
    let mut cycles = 0u64;
    // SAFETY: the pseudo handle of this thread; writes one u64.
    unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut cycles) };
    cycles
}

/// The processor's cycles in a nanosecond: its time-stamp counter against our clock since the
/// first ask.
fn cycles_a_ns() -> f64 {
    static FROM: OnceLock<(u64, u64)> = OnceLock::new();
    // SAFETY: reads the time-stamp counter.
    let tsc = || unsafe { core::arch::x86_64::_rdtsc() };
    let (ns0, tsc0) = *FROM.get_or_init(|| (now(), tsc()));
    let (ns, cycles) = (now().saturating_sub(ns0), tsc().saturating_sub(tsc0));
    if ns < 100_000_000 { 0.0 } else { cycles as f64 / ns as f64 }
}

/// This thread does `name`: for the slow-frame threads file, which lists the title's
/// unnamed threads by what the layer's entry points saw them do.
pub fn thread_role(name: &'static str) {
    crate::slowthreads::role(name);
}

/// A phase begins on this thread: what [`end`] takes.
pub fn begin(id: u32) -> (u64, u64, u64) {
    crate::slowthreads::role(if id == BEGIN_OF_DRAWS { "render (begin of the draws)" } else { "render phase" });
    let frame = if id == BEGIN_OF_DRAWS { FRAME.fetch_add(1, Relaxed) + 1 } else { FRAME.load(Relaxed) };
    RECORDING.set(id);
    if reported() {
        let _ = cycles_a_ns();
        (frame, now(), cycles())
    } else {
        (frame, 0, 0)
    }
}

/// The phase [`begin`] began has ended.
pub fn end(id: u32, (frame, began, cycles_before): (u64, u64, u64)) {
    RECORDING.set(256);
    if reported() {
        let ended = now();
        let mut runs = RUNS.lock().unwrap_or_else(|e| e.into_inner());
        if runs.len() < 1 << 20 {
            runs.push(Run { frame, id, thread: thread(), began, ended, cycles: cycles().saturating_sub(cycles_before) });
        }
    }
}

/// The title's ring of tasks (`vivivi_game::hooks::PhaseRing`), as addresses.
#[derive(Debug, Clone, Copy)]
pub struct Ring {
    pub lock: usize,
    pub lock_fn: usize,
    pub unlock_fn: usize,
    pub entries: usize,
    pub put: usize,
    pub taken: usize,
    pub waiting: usize,
    pub task_id: usize,
}

static RING: OnceLock<Ring> = OnceLock::new();

/// The ring's entries.
const SLOTS: u32 = 128;

/// Tells [`order_waiting`] where the title's ring is.
pub fn set_ring(ring: Ring) {
    let _ = RING.set(ring);
}

/// Computes the new slot permutation in place into `places` (stack-allocated, zero
/// heap allocations). Returns `true` if any entry actually moved.
fn ordered_into(ids: &[u32], order: Order, places: &mut [usize]) -> bool {
    let Order::First(first) = order else { return false };
    let n = ids.len();
    let mut ahead = [usize::MAX; MAX_AHEAD];
    let mut ahead_len = 0usize;
    for &id in &first {
        if id >= 256 || ahead_len >= MAX_AHEAD {
            break;
        }
        if let Some(pos) = ids.iter().position(|&i| i == id) {
            ahead[ahead_len] = pos;
            ahead_len += 1;
        }
    }
    if ahead_len == 0 {
        return false;
    }
    let mut changed = false;
    let mut out = 0usize;
    for &p in &ahead[..ahead_len] {
        if out != p {
            changed = true;
        }
        places[out] = p;
        out += 1;
    }
    for k in 0..n {
        if !ahead[..ahead_len].contains(&k) {
            if out != k {
                changed = true;
            }
            places[out] = k;
            out += 1;
        }
    }
    changed
}

/// On the render thread, as it is about to put a task on the ring: the
/// tasks still waiting there are put in the order asked ([`order`]). Under
/// the ring's own lock, as the workers take; only the pointers that wait
/// change places, and nothing if a null one (a worker's end of turn) waits.
pub fn order_waiting() {
    let order = order();
    let Some(r) = RING.get().filter(|_| order != Order::Title) else { return };
    // SAFETY: the title's lock functions, each taking the lock's address; the ring's words and
    // entries are the title's, in its image, read and written under that lock as its own code does.
    unsafe {
        let lock: extern "system" fn(usize) = std::mem::transmute(r.lock_fn);
        let unlock: extern "system" fn(usize) = std::mem::transmute(r.unlock_fn);
        lock(r.lock);
        let taken = (r.taken as *const u32).read_volatile();
        let waiting = (r.waiting as *const u32).read_volatile();
        LOOKS[0].fetch_add(1, Relaxed);
        if (2..=SLOTS).contains(&waiting) && taken < SLOTS {
            let n = waiting as usize;
            let slot = |k: usize| (r.entries + ((taken as usize + 1 + k) % SLOTS as usize) * 8) as *mut usize;
            let mut tasks = [0usize; SLOTS as usize];
            let mut ids = [0u32; SLOTS as usize];
            let mut all_valid = true;
            for k in 0..n {
                let t = slot(k).read_volatile();
                if t == 0 {
                    all_valid = false;
                    break;
                }
                tasks[k] = t;
                ids[k] = ((t + r.task_id) as *const u32).read_unaligned();
            }
            if all_valid {
                let mut places = [0usize; SLOTS as usize];
                if ordered_into(&ids[..n], order, &mut places[..n]) {
                    let mut moved = 0u64;
                    for k in 0..n {
                        let p = places[k];
                        slot(k).write_volatile(tasks[p]);
                        if p > k {
                            moved += 1;
                        }
                    }
                    LOOKS[1].fetch_add(1, Relaxed);
                    LOOKS[2].fetch_add(moved, Relaxed);
                }
            }
        }
        unlock(r.lock);
    }
}

/// The report (`VIVIVI_PHASE_TIMES=1`): the frames whose draws began and
/// ended since the last one.
pub(crate) fn line(_frames: f64) {
    if !reported() {
        return;
    }
    let newest = FRAME.load(Relaxed);
    let runs: Vec<Run> = {
        let mut all = RUNS.lock().unwrap_or_else(|e| e.into_inner());
        // The frame being recorded stays for the next report.
        let (done, open): (Vec<Run>, Vec<Run>) = all.drain(..).partition(|r| r.frame < newest);
        *all = open;
        done
    };
    let looks = [0, 1, 2].map(|i| LOOKS[i].swap(0, Relaxed));
    let waits = [0, 1].map(|i| WAITS[i].swap(0, Relaxed));
    let waited_by: Vec<u64> = WAITED_BY.iter().map(|w| w.swap(0, Relaxed)).collect();
    // SAFETY: two words of the title's device parameters, in its image; read for the log.
    let pool = [0, 1].map(|i| match POOL[i].load(Relaxed) {
        0 => 0,
        at => unsafe { (at as usize as *const u32).read_volatile() },
    });
    let mut by_frame: std::collections::BTreeMap<u64, Vec<Run>> = std::collections::BTreeMap::new();
    for r in runs.into_iter().filter(|r| r.frame > 0) {
        by_frame.entry(r.frame).or_default().push(r);
    }
    let ms = |ns: u64| ns as f64 / 1e6;
    let mut frames = 0u64;
    // Sums over frames: the span, the phases' time, the workers' span and time, the last worker
    // phase's length, start, time alone at the end, and the others' time under it.
    let mut sum = [0f64; 8];
    let mut workers = 0f64;
    let mut last: std::collections::BTreeMap<u32, u64> = std::collections::BTreeMap::new();
    // Per phase: runs, length, start and end after the frame's start, runs on a worker, time on
    // the processor.
    let mut by_phase: std::collections::BTreeMap<u32, [f64; 6]> = std::collections::BTreeMap::new();
    let rate = cycles_a_ns();
    let on_processor = |r: &Run| if rate > 0.0 { r.cycles as f64 / rate / 1e6 } else { 0.0 };
    let mut processor = 0f64;
    // From one frame's begin of the draws to the next one's, and from a frame's last phase's
    // end to the next frame's begin of the draws (the title's sends and present, then its wait
    // for the next frame's phases): sums and pairs of frames one after another.
    let mut between = [0f64; 3];
    let mut before: Option<(u64, u64, u64)> = None;
    for (number, runs) in &by_frame {
        let Some(first) = runs.iter().find(|r| r.id == BEGIN_OF_DRAWS) else { continue };
        let (start, render) = (first.began, first.thread);
        let end = runs.iter().map(|r| r.ended).max().unwrap_or(start);
        if let Some((_, began, ended)) = before.filter(|b| b.0 + 1 == *number) {
            between[0] += ms(start.saturating_sub(began));
            between[1] += ms(start.saturating_sub(ended));
            between[2] += 1.0;
        }
        before = Some((*number, start, end));
        frames += 1;
        sum[0] += ms(end - start);
        sum[1] += runs.iter().map(|r| ms(r.ended - r.began)).sum::<f64>();
        for r in runs {
            let p = by_phase.entry(r.id).or_default();
            p[0] += 1.0;
            p[1] += ms(r.ended - r.began);
            p[2] += ms(r.began.saturating_sub(start));
            p[3] += ms(r.ended.saturating_sub(start));
            p[4] += f64::from(u8::from(r.thread != render));
            p[5] += on_processor(r);
        }
        let on_workers: Vec<&Run> = runs.iter().filter(|r| r.thread != render).collect();
        let Some(l) = on_workers.iter().max_by_key(|r| r.ended) else { continue };
        let threads: std::collections::BTreeSet<u32> = on_workers.iter().map(|r| r.thread).collect();
        workers += threads.len() as f64;
        let began = on_workers.iter().map(|r| r.began).min().unwrap_or(l.began);
        sum[2] += ms(l.ended - began);
        sum[3] += on_workers.iter().map(|r| ms(r.ended - r.began)).sum::<f64>();
        processor += on_workers.iter().map(|r| on_processor(r)).sum::<f64>();
        *last.entry(l.id).or_default() += 1;
        sum[4] += ms(l.ended - l.began);
        sum[5] += ms(l.began.saturating_sub(start));
        let before = on_workers.iter().filter(|r| !std::ptr::eq(**r, *l)).map(|r| r.ended).max().unwrap_or(l.began);
        sum[6] += ms(l.ended.saturating_sub(before.max(l.began)));
        sum[7] += on_workers
            .iter()
            .filter(|r| !std::ptr::eq(**r, *l))
            .map(|r| ms(r.ended.min(l.ended).saturating_sub(r.began.max(l.began))))
            .sum::<f64>();
    }
    if frames == 0 {
        return;
    }
    let n = frames as f64;
    let mut ended_last: Vec<(u32, u64)> = last.into_iter().collect();
    ended_last.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    let ended_last: Vec<String> = ended_last
        .iter()
        .take(4)
        .map(|(id, count)| format!("{id} {} in {:.0}%", name(*id), 100.0 * *count as f64 / n))
        .collect();
    let mut phases: Vec<(u32, [f64; 6])> = by_phase.into_iter().collect();
    phases.sort_by(|a, b| b.1[1].total_cmp(&a.1[1]));
    let phases: Vec<String> = phases
        .iter()
        .take(24)
        .map(|(id, p)| {
            format!(
                "{id} {}: {:.1} x {:.2} ms ({:.2} on the processor), +{:.1} to +{:.1}{}{}",
                name(*id),
                p[0] / n,
                p[1] / p[0],
                p[5] / p[0],
                p[2] / p[0],
                p[3] / p[0],
                if p[4] * 2.0 > p[0] { "" } else { " (render thread)" },
                match waited_by.get(*id as usize).copied().unwrap_or(0) as f64 / 1e6 / n {
                    w if w >= 0.05 => format!(" ({w:.2} ms taking chunks)"),
                    _ => String::new(),
                }
            )
        })
        .collect();
    tracing::info!(
        "render phases (VIVIVI_PHASE_TIMES), per frame over {frames} frames: from one begin of the draws to the next \
         {:.2} ms, of it {:.2} ms from the last phase's end to the next begin of the draws (the sends, the present \
         and the wait for the next frame's phases); from the begin of the draws to the last \
         phase's end {:.2} ms, {:.1} ms of phases in all; on the workers: {:.1} threads, {:.2} ms from their first \
         phase's begin to their last one's end, {:.1} ms of phases ({:.0}% busy), {:.1} ms of them on the processor; \
         the worker phase that ended last: \
         {}; it ran {:.2} ms from +{:.2} ms, the last {:.2} ms of it after every other worker phase had ended, with \
         {:.2} other workers busy under it on average; waiting tasks looked at {:.1} times a frame, put in another \
         order {:.1} times, {:.1} tasks moved ahead; command-buffer chunks taken {:.1} a frame, {:.2} ms in the \
         takes with their waits for budget (the title has {} chunks of {} KiB); by phase, the longest first (runs x mean length, mean begin to mean end \
         after the begin of the draws): {}",
        between[0] / between[2].max(1.0),
        between[1] / between[2].max(1.0),
        sum[0] / n,
        sum[1] / n,
        workers / n,
        sum[2] / n,
        sum[3] / n,
        100.0 * sum[3] / (sum[2] * (workers / n)).max(1e-9),
        processor / n,
        ended_last.join(", "),
        sum[4] / n,
        sum[5] / n,
        sum[6] / n,
        sum[7] / sum[4].max(1e-9),
        looks[0] as f64 / n,
        looks[1] as f64 / n,
        looks[2] as f64 / n,
        waits[0] as f64 / n,
        waits[1] as f64 / 1e6 / n,
        pool[1],
        pool[0] >> 10,
        phases.join("; "),
    );
}

#[cfg(test)]
mod tests {
    use super::{Order, ordered_into, parse_order};

    fn ordered(ids: &[u32], order: Order) -> Option<Vec<usize>> {
        let mut places = vec![0usize; ids.len()];
        ordered_into(ids, order, &mut places).then_some(places)
    }

    fn make_order(ids: &[u32]) -> Order {
        let mut arr = [256u32; super::MAX_ORDER];
        for (i, &id) in ids.iter().enumerate() {
            arr[i] = id;
        }
        Order::First(arr)
    }

    #[test]
    fn the_named_phases_go_first_in_the_order_named_and_the_rest_keep_theirs() {
        let order = make_order(&[1, 11]);
        // Phases 23, 24, 11, 25, 1 wait: lighting, then water, then the rest as they were.
        assert_eq!(ordered(&[23, 24, 11, 25, 1], order), Some(vec![4, 2, 0, 1, 3]));
        assert_eq!(ordered(&[23, 24, 1, 25], order), Some(vec![2, 0, 1, 3]));
        assert_eq!(ordered(&[1, 11, 23], order), None);
        assert_eq!(ordered(&[23, 24], order), None);
        assert_eq!(ordered(&[23, 1], Order::Title), None);
        // Of several tasks of one phase only the first goes ahead.
        assert_eq!(ordered(&[21, 1, 21, 1], make_order(&[1])), Some(vec![1, 0, 2, 3]));
        // Even with 8 phases configured, at most MAX_AHEAD (6) are promoted per scan.
        let wide = make_order(&[1, 69, 78, 25, 11, 14, 24, 67]);
        assert_eq!(
            ordered(&[99, 67, 24, 14, 11, 25, 78, 69, 1], wide),
            Some(vec![8, 7, 6, 5, 4, 3, 0, 1, 2])
        );
    }

    #[test]
    fn the_order_is_one_to_sixteen_different_phase_numbers() {
        assert_eq!(parse_order("1"), make_order(&[1]));
        assert_eq!(parse_order(" 1, 11 ,78"), make_order(&[1, 11, 78]));
        assert_eq!(parse_order("1,78,25,11"), make_order(&[1, 78, 25, 11]));
        assert_eq!(parse_order("1,78,25,11,24"), make_order(&[1, 78, 25, 11, 24]));
        assert_eq!(parse_order("1,69,78,25,11,14,24,67"), make_order(&[1, 69, 78, 25, 11, 14, 24, 67]));
        for bad in [
            "",
            "longest",
            "1,1",
            "1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17",
            "300",
            "1,x",
        ] {
            assert_eq!(parse_order(bad), Order::Title, "{bad}");
        }
    }
}
