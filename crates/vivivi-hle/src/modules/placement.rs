//! Which of the host's processors the title runs on.
//!
//! The console is uniform: eight cores of one kind with two hardware
//! threads each, seven of them the title's, which are the fourteen
//! processors its masks count. The title places its threads by those
//! numbers with `SetThreadGroupAffinity`, its only placement call (the five
//! recording threads share 8 to 12). On the console that only keeps groups
//! of threads apart; it says nothing about which of a host's cores are the
//! better ones, and a host has kinds: cores with a larger shared cache, or
//! cores of a faster class.
//!
//! `VIVIVI_CORES` says what is done:
//! - `fast`, the default: the threads that run the title are bound to the
//!   host's better cores ([`better`]), with the layer's threads that do a
//!   frame's work beside them, and the title's masks are not passed on: the
//!   host's scheduler spreads those threads over those cores. Every other
//!   thread runs on all the processors the process was started with, so
//!   that compiles and writes do not take processors from the title's
//!   threads while the others idle: the layer's pipeline workers, its
//!   writers and watchers, the emulated console units (storage, XMA), and
//!   the host libraries' threads (the host D3D12's, the card driver's, the
//!   host's thread pool). The process itself is not bound: a thread's mask
//!   must lie inside its process's. A new thread starts with its process's
//!   mask, not its creator's (on Windows; Wine's server does the same), so
//!   each thread is bound by itself, before it runs anything of its own:
//!   - the title's main thread first thing (`spawn_main`'s start, [`title_thread`]);
//!   - every thread a title image creates: the title's `CreateThread` is
//!     this module's, which creates it suspended and binds it ([`CreateThread`]);
//!   - the layer's threads that run title code (the task queues' workers,
//!     delayed deliveries and completions, input callbacks, suspend
//!     routines) as each starts ([`title_thread`]);
//!   - the layer's frame threads as each starts (`vivivi_gpu::on_frame_thread`).
//!
//!   A mask a title image gives a thread with `SetThreadAffinityMask` (the
//!   video library's, for its own threads: one console processor) is not
//!   passed on either ([`SetThreadAffinityMask`]): it would take the thread
//!   off those cores, or put it on one processor of them.
//!
//!   A thread the card driver starts from the host's own side under Proton
//!   is not a Windows thread: it takes its creator's mask (Linux), which is
//!   all of the process's processors unless a bound thread created it. A host
//!   whose cores are all alike to the process binds nothing.
//! - `title`: the process is not bound, and a mask of console processors is
//!   translated: each console processor is one host core, taken in the
//!   host's order, and the thread may run on every hardware thread of the
//!   cores its mask names. (The call as it was put the five recording
//!   threads on two cores and a half on Windows, which numbers a core's two
//!   hardware threads next to each other: the other hardware thread of a
//!   recording thread's core busy for 76 to 84% of its running time, kernel
//!   traces.) A host that cannot give each console processor
//!   a core of its own gets no placement.
//! - `free`: nothing is bound and no mask is passed on.
#![allow(non_snake_case)]
// Title code calls this through its import table, passing pointers the real
// API would trust.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::ffi::c_void;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Mutex, OnceLock};

use crate::modules::files::host;
use crate::{HleModule, hle_export};

/// `GROUP_AFFINITY`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GroupAffinity {
    mask: usize,
    group: u16,
    reserved: [u16; 3],
}

/// Processors the console gives a title, numbered from 0.
const CONSOLE_PROCESSORS: usize = 14;

/// Why the host has no core for each console processor.
#[derive(Clone, Copy)]
enum NoCores {
    /// The host would not describe its cores.
    NotTold,
    /// Its processors are in more than one group: a thread's mask names
    /// processors of one group only.
    Groups,
    /// It has this many cores of its fastest kind, fewer than the console
    /// has processors.
    Few(usize),
}

/// The host's cores of its fastest kind in the host's order, as the mask of
/// each core's processors: the first [`CONSOLE_PROCESSORS`] of them, one
/// for each console processor.
fn cores() -> &'static Result<[u64; CONSOLE_PROCESSORS], NoCores> {
    static CORES: OnceLock<Result<[u64; CONSOLE_PROCESSORS], NoCores>> = OnceLock::new();
    CORES.get_or_init(|| {
        let cores = host_cores();
        match &cores {
            Ok(cores) => tracing::info!(
                "thread placement: a console processor is a host core; console processors 0 to {} are the host's \
                 processors {}",
                CONSOLE_PROCESSORS - 1,
                cores.iter().map(|&core| listed(core)).collect::<Vec<_>>().join(", ")
            ),
            Err(why) => tracing::info!(
                "thread placement: the host has no core for each of the console's {CONSOLE_PROCESSORS} processors \
                 ({}); the title's placement of its threads is not passed on",
                match why {
                    NoCores::NotTold => "it would not describe its cores".to_owned(),
                    NoCores::Groups => "its processors are in more than one group".to_owned(),
                    NoCores::Few(cores) => format!("it has {cores} cores of its fastest kind"),
                }
            ),
        }
        cores
    })
}

