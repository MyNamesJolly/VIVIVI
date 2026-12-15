//! `VIVIVI_MODEL_TIMES=1` (14 December; off unless set): the title's model streaming timed,
//! from a model first wanted to it being resident and to its first drawable, with the model
//! loader's pools sampled once a frame. One report line every 5 s (with the other timers).
//!
//! The chain (native/model-detail-study.md, 14 December; this build only, every entry's first
//! bytes checked before it is hooked):
//! - the wish list `0x140004CE0(strm, &{u32* ids, u32 n}, u16 kind, u8 flags)`: the ids the
//!   frame wants (flags 8: urgent). A model's first wish stamps it;
//! - `SetModelLoaded` (archetype vt+0x70, `0x144F28D90` and its copy `0x140E48B40`;
//!   rcx the archetype, dl 1 loaded / 0 unloaded): its id is the archetype's local id
//!   (+0x58, 22 bits) plus the base of its module (type +0x84 & 7 in 1-3, the modules' table
//!   `0x146522390`, the base at module +8), as `0x144FD0D70` makes it;
//! - `CreateDrawable 0x144F3FDE0(entity)` (the archetype at entity +0x20): the first after a
//!   load closes the load;
//! - the request set `0x14266A030` (once a frame): the loader `*0x147BC5D90` sampled there
//!   (normal slots used +0x28 of 2,048, urgent +0xC0 of 256, free nodes +0xBBD0 of 256, active
//!   records +0x15C) with the needs-a-drawable request list (count `0x149F160C4`, cap
//!   `0x149F160C0`).
//!
//! The loader runs on the title's streaming loop thread (`0x142592C50`), the thread that also
//! plans the texture batches.
//!
//! `VIVIVI_MODEL_TIMES=pools` (15 December): the loader's pools only, without the wish, load and
//! drawable hooks (a thousand calls a frame and more in the city; their wish-to-load pairing does
//! not hold: most loads match no wish). Both forms also count the loader's passes and, at each
//! pass's start (`0x14507AF40`, on the streaming loop thread itself, so the list is not being
//! rebuilt meanwhile), the step its active records are at (`0x142593560`'s state, record +8 bits
//! 0-4: 0 dependencies and a slot, 1-2 a countdown, 3 ready to read, 4 the read running, 5
//! waiting for a node, 6 the node's work, 10 the dependencies, 11-12 placing, 13 done, 15 free).
//!
//! `VIVIVI_STREAM_PRIORITY=highest|above|normal` (15 December; off unless set; a trial): the
//! streaming loop thread is put at that priority at its first pass (and again if it is found at
//! another, every 64 passes; `vivivi_gpu::floor_pin`). The user's city drive (s28): the thread got
//! ~20% of a processor, ready and not running about two thirds of the time, with ~28% of its
//! samples in the floors' priority calls. At highest (s31) the loader kept up (passes per 5 s
//! 1,000-7,600 against 11-37, 11% more draws a frame) and frames were slower (27.1 against 29.1
//! fps); above normal stays under the frame's threads (highest), and its floors still raise it
//! there while it holds the layer's locks.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use vivivi_loader::callhook::{Regs, hook_entry};

/// The title build these addresses are of (its blake3, hex, start).
const IMAGE: &str = "b99f876b74d4a77f";
const WISH: usize = 0x4CE0;
const WISH_ENTRY: [u8; 6] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x55];
const LOADED: [usize; 2] = [0x4F2_8D90, 0xE4_8B40];
const LOADED_ENTRY: [u8; 6] = [0x8A, 0x81, 0x84, 0x00, 0x00, 0x00];
const DRAWABLE: usize = 0x4F3_FDE0;
const DRAWABLE_ENTRY: [u8; 6] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x54];
const REQUEST_SET: usize = 0x266_A030;
const REQUEST_SET_ENTRY: [u8; 5] = [0x55, 0x41, 0x57, 0x41, 0x56];
const MODULES: usize = 0x652_2390;
const LOADER: usize = 0x7BC_5D90;
/// The loader's pass start (rcx the loader); it rebuilds the active list (+0x160, count +0x15C).
const PASS: usize = 0x507_AF40;
const PASS_ENTRY: [u8; 8] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54];
const LIST_COUNT: usize = 0x9F1_60C4;
const LIST_CAP: usize = 0x9F1_60C0;

