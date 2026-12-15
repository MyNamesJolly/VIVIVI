//! Where each frame's time went, frame by frame (`VIVIVI_SLOW_FRAMES=<file>`;
//! nothing otherwise): a CSV of its own with one row per title present, for
//! the 1 % and 0.1 % lows. The averaged reports (`VIVIVI_CARD_TIMES`,
//! `crate::framewaits`) cannot say what one frame of 90-275 ms among
//! thousands of 33 ms ones waited for.
//!
//! A row covers the time from one present to the next (the rows join the
//! frame file's by `frame`). Each part is timed where it happens and added
//! to the row of the frame in which it ends: a wait begun in one frame and
//! ended in the next is the next one's. Parts:
//!
//! - every wait of the layer's threads and the title's that `crate::stall`
//!   notes (locks, the card, the line of flights, a wide refresh's jobs, a
//!   pipeline waited for or made at a draw, the write-guard handler), but
//!   its idle threads;
//! - the title's queue calls, its present and its frame-event waits
//!   (`crate::framewaits::Call`), the host's present inside the title's,
//!   the title's pipeline creations, shader translations, texture uploads
//!   a drain detiles itself, and the title's own `Sleep` loops (its render
//!   thread stands at the card's fence there, or a pool of its has run
//!   out).
//!
//! The parts nest (a present holds the host's present and the waits inside
//! it) and the threads wait for each other (the title's update thread for
//! its render thread, that for its submit thread), so they do not add up to
//! the frame. Per part a row has, on the title's threads: the milliseconds,
//! the count and the longest single one; and on the layer's own threads
//! (those named when we started them): the milliseconds and the count. And
//! per row the longest single part on a title thread, with the thread: the
//! one place a frame of 200 ms stood, if it stood in one. A long frame with
//! no long part spent its time in the title's own work or in the system's;
//! the sampled profile answers that.
//!
//! Per row also: the pipelines made or loaded and the shaders translated in
//! the frame (all threads), and the process's processor time, page faults
//! and committed memory.
//!
//! And behind the parts: the card's time of an earlier frame ([`CARD_LAG`],
//! from the host lists' first and last timestamps, `crate::cardzones` in
//! its light form), and the processor time of the title's threads, ours
//! and the others', with the busiest of each (`crate::slowthreads`, which
//! also writes each thread's total to `<file stem>.threads.csv`).

use std::cell::Cell;
use std::io::Write as _;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// A part of a frame that is timed (the first sixteen are reached by their
/// number from `crate::stall` and `crate::framewaits`).
#[derive(Clone, Copy)]
#[repr(usize)]
#[allow(dead_code)]
pub(crate) enum Part {
    // `crate::stall::Doing`, in its order from `GuardsLock` on.
    GuardsLock,
    JournalLock,
    ReadingWait,
    ChangeWait,
    Handler,
    CardWait,
    LineWait,
    WideWait,
    PipelineWait,
    PipelineMake,
    // `crate::framewaits::Call`, in its order.
    Execute,
    Signal,
    QueueWait,
    Present,
    EventPoll,
    EventWait,
    // The rest.
    /// The host's present inside the title's.
    HostPresent,
    /// The title's pipeline creations.
    Create,
    /// A shader's translation.
    Translate,
    /// A drain reading and detiling a texture upload itself (or waiting for
    /// the texture thread's read of it).
    TexDrain,
    /// The title's own `Sleep` calls.
    TitleSleep,
    /// A host call of the layer's own in the submit path
    /// (`crate::submitzones::host`).
    HostCall,
    // `Host::texture_send`'s pieces (`crate::texevents`).
    /// A host texture made for a placement (any maker).
    TexMake,
    /// The mip handles' sends.
    TexMips,
    /// A drain of the queued events (barriers, copies, its send).
    TexDrainList,
    /// The send of the graphics queue's work ahead of the drain's list.
    TexGraphicsSend,
    /// The slots made at their due flip.
    TexMirror,
    /// The slots of released textures made null.
    TexLinger,
    /// Uploads in the drains (a count, no time).
    TexUploads,
}