/// `RelationProcessorCore`.
const CORE: u32 = 0;
/// `RelationCache`.
const CACHE: u32 = 2;

/// The host's description of itself by `relation`
/// (`GetLogicalProcessorInformationEx`): of each entry, its bytes.
fn described(relation: u32) -> Option<Vec<Vec<u8>>> {
    let describe = host!("kernel32.dll", "GetLogicalProcessorInformationEx": extern "system" fn(u32, *mut u8, *mut u32) -> i32);
    let mut len = 0u32;
    describe(relation, std::ptr::null_mut(), &mut len);
    // (In 8-byte words: the entries hold 8-byte masks.)
    let mut words = vec![0u64; (len as usize).div_ceil(8)];
    if len == 0 || describe(relation, words.as_mut_ptr().cast(), &mut len) == 0 {
        return None;
    }
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).take(len as usize).collect();
    let mut entries = Vec::new();
    let mut at = 0;
    while at + 8 <= bytes.len() {
        let size = word(&bytes, at + 4, 4) as usize;
        if size < 8 || at + size > bytes.len() {
            return None;
        }
        if word(&bytes, at, 4) as u32 == relation {
            entries.push(bytes[at..at + size].to_vec());
        }
        at += size;
    }
    Some(entries)
}

/// The `n` bytes of `bytes` at `at` as a number.
fn word(bytes: &[u8], at: usize, n: usize) -> u64 {
    bytes[at..at + n].iter().rev().fold(0u64, |v, &b| v << 8 | u64::from(b))
}

/// The host's cores: of each, its efficiency class and its processors.
fn classed_cores() -> Result<Vec<(u8, u64)>, NoCores> {
    /// A `SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX` of a core with one group:
    /// relationship and size, flags, efficiency class, 20 reserved bytes,
    /// the group count at 30, the group's mask at 32 and its number at 40.
    const ENTRY: usize = 48;
    let mut found = Vec::new();
    for entry in described(CORE).ok_or(NoCores::NotTold)? {
        if entry.len() < ENTRY {
            return Err(NoCores::NotTold);
        }
        if word(&entry, 30, 2) != 1 || word(&entry, 40, 2) != 0 {
            return Err(NoCores::Groups);
        }
        found.push((entry[9], word(&entry, 32, 8)));
    }
    Ok(found)
}

/// The host's better cores, as a mask of their processors: of its cores of
/// the fastest class, those under the largest third-level cache where the
/// sizes of those caches differ (a processor with the stacked cache on one
/// half of its cores), else all of that class. `None` where the host does
/// not describe its cores or has several processor groups.
fn better() -> Option<u64> {
    /// A cache's entry: its level at 8, its size at 12, its processors'
    /// mask at 40 and their group at 48.
    const ENTRY: usize = 56;
    let cores = classed_cores().ok()?;
    let fastest = cores.iter().map(|core| core.0).max()?;
    let fast = cores.iter().filter(|core| core.0 == fastest).fold(0, |all, core| all | core.1);
    // (size, the processors under it) of each third-level cache over them.
    let caches: Vec<(u64, u64)> = described(CACHE)
        .unwrap_or_default()
        .iter()
        .filter(|entry| entry.len() >= ENTRY && entry[8] == 3 && word(entry, 48, 2) == 0)
        .map(|entry| (word(entry, 12, 4), word(entry, 40, 8)))
        .filter(|cache| cache.1 & fast != 0)
        .collect();
    let largest = caches.iter().map(|cache| cache.0).max();
    let under = caches.iter().filter(|cache| Some(cache.0) == largest).fold(0, |all, cache| all | cache.1);
    Some(if under & fast != 0 { under & fast } else { fast })
}

/// What `VIVIVI_CORES` asks for (the module's text).
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Fast,
    Title,
    Free,
}

/// The mode, read when first asked ([`start`]).
fn mode() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(|| {
        let mode = match std::env::var("VIVIVI_CORES").as_deref().map(str::trim) {
            Ok("title") => Mode::Title,
            Ok("free") => Mode::Free,
            Ok("fast") | Err(_) => Mode::Fast,
            Ok(other) => {
                tracing::warn!("thread placement: VIVIVI_CORES={other} is none of fast, title and free; fast is used");
                Mode::Fast
            }
        };
        if mode == Mode::Free {
            tracing::info!("thread placement: VIVIVI_CORES=free; nothing is bound");
        }
        mode
    })
}