static BASE: OnceLock<usize> = OnceLock::new();
/// Ids wanted and not yet loaded: when first wanted, and whether that wish was urgent.
static WANTED: Mutex<Option<HashMap<u32, (Instant, bool)>>> = Mutex::new(None);
/// Archetypes loaded and not drawn since: when loaded.
static LOADED_AT: Mutex<Option<HashMap<usize, Instant>>> = Mutex::new(None);
static WANT_US: Mutex<Vec<u32>> = Mutex::new(Vec::new());
static URGENT_US: Mutex<Vec<u32>> = Mutex::new(Vec::new());
static DRAW_US: Mutex<Vec<u32>> = Mutex::new(Vec::new());
/// 0 wish calls, 1 ids in them, 2 new wants, 3 most ids in one call, 4 loads, 5 unloads,
/// 6 loads never wished (in this timer's sight), 7 drawables made, 8 first drawables after a
/// load, 9 urgent wish calls, 10 frames sampled.
static N: [AtomicU64; 11] = [const { AtomicU64::new(0) }; 11];
/// Per window: most normal slots used, most urgent slots used, most active records, most in the
/// request list, the request list's cap; fewest free nodes.
static MOST: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];
static FEWEST_NODES: AtomicU64 = AtomicU64::new(u64::MAX);
/// Frames in the window with every normal slot taken (2,048) or no node free.
static FULL: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
/// Per window: the loader's passes, the active records summed over them by step (state 0-15)
/// (state 0-31; the title knows 0-15) and the most in each step at one pass start.
static PASSES: AtomicU64 = AtomicU64::new(0);
static AT_STEP: [AtomicU64; 32] = [const { AtomicU64::new(0) }; 32];
static MOST_AT_STEP: [AtomicU64; 32] = [const { AtomicU64::new(0) }; 32];
/// The streaming loop thread (its id) once pinned; passes seen on any other thread.
static PINNED: AtomicU64 = AtomicU64::new(0);
static OTHER_THREAD_PASSES: AtomicU64 = AtomicU64::new(0);

/// 0 off, 1 everything, 2 the pools only.
fn mode() -> u8 {
    static MODE: OnceLock<u8> = OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("VIVIVI_MODEL_TIMES").as_deref().map(str::trim) {
        Ok("1") => 1,
        Ok("pools") => 2,
        _ => 0,
    })
}

fn on() -> bool {
    mode() != 0
}

/// The streaming loop thread's priority asked for (`VIVIVI_STREAM_PRIORITY`), if any.
fn pin_level() -> Option<i32> {
    static LEVEL: OnceLock<Option<i32>> = OnceLock::new();
    *LEVEL.get_or_init(|| match std::env::var("VIVIVI_STREAM_PRIORITY").map(|v| v.trim().to_ascii_lowercase()) {
        Ok(v) if v == "highest" => Some(2),
        Ok(v) if v == "above" => Some(1),
        Ok(v) if v == "normal" => Some(0),
        _ => None,
    })
}

fn pin_on() -> bool {
    pin_level().is_some()
}

/// Hooks the chain (before any title code runs).
pub fn install(blake3_hex: &str, base: usize) {
    if !(on() || pin_on()) || !blake3_hex.starts_with(IMAGE) || BASE.set(base).is_err() {
        return;
    }
    let all: [(&str, usize, &[u8], vivivi_loader::callhook::Before); 6] = [
        ("wish list", WISH, &WISH_ENTRY, wish),
        ("model loaded", LOADED[0], &LOADED_ENTRY, loaded),
        ("model loaded (copy)", LOADED[1], &LOADED_ENTRY, loaded),
        ("drawable made", DRAWABLE, &DRAWABLE_ENTRY, drawable),
        ("request set", REQUEST_SET, &REQUEST_SET_ENTRY, frame),
        ("loader pass", PASS, &PASS_ENTRY, pass),
    ];
    let hooks = match mode() {
        1 => &all[..],
        2 => &all[4..],
        _ => &all[5..],
    };
    let mut placed = 0;
    for &(name, rva, entry, before) in hooks {
        // SAFETY: the title's mapped code, no title thread runs yet; the first bytes are checked.
        match unsafe { hook_entry(base + rva, entry, before) } {
            Ok(()) => placed += 1,
            Err(e) => tracing::info!(error = %e, name, "model streaming timer: not hooked"),
        }
    }
    if let Some(level) = pin_level() {
        tracing::info!(
            level,
            "perf: the title's streaming loop thread at a priority of its own from its first pass (VIVIVI_STREAM_PRIORITY)"
        );
    }
    if on() {
        tracing::info!(placed, "model streaming: the title's model loads are timed (VIVIVI_MODEL_TIMES)");
        vivivi_gpu::on_timed_report(report);
    }
}