/// The submit path's places and stages (`crate::submitzones::Place`, in
/// its order), each with its own time only, follow the parts above.
const ZONE_FIRST: usize = 29;
const ZONES: usize = 26;
const PARTS: usize = ZONE_FIRST + ZONES;

/// The parts' names in the file's columns.
const NAMES: [&str; PARTS] = [
    "guards",
    "journal",
    "reading",
    "change",
    "handler",
    "card",
    "line",
    "wide",
    "pipewait",
    "pipemake",
    "execute",
    "signal",
    "qwait",
    "present",
    "eventpoll",
    "eventwait",
    "hostpresent",
    "create",
    "translate",
    "texdrain",
    "sleep",
    "hostcall",
    "texmake",
    "texmips",
    "texdrainlist",
    "texgfxsend",
    "texmirror",
    "texlinger",
    "texuploads",
    "z_lock",
    "z_plan",
    "z_blocked",
    "z_sweep",
    "z_begin",
    "z_askonce",
    "z_steps",
    "z_preludes",
    "z_flush",
    "z_snapshots",
    "z_piecessend",
    "z_texsend",
    "z_smallsend",
    "z_cardbefore",
    "z_execute",
    "z_after",
    "z_sync",
    "z_queue",
    "z_join",
    "z_most",
    "z_land",
    "z_release",
    "z_present",
    "z_signal",
    "z_wait",
    "z_framewait",
];

/// Parts that are pacing or the title's own idling, not a cause: left out
/// of the row's longest (one title thread sleeps a whole second in a loop).
const NOT_A_CAUSE: [usize; 3] = [Part::TitleSleep as usize, Part::EventWait as usize, ZONE_FIRST + 25];

/// A place or stage of the submit path (`crate::submitzones::Place` as
/// `usize`) took `ns` on this thread.
pub(crate) fn zone_add(place: usize, ns: u64) {
    if place < ZONES {
        add_to(ZONE_FIRST + place, ns, true);
    }
}

/// The system's memory counters (`NtQuerySystemInformation`, its
/// performance information: 32-bit counts after four 64-bit ones): pages
/// made of zeros on demand, soft faults from the standby and modified lists
/// (transition), pages read from disk for hard faults and the reads that
/// brought them, and the pages available.
fn system_pages() -> [u32; 5] {
    #[link(name = "ntdll", kind = "raw-dylib")]
    unsafe extern "system" {
        fn NtQuerySystemInformation(class: u32, info: *mut u8, length: u32, returned: *mut u32) -> i32;
    }
    const SYSTEM_PERFORMANCE_INFORMATION: u32 = 2;
    let mut info = [0u64; 128];
    let mut returned = 0u32;
    // SAFETY: a buffer of 1 KiB, larger than the structure, and its length.
    let status = unsafe {
        NtQuerySystemInformation(SYSTEM_PERFORMANCE_INFORMATION, info.as_mut_ptr().cast(), 1024, &mut returned)
    };
    if status < 0 {
        return [0; 5];
    }
    // The 32-bit counts from byte 32 on: 3 available pages, 9 transition,
    // 11 demand zero, 12 page reads, 13 page read I/Os.
    let word = |i: usize| {
        let at = 32 + 4 * i;
        let pair = info[at / 8];
        (if at % 8 == 0 { pair } else { pair >> 32 }) as u32
    };
    [word(11), word(9), word(12), word(13), word(3)]
}

/// `crate::stall::Doing`'s first value timed here (`GuardsLock`) and its
/// last (`PipelineMake`).
const DOING_FIRST: u32 = 2;
const DOING_LAST: u32 = 11;

/// `crate::framewaits::Call`'s first part here.
const CALL_FIRST: usize = Part::Execute as usize;

/// One part's sums since the last row: on the title's threads the
/// nanoseconds, the count, the longest and its thread; on the layer's own
/// the nanoseconds and the count.
struct Sums {
    title: [AtomicU64; 4],
    ours: [AtomicU64; 2],
}