/// Reads the mode and, in [`Mode::Fast`], which processors threads are
/// bound to, and has the layer's frame threads bound as they start. Called
/// once, before any title code runs.
pub fn start() {
    if bound_to().is_some() || recording_on() {
        vivivi_gpu::on_frame_thread(frame_thread);
    }
    if bound_to().is_some() {
        #[cfg(feature = "diagnostics")]
        vivivi_gpu::on_report(report);
    }
}

/// The processors the title's threads and the layer's frame threads are
/// bound to (the module's text): in [`Mode::Fast`] the host's better cores
/// within the process's processors, where they are fewer than those;
/// otherwise none, and nothing is bound.
fn bound_to() -> Option<usize> {
    static BOUND: OnceLock<Option<usize>> = OnceLock::new();
    *BOUND.get_or_init(|| if mode() == Mode::Fast { chosen() } else { None })
}

fn chosen() -> Option<usize> {
    let process = host!("kernel32.dll", "GetCurrentProcess": extern "system" fn() -> *mut c_void)();
    let get = host!("kernel32.dll", "GetProcessAffinityMask": extern "system" fn(*mut c_void, *mut usize, *mut usize) -> i32);
    let (mut allowed, mut system) = (0usize, 0usize);
    if get(process, &mut allowed, &mut system) == 0 {
        tracing::warn!("thread placement: the host would not say the process's processors; nothing is bound");
        return None;
    }
    let Some(better) = better() else {
        tracing::info!("thread placement: the host does not describe its cores in one group; nothing is bound");
        return None;
    };
    // (Inside what the process was started with.)
    let wanted = better & allowed as u64;
    if wanted == 0 || wanted == allowed as u64 {
        tracing::info!(
            processors = listed(allowed as u64),
            "thread placement: the host's cores are all alike to the process; nothing is bound"
        );
        return None;
    }
    tracing::info!(
        bound = listed(wanted),
        free = listed(allowed as u64),
        "thread placement: the title's threads and the layer's frame threads are bound to the host's better cores \
         as each starts; every other thread (pipeline compiles, the layer's writers, storage and XMA, the host \
         libraries' threads) runs on all of the process's processors"
    );
    Some(wanted as usize)
}

/// Whose a bound thread is.
#[derive(Clone, Copy)]
enum Side {
    Title,
    Layer,
}

/// Threads bound so far: the title's, the layer's frame threads; and binds
/// the host refused.
static BOUND_THREADS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

/// Binds `thread` to [`bound_to`]'s processors, if any.
fn bind(thread: *mut c_void, side: Side) {
    let Some(mask) = bound_to() else { return };
    let set = host!("kernel32.dll", "SetThreadAffinityMask": extern "system" fn(*mut c_void, usize) -> usize);
    if set(thread, mask) == 0 {
        if BOUND_THREADS[2].fetch_add(1, Relaxed) == 0 {
            tracing::warn!(
                error = %std::io::Error::last_os_error(),
                "thread placement: the host refused to bind a thread; it runs on all of the process's processors"
            );
        }
        return;
    }
    BOUND_THREADS[side as usize].fetch_add(1, Relaxed);
}

fn current_thread() -> *mut c_void {
    host!("kernel32.dll", "GetCurrentThread": extern "system" fn() -> *mut c_void)()
}

/// Binds the calling thread, one that runs title code, where the title's
/// threads run (the module's text). Called first by such a thread.
pub fn title_thread() {
    bind(current_thread(), Side::Title);
}

/// [`title_thread`] for a thread of the layer's that does a frame's work
/// (`vivivi_gpu::on_frame_thread`), raised with `VIVIVI_RECORD_PRIORITY=1`
/// ([`raise_frame_thread`]).
fn frame_thread() {
    bind(current_thread(), Side::Layer);
    raise_frame_thread();
}

type SetThreadSelectedCpuSetsFn = unsafe extern "system" fn(*mut c_void, *const u32, u32) -> i32;
type GetSystemCpuSetInformationFn =
    unsafe extern "system" fn(*mut u8, u32, *mut u32, *mut c_void, u32) -> i32;