/// The loader's pass start, on the streaming loop thread: the thread pinned
/// (`VIVIVI_STREAM_PRIORITY`) and the active records counted by step (`VIVIVI_MODEL_TIMES`).
unsafe extern "C" fn pass(regs: *mut Regs) {
    // SAFETY: the saved registers of the call.
    let loader = unsafe { (*regs).rcx as usize };
    let n = PASSES.fetch_add(1, Relaxed);
    if let Some(level) = pin_level() {
        use windows_sys::Win32::System::Threading::{GetCurrentThread, GetCurrentThreadId, GetThreadPriority};
        // SAFETY: the calling thread's own id.
        let me = u64::from(unsafe { GetCurrentThreadId() });
        let pinned = PINNED.load(Relaxed);
        if pinned == 0 {
            // SAFETY: the calling thread's pseudo handle; its own priority only.
            let was = unsafe { GetThreadPriority(GetCurrentThread()) };
            if vivivi_gpu::floor_pin(level) {
                PINNED.store(me, Relaxed);
                tracing::info!(thread = me, was, level, "perf: the title's streaming loop thread is at its own priority now");
            }
        } else if pinned != me {
            OTHER_THREAD_PASSES.fetch_add(1, Relaxed);
        } else if n % 64 == 0 {
            // SAFETY: the calling thread's pseudo handle; its own priority only (not raised here:
            // the pass starts outside any call into the layer).
            if unsafe { GetThreadPriority(GetCurrentThread()) } != level {
                vivivi_gpu::floor_pin(level);
            }
        }
    }
    if !on() || loader == 0 {
        return;
    }
    // SAFETY: the loader's active list as its own thread left it at the last pass (this is that
    // thread, before the pass rebuilds it): count +0x15C, the records' pointers at +0x160.
    unsafe {
        let (count, list) = (read::<u32>(loader + 0x15C) as usize, read::<usize>(loader + 0x160));
        if list == 0 || count > 8192 {
            return;
        }
        let mut at = [0u64; 32];
        for i in 0..count {
            let record = read::<usize>(list + i * 8);
            if record != 0 {
                at[(read::<u32>(record + 8) & 0x1F) as usize] += 1;
            }
        }
        for (i, &k) in at.iter().enumerate() {
            if k != 0 {
                AT_STEP[i].fetch_add(k, Relaxed);
                MOST_AT_STEP[i].fetch_max(k, Relaxed);
            }
        }
    }
}

fn us(from: Instant) -> u32 {
    from.elapsed().as_micros().min(u128::from(u32::MAX)) as u32
}

/// # Safety
/// `at` is a readable title address.
unsafe fn read<T: Copy>(at: usize) -> T {
    // SAFETY: as the caller says.
    unsafe { std::ptr::read_unaligned(at as *const T) }
}