static SUMS: [Sums; PARTS] =
    [const { Sums { title: [const { AtomicU64::new(0) }; 4], ours: [const { AtomicU64::new(0) }; 2] } }; PARTS];

/// Whether the file is asked for.
pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VIVIVI_SLOW_FRAMES").is_some_and(|v| !v.is_empty()))
}

thread_local! {
    /// This thread: 0 not looked at yet, 1 the title's, 2 the layer's own.
    static CLASS: Cell<u8> = const { Cell::new(0) };
}

/// Whether this thread is the title's: a thread the title made has no
/// name of ours (the process's first thread, "main", runs the title too).
/// `may_look`: the name may be looked at (which allocates the first time
/// on a thread the title made); the write-guard handler does not, and
/// counts a thread not looked at yet as the title's.
fn title_thread(may_look: bool) -> bool {
    CLASS
        .try_with(|class| {
            if class.get() == 0 {
                if !may_look {
                    return true;
                }
                let ours = std::thread::current().name().is_some_and(|name| name != "main");
                class.set(if ours { 2 } else { 1 });
            }
            class.get() == 1
        })
        .unwrap_or(false)
}

fn thread_id() -> u64 {
    // SAFETY: a plain query.
    u64::from(unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() })
}

fn add_to(part: usize, ns: u64, may_look: bool) {
    let sums = &SUMS[part];
    if title_thread(may_look) {
        sums.title[0].fetch_add(ns, Relaxed);
        sums.title[1].fetch_add(1, Relaxed);
        if sums.title[2].fetch_max(ns, Relaxed) < ns {
            sums.title[3].store(thread_id(), Relaxed);
        }
    } else {
        sums.ours[0].fetch_add(ns, Relaxed);
        sums.ours[1].fetch_add(1, Relaxed);
    }
}

/// A part timed until what [`time`] returns is dropped.
pub(crate) struct Timer(Option<(Part, Instant)>);

/// Times `part` on this thread until the result is dropped (nothing when
/// the file is not asked for).
pub(crate) fn time(part: Part) -> Timer {
    Timer(on().then(|| (part, Instant::now())))
}

impl Drop for Timer {
    fn drop(&mut self) {
        if let Some((part, since)) = self.0 {
            add_to(part as usize, since.elapsed().as_nanos() as u64, true);
        }
    }
}

/// `n` more of `part` on this thread, with no time (a count).
pub(crate) fn count(part: Part, n: u64) {
    if on() && n > 0 {
        let sums = &SUMS[part as usize];
        let at = if title_thread(true) { &sums.title[1] } else { &sums.ours[1] };
        at.fetch_add(n, Relaxed);
    }
}

/// When a wait `crate::stall` notes began, if it is timed here: its
/// `Doing` value and the time (`None` when the file is not asked for or
/// the thread is idle).
pub(crate) fn wait_begins(doing: u32) -> Option<(u32, Instant)> {
    ((DOING_FIRST..=DOING_LAST).contains(&doing) && on()).then(|| (doing, Instant::now()))
}

/// A wait [`wait_begins`] timed has ended.
pub(crate) fn wait_ends((doing, since): (u32, Instant)) {
    // The handler's is the write-guard fault's: no allocation there.
    let handler = doing == DOING_FIRST + Part::Handler as u32;
    add_to((doing - DOING_FIRST) as usize, since.elapsed().as_nanos() as u64, !handler);
}

/// A call of the title's (`crate::framewaits::Call` as `usize`) took `ns`.
pub(crate) fn called(call: usize, ns: u64) {
    if on() && CALL_FIRST + call < PARTS {
        add_to(CALL_FIRST + call, ns, true);
    }
}

struct File {
    out: std::io::BufWriter<std::fs::File>,
    start: Instant,
    last: Instant,
    /// At the last row ([`counts`]).
    counts: [u64; 9],
    /// The threads file (`crate::slowthreads::totals`).
    threads: Option<std::io::BufWriter<std::fs::File>>,
    /// The last presents: their number and our counter.
    presents: std::collections::VecDeque<(u64, u64)>,
    /// The time-stamp counter and ours when the file was opened.
    tsc: (u64, u64),
    /// When the queues' clocks were last read against ours.
    calibrated: Instant,
    rows: u64,
}