/// Soft CPU-set preference for bulk background workers on uniform multi-core
/// CPUs (`>= 4` physical cores, e.g. Ryzen 5 5600 6C/12T): prefers the upper
/// half of physical cores via `SetThreadSelectedCpuSets` so background I/O,
/// pipeline compiles, and streaming workers avoid polluting cores `0..N/2`
/// L1/L2 caches while still allowing Windows to schedule them anywhere if
/// lower cores are idle. Disabled when `VIVIVI_BG_CPUSETS=0` or
/// `VIVIVI_CORES=free`, or on non-uniform CPUs where [`bound_to`] already
/// isolates the title's threads.
fn bg_cpu_sets() -> Option<(SetThreadSelectedCpuSetsFn, &'static [u32])> {
    static SETS: OnceLock<Option<(SetThreadSelectedCpuSetsFn, Vec<u32>)>> = OnceLock::new();
    SETS.get_or_init(|| {
        if mode() != Mode::Fast || bound_to().is_some() {
            return None;
        }
        if std::env::var("VIVIVI_BG_CPUSETS")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"))
        {
            tracing::info!("thread placement: background CPU-set preference disabled (VIVIVI_BG_CPUSETS=0)");
            return None;
        }
        let get_info_addr = crate::host::function("kernel32.dll", "GetSystemCpuSetInformation")?;
        let set_sets_addr = crate::host::function("kernel32.dll", "SetThreadSelectedCpuSets")?;
        // SAFETY: standard Win10+ kernel32.dll exports with the exact Win32 signatures.
        let get_info: GetSystemCpuSetInformationFn = unsafe { std::mem::transmute(get_info_addr) };
        let set_sets: SetThreadSelectedCpuSetsFn = unsafe { std::mem::transmute(set_sets_addr) };

        let process = host!("kernel32.dll", "GetCurrentProcess": extern "system" fn() -> *mut c_void)();
        let get_mask = host!("kernel32.dll", "GetProcessAffinityMask": extern "system" fn(*mut c_void, *mut usize, *mut usize) -> i32);
        let (mut allowed, mut system) = (0usize, 0usize);
        if get_mask(process, &mut allowed, &mut system) == 0 {
            return None;
        }
        let allowed_u64 = allowed as u64;

        let mut len = 0u32;
        // SAFETY: querying required buffer size with null buffer.
        unsafe { get_info(std::ptr::null_mut(), 0, &mut len, process, 0) };
        if len == 0 {
            return None;
        }
        let mut words = vec![0u64; (len as usize).div_ceil(8)];
        let mut returned = 0u32;
        // SAFETY: `words` is 8-byte aligned and holds at least `len` bytes.
        if unsafe { get_info(words.as_mut_ptr().cast::<u8>(), len, &mut returned, process, 0) } == 0
            || returned == 0
        {
            return None;
        }
        let bytes: Vec<u8> = words
            .iter()
            .flat_map(|w| w.to_le_bytes())
            .take(returned as usize)
            .collect();

        // Parse SYSTEM_CPU_SET_INFORMATION records (Type == 0 = CpuSetInformation):
        // offset 0: Size (u32), 4: Type (u32), 8: Id (u32), 12: Group (u16),
        // 14: LogicalProcessorIndex (u8), 15: CoreIndex (u8).
        let mut entries: Vec<(u8, u8, u32)> = Vec::new();
        let mut at = 0usize;
        while at + 8 <= bytes.len() {
            let size = word(&bytes, at, 4) as usize;
            if size < 8 || at + size > bytes.len() {
                break;
            }
            let kind = word(&bytes, at + 4, 4) as u32;
            if kind == 0 && size >= 20 {
                let id = word(&bytes, at + 8, 4) as u32;
                let group = word(&bytes, at + 12, 2) as u16;
                let logical = bytes[at + 14];
                let core = bytes[at + 15];
                if group == 0 && logical < 64 && (allowed_u64 >> logical) & 1 != 0 {
                    entries.push((core, logical, id));
                }
            }
            at += size;
        }

        let mut cores: Vec<u8> = entries.iter().map(|&(c, _, _)| c).collect();
        cores.sort_unstable();
        cores.dedup();
        if cores.len() < 4 {
            return None;
        }
        let split = cores.len() / 2;
        let upper = &cores[split..];
        let mut chosen: Vec<(u8, u32)> = entries
            .into_iter()
            .filter(|(c, _, _)| upper.contains(c))
            .map(|(_, logical, id)| (logical, id))
            .collect();
        chosen.sort_unstable_by_key(|&(logical, _)| logical);
        if chosen.is_empty() {
            return None;
        }
        let logical_mask = chosen.iter().fold(0u64, |m, &(l, _)| m | (1u64 << l));
        let ids: Vec<u32> = chosen.into_iter().map(|(_, id)| id).collect();
        tracing::info!(
            upper_cores = upper.len(),
            total_cores = cores.len(),
            logical = listed(logical_mask),
            "thread placement: background workers softly prefer upper physical cores (SetThreadSelectedCpuSets; VIVIVI_BG_CPUSETS)"
        );
        Some((set_sets, ids))
    })
    .as_ref()
    .map(|(f, ids)| (*f, ids.as_slice()))
}