unsafe extern "C" fn wish(regs: *mut Regs) {
    // SAFETY: the saved registers of the call; the list as the title passes it.
    let (list, urgent) = unsafe { ((*regs).rdx as usize, (*regs).r9 & 8 != 0) };
    if list == 0 {
        return;
    }
    // SAFETY: {u32* ids, u32 n}, the title's.
    let (ids, n) = unsafe { (read::<usize>(list), read::<u32>(list + 8) as usize) };
    N[0].fetch_add(1, Relaxed);
    N[9].fetch_add(u64::from(urgent), Relaxed);
    if ids == 0 || n == 0 || n > 100_000 {
        return;
    }
    N[1].fetch_add(n as u64, Relaxed);
    N[3].fetch_max(n as u64, Relaxed);
    // SAFETY: n ids of the title's, read as it reads them.
    let ids = unsafe { std::slice::from_raw_parts(ids as *const u32, n) };
    let now = Instant::now();
    let mut new = 0;
    let mut g = WANTED.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(HashMap::new);
    if m.len() > 500_000 {
        return;
    }
    for &id in ids {
        m.entry(id & 0x0FFF_FFFF).or_insert_with(|| {
            new += 1;
            (now, urgent)
        });
    }
    N[2].fetch_add(new, Relaxed);
}

/// The streaming id of an archetype (`0x144FD0D70`), if it has one.
///
/// # Safety
/// `archetype` is the title's archetype.
unsafe fn model_id(base: usize, archetype: usize) -> Option<u32> {
    // SAFETY: the archetype's fields and the modules' table, as the title reads them.
    unsafe {
        let local = read::<u32>(archetype + 0x58) & 0x3F_FFFF;
        let kind = read::<u8>(archetype + 0x84) & 7;
        if local == 0x3F_FFFF || !(1..=3).contains(&kind) {
            return None;
        }
        let module = read::<usize>(base + MODULES + usize::from(kind - 1) * 8);
        if module == 0 {
            return None;
        }
        Some(local.wrapping_add(read::<u32>(module + 8)) & 0x0FFF_FFFF)
    }
}

unsafe extern "C" fn loaded(regs: *mut Regs) {
    let Some(&base) = BASE.get() else {
        return;
    };
    // SAFETY: the saved registers of the call.
    let (archetype, on) = unsafe { ((*regs).rcx as usize, (*regs).rdx & 0xFF != 0) };
    if archetype == 0 {
        return;
    }
    if !on {
        N[5].fetch_add(1, Relaxed);
        LOADED_AT.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).remove(&archetype);
        return;
    }
    N[4].fetch_add(1, Relaxed);
    // SAFETY: the archetype the title passes.
    let wanted = unsafe { model_id(base, archetype) }
        .and_then(|id| WANTED.lock().unwrap_or_else(|e| e.into_inner()).as_mut().and_then(|m| m.remove(&id)));
    match wanted {
        Some((at, urgent)) => (if urgent { &URGENT_US } else { &WANT_US })
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(us(at)),
        None => {
            N[6].fetch_add(1, Relaxed);
        }
    }
    LOADED_AT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(HashMap::new)
        .insert(archetype, Instant::now());
}

unsafe extern "C" fn drawable(regs: *mut Regs) {
    // SAFETY: the saved registers of the call.
    let entity = unsafe { (*regs).rcx as usize };
    if entity == 0 {
        return;
    }
    N[7].fetch_add(1, Relaxed);
    // SAFETY: the entity the title passes; its archetype at +0x20.
    let archetype = unsafe { read::<usize>(entity + 0x20) };
    let at = LOADED_AT.lock().unwrap_or_else(|e| e.into_inner()).as_mut().and_then(|m| m.remove(&archetype));
    if let Some(at) = at {
        N[8].fetch_add(1, Relaxed);
        DRAW_US.lock().unwrap_or_else(|e| e.into_inner()).push(us(at));
    }
}

unsafe extern "C" fn frame(_: *mut Regs) {
    let Some(&base) = BASE.get() else {
        return;
    };
    N[10].fetch_add(1, Relaxed);
    // SAFETY: the title's globals and its loader, read as plain values (a torn read only blurs
    // a figure of a report).
    unsafe {
        let loader = read::<usize>(base + LOADER);
        if loader != 0 {
            let (normal, urgent, active, nodes) = (
                read::<u32>(loader + 0x28),
                read::<u32>(loader + 0xC0),
                read::<u32>(loader + 0x15C),
                read::<u32>(loader + 0xBBD0),
            );
            MOST[0].fetch_max(u64::from(normal), Relaxed);
            MOST[1].fetch_max(u64::from(urgent), Relaxed);
            MOST[2].fetch_max(u64::from(active), Relaxed);
            FEWEST_NODES.fetch_min(u64::from(nodes), Relaxed);
            FULL[0].fetch_add(u64::from(normal >= 2048), Relaxed);
            FULL[1].fetch_add(u64::from(nodes == 0), Relaxed);
        }
        MOST[3].fetch_max(u64::from(read::<u32>(base + LIST_COUNT)), Relaxed);
        MOST[4].store(u64::from(read::<u32>(base + LIST_CAP)), Relaxed);
    }
}