/// Rows between two writes of the threads file.
const THREADS_EVERY: u64 = 150;

/// The card's time per frame: the row of frame N carries the card's time
/// of frame N - `CARD_LAG` (`card_frame`), whose lists have landed by then.
/// Lists are timed at their start and close on the two host queues (the
/// copy queue's take no timestamps); a list's time goes to the frame in
/// which its submission was sent, and the card's busy time of a frame is
/// what of the lists' spans lies between its present and the one before
/// (our counter, the queues' clocks read against it every half second).
/// Columns: the busy ms of both queues together and of each, the ms of
/// the frame's own lists per queue (their sums), their count, the span
/// from the first one's start to the last one's end, the longest a
/// submission of the frame stood sent before its first list began, the
/// last list's end against the frame's present (below 0: before it), the
/// lists landed with no timestamps since the last row, and those landed
/// after their frame's row was written.
const CARD_LAG: u64 = 8;

const CARD_HEAD: &str = ",card_frame,card_busy_ms,card_gfx_busy_ms,card_comp_busy_ms,card_gfx_ms,card_comp_ms,card_lists,\
card_span_ms,card_wait_ms,card_end_ms,card_untimed,card_late,\
title_cpu_ms,ours_cpu_ms,other_cpu_ms,title_top_ms,title_top_tid,title_2nd_ms,title_2nd_tid,ours_top_ms,ours_top_tid,\
other_top_ms,other_top_tid,title_kernel_ms,ours_kernel_ms,other_kernel_ms,title_top_kernel_ms,\
heaps_made,heaps_made_upload,heaps_released,heaps_released_young,heaps_released_most_kib,heap_makers_max,heap_takes_waited";

/// Our performance counter now.
pub(crate) fn qpc() -> u64 {
    let mut now = 0i64;
    // SAFETY: one out value.
    unsafe { windows_sys::Win32::System::Performance::QueryPerformanceCounter(&mut now) };
    now as u64
}

/// Its ticks a second.
fn qpc_hz() -> u64 {
    static HZ: OnceLock<u64> = OnceLock::new();
    *HZ.get_or_init(|| {
        let mut hz = 0i64;
        // SAFETY: one out value.
        unsafe { windows_sys::Win32::System::Performance::QueryPerformanceFrequency(&mut hz) };
        (hz as u64).max(1)
    })
}

fn tsc() -> u64 {
    // SAFETY: reads the time-stamp counter.
    unsafe { core::arch::x86_64::_rdtsc() }
}

/// The number of the row whose frame is being made: what lists sent now
/// count toward (0: before the file's first row).
static BUILDING: AtomicU64 = AtomicU64::new(0);

pub(crate) fn building() -> u64 {
    BUILDING.load(Relaxed)
}

/// A list's run on the card, in our counter's ticks.
struct Run {
    queue: usize,
    start: u64,
    end: u64,
    /// Our counter when its submission was sent (0: not read).
    sent: u64,
    submission: u64,
    frame: u64,
}

static RUNS: Mutex<Vec<Run>> = Mutex::new(Vec::new());

/// Per host queue: its clock, its ticks a second and our counter, read at
/// one moment.
static CALIBRATION: Mutex<[Option<(u64, u64, u64)>; 2]> = Mutex::new([None; 2]);

/// Lists landed with no timestamps, and lists landed after their frame's
/// row, since the last row; the last frame whose card time was written.
static UNTIMED: AtomicU64 = AtomicU64::new(0);
static LATE: AtomicU64 = AtomicU64::new(0);
static DONE: AtomicU64 = AtomicU64::new(0);

fn calibrate() {
    let Some(host) = crate::host::host() else {
        return;
    };
    let read = [host.queue_calibration(0), host.queue_calibration(1)];
    *CALIBRATION.lock().unwrap_or_else(|e| e.into_inner()) = read;
}