/// Applies a soft CPU-set preference for bulk background worker threads
/// (`dstorage`, pipeline compilation, texture streaming, memory cleanup) so
/// they prefer the upper half of physical cores on uniform CPUs (`>= 4`
/// physical cores) without restricting Windows from scheduling them elsewhere
/// when lower cores are idle.
pub fn background_thread() {
    let Some((set_sets, ids)) = bg_cpu_sets() else {
        return;
    };
    // SAFETY: current thread pseudo-handle and valid CPU Set ID slice.
    let ok = unsafe { set_sets(current_thread(), ids.as_ptr(), ids.len() as u32) };
    if ok == 0 {
        static WARNED: std::sync::Once = std::sync::Once::new();
        WARNED.call_once(|| {
            tracing::warn!(
                error = %std::io::Error::last_os_error(),
                "thread placement: SetThreadSelectedCpuSets refused for a background thread"
            );
        });
    }
}

/// `VIVIVI_RECORD_PRIORITY=1` (lisan-al-gaib 2bf5cb99a, larp-amd #248): the title's
/// recording threads (those it places on console processors 8 to 12 alone) and the
/// layer's frame threads are raised to `THREAD_PRIORITY_HIGHEST`, the title's task
/// workers' priority. On the console the two kinds run on processors of their own; on a
/// host they share cores, and the task workers of the next frame took the cores from
/// the recording threads the render thread's chain waits on. On by default; `0` turns it off: priorities
/// as made.
fn recording_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        // On by default since 9 Dec (ag-opt: porch cap 60 +2.4 fps, 1% low +4.7; boat no regression;
        // captures alike). `0`/`off`/`false`: priorities as made, as before.
        let on = !std::env::var("VIVIVI_RECORD_PRIORITY")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"));
        tracing::info!(on, "perf: recording threads and the layer's frame threads raised to highest (VIVIVI_RECORD_PRIORITY)");
        on
    })
}

/// The console processors the title keeps its recording threads on (the render
/// phases' workers, `apps/vivivi/src/subrender.rs`), apart from its task workers.
const RECORDING_PROCESSORS: u64 = 0x1F00;

/// `THREAD_PRIORITY_HIGHEST`.
const PRIORITY_HIGHEST: i32 = 2;

/// Recording threads raised, raises refused, frame threads raised.
static RAISED: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

fn raise(thread: *mut c_void, which: usize) {
    // Never lowers: a thread the title made time-critical (15) stays so.
    let get = host!("kernel32.dll", "GetThreadPriority": extern "system" fn(*mut c_void) -> i32);
    if get(thread) >= PRIORITY_HIGHEST {
        return;
    }
    let set = host!("kernel32.dll", "SetThreadPriority": extern "system" fn(*mut c_void, i32) -> i32);
    if set(thread, PRIORITY_HIGHEST) == 0 {
        if RAISED[1].fetch_add(1, Relaxed) == 0 {
            tracing::warn!(error = %std::io::Error::last_os_error(), "VIVIVI_RECORD_PRIORITY: the host refused a raise");
        }
        return;
    }
    let n = RAISED[which].fetch_add(1, Relaxed) + 1;
    if n > 32 {
        return;
    }
    tracing::info!(n, kind = if which == 0 { "recording" } else { "frame" }, "VIVIVI_RECORD_PRIORITY: a thread raised to highest");
}

/// The level the title's render thread is raised to, if any (`VIVIVI_RENDER_PRIORITY`).
///
/// The title runs its render thread at above normal (1): the thread that begins a frame's
/// draws, hands the phases to the recording threads, then closes and enqueues every list
/// and ends the frame's draws, alone. On the console it shares no processor with the task
/// workers (highest, 2). On a host it does, and with the recording threads raised to
/// highest too ([`recording_on`]) it stood below sixteen threads: its enqueue work ran
/// about 60% of its time off the processor on porch, inside plain driver calls, and all
/// on it once raised (w59-spans-p, w60-rp15-p, 12 December).
/// `2` or `15`: raised to that at its first begin of the draws; `0`: left as the title
/// made it. Unset: [`RENDER_LEVEL`].
fn render_level() -> Option<i32> {
    static LEVEL: OnceLock<Option<i32>> = OnceLock::new();
    *LEVEL.get_or_init(|| {
        let level = match std::env::var("VIVIVI_RENDER_PRIORITY").ok().as_deref().map(str::trim) {
            Some("0" | "off" | "false") => None,
            Some("2") => Some(PRIORITY_HIGHEST),
            Some("15") => Some(15),
            _ => RENDER_LEVEL,
        };
        tracing::info!(?level, "perf: the title's render thread's priority (VIVIVI_RENDER_PRIORITY; none: as the title made it)");
        level
    })
}