fn spread(list: &Mutex<Vec<u32>>) -> String {
    let mut v = std::mem::take(&mut *list.lock().unwrap_or_else(|e| e.into_inner()));
    if v.is_empty() {
        return "none".into();
    }
    v.sort_unstable();
    let at = |p: f64| v[((v.len() - 1) as f64 * p) as usize] as f64 / 1e3;
    format!("{}, median {:.0} ms, 90% {:.0}, 99% {:.0}, longest {:.0}", v.len(), at(0.5), at(0.9), at(0.99), at(1.0))
}

fn report() {
    let (wanting, oldest, urgent_wanting) = {
        let mut g = WANTED.lock().unwrap_or_else(|e| e.into_inner());
        let m = g.get_or_insert_with(HashMap::new);
        m.retain(|_, (at, _)| at.elapsed().as_secs() < 120);
        (
            m.len(),
            m.values().map(|(at, _)| at.elapsed().as_secs_f64()).fold(0.0, f64::max),
            m.values().filter(|(_, u)| *u).count(),
        )
    };
    {
        let mut g = LOADED_AT.lock().unwrap_or_else(|e| e.into_inner());
        g.get_or_insert_with(HashMap::new).retain(|_, at| at.elapsed().as_secs() < 120);
    }
    let n: [u64; 11] = std::array::from_fn(|i| N[i].swap(0, Relaxed));
    let most: [u64; 5] = std::array::from_fn(|i| if i == 4 { MOST[i].load(Relaxed) } else { MOST[i].swap(0, Relaxed) });
    let nodes = FEWEST_NODES.swap(u64::MAX, Relaxed);
    let full: [u64; 2] = std::array::from_fn(|i| FULL[i].swap(0, Relaxed));
    let passes = PASSES.swap(0, Relaxed);
    let steps = (0..32)
        .filter_map(|i| {
            let (sum, most) = (AT_STEP[i].swap(0, Relaxed), MOST_AT_STEP[i].swap(0, Relaxed));
            (most != 0).then(|| format!("{i}: {:.0} (most {most})", sum as f64 / passes.max(1) as f64))
        })
        .collect::<Vec<_>>()
        .join(", ");
    let others = OTHER_THREAD_PASSES.swap(0, Relaxed);
    tracing::info!(
        "model streaming (VIVIVI_MODEL_TIMES), in the window: {} wish calls ({} urgent), {} ids, most in one {}, {} newly \
         wanted; loaded {} (never wished {}), unloaded {}; first wanted -> loaded: {}; urgent: {}; wanted and not loaded \
         now {} ({} urgent, oldest {:.1} s); loaded -> first drawable: {} ({} drawables made); loader over {} frames: \
         normal slots most {} of 2048 (all taken in {} frames), urgent most {} of 256, active records most {}, free \
         nodes fewest {} of 256 (none in {} frames); needs-a-drawable list most {} of {}; loader passes {} (on \
         another thread than the pinned one {}), active records at a pass start by step (average, most): {}",
        n[0],
        n[9],
        n[1],
        n[3],
        n[2],
        n[4],
        n[6],
        n[5],
        spread(&WANT_US),
        spread(&URGENT_US),
        wanting,
        urgent_wanting,
        oldest,
        spread(&DRAW_US),
        n[7],
        n[10],
        most[0],
        full[0],
        most[1],
        most[2],
        if nodes == u64::MAX { 0 } else { nodes },
        full[1],
        most[3],
        most[4],
        passes,
        others,
        if steps.is_empty() { "none".into() } else { steps },
    );
}