/// A list that landed took no timestamps.
pub(crate) fn card_unread() {
    UNTIMED.fetch_add(1, Relaxed);
}

/// A list ran on host queue `queue` from the card's clock `start` to
/// `end`; its submission was sent at our counter's `sent`, as number
/// `submission`, while row `frame`'s frame was made.
pub(crate) fn card_ran(queue: usize, start: u64, end: u64, sent: u64, submission: u64, frame: u64) {
    let Some((card, hz, ours)) = CALIBRATION.lock().unwrap_or_else(|e| e.into_inner()).get(queue).copied().flatten() else {
        return;
    };
    let ours_hz = qpc_hz() as i128;
    let to_ours = |t: u64| {
        let v = ours as i128 + (t as i128 - card as i128) * ours_hz / (hz.max(1) as i128);
        v.max(0) as u64
    };
    if frame != 0 && frame <= DONE.load(Relaxed) {
        LATE.fetch_add(1, Relaxed);
    }
    let (start, end) = (to_ours(start), to_ours(end));
    let mut runs = RUNS.lock().unwrap_or_else(|e| e.into_inner());
    // (A bound for a run whose rows stopped: the oldest go.)
    if runs.len() > 200_000 {
        runs.drain(..100_000);
    }
    runs.push(Run { queue, start, end: end.max(start), sent, submission, frame });
}

/// The time of the spans in `spans` (any order), counted once where they
/// overlap.
fn union(spans: &mut [(u64, u64)]) -> u64 {
    spans.sort_unstable();
    let (mut sum, mut reach) = (0u64, 0u64);
    for &(a, b) in spans.iter() {
        let a = a.max(reach);
        if b > a {
            sum += b - a;
            reach = b;
        }
    }
    sum
}

/// The card columns of the row of present `number` ([`CARD_LAG`]), and the
/// runs no later row needs dropped.
fn card_columns(presents: &std::collections::VecDeque<(u64, u64)>, number: u64) -> String {
    let (untimed, late) = (UNTIMED.swap(0, Relaxed), LATE.swap(0, Relaxed));
    let blank = format!(",,,,,,,,,,,{untimed},{late}");
    let Some(frame) = number.checked_sub(CARD_LAG) else {
        return blank;
    };
    let at = |n: u64| presents.iter().find(|p| p.0 == n).map(|p| p.1);
    let (Some(w0), Some(w1)) = (frame.checked_sub(1).and_then(at), at(frame)) else {
        return blank;
    };
    let ms = |ticks: u64| ticks as f64 * 1e3 / qpc_hz() as f64;
    let mut runs = RUNS.lock().unwrap_or_else(|e| e.into_inner());
    let mut busy: [Vec<(u64, u64)>; 2] = [Vec::new(), Vec::new()];
    let mut own = [0u64; 2];
    let (mut lists, mut first, mut last) = (0u64, u64::MAX, 0u64);
    let mut submissions: std::collections::HashMap<u64, (u64, u64)> = Default::default();
    for r in runs.iter() {
        let (a, b) = (r.start.max(w0), r.end.min(w1));
        if b > a {
            busy[r.queue.min(1)].push((a, b));
        }
        if r.frame == frame {
            own[r.queue.min(1)] += r.end - r.start;
            lists += 1;
            (first, last) = (first.min(r.start), last.max(r.end));
            if r.sent != 0 {
                let s = submissions.entry(r.submission).or_insert((u64::MAX, r.sent));
                s.0 = s.0.min(r.start);
            }
        }
    }
    let wait = submissions.values().map(|&(start, sent)| start.saturating_sub(sent)).max().unwrap_or(0);
    let mut both: Vec<(u64, u64)> = busy[0].iter().chain(&busy[1]).copied().collect();
    let all = union(&mut both);
    let gfx = union(&mut busy[0]);
    let comp = union(&mut busy[1]);
    let (span, end) = if lists > 0 {
        (ms(last - first), if last >= w1 { ms(last - w1) } else { -ms(w1 - last) })
    } else {
        (0.0, 0.0)
    };
    runs.retain(|r| !(r.end <= w1 && r.frame <= frame));
    drop(runs);
    DONE.store(frame, Relaxed);
    format!(
        ",{frame},{:.3},{:.3},{:.3},{:.3},{:.3},{lists},{span:.3},{:.3},{end:.3},{untimed},{late}",
        ms(all),
        ms(gfx),
        ms(comp),
        ms(own[0]),
        ms(own[1]),
        ms(wait),
    )
}