/// Whether the render thread is raised ([`render_level`]): the phase hook is placed for it.
pub fn render_raised() -> bool {
    render_level().is_some()
}

/// [`render_level`] with nothing asked: highest, the level of the threads it shares the
/// processors with. Porch at the 30 cap, 150 s arms (12 December): the frame's serial path
/// (begin of the draws to the begin of the end phase) 24.6 to 25.9 ms as the title made it
/// (3 arms), 22.2 to 23.0 ms raised (2 arms at 15, 1 at 2, 1 with the recording threads at 15
/// too); frames of 12,000 draws and more 40.1 to 42.3 ms against 38.4 to 40.4. Time-critical
/// (15) gave nothing over highest.
const RENDER_LEVEL: Option<i32> = Some(PRIORITY_HIGHEST);

/// The calling thread begins a frame's draws: it is the title's render thread, raised
/// once ([`render_level`]; never lowered).
pub fn render_thread() {
    thread_local! {
        static SEEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    if SEEN.replace(true) {
        return;
    }
    let Some(level) = render_level() else { return };
    let thread = current_thread();
    let get = host!("kernel32.dll", "GetThreadPriority": extern "system" fn(*mut c_void) -> i32);
    let before = get(thread);
    if before >= level {
        return;
    }
    let set = host!("kernel32.dll", "SetThreadPriority": extern "system" fn(*mut c_void, i32) -> i32);
    let done = set(thread, level) != 0;
    tracing::info!(before, level, done, "VIVIVI_RENDER_PRIORITY: the title's render thread raised");
}

fn raise_frame_thread() {
    if recording_on() {
        raise(current_thread(), 2);
    }
}

/// A thread the title places on its recording processors alone is raised
/// ([`recording_on`]). Every distinct mask is said once with the thread's priority as
/// the title left it, so the raised set can be checked in the log.
fn recording_priority(thread: *mut c_void, mask: u64) {
    if !recording_on() || mask == 0 {
        return;
    }
    {
        static SAID: Mutex<Vec<u64>> = Mutex::new(Vec::new());
        let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
        if !said.contains(&mask) {
            said.push(mask);
            let get = host!("kernel32.dll", "GetThreadPriority": extern "system" fn(*mut c_void) -> i32);
            tracing::info!(
                console = listed(mask),
                priority = get(thread),
                recording = mask & !RECORDING_PROCESSORS == 0,
                "VIVIVI_RECORD_PRIORITY: the title places a thread"
            );
        }
    }
    if mask & !RECORDING_PROCESSORS == 0 {
        raise(thread, 0);
    }
}

/// The report's line, when threads were bound since the last one.
#[cfg(feature = "diagnostics")]
fn report() {
    static SAID: Mutex<[u64; 3]> = Mutex::new([0; 3]);
    let now: [u64; 3] = std::array::from_fn(|i| BOUND_THREADS[i].load(Relaxed));
    let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
    if *said == now {
        return;
    }
    *said = now;
    tracing::debug!(
        "thread placement: bound to the better cores so far: {} title threads, {} of the layer's frame threads; \
         {} binds refused",
        now[0],
        now[1],
        now[2]
    );
}

/// `CREATE_SUSPENDED`.
const CREATE_SUSPENDED: u32 = 4;

/// Maps `CreateThread` handle -> real guest engine thread entry RVA (when started
/// via the title's trampoline at `title+0x2215ea0`) so `SetThreadPriority` can
/// identify the title's audio mix worker and register it in MMCSS `"Pro Audio"`.
static THREAD_ENTRY_RVA: Mutex<Option<std::collections::HashMap<usize, usize>>> = Mutex::new(None);

fn record_thread_entry(
    thread: *mut c_void,
    start: *const c_void,
    parameter: *mut c_void,
) -> Option<usize> {
    if thread.is_null() || parameter.is_null() {
        return None;
    }
    let base = crate::runtime::main_image()?;
    if (start as usize).wrapping_sub(base) != 0x221_5ea0 {
        return None;
    }
    // SAFETY: title's thread-start wrapper block `[real_fn, real_arg, handle]`.
    let real_fn = unsafe { (parameter as *const usize).read_unaligned() };
    let rva = real_fn.wrapping_sub(base);
    let mut map = THREAD_ENTRY_RVA.lock().unwrap_or_else(|e| e.into_inner());
    map.get_or_insert_with(std::collections::HashMap::new)
        .insert(thread as usize, rva);
    Some(rva)
}

/// Preserves the title audio mixer's `TIME_CRITICAL` priority and schedules
/// MMCSS `"Pro Audio"` registration when it runs its first XMA read.
pub extern "system" fn SetThreadPriority(thread: *mut c_void, priority: i32) -> i32 {
    let set = host!("kernel32.dll", "SetThreadPriority": extern "system" fn(*mut c_void, i32) -> i32);
    #[cfg(windows)]
    {
        let rva = THREAD_ENTRY_RVA
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .and_then(|m| m.get(&(thread as usize)).copied());
        if let Some(rva) = rva
            && rva == super::audio::scheduling::TITLE_MIX_WORKER
            && let Some(policy) = super::audio::scheduling::title_policy(rva, priority)
        {
            let result = set(thread, policy.priority);
            super::audio::scheduling::note_mixer(thread, policy, result != 0);
            return result;
        }
    }
    set(thread, priority)
}

/// A title image's new thread, bound where the title's threads run (the
/// module's text) before it runs: created suspended, bound, then let go
/// unless the title asked for it suspended.
pub extern "system" fn CreateThread(
    attributes: *const c_void,
    stack: usize,
    start: *const c_void,
    parameter: *mut c_void,
    flags: u32,
    id: *mut u32,
) -> *mut c_void {
    let create = host!("kernel32.dll", "CreateThread": extern "system" fn(*const c_void, usize, *const c_void, *mut c_void, u32, *mut u32) -> *mut c_void);
    if bound_to().is_none() {
        let thread = create(attributes, stack, start, parameter, flags, id);
        let _ = record_thread_entry(thread, start, parameter);
        return thread;
    }
    let thread = create(attributes, stack, start, parameter, flags | CREATE_SUSPENDED, id);
    if thread.is_null() {
        return thread;
    }
    let _ = record_thread_entry(thread, start, parameter);
    bind(thread, Side::Title);
    if flags & CREATE_SUSPENDED == 0 {
        host!("kernel32.dll", "ResumeThread": extern "system" fn(*mut c_void) -> u32)(thread);
    }
    thread
}

/// Queries the current affinity mask of `thread` (for answering dropped
/// `SetThreadAffinityMask` calls without narrowing or erroring on console masks).
fn current_thread_affinity(thread: *mut c_void) -> usize {
    let get = host!("kernel32.dll", "GetThreadGroupAffinity": extern "system" fn(*mut c_void, *mut GroupAffinity) -> i32);
    let mut current = GroupAffinity {
        mask: 0,
        group: 0,
        reserved: [0; 3],
    };
    if get(thread, &mut current) != 0 && current.mask != 0 {
        return current.mask;
    }
    let process = host!("kernel32.dll", "GetCurrentProcess": extern "system" fn() -> *mut c_void)();
    let get_proc = host!("kernel32.dll", "GetProcessAffinityMask": extern "system" fn(*mut c_void, *mut usize, *mut usize) -> i32);
    let (mut allowed, mut system) = (0usize, 0usize);
    if get_proc(process, &mut allowed, &mut system) != 0 {
        allowed
    } else {
        0
    }
}

/// A title image's mask for a thread: in [`Mode::Fast`] and [`Mode::Free`] not
/// passed on — even on uniform CPUs (e.g. 6C/12T Ryzen 5 5600 where `bound_to()`
/// is `None`), because console masks like `0x3f00` include nonexistent CPUs
/// 12–13 and crowd audio/video threads onto CPUs 8–11 alongside background
/// workers. In [`Mode::Title`] the host's call runs as is.
pub extern "system" fn SetThreadAffinityMask(thread: *mut c_void, mask: usize) -> usize {
    static SAID: std::sync::Once = std::sync::Once::new();
    if mask == 0 {
        return host!("kernel32.dll", "SetThreadAffinityMask": extern "system" fn(*mut c_void, usize) -> usize)(thread, mask);
    }
    if mode() != Mode::Title {
        SAID.call_once(|| {
            tracing::debug!(
                asked = listed(mask as u64),
                "thread placement: a title image places a thread with SetThreadAffinityMask; not passed on"
            )
        });
        return bound_to().unwrap_or_else(|| current_thread_affinity(thread));
    }
    host!("kernel32.dll", "SetThreadAffinityMask": extern "system" fn(*mut c_void, usize) -> usize)(thread, mask)
}

fn host_cores() -> Result<[u64; CONSOLE_PROCESSORS], NoCores> {
    // (efficiency class, the core's processors)
    let found = classed_cores()?;
    // On a host with two kinds of core, the faster kind (the higher class).
    let fastest = found.iter().map(|core| core.0).max().ok_or(NoCores::NotTold)?;
    let mut masks: Vec<u64> = found.iter().filter(|core| core.0 == fastest && core.1 != 0).map(|core| core.1).collect();
    masks.sort_unstable_by_key(|mask| mask.trailing_zeros());
    if masks.len() < CONSOLE_PROCESSORS {
        return Err(NoCores::Few(masks.len()));
    }
    Ok(std::array::from_fn(|k| masks[k]))
}

/// The processors of `mask` as text: "8-12", "0-7, 13".
fn listed(mask: u64) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut n = 0;
    while n < 64 {
        if mask >> n & 1 == 0 {
            n += 1;
            continue;
        }
        let first = n;
        while n < 64 && mask >> n & 1 == 1 {
            n += 1;
        }
        out.push(if n - 1 == first { format!("{first}") } else { format!("{first}-{}", n - 1) });
    }
    out.join(", ")
}