/// The process's processor time so far (user and kernel), in microseconds.
fn processor_us() -> u64 {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
    // SAFETY: our own process and four valid out pointers.
    unsafe { GetProcessTimes(GetCurrentProcess(), &mut created, &mut exited, &mut kernel, &mut user) };
    let us = |t: FILETIME| ((u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)) / 10;
    us(user) + us(kernel)
}

/// The process's page faults so far and its committed bytes.
fn memory() -> (u64, u64) {
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut c = PROCESS_MEMORY_COUNTERS { cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32, ..Default::default() };
    // SAFETY: our own process and a sized structure.
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
    (u64::from(c.PageFaultCount), c.PagefileUsage as u64)
}

/// Pipelines made or loaded, shaders translated, the process's processor
/// microseconds and page faults, and the system's pages ([`system_pages`]:
/// demand zero, transition, read, read I/Os, available).
fn counts() -> [u64; 9] {
    let (faults, _) = memory();
    let pipelines = crate::pipeline::host_counts();
    let pages = system_pages().map(u64::from);
    [
        pipelines[0] + pipelines[1],
        crate::shader_cache::counts().1,
        processor_us(),
        faults,
        pages[0],
        pages[1],
        pages[2],
        pages[3],
        pages[4],
    ]
}

/// The title's present `number` (on its presenting thread): the row of the
/// frame that ends here.
pub(crate) fn frame(number: u64) {
    if !on() {
        return;
    }
    static FILE: OnceLock<Option<Mutex<File>>> = OnceLock::new();
    let Some(file) = FILE
        .get_or_init(|| {
            let path = std::env::var_os("VIVIVI_SLOW_FRAMES")?;
            let mut out = std::io::BufWriter::new(std::fs::File::create(path).ok()?);
            let mut head = String::from(
                "frame,seconds,frame_ms,cpu_ms,faults,commit_mb,made,translated,\
                 sys_demandzero,sys_transition,sys_hardpages,sys_hardreads,sys_avail_mb,longest,longest_ms,longest_thread",
            );
            for name in NAMES {
                head += &format!(",{name}_ms,{name}_n,{name}_max,{name}_ours_ms,{name}_ours_n");
            }
            head += CARD_HEAD;
            head += crate::rt::FRAME_HEAD;
            head += crate::list::THIN_HEAD;
            let _ = writeln!(out, "{head}");
            // Each thread's processor time, beside the file.
            let threads_path = {
                let p = std::path::PathBuf::from(std::env::var_os("VIVIVI_SLOW_FRAMES")?);
                let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                p.with_file_name(format!("{stem}.threads.csv"))
            };
            let threads = std::fs::File::create(threads_path).ok().map(std::io::BufWriter::new);
            let threads = threads.and_then(|mut t| writeln!(t, "frame,id,kind,module,name,ms").ok().map(|()| t));
            crate::slowthreads::start();
            crate::slowthreads::read();
            calibrate();
            // What came before the first present is not a frame's.
            for sums in &SUMS {
                sums.title.iter().chain(&sums.ours).for_each(|c| c.store(0, Relaxed));
            }
            let now = Instant::now();
            Some(Mutex::new(File {
                out,
                start: now,
                last: now,
                counts: counts(),
                threads,
                presents: std::collections::VecDeque::new(),
                tsc: (tsc(), qpc()),
                calibrated: now,
                rows: 0,
            }))
        })
        .as_ref()
    else {
        return;
    };
    let mut f = file.lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    // Lists sent from here on are of the next row's frame.
    let at = qpc();
    BUILDING.store(number + 1, Relaxed);
    if now.duration_since(f.calibrated).as_millis() >= 500 {
        calibrate();
        f.calibrated = now;
    }
    f.presents.push_back((number, at));
    if f.presents.len() > 64 {
        f.presents.pop_front();
    }
    let card = card_columns(&f.presents, number);
    // Cycles a second: the time-stamp counter's rate against ours since
    // the file was opened.
    let hz = {
        let seconds = at.saturating_sub(f.tsc.1) as f64 / qpc_hz() as f64;
        if seconds > 0.2 { tsc().saturating_sub(f.tsc.0) as f64 / seconds } else { 3e9 }
    };
    let kinds = crate::slowthreads::read();
    let kind_ms = |c: u64| c as f64 * 1e3 / hz;
    let cpu = format!(
        ",{:.3},{:.3},{:.3},{:.3},{},{:.3},{},{:.3},{},{:.3},{},{:.1},{:.1},{:.1},{:.1}",
        kind_ms(kinds[0].cycles),
        kind_ms(kinds[1].cycles),
        kind_ms(kinds[2].cycles),
        kind_ms(kinds[0].top.0),
        kinds[0].top.1,
        kind_ms(kinds[0].second.0),
        kinds[0].second.1,
        kind_ms(kinds[1].top.0),
        kinds[1].top.1,
        kind_ms(kinds[2].top.0),
        kinds[2].top.1,
        kinds[0].kernel as f64 / 1e4,
        kinds[1].kernel as f64 / 1e4,
        kinds[2].kernel as f64 / 1e4,
        kinds[0].top_kernel as f64 / 1e4,
    ) + &crate::heaps::frame_stats().map(|n| format!(",{n}")).concat();
    f.rows += 1;
    if f.rows % THREADS_EVERY == 0 {
        let lines = crate::slowthreads::totals(number, hz);
        if let Some(t) = f.threads.as_mut() {
            let _ = t.write_all(lines.as_bytes());
            let _ = t.flush();
        }
    }
    let ms = |ns: u64| ns as f64 / 1e6;
    let mut row = format!(
        "{number},{:.3},{:.3}",
        now.duration_since(f.start).as_secs_f64(),
        ms(now.duration_since(f.last).as_nanos() as u64)
    );
    let counts = counts();
    let since = |i: usize| counts[i].saturating_sub(f.counts[i]);
    // The system's counts are 32-bit and wrap.
    let pages = |i: usize| (counts[i] as u32).wrapping_sub(f.counts[i] as u32);
    row += &format!(
        ",{:.2},{},{},{},{},{},{},{},{},{}",
        since(2) as f64 / 1e3,
        since(3),
        memory().1 >> 20,
        since(0),
        since(1),
        pages(4),
        pages(5),
        pages(6),
        pages(7),
        counts[8] * 4096 >> 20
    );
    let mut parts = String::new();
    let mut longest = (0u64, "", 0u64);
    for (i, (sums, name)) in SUMS.iter().zip(NAMES).enumerate() {
        let [t_ns, t_n, t_max, t_thread] = sums.title.each_ref().map(|c| c.swap(0, Relaxed));
        let [o_ns, o_n] = sums.ours.each_ref().map(|c| c.swap(0, Relaxed));
        if t_max > longest.0 && !NOT_A_CAUSE.contains(&i) {
            longest = (t_max, name, t_thread);
        }
        parts += &format!(",{:.3},{t_n},{:.3},{:.3},{o_n}", ms(t_ns), ms(t_max), ms(o_ns));
    }
    row += &format!(",{},{:.3},{}{parts}{card}{cpu}{}{}", longest.1, ms(longest.0), longest.2, crate::rt::frame_columns(), crate::list::thin_columns());
    let _ = writeln!(f.out, "{row}");
    let _ = f.out.flush();
    f.last = now;
    f.counts = counts;
}