/// What the layer does with a mask the title places a thread with, in
/// [`Mode::Title`].
enum Placed {
    /// A mask of console processors: these host processors.
    Host(u64),
    /// A mask of console processors on a host with no core for each: the
    /// thread is not placed.
    Dropped,
    /// Not console processors (no processor, or one past the console's:
    /// the title's mask of "all", which it makes from the host's own
    /// count): to the host as it is.
    AsItIs,
}

fn placed(mask: u64) -> Placed {
    if mask == 0 || mask >> CONSOLE_PROCESSORS != 0 {
        return Placed::AsItIs;
    }
    match cores() {
        Ok(cores) => Placed::Host(
            (0..CONSOLE_PROCESSORS).filter(|k| mask >> k & 1 == 1).fold(0, |host, k| host | cores[k]),
        ),
        Err(_) => Placed::Dropped,
    }
}

/// Says each mask of console processors the title places threads with once,
/// with what became of it.
fn said(mask: u64, host: Option<u64>, done: bool) {
    static SAID: Mutex<Vec<u64>> = Mutex::new(Vec::new());
    let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
    if said.contains(&mask) {
        return;
    }
    said.push(mask);
    match host {
        Some(host) => tracing::debug!(
            console = listed(mask),
            host = listed(host),
            accepted = done,
            "thread placement: the title places a thread on console processors; it runs on the host's"
        ),
        None => tracing::debug!(console = listed(mask), "thread placement: the title places a thread on console processors; not passed on"),
    }
}

/// The title's placement of a thread: not passed on, or translated from the
/// console's processors to the host's, by the mode (the module's text).
pub extern "system" fn SetThreadGroupAffinity(
    thread: *mut c_void,
    affinity: *const GroupAffinity,
    previous: *mut GroupAffinity,
) -> i32 {
    let set = host!("kernel32.dll", "SetThreadGroupAffinity": extern "system" fn(*mut c_void, *const GroupAffinity, *mut GroupAffinity) -> i32);
    if affinity.is_null() {
        return set(thread, affinity, previous);
    }
    // SAFETY: the title passes a `GROUP_AFFINITY`.
    let asked = unsafe { affinity.read_unaligned() };
    recording_priority(thread, asked.mask as u64);
    let placed = if mode() == Mode::Title { placed(asked.mask as u64) } else { Placed::Dropped };
    match placed {
        Placed::AsItIs => set(thread, affinity, previous),
        Placed::Host(mask) => {
            // (The group as the title has it: it reads the thread's own
            // first, and the cores are all of group 0.)
            let host = GroupAffinity { mask: mask as usize, ..asked };
            let done = set(thread, &host, previous);
            said(asked.mask as u64, Some(mask), done != 0);
            done
        }
        Placed::Dropped => {
            said(asked.mask as u64, None, true);
            if previous.is_null() {
                return 1;
            }
            // What the thread has, as the call would have told it.
            let get = host!("kernel32.dll", "GetThreadGroupAffinity": extern "system" fn(*mut c_void, *mut GroupAffinity) -> i32);
            get(thread, previous)
        }
    }
}

pub(crate) fn module() -> HleModule {
    HleModule {
        name: "placement",
        dlls: &[
            "kernel32.dll",
            "kernelbase.dll",
            "api-ms-win-core-processtopology-*",
            "api-ms-win-core-processthreads-*",
        ],
        exports: vec![
            hle_export!(SetThreadGroupAffinity),
            hle_export!(SetThreadAffinityMask),
            hle_export!(CreateThread),
            hle_export!(SetThreadPriority),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn set_thread_affinity_mask_drops_console_0x3f00_mask_without_pinning_or_failing() {
        let thread = current_thread();
        let before = current_thread_affinity(thread);
        assert_ne!(before, 0);
        // 0x3f00 asks for console CPUs 8..13 (invalid on 12-LP chips, crowds CPUs 8..11).
        let prev = SetThreadAffinityMask(thread, 0x3f00);
        assert_ne!(prev, 0, "console 0x3f00 mask must not fail");
        let after = current_thread_affinity(thread);
        assert_eq!(after, before, "console 0x3f00 mask must not pin or narrow thread affinity");
    }
}
