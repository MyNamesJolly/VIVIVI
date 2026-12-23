//! More recording threads than the title's build has: eight, or what
//! `VIVIVI_SUBRENDER_WORKERS` asks (6 to 8; 5 leaves the title as it is).
//!
//! The title records its parallel render phases on five threads, a count
//! compiled into it: its per-thread data are static arrays of five (by the
//! index byte in the thread's TLS block) or six (by index + flag, the
//! render thread first), addressed from some four thousand instructions,
//! and a setter called off those threads changes all six elements with
//! code written out six times. What is done about each, before the title
//! runs (the arrays first, the count last):
//!
//! 1. Every such array is moved to memory near the image with room behind
//!    it, and every instruction that addresses it is aimed there
//!    (`vivivi_loader::move_data`, which finds them itself and refuses on
//!    a count the build's table does not give). The first elements stay as
//!    they are laid out, so the title's code for its own five is unchanged.
//! 2. An added thread gets an index byte the build never used
//!    (`vivivi_game::subrender`, `added`), so its elements lie in that
//!    room, and the title's indexed code serves it as written.
//! 3. The setters that change "all six" are detoured to a thunk that runs
//!    each again for every added element (`vivivi_loader`, `replay`), from
//!    the first start of the recording threads on.
//! 4. What the title counts or encodes by thread: the count itself, the
//!    index byte a thread is given, the waiter's tag in a task's budget
//!    word (the thread's number, so it stays in four bits), the ranks that
//!    have a page reservation, and the mask of slots its contexts take in
//!    the textures' state records (a byte: eight threads at most). A record
//!    has two pointers for each of five such slots; an added thread's are
//!    kept here, by the record's address (`track_cell`).
//! 5. Arrays inside objects (the particle manager's, the async queue's
//!    events, the render-phase objects' viewports): the object is made
//!    longer and the added elements lie behind its end, or the array is
//!    used at its end. Where the title builds or rewrites an array element
//!    by element, with code written out for five, the added elements are
//!    done right after its last (`vivivi_loader::call_after`): the same
//!    call, or a copy of the last element where the title makes them alike.
//!
//! Async compute is turned off by the title's own switch: each recording
//! thread would have a second context for it, and the title has twelve
//! track slots for all its contexts (the render thread's and five threads'
//! two each are eleven).
//!
//! After the arrays are moved, a step that fails leaves the title's count
//! at five: the moved arrays alone change nothing it does.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use vivivi_game::subrender::{Act, By, Fill, Subrender, Table};

/// The build's recording threads, and the elements it has by slot.
const BUILT: usize = 5;

struct Live {
    table: &'static Subrender,
    base: usize,
    /// Where each of the table's arrays is now.
    homes: Vec<usize>,
    /// The index bytes of the threads added.
    added: &'static [u8],
}

static LIVE: OnceLock<Live> = OnceLock::new();

/// The element of an added thread (its number among the added ones, its
/// index byte) in an array addressed by `by`.
fn element(by: By, k: usize, index: u8) -> usize {
    match by {
        By::Slot => index as usize + 1,
        By::Worker => index as usize,
        By::Thread | By::Rank => BUILT + k,
    }
}

/// The elements the build has in an array, and the elements it gets.
fn elements(by: By, highest: u8) -> (usize, usize) {
    match by {
        By::Slot => (BUILT + 1, highest as usize + 2),
        By::Worker => (BUILT, highest as usize + 1),
        By::Thread | By::Rank => (BUILT, 16),
    }
}

/// The bytes a moved array gets: every row where it is, and the last one
/// as long as the highest element needs.
fn room(t: &Table, highest: u8) -> usize {
    let (built, all) = elements(t.by, highest);
    t.len - built * t.stride + all * t.stride
}

impl Live {
    /// Calls `each` with the address of every added thread's element in
    /// every row of array `i`, and of the build's last element in that row.
    fn added_elements(&self, i: usize, mut each: impl FnMut(usize, usize)) {
        let t = &self.table.tables[i];
        let (built, _) = elements(t.by, 0);
        for &row in t.rows {
            let first = self.homes[i] + row;
            for (k, &index) in self.added.iter().enumerate() {
                each(first + element(t.by, k, index) * t.stride, first + (built - 1) * t.stride);
            }
        }
    }
}

/// Fast non-cryptographic hasher for pointer/tuple keys in `TRACK` shards and TLS maps.
#[derive(Default)]
struct FastHash(u64);

impl std::hash::Hasher for FastHash {
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0.rotate_left(5) ^ u64::from(b)).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
    }
    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.0 = (self.0.rotate_left(5) ^ (i as u64)).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

type FastMap<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<FastHash>>;

const TRACK_SHARDS: usize = 64;
const TRACK_TLS_SLOTS: usize = 512;

#[inline]
fn track_hash(entry: usize) -> usize {
    ((entry >> 6).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 55) as usize
}

/// The pointers a texture's state record would hold for the queue slots
/// behind the build's five (two for each: `first_use_rec`, `worker_xrec`),
/// by the record's address, sharded across 64 locks. A record's cells are
/// never taken away: the title clears a record it allocates, and so are
/// they then (in place), which lets each recording thread cache `(entry, ptr)`
/// lock-free in TLS forever.
static TRACK: [std::sync::RwLock<Option<FastMap<usize, &'static [std::sync::atomic::AtomicU64; 6]>>>;
    TRACK_SHARDS] = [const { std::sync::RwLock::new(None) }; TRACK_SHARDS];

thread_local! {
    static TRACK_TLS: std::cell::UnsafeCell<[(usize, *const [std::sync::atomic::AtomicU64; 6]); TRACK_TLS_SLOTS]> =
        const { std::cell::UnsafeCell::new([(0, std::ptr::null()); TRACK_TLS_SLOTS]) };
    static LOCAL_SHADOW_VIEWS: std::cell::RefCell<FastMap<(usize, usize, usize), usize>> =
        std::cell::RefCell::new(FastMap::default());
}

/// Where record `entry` keeps pointer `kind` (0, 1) of queue slot `slot`
/// (5 to 7).
extern "C" fn track_cell(entry: usize, slot: usize, kind: usize) -> *const std::sync::atomic::AtomicU64 {
    let at = ((slot - BUILT) * 2 + kind).min(5);
    let h = track_hash(entry);
    let tls_slot = h & (TRACK_TLS_SLOTS - 1);
    let cached = TRACK_TLS.with(|cell| {
        // SAFETY: thread-local cell, accessed only inside this non-reentrant
        // leaf function without holding any reference across calls.
        let entry_ref = unsafe { &(*cell.get())[tls_slot] };
        if entry_ref.0 == entry && !entry_ref.1.is_null() {
            Some(entry_ref.1)
        } else {
            None
        }
    });
    if let Some(cells) = cached {
        // SAFETY: `cells` came from a leaked `&'static [AtomicU64; 6]`.
        return unsafe { &(*cells)[at] };
    }
    let shard = &TRACK[h & (TRACK_SHARDS - 1)];
    let cells: &'static [std::sync::atomic::AtomicU64; 6] =
        if let Some(cells) = shard.read().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|map| map.get(&entry).copied()) {
            cells
        } else {
            let mut map = shard.write().unwrap_or_else(|e| e.into_inner());
            *map.get_or_insert_with(Default::default)
                .entry(entry)
                .or_insert_with(|| Box::leak(Box::new([const { std::sync::atomic::AtomicU64::new(0) }; 6])))
        };
    let ptr = cells as *const [std::sync::atomic::AtomicU64; 6];
    TRACK_TLS.with(|cell| {
        // SAFETY: thread-local cell, single mutable write.
        unsafe { (*cell.get())[tls_slot] = (entry, ptr) };
    });
    &cells[at]
}

/// After the title cleared a record it just allocated (`entry`).
fn track_made(entry: usize, _: usize) {
    let shard = &TRACK[track_hash(entry) & (TRACK_SHARDS - 1)];
    if let Some(cells) = shard.read().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|map| map.get(&entry)) {
        for cell in cells.iter() {
            cell.store(0, Ordering::Relaxed);
        }
    }
}

/// A view as the title keeps it (`rage_tex_view`): the texture at +8, the
/// range of its last transition at +0x12, its descriptor at +0x18.
#[repr(C, align(16))]
struct View([u8; 32]);

/// The view of target `index` of the row at `row` for the thread whose
/// index byte is `scaled / 16`. The title's five views of a target differ
/// in nothing but the range each thread writes before it uses its own
/// (they have one descriptor), and a use begins and ends within one call
/// on one thread: an added thread's is a copy of the first thread's, taken
/// again at every use so that it follows the title's making the views anew.
extern "C" fn shadow_view(row: usize, scaled: usize, index: usize) -> usize {
    let key = (row, scaled >> 4, index);
    let view = LOCAL_SHADOW_VIEWS.with(|cell| {
        let mut map = cell.borrow_mut();
        *map.entry(key)
            .or_insert_with(|| Box::leak(Box::new(View([0; 32]))) as *mut View as usize)
    });
    unsafe {
        let first = *((*(row as *const usize) + index * 8) as *const usize);
        std::ptr::copy_nonoverlapping(first as *const u8, view as *mut u8, 32);
    }
    view
}

unsafe extern "C" {
    fn vivivi_shadow_view_r12();
    fn vivivi_shadow_view_r15();
    fn vivivi_track_load_first();
    fn vivivi_track_store_first();
    fn vivivi_track_clear_second();
    fn vivivi_track_load_second();
    fn vivivi_track_store_second();
    fn vivivi_track_clear_first();
}

// One routine for each of the six instructions (`track_slots`), called in
// its place: the instruction itself for a slot below five, else the same
// on the cell `track_cell` gives. `vivivi_track_cell` takes the record,
// the slot and the kind on the stack, returns the cell in rax and keeps
// every other register and the flags; the two that clear keep the flags
// themselves, the others stand before a `test` or a `cmp`.
std::arch::global_asm!(
    "
    .globl vivivi_track_cell
vivivi_track_cell:
    pushfq
    push rbp
    mov rbp, rsp
    push rcx
    push rdx
    push r8
    push r9
    push r10
    push r11
    lea rsp, [rsp - 0x80]
    and rsp, -16
    movups [rsp + 0x20], xmm0
    movups [rsp + 0x30], xmm1
    movups [rsp + 0x40], xmm2
    movups [rsp + 0x50], xmm3
    movups [rsp + 0x60], xmm4
    movups [rsp + 0x70], xmm5
    mov rcx, [rbp + 40]
    mov rdx, [rbp + 32]
    mov r8, [rbp + 24]
    call {cell}
    movups xmm0, [rsp + 0x20]
    movups xmm1, [rsp + 0x30]
    movups xmm2, [rsp + 0x40]
    movups xmm3, [rsp + 0x50]
    movups xmm4, [rsp + 0x60]
    movups xmm5, [rsp + 0x70]
    lea rsp, [rbp - 48]
    pop r11
    pop r10
    pop r9
    pop r8
    pop rdx
    pop rcx
    pop rbp
    popfq
    ret

    .globl vivivi_shadow_view
vivivi_shadow_view:
    pushfq
    push rbp
    mov rbp, rsp
    push rcx
    push rdx
    push r8
    push r9
    push r10
    push r11
    lea rsp, [rsp - 0x80]
    and rsp, -16
    movups [rsp + 0x20], xmm0
    movups [rsp + 0x30], xmm1
    movups [rsp + 0x40], xmm2
    movups [rsp + 0x50], xmm3
    movups [rsp + 0x60], xmm4
    movups [rsp + 0x70], xmm5
    mov rcx, [rbp + 40]
    mov rdx, [rbp + 32]
    mov r8, [rbp + 24]
    call {view}
    movups xmm0, [rsp + 0x20]
    movups xmm1, [rsp + 0x30]
    movups xmm2, [rsp + 0x40]
    movups xmm3, [rsp + 0x50]
    movups xmm4, [rsp + 0x60]
    movups xmm5, [rsp + 0x70]
    lea rsp, [rbp - 48]
    pop r11
    pop r10
    pop r9
    pop r8
    pop rdx
    pop rcx
    pop rbp
    popfq
    ret

    .globl vivivi_shadow_view_r12
vivivi_shadow_view_r12:
    pushfq
    cmp eax, 80
    jae 1f
    mov rax, [rax + rdx]
    mov r12, [rax + rcx*8]
    popfq
    ret
1:  push rdx
    push rax
    push rcx
    call vivivi_shadow_view
    lea rsp, [rsp + 24]
    mov r12, rax
    popfq
    ret

    .globl vivivi_shadow_view_r15
vivivi_shadow_view_r15:
    pushfq
    cmp eax, 80
    jae 1f
    mov rax, [rax + rdx]
    mov r15, [rax + rcx*8]
    popfq
    ret
1:  push rdx
    push rax
    push rcx
    call vivivi_shadow_view
    lea rsp, [rsp + 24]
    mov r15, rax
    popfq
    ret

    .globl vivivi_track_load_first
vivivi_track_load_first:
    cmp edi, 5
    jae 1f
    mov r12, [r13 + rdi*8]
    ret
1:  push rax
    push r13
    push rdi
    push 0
    call vivivi_track_cell
    lea rsp, [rsp + 24]
    mov r12, [rax]
    pop rax
    ret

    .globl vivivi_track_store_first
vivivi_track_store_first:
    cmp edi, 5
    jae 1f
    mov [r13 + rdi*8], r12
    ret
1:  push rax
    push r13
    push rdi
    push 0
    call vivivi_track_cell
    lea rsp, [rsp + 24]
    mov [rax], r12
    pop rax
    ret

    .globl vivivi_track_clear_second
vivivi_track_clear_second:
    pushfq
    cmp edi, 5
    jae 1f
    mov qword ptr [r13 + rdi*8 + 0x28], 0
    popfq
    ret
1:  push rax
    push r13
    push rdi
    push 1
    call vivivi_track_cell
    lea rsp, [rsp + 24]
    mov qword ptr [rax], 0
    pop rax
    popfq
    ret

    .globl vivivi_track_load_second
vivivi_track_load_second:
    cmp r12d, 5
    jae 1f
    mov rbx, [r14 + r12*8 + 0x28]
    ret
1:  push rax
    push r14
    push r12
    push 1
    call vivivi_track_cell
    lea rsp, [rsp + 24]
    mov rbx, [rax]
    pop rax
    ret

    .globl vivivi_track_store_second
vivivi_track_store_second:
    cmp r12d, 5
    jae 1f
    mov [r14 + r12*8 + 0x28], rbx
    ret
1:  push rax
    push r14
    push r12
    push 1
    call vivivi_track_cell
    lea rsp, [rsp + 24]
    mov [rax], rbx
    pop rax
    ret

    .globl vivivi_track_clear_first
vivivi_track_clear_first:
    pushfq
    cmp r12d, 5
    jae 1f
    mov qword ptr [r14 + r12*8], 0
    popfq
    ret
1:  push rax
    push r14
    push r12
    push 0
    call vivivi_track_cell
    lea rsp, [rsp + 24]
    mov qword ptr [rax], 0
    pop rax
    popfq
    ret
    ",
    cell = sym track_cell,
    view = sym shadow_view,
);

/// `frame_run_render_phases` as it was.
static RUN_PHASES: AtomicUsize = AtomicUsize::new(0);

/// In place of `frame_run_render_phases(list)`, whose first call makes the
/// recording threads: before that call, the added threads' elements of the
/// arrays marked so become copies of the build's last one (which no thread
/// has had for its own yet), their wait semaphores are made, and the
/// setters start to run for them too.
extern "system" fn run_phases(list: usize, b: usize, c: usize, d: usize) -> u64 {
    static FIRST: std::sync::Once = std::sync::Once::new();
    FIRST.call_once(|| {
        let Some(live) = LIVE.get() else { return };
        let s = live.table;
        for (i, t) in s.tables.iter().enumerate() {
            if t.fill == Fill::Copy {
                // SAFETY: elements of an array of ours, `stride` long each;
                // no thread has an added element's index yet.
                live.added_elements(i, |element, last| unsafe {
                    std::ptr::copy_nonoverlapping(last as *const u8, element as *mut u8, t.stride);
                    for &at in t.fix {
                        let pointer = (element + at) as *mut usize;
                        if let Some(inside) = pointer.read().checked_sub(last).filter(|&inside| inside < t.stride) {
                            pointer.write(element + inside);
                        }
                    }
                });
            }
        }
        // SAFETY: the title's own maker of these semaphores, on its render
        // thread; the table of handles is ours, 16 long.
        let create: extern "system" fn(u32) -> usize = unsafe { std::mem::transmute(live.base + s.semaphore_create) };
        live.added_elements(s.wait_semaphores, |element, _| unsafe { (element as *mut usize).write(create(0)) });
        vivivi_loader::replay_for(live.added);
    });
    // SAFETY: the address the detour stored, of the function's moved start.
    let original: extern "system" fn(usize, usize, usize, usize) -> u64 = unsafe { std::mem::transmute(RUN_PHASES.load(Ordering::Acquire)) };
    let base = LPT_BASE.load(Ordering::Acquire);
    let (split, split_3way, split_4way) = if base != 0 && lighting_split_installed() {
        inject_lighting_split(list, base)
    } else {
        (false, false, false)
    };
    struct RunPhasesSplitGuard;
    impl Drop for RunPhasesSplitGuard {
        fn drop(&mut self) {
            SPLIT_ACTIVE_THIS_FRAME.store(false, Ordering::Release);
            SPLIT_3WAY_ACTIVE_THIS_FRAME.store(false, Ordering::Release);
            SPLIT_4WAY_ACTIVE_THIS_FRAME.store(false, Ordering::Release);
            light_sync_release_all();
        }
    }
    SPLIT_ACTIVE_THIS_FRAME.store(split, Ordering::Release);
    SPLIT_3WAY_ACTIVE_THIS_FRAME.store(split_3way, Ordering::Release);
    SPLIT_4WAY_ACTIVE_THIS_FRAME.store(split_4way, Ordering::Release);
    let _split_guard = RunPhasesSplitGuard;
    let result = original(list, b, c, d);
    drop(_split_guard);
    lpt_flush_pending_wakes();
    result
}

// ---------------------------------------------------------------------------
// Wave 18C + 19C: Dynamic ready-aware LPT scheduler + wake-after-unlock +
// RT boost + 2-way/3-way/4-way Lighting Split (`phase=1`, `0x15b4aa0`/`0x15b4ab0`)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum LptMode {
    Off,
    TopN(usize),
    Dynamic,
    All,
}

fn parse_default_on_switch(raw: Option<&str>) -> bool {
    !matches!(
        raw.map(str::trim).map(str::to_ascii_lowercase).as_deref(),
        Some("0" | "false" | "off" | "no")
    )
}

fn env_default_on(name: &str) -> bool {
    parse_default_on_switch(std::env::var(name).ok().as_deref())
}

fn lpt_mode() -> LptMode {
    static MODE: OnceLock<LptMode> = OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("VIVIVI_SUBRENDER_LPT") {
        Ok(val) => match val.trim().to_ascii_lowercase().as_str() {
            "0" | "off" | "false" | "no" => LptMode::Off,
            "all" | "full" => LptMode::All,
            "dyn" | "dynamic" | "auto" => LptMode::Dynamic,
            "top6" => LptMode::TopN(6),
            "1" | "on" | "true" | "top4" => LptMode::TopN(4),
            s => match s.parse::<usize>() {
                Ok(0) => LptMode::Off,
                Ok(n) => LptMode::TopN(n.min(32)),
                Err(_) => LptMode::Dynamic,
            },
        },
        Err(_) => LptMode::Dynamic,
    })
}

fn lpt_dynamic_pop_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = env_default_on("VIVIVI_LPT_DYNAMIC_POP");
        tracing::info!("subrender: VIVIVI_LPT_DYNAMIC_POP={on}");
        on
    })
}

fn unlock_wake_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| env_default_on("VIVIVI_SUBRENDER_UNLOCK_WAKE"))
}

fn rt_phase_boost_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = env_default_on("VIVIVI_RT_PHASE_BOOST");
        tracing::info!("subrender: RT phase=78 boost (VIVIVI_RT_PHASE_BOOST) on={on}");
        on
    })
}

fn lighting_boost_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| env_default_on("VIVIVI_LIGHTING_BOOST"))
}

fn boost_priority() -> i32 {
    use windows_sys::Win32::System::Threading::{THREAD_PRIORITY_HIGHEST, THREAD_PRIORITY_TIME_CRITICAL};
    static PRIO: OnceLock<i32> = OnceLock::new();
    *PRIO.get_or_init(|| {
        let capped = env_default_on("VIVIVI_BOOST_CAP");
        if capped { THREAD_PRIORITY_HIGHEST } else { THREAD_PRIORITY_TIME_CRITICAL }
    })
}

fn lighting_split_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| env_default_on("VIVIVI_LIGHTING_SPLIT"))
}

fn lighting_split_3way_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| lighting_split_enabled() && env_default_on("VIVIVI_LIGHTING_SPLIT_3WAY"))
}

fn lighting_split_4way_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| lighting_split_3way_enabled() && env_default_on("VIVIVI_LIGHTING_SPLIT_4WAY"))
}

/// `VIVIVI_LIGHTING_4WAY_A1_FIRST` (default ON): moves Part A1 (`0x3e..0x15b511b`)
/// to the head of the queued batch so Part C (which waits for A1) never stalls.
fn a1_first_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| env_default_on("VIVIVI_LIGHTING_4WAY_A1_FIRST"))
}

/// `VIVIVI_LIGHTING_4WAY_C_AFTER_A1` (default ON): Part C (`0x15b63ab..0x53`) waits
/// at `0x15b63b4` until Part A1 ends — critical invariant preventing 1-in-8-frame
/// `R8_UNORM` tiled shadow-mask dropout.
fn c_after_a1_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = env_default_on("VIVIVI_LIGHTING_4WAY_C_AFTER_A1");
        tracing::info!("lighting split: 4-way Part C waits for Part A1 (VIVIVI_LIGHTING_4WAY_C_AFTER_A1) on={on}");
        on
    })
}

fn a2_first_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("VIVIVI_SUBRENDER_A2_FIRST").ok().as_deref().map(str::trim) == Some("1"))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ThreeWaySync {
    None,
    Past46,
    Past47,
    Full,
}

fn lighting_3way_sync() -> ThreeWaySync {
    static MODE: OnceLock<ThreeWaySync> = OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("VIVIVI_LIGHTING_3WAY_SYNC") {
        Ok(val) => match val.trim().to_ascii_lowercase().as_str() {
            "none" | "0" | "off" => ThreeWaySync::None,
            "past46" | "46" => ThreeWaySync::Past46,
            "past47" | "47" => ThreeWaySync::Past47,
            "full" | "all" => ThreeWaySync::Full,
            _ => ThreeWaySync::None,
        },
        Err(_) => ThreeWaySync::None,
    })
}

fn lighting_prof_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        matches!(
            std::env::var("VIVIVI_LIGHTING_PROF").ok().as_deref().map(str::trim).map(str::to_ascii_lowercase).as_deref(),
            Some("1" | "true" | "on" | "yes")
        )
    })
}

fn order_lighting_producer(tasks: &mut [usize], a2: usize, b: usize) {
    let a2_at = tasks.iter().position(|&task| task == a2);
    let b_at = tasks.iter().position(|&task| task == b);
    if let (Some(a2_at), Some(b_at)) = (a2_at, b_at)
        && b_at < a2_at
    {
        tasks.swap(b_at, a2_at);
    }
}

/// Moves `first` to the head of `tasks`; every other task keeps its order.
fn order_lighting_first(tasks: &mut [usize], first: usize) {
    if let Some(at) = tasks.iter().position(|&task| task == first) {
        tasks[..=at].rotate_right(1);
    }
}

static LPT_BASE: AtomicUsize = AtomicUsize::new(0);
static LPT_THREADS: AtomicU32 = AtomicU32::new(BUILT as u32);
static LPT_PENDING_LEN: AtomicUsize = AtomicUsize::new(0);
static UNLOCK_WAKE_READY: AtomicBool = AtomicBool::new(false);
static CREDIT_HOOKS_READY: AtomicBool = AtomicBool::new(false);
static LPT_POP_INSTALLED: AtomicBool = AtomicBool::new(false);
static mut LPT_PENDING_EVENTS: [usize; 16] = [0; 16];

/// 512-slot lock-free EMA duration table (microseconds).
/// Slots `0..499` = mixed `(pid, fn_rva)` hash; `500..504` = lighting split sub-phases.
const EMA_LIGHT_A: usize = 500;
const EMA_LIGHT_A2: usize = 501;
const EMA_LIGHT_B: usize = 502;
const EMA_LIGHT_C: usize = 503;
static LPT_EMA_US: [AtomicU32; 512] = [const { AtomicU32::new(0) }; 512];

static LPT_WAVE_POPS: AtomicU32 = AtomicU32::new(0);
static ACTIVE_DYN_HOISTED: AtomicU32 = AtomicU32::new(0);
static INITIAL_HOISTS: AtomicU32 = AtomicU32::new(0);
static WAVE_WORKERS: AtomicU32 = AtomicU32::new(8);
static DYN_HOIST_COUNT: AtomicU64 = AtomicU64::new(0);
static DYN_UNREADY_SKIP: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static TLS_DYN_HOISTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static TLS_B_BLOCKED_US: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

// ============================================================================
// Wave 19C: 3-Way / 4-Way Parallel Split of Lighting Phase (`phase=1`, `0x15b4aa0`)
// ============================================================================
// Splits `0x15b4ab0` at exact RT-depth=0, crossing-branches=0 boundaries into
// up to 4 adjacent `RagePhase` entries so the guest engine submits adjacent
// command lists in exact GPU order with native `title_tex_track` barriers:
//   - Part A1: `0x3e..0x15b511b` (depth copy + `UnlockRT`, signals A1_DONE)
//   - Part A2: `0x15b5120..0x48` (signals PAST_46 at 0x47, PAST_47 at 0x48, PART_A_DONE at 0x49)
//   - Part B : `0x49..0x4b`      (waits PAST_46 at 49b, signals PART_B_DONE at 0x15b63b4)
//   - Part C : `0x15b63ab..0x53` (waits A1_DONE at 0x15b63b4, then runs LockRT(1) + 0x4e..0x53)

#[repr(C, align(64))]
struct RagePhase {
    dep_sem: usize,  // +0x00
    fn_ptr: usize,   // +0x08
    this_ptr: usize, // +0x10
    arg_u32: u32,    // +0x18
    phase_id: u32,   // +0x1C
    _pad: [u64; 4],  // +0x20..+0x40
}

static mut PART_A2_PHASE: RagePhase = RagePhase {
    dep_sem: 0,
    fn_ptr: 0,
    this_ptr: 0,
    arg_u32: 0,
    phase_id: 1,
    _pad: [0; 4],
};

static mut PART_B_PHASE: RagePhase = RagePhase {
    dep_sem: 0,
    fn_ptr: 0,
    this_ptr: 0,
    arg_u32: 0,
    phase_id: 1,
    _pad: [0; 4],
};

static mut PART_C_PHASE: RagePhase = RagePhase {
    dep_sem: 0,
    fn_ptr: 0,
    this_ptr: 0,
    arg_u32: 0,
    phase_id: 1,
    _pad: [0; 4],
};

static SPLIT_INSTALLED: AtomicBool = AtomicBool::new(false);
static SPLIT_3WAY_INSTALLED: AtomicBool = AtomicBool::new(false);
static SPLIT_4WAY_INSTALLED: AtomicBool = AtomicBool::new(false);
static SPLIT_ACTIVE_THIS_FRAME: AtomicBool = AtomicBool::new(false);
static SPLIT_3WAY_ACTIVE_THIS_FRAME: AtomicBool = AtomicBool::new(false);
static SPLIT_4WAY_ACTIVE_THIS_FRAME: AtomicBool = AtomicBool::new(false);

static SPLIT_EPOCH: AtomicU64 = AtomicU64::new(0);
static PAST_46_FAST: AtomicBool = AtomicBool::new(true);
static PAST_47_FAST: AtomicBool = AtomicBool::new(true);
static PART_A_DONE_FAST: AtomicBool = AtomicBool::new(true);
static PART_B_DONE_FAST: AtomicBool = AtomicBool::new(true);
// 4-way/3-way: Part A1 of this frame has not ended yet. Mirror of `!LIGHT_SYNC.0.5`.
static PART_A1_PENDING: AtomicBool = AtomicBool::new(false);
// (epoch, past_46, past_47, part_a_done, part_b_done, part_a1_done)
static LIGHT_SYNC: (std::sync::Mutex<(u64, bool, bool, bool, bool, bool)>, std::sync::Condvar) =
    (std::sync::Mutex::new((0, true, true, true, true, true)), std::sync::Condvar::new());

static ORIG_FREE_PHASE: AtomicUsize = AtomicUsize::new(0);
static TITLE_TLS_INDEX: AtomicUsize = AtomicUsize::new(0);
#[unsafe(no_mangle)]
static LIGHT_MARKER_TARGET: AtomicUsize = AtomicUsize::new(0);
#[unsafe(no_mangle)]
static LIGHT_5120_TARGET: AtomicUsize = AtomicUsize::new(0);
#[unsafe(no_mangle)]
static LIGHT_63B4_TARGET: AtomicUsize = AtomicUsize::new(0);

// Optional profiler counters (`VIVIVI_LIGHTING_PROF=1`)
static LIGHT_PROF_FRAMES: AtomicU64 = AtomicU64::new(0);
static LIGHT_PROF_A_US: AtomicU64 = AtomicU64::new(0);
static LIGHT_PROF_A2_US: AtomicU64 = AtomicU64::new(0);
static LIGHT_PROF_B_US: AtomicU64 = AtomicU64::new(0);
static LIGHT_PROF_C_US: AtomicU64 = AtomicU64::new(0);
static LIGHT_PROF_B_WAIT_US: AtomicU64 = AtomicU64::new(0);
static LIGHT_PROF_C_WAIT_US: AtomicU64 = AtomicU64::new(0);

// Distinct static counters prevent `/OPT:ICF` folding between entry stubs.
static PART_A2_CALLS: AtomicU64 = AtomicU64::new(0);
static PART_B_CALLS: AtomicU64 = AtomicU64::new(0);
static PART_C_CALLS: AtomicU64 = AtomicU64::new(0);
// The render thread publishes one predicate for each injected A2 task.
static PART_A2_DIL: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// 0 = normal/unsplit, 1 = Part A / A1, 2 = Part B, 3 = Part C, 4 = Part A2 (4-way)
    static TLS_LIGHT_ROLE: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    static TLS_LIGHT_EPOCH: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

#[inline]
fn lighting_split_installed() -> bool {
    SPLIT_INSTALLED.load(Ordering::Acquire)
}

#[inline]
unsafe fn read_tls_base() -> usize {
    let idx = TITLE_TLS_INDEX.load(Ordering::Relaxed);
    let table: *const usize;
    unsafe {
        std::arch::asm!("mov {}, gs:[0x58]", out(reg) table, options(nostack, readonly, preserves_flags));
        *table.add(idx)
    }
}

fn light_sync_reset(three_or_four_way: bool) -> u64 {
    let mut g = LIGHT_SYNC.0.lock().unwrap_or_else(|e| e.into_inner());
    g.0 = g.0.wrapping_add(1);
    g.1 = false;
    g.2 = false;
    g.3 = false;
    g.4 = false;
    g.5 = !three_or_four_way;
    let epoch = g.0;
    SPLIT_EPOCH.store(epoch, Ordering::Release);
    PAST_46_FAST.store(false, Ordering::Release);
    PAST_47_FAST.store(false, Ordering::Release);
    PART_A_DONE_FAST.store(false, Ordering::Release);
    PART_B_DONE_FAST.store(false, Ordering::Release);
    PART_A1_PENDING.store(three_or_four_way, Ordering::Release);
    // Any waiter left from an earlier frame sees the new epoch immediately.
    LIGHT_SYNC.1.notify_all();
    epoch
}

/// Releases all lighting-split waiters when `run_phases` returns (safety net for
/// any abnormal exit path where a producer task never ran).
fn light_sync_release_all() {
    if !PART_A1_PENDING.load(Ordering::Acquire)
        && PART_A_DONE_FAST.load(Ordering::Acquire)
        && PART_B_DONE_FAST.load(Ordering::Acquire)
    {
        return;
    }
    let mut g = LIGHT_SYNC.0.lock().unwrap_or_else(|e| e.into_inner());
    g.1 = true;
    g.2 = true;
    g.3 = true;
    g.4 = true;
    g.5 = true;
    PAST_46_FAST.store(true, Ordering::Release);
    PAST_47_FAST.store(true, Ordering::Release);
    PART_A_DONE_FAST.store(true, Ordering::Release);
    PART_B_DONE_FAST.store(true, Ordering::Release);
    PART_A1_PENDING.store(false, Ordering::Release);
    LIGHT_SYNC.1.notify_all();
}

/// Part A1 has ended (at `0x15b5120`, or its task returned by any path):
/// releases Part C waiting at `0x15b63b4`.
fn light_signal_part_a1_done() {
    if !PART_A1_PENDING.load(Ordering::Acquire) {
        return;
    }
    let mut g = LIGHT_SYNC.0.lock().unwrap_or_else(|e| e.into_inner());
    g.5 = true;
    PART_A1_PENDING.store(false, Ordering::Release);
    LIGHT_SYNC.1.notify_all();
}

/// Waits until Part A1 of this frame has ended. Returns immediately in 2-way
/// frames or once the frame's epoch has advanced.
fn light_wait_part_a1() {
    if !PART_A1_PENDING.load(Ordering::Acquire) {
        return;
    }
    let my_epoch = TLS_LIGHT_EPOCH.with(|c| c.get());
    let t0 = if lighting_prof_enabled() { now_us() } else { 0 };
    let mut g = LIGHT_SYNC.0.lock().unwrap_or_else(|e| e.into_inner());
    while g.0 == my_epoch && !g.5 {
        g = LIGHT_SYNC.1.wait(g).unwrap_or_else(|e| e.into_inner());
    }
    drop(g);
    if t0 != 0 {
        LIGHT_PROF_C_WAIT_US.fetch_add(now_us().saturating_sub(t0), Ordering::Relaxed);
    }
}

fn light_signal_past_46() {
    if PAST_46_FAST.swap(true, Ordering::AcqRel) {
        return;
    }
    let mut g = LIGHT_SYNC.0.lock().unwrap_or_else(|e| e.into_inner());
    g.1 = true;
    LIGHT_SYNC.1.notify_all();
}

fn light_signal_past_47() {
    PAST_46_FAST.store(true, Ordering::Release);
    if PAST_47_FAST.swap(true, Ordering::AcqRel) {
        return;
    }
    let mut g = LIGHT_SYNC.0.lock().unwrap_or_else(|e| e.into_inner());
    g.1 = true;
    g.2 = true;
    LIGHT_SYNC.1.notify_all();
}

fn light_signal_part_a_done() {
    PAST_46_FAST.store(true, Ordering::Release);
    PAST_47_FAST.store(true, Ordering::Release);
    if PART_A_DONE_FAST.swap(true, Ordering::AcqRel) {
        return;
    }
    let mut g = LIGHT_SYNC.0.lock().unwrap_or_else(|e| e.into_inner());
    g.1 = true;
    g.2 = true;
    g.3 = true;
    LIGHT_SYNC.1.notify_all();
}

fn light_signal_part_b_done() {
    if PART_B_DONE_FAST.swap(true, Ordering::AcqRel) {
        return;
    }
    let mut g = LIGHT_SYNC.0.lock().unwrap_or_else(|e| e.into_inner());
    g.4 = true;
    LIGHT_SYNC.1.notify_all();
}

fn light_wait_past_46() {
    if PAST_46_FAST.load(Ordering::Acquire) {
        return;
    }
    let my_epoch = TLS_LIGHT_EPOCH.with(|c| c.get());
    let prof = lighting_prof_enabled();
    let time_wait = prof || a2_first_enabled();
    let start = time_wait.then(now_us);
    let mut g = LIGHT_SYNC.0.lock().unwrap_or_else(|e| e.into_inner());
    while g.0 == my_epoch && !g.1 {
        g = LIGHT_SYNC.1.wait(g).unwrap_or_else(|e| e.into_inner());
    }
    drop(g);
    if let Some(start) = start {
        let elapsed = now_us().saturating_sub(start);
        TLS_B_BLOCKED_US.with(|wait| wait.set(wait.get().saturating_add(elapsed)));
        if prof {
            LIGHT_PROF_B_WAIT_US.fetch_add(elapsed, Ordering::Relaxed);
        }
    }
}

fn light_wait_part_c() {
    let mode = lighting_3way_sync();
    if mode == ThreeWaySync::None {
        return;
    }
    let t0 = if lighting_prof_enabled() { now_us() } else { 0 };
    let ready_fast = || match mode {
        ThreeWaySync::None => true,
        ThreeWaySync::Past46 => PAST_46_FAST.load(Ordering::Acquire),
        ThreeWaySync::Past47 => PAST_47_FAST.load(Ordering::Acquire),
        ThreeWaySync::Full => PART_A_DONE_FAST.load(Ordering::Acquire) && PART_B_DONE_FAST.load(Ordering::Acquire),
    };
    if !ready_fast() {
        let my_epoch = TLS_LIGHT_EPOCH.with(|c| c.get());
        let mut g = LIGHT_SYNC.0.lock().unwrap_or_else(|e| e.into_inner());
        while g.0 == my_epoch
            && !match mode {
                ThreeWaySync::None => true,
                ThreeWaySync::Past46 => g.1,
                ThreeWaySync::Past47 => g.2,
                ThreeWaySync::Full => g.3 && g.4,
            }
        {
            g = LIGHT_SYNC.1.wait(g).unwrap_or_else(|e| e.into_inner());
        }
    }
    if t0 != 0 {
        LIGHT_PROF_C_WAIT_US.fetch_add(now_us().saturating_sub(t0), Ordering::Relaxed);
    }
}

fn light_wait_at_4e(role: u8) {
    if role != 2 {
        return;
    }
    let t0 = if lighting_prof_enabled() { now_us() } else { 0 };
    if !PART_A_DONE_FAST.load(Ordering::Acquire) {
        let my_epoch = TLS_LIGHT_EPOCH.with(|c| c.get());
        let mut g = LIGHT_SYNC.0.lock().unwrap_or_else(|e| e.into_inner());
        while g.0 == my_epoch && !g.3 {
            g = LIGHT_SYNC.1.wait(g).unwrap_or_else(|e| e.into_inner());
        }
    }
    if t0 != 0 {
        LIGHT_PROF_B_WAIT_US.fetch_add(now_us().saturating_sub(t0), Ordering::Relaxed);
    }
}

/// Retail reads these two fields from a single lighting-state pointer at
/// `0x15b4dd8` (`base + 0x08FD_C570`). Capture them before fan-out so Part A2
/// can run independently of Part A1.
unsafe fn lighting_dil_snapshot(state: *const *const u8) -> Option<bool> {
    let p = unsafe { state.read_volatile() };
    if p.is_null() {
        return None;
    }
    let (shadow_state, lights) = unsafe {
        (p.add(0x248).cast::<u64>().read_volatile(), p.add(8).cast::<u32>().read_volatile())
    };
    Some(shadow_state != 0 && lights != 0)
}

#[inline(never)]
extern "system" fn lighting_part_a2_entry(this_ptr: usize, arg_u32: u32) -> u64 {
    PART_A2_CALLS.fetch_add(1, Ordering::Relaxed);
    let base = LPT_BASE.load(Ordering::Relaxed);
    let body: extern "system" fn(usize, u32) -> u64 = unsafe { std::mem::transmute(base + 0x015B_4AB0) };
    body(this_ptr, arg_u32)
}

#[inline(never)]
extern "system" fn lighting_part_b_entry(this_ptr: usize, arg_u32: u32) -> u64 {
    PART_B_CALLS.fetch_add(1, Ordering::Relaxed);
    let base = LPT_BASE.load(Ordering::Relaxed);
    let body: extern "system" fn(usize, u32) -> u64 = unsafe { std::mem::transmute(base + 0x015B_4AB0) };
    body(this_ptr, arg_u32)
}

#[inline(never)]
extern "system" fn lighting_part_c_entry(this_ptr: usize, arg_u32: u32) -> u64 {
    PART_C_CALLS.fetch_add(1, Ordering::Relaxed);
    let base = LPT_BASE.load(Ordering::Relaxed);
    let body: extern "system" fn(usize, u32) -> u64 = unsafe { std::mem::transmute(base + 0x015B_4AB0) };
    body(this_ptr, arg_u32)
}

/// Detour of `0x4ea5b20(mgr, phase)` so static injected `RagePhase` entries
/// never enter the title's intrusive free list while still clearing `tls[0x10e8] = 0`.
extern "system" fn safe_free_phase(mgr: usize, phase: usize) -> u64 {
    if phase == (&raw const PART_A2_PHASE) as usize
        || phase == (&raw const PART_B_PHASE) as usize
        || phase == (&raw const PART_C_PHASE) as usize
    {
        // SAFETY: matches `0x4ea5b43: mov qword ptr [rax + 0x10e8], 0`.
        unsafe {
            let tls = read_tls_base();
            *((tls + 0x10E8) as *mut usize) = 0;
        }
        return 0;
    }
    let orig: extern "system" fn(usize, usize) -> u64 =
        unsafe { std::mem::transmute(ORIG_FREE_PHASE.load(Ordering::Acquire)) };
    orig(mgr, phase)
}

/// Scans `run_phases(list)`'s 128-entry ring buffer and inserts Lighting split
/// phases (`&PART_A2_PHASE`, `&PART_B_PHASE`, `&PART_C_PHASE`) immediately
/// after `phase=1` (`0x15b4aa0`, `dep_sem == 0`, parallel flag set).
fn inject_lighting_split(list: usize, base: usize) -> (bool, bool, bool) {
    if list == 0 || !lighting_split_enabled() {
        return (false, false, false);
    }
    let want_3way = SPLIT_3WAY_INSTALLED.load(Ordering::Acquire) && lighting_split_3way_enabled();
    let want_4way = want_3way && SPLIT_4WAY_INSTALLED.load(Ordering::Acquire) && lighting_split_4way_enabled();
    let max_added = if want_4way { 3usize } else if want_3way { 2usize } else { 1usize };
    // SAFETY: called on the single Render thread at entry of `run_phases(list)`.
    unsafe {
        let entries = (list + 0x50) as *mut usize;
        let write_ptr = (list + 0x450) as *mut u32;
        let read_idx = *((list + 0x454) as *const u32) as usize;
        let count_ptr = (list + 0x458) as *mut u32;
        let write_idx = write_ptr.read() as usize;
        let count = count_ptr.read() as usize;

        if count < 4 || count + max_added > 121 || (read_idx + count) % 128 != write_idx % 128 {
            return (false, false, false);
        }
        let flags = *((list + 0x530) as *const usize);
        if flags == 0 || *((flags + 4) as *const u32) == 0x8000_0000 {
            return (false, false, false);
        }

        let target_fn = base + 0x015B_4AA0;
        let part_a2_addr = (&raw mut PART_A2_PHASE) as usize;
        let part_b_addr = (&raw mut PART_B_PHASE) as usize;
        let part_c_addr = (&raw mut PART_C_PHASE) as usize;
        let mut found_j: Option<usize> = None;
        for j in 0..count {
            let slot = (read_idx + 1 + j) % 128;
            let phase = entries.add(slot).read();
            if phase == 0 || phase == part_a2_addr || phase == part_b_addr || phase == part_c_addr {
                continue;
            }
            let dep_sem = (phase as *const usize).read();
            let fn_ptr = ((phase + 0x08) as *const usize).read();
            let phase_id = ((phase + 0x1C) as *const u32).read();
            if dep_sem == 0 && fn_ptr == target_fn && phase_id == 1 {
                found_j = Some(j);
                break;
            }
        }
        let Some(lj) = found_j else {
            return (false, false, false);
        };

        let src_phase = entries.add((read_idx + 1 + lj) % 128).read();
        let src_this = ((src_phase + 0x10) as *const usize).read();
        let src_arg = ((src_phase + 0x18) as *const u32).read();

        let a2_dil = if want_4way {
            lighting_dil_snapshot((base + 0x08FD_C570) as *const *const u8)
        } else {
            None
        };
        let want_4way = a2_dil.is_some();
        let add_n = if want_4way { 3 } else if want_3way { 2 } else { 1 };
        if let Some(dil) = a2_dil {
            PART_A2_DIL.store(dil, Ordering::Release);
            PART_A2_PHASE.dep_sem = 0;
            PART_A2_PHASE.fn_ptr = lighting_part_a2_entry as *const () as usize;
            PART_A2_PHASE.this_ptr = src_this;
            PART_A2_PHASE.arg_u32 = src_arg;
            PART_A2_PHASE.phase_id = 1;
        }

        PART_B_PHASE.dep_sem = 0;
        PART_B_PHASE.fn_ptr = lighting_part_b_entry as *const () as usize;
        PART_B_PHASE.this_ptr = src_this;
        PART_B_PHASE.arg_u32 = src_arg;
        PART_B_PHASE.phase_id = 1;

        if want_3way {
            PART_C_PHASE.dep_sem = 0;
            PART_C_PHASE.fn_ptr = lighting_part_c_entry as *const () as usize;
            PART_C_PHASE.this_ptr = src_this;
            PART_C_PHASE.arg_u32 = src_arg;
            PART_C_PHASE.phase_id = 1;
        }

        for j in (lj + 1..count).rev() {
            let from = (read_idx + 1 + j) % 128;
            let to = (read_idx + 1 + j + add_n) % 128;
            entries.add(to).write(entries.add(from).read());
        }
        if want_4way {
            entries.add((read_idx + 1 + lj + 1) % 128).write(part_a2_addr);
            entries.add((read_idx + 1 + lj + 2) % 128).write(part_b_addr);
            entries.add((read_idx + 1 + lj + 3) % 128).write(part_c_addr);
        } else {
            entries.add((read_idx + 1 + lj + 1) % 128).write(part_b_addr);
            if want_3way {
                entries.add((read_idx + 1 + lj + 2) % 128).write(part_c_addr);
            }
        }
        write_ptr.write(((write_idx + add_n) % 128) as u32);
        count_ptr.write((count + add_n) as u32);

        light_sync_reset(want_3way);
        (true, want_3way, want_4way)
    }
}

/// Binds a static global CBV (`base + cbv_rva`) into `gctx + 0x5540` under the
/// engine's global var ID at `base + id_rva`, matching `0x3574440` / `0x1d9c50`.
#[inline]
unsafe fn bind_static_cbv(base: usize, gctx: usize, id_rva: usize, cbv_rva: usize) {
    unsafe {
        let id = *((base + id_rva) as *const u16) as u32;
        if id == 0 {
            return;
        }
        let slot = (id >> 2) as usize;
        let cbv = (base + cbv_rva) as u64;
        let cell = (gctx + 0x5540 + slot * 8) as *mut u64;
        if cell.read() != cbv {
            cell.write(cbv);
            let dirty = (gctx + 0x20) as *mut u64;
            dirty.write(dirty.read() | (0x1000u64 << (id & 3)));
            let notify: extern "system" fn(usize, u32, u32) = std::mem::transmute(base + 0x04DA_8E20);
            notify(gctx, id, 0);
            *((gctx + 0x70C0 + slot * 2) as *mut u16) = 0;
        }
    }
}

#[repr(C, align(16))]
struct DeferredMirrorConstants<T>(T);

fn deferred_mirror_flags(value: u32) -> DeferredMirrorConstants<[u32; 4]> {
    DeferredMirrorConstants([value, 0, 0, 0])
}

fn deferred_mirror_blend(
    [s0, s1, s2, s3, s6]: [f32; 5],
    dt: f32,
    mut get_tau: impl FnMut() -> f32,
    expf: impl Fn(f32) -> f32,
) -> DeferredMirrorConstants<[f32; 12]> {
    let s4 = expf(-dt / get_tau());
    let s5 = expf(dt / (get_tau() * -0.5));
    DeferredMirrorConstants([s0, s1, s2, s3, s6, 0.0, 0.0, 0.0, s4, s5, 0.0, 0.0])
}

unsafe fn rebind_deferred_mirror_state(base: usize) {
    unsafe {
        let tls = read_tls_base();
        let gctx = *((tls + 0x12A8) as *const usize);
        if gctx == 0 {
            return;
        }
        let bind_uav: extern "system" fn(usize, u8) = std::mem::transmute(base + 0x0202_E7D0);
        bind_uav(gctx, 0);
        rebind_deferred_mirror_cbvs(base, gctx);
    }
}

unsafe fn rebind_deferred_mirror_cbvs(base: usize, gctx: usize) {
    unsafe {
        let upload_cbv: extern "system" fn(usize, u32, *const u8, usize) -> usize =
            std::mem::transmute(base + 0x04E3_D460);
        let notify_cbv: extern "system" fn(usize, u32, usize) =
            std::mem::transmute(base + 0x04DA_8E20);
        let bind_cbv = |id: u16, data: *const u8, len: usize| {
            let dst = upload_cbv(gctx, u32::from(id), data, len);
            notify_cbv(gctx, u32::from(id), dst);
            *((gctx + 0x70C0 + usize::from(id >> 2) * 2) as *mut u16) = 0;
        };

        let id0 = *((base + 0x0765_8A00) as *const u16);
        if id0 != 0 {
            let flags = deferred_mirror_flags(*((base + 0x0765_8974) as *const u32));
            bind_cbv(id0, flags.0.as_ptr().cast(), size_of_val(&flags));
        }

        let id2 = *((base + 0x0765_8A02) as *const u16);
        if id2 != 0 {
            let get_weights: extern "system" fn() -> *const f32 = std::mem::transmute(base + 0x025E_85C0);
            let get_tau: extern "system" fn() -> f32 = std::mem::transmute(base + 0x025E_6980);
            let title_expf: extern "system" fn(f32) -> f32 = std::mem::transmute(base + 0x05F4_0780);
            let weights = get_weights().cast::<[f32; 5]>();
            let dt = *((base + 0x0A94_3794) as *const f32);
            let blend = deferred_mirror_blend(*weights, dt, || get_tau(), |x| title_expf(x));
            bind_cbv(id2, blend.0.as_ptr().cast(), size_of_val(&blend));
        }
    }
}

/// Called by `vivivi_light_at_3f` (`0x15b4b71`). For Part A2 (`role == 4`),
/// Part B (`role == 2`), or Part C (`role == 3`), replays the exact per-thread
/// `gctx` bindings and returns the target resume address.
extern "C" fn on_light_at_3f(redirect_dil: &mut u8) -> usize {
    let role = TLS_LIGHT_ROLE.with(|c| c.get());
    if role != 2 && role != 3 && role != 4 {
        return 0;
    }
    let base = LPT_BASE.load(Ordering::Relaxed);
    unsafe {
        let tls = read_tls_base();
        let gctx = *((tls + 0x12A8) as *const usize);
        // Depth copy (`0x11018c0`) is executed by Part A1 on GPU before Part A2/B/C submits.
        *((tls + 0x973) as *mut u8) = 1;
        *((tls + 0x974) as *mut u32) = 0;
        if role != 4 {
            // Stochastic RT Reflections per-thread TLS state set by Part A2 and read by B & C.
            *((tls + 0x9A0) as *mut u32) = 0;
            *((tls + 0x9A4) as *mut u8) = 1;
            *((tls + 0x9A5) as *mut u8) = 0;
        }

        let bind_gbuffers: extern "system" fn(usize) = std::mem::transmute(base + 0x050D_0D10);
        if gctx != 0 {
            bind_gbuffers(gctx);
            bind_static_cbv(base, gctx, 0x0876_A790, 0x0876_A750);
            bind_static_cbv(base, gctx, 0x0876_F2E0, 0x0876_F2A0);
        }
        if role != 4 {
            let bind_depth_srv: extern "system" fn() = std::mem::transmute(base + 0x050C_CB70);
            let bind_cbv_1: extern "system" fn() = std::mem::transmute(base + 0x001D_9C50);
            let bind_cbv_2: extern "system" fn() = std::mem::transmute(base + 0x001D_9CF0);
            let bind_gi_cbv: extern "system" fn() = std::mem::transmute(base + 0x0357_4440);
            bind_depth_srv();
            bind_cbv_1();
            bind_cbv_2();
            bind_gi_cbv();
            if role == 3 && gctx != 0 {
                rebind_deferred_mirror_cbvs(base, gctx);
            }
        }
    }
    *redirect_dil = if role == 4 { u8::from(PART_A2_DIL.load(Ordering::Acquire)) } else { 2 };
    match role {
        4 => base + 0x015B_5120,
        3 => base + 0x015B_63AB,
        _ => base + 0x015B_5C3C,
    }
}

/// Called by `vivivi_light_at_5120` (`0x15b5120: call 0x50ccb70`, right after
/// depth copy + `UnlockRT`, at exact RT-depth=0). Signals A1_DONE and in 4-way
/// mode redirects Part A1 directly to Epilog (`0x15b6d84`).
extern "C" fn on_light_at_5120() -> usize {
    let is_4way = SPLIT_4WAY_ACTIVE_THIS_FRAME.load(Ordering::Acquire);
    if !is_4way && !SPLIT_3WAY_ACTIVE_THIS_FRAME.load(Ordering::Acquire) {
        return 0;
    }
    if TLS_LIGHT_ROLE.with(|c| c.get()) == 1 {
        light_signal_part_a1_done();
        if is_4way {
            return LPT_BASE.load(Ordering::Relaxed) + 0x015B_6D84;
        }
    }
    0
}

/// Called by `vivivi_light_at_49` (`0x15b5c66`). Signals `PART_A_DONE` and
/// jumps Part A (2/3-way) or Part A2 (4-way) directly to Epilog (`0x15b6d84`).
extern "C" fn on_light_at_49() -> usize {
    let role = TLS_LIGHT_ROLE.with(|c| c.get());
    if role != 1 && role != 4 {
        return 0;
    }
    light_signal_part_a_done();
    LPT_BASE.load(Ordering::Relaxed) + 0x015B_6D84
}

/// Called by `vivivi_light_at_63b4` (`0x15b63b4: call 0x52d22e0`, right before
/// `LockRT(1)` + `Marker 0x4e..0x53`, at exact RT-depth=0).
extern "C" fn on_light_at_63b4() -> usize {
    if !SPLIT_3WAY_ACTIVE_THIS_FRAME.load(Ordering::Acquire) {
        return 0;
    }
    let role = TLS_LIGHT_ROLE.with(|c| c.get());
    if role == 2 {
        light_signal_part_b_done();
        return LPT_BASE.load(Ordering::Relaxed) + 0x015B_6D84;
    }
    if role == 3 {
        if c_after_a1_enabled() {
            light_wait_part_a1();
        }
        light_wait_part_c();
    }
    0
}

/// Replaces `0x15b58ae: call 0x369a50` (`Marker 0x47`). Part A / A2 signals `PAST_46`.
extern "system" fn light_at_47(ctx: usize, marker_id: u32) -> u64 {
    let role = TLS_LIGHT_ROLE.with(|c| c.get());
    if role == 1 || role == 4 {
        light_signal_past_46();
    }
    let f: extern "system" fn(usize, u32) -> u64 =
        unsafe { std::mem::transmute(LIGHT_MARKER_TARGET.load(Ordering::Relaxed)) };
    f(ctx, marker_id)
}

/// Replaces `0x15b5c14: call 0x369a50` (`Marker 0x48`). Part A / A2 signals `PAST_47`.
extern "system" fn light_at_48(ctx: usize, marker_id: u32) -> u64 {
    let role = TLS_LIGHT_ROLE.with(|c| c.get());
    if role == 1 || role == 4 {
        light_signal_past_47();
    }
    let f: extern "system" fn(usize, u32) -> u64 =
        unsafe { std::mem::transmute(LIGHT_MARKER_TARGET.load(Ordering::Relaxed)) };
    f(ctx, marker_id)
}

/// Replaces `0x15b6207: call 0x3298510` (`49b`). Part B waits for `PAST_46`
/// before `0x25eed00` could touch ping-pong history `0x076b9000`.
extern "system" fn light_at_49b(a: usize, b: usize, c: usize, d: usize) -> u64 {
    let part_b = TLS_LIGHT_ROLE.with(|cell| cell.get()) == 2;
    if part_b {
        light_wait_past_46();
    }
    let base = LPT_BASE.load(Ordering::Relaxed);
    let f: extern "system" fn(usize, usize, usize, usize) -> u64 =
        unsafe { std::mem::transmute(base + 0x0329_8510) };
    let result = f(a, b, c, d);
    if part_b {
        unsafe { rebind_deferred_mirror_state(base) };
    }
    result
}

/// Replaces `0x15b644a: call 0x369a50` (`Marker 0x4e`). In 2-way mode, Part B
/// waits for `PART_A_DONE`.
extern "system" fn light_at_4e(ctx: usize, marker_id: u32) -> u64 {
    let role = TLS_LIGHT_ROLE.with(|c| c.get());
    if role == 2 || role == 3 {
        light_wait_at_4e(role);
    }
    let f: extern "system" fn(usize, u32) -> u64 =
        unsafe { std::mem::transmute(LIGHT_MARKER_TARGET.load(Ordering::Relaxed)) };
    f(ctx, marker_id)
}

unsafe extern "C" {
    fn vivivi_light_at_3f();
    fn vivivi_light_at_5120();
    fn vivivi_light_at_49();
    fn vivivi_light_at_63b4();
}

// A2 resumes before retail restores all of RDI at 0x15b59ed. B/C resume
// after that instruction and still need this_ptr. R11 is volatile at the call.
macro_rules! light_redirect_rdi {
    () => {
        "
        cmp r11b, 2
        je 8f
        mov dil, r11b
        jmp 9f
    8:
        mov rdi, rbx
    9:
        "
    };
}

std::arch::global_asm!(
    "
    .globl vivivi_light_at_3f
vivivi_light_at_3f:
    push rcx
    push rdx
    sub rsp, 0x28
    lea rcx, [rsp + 0x20]
    call {on_3f}
    test rax, rax
    jnz 1f
    add rsp, 0x28
    pop rdx
    pop rcx
    mov rax, [rip + {marker_target}]
    jmp rax
1:
    mov r11b, byte ptr [rsp + 0x20]
    add rsp, 0x28
    pop rdx
    pop rcx
    add rsp, 8
    ",
    light_redirect_rdi!(),
    "
    jmp rax

    .globl vivivi_light_at_5120
vivivi_light_at_5120:
    push rcx
    push rdx
    sub rsp, 0x28
    call {on_5120}
    test rax, rax
    jnz 1f
    add rsp, 0x28
    pop rdx
    pop rcx
    mov rax, [rip + {target_5120}]
    jmp rax
1:
    add rsp, 0x28
    pop rdx
    pop rcx
    add rsp, 8
    jmp rax

    .globl vivivi_light_at_49
vivivi_light_at_49:
    push rcx
    push rdx
    sub rsp, 0x28
    call {on_49}
    test rax, rax
    jnz 1f
    add rsp, 0x28
    pop rdx
    pop rcx
    mov rax, [rip + {marker_target}]
    jmp rax
1:
    add rsp, 0x28
    pop rdx
    pop rcx
    add rsp, 8
    jmp rax

    .globl vivivi_light_at_63b4
vivivi_light_at_63b4:
    push rcx
    push rdx
    sub rsp, 0x28
    call {on_63b4}
    test rax, rax
    jnz 1f
    add rsp, 0x28
    pop rdx
    pop rcx
    mov rax, [rip + {target_63b4}]
    jmp rax
1:
    add rsp, 0x28
    pop rdx
    pop rcx
    add rsp, 8
    jmp rax
    ",
    on_3f = sym on_light_at_3f,
    on_5120 = sym on_light_at_5120,
    on_49 = sym on_light_at_49,
    on_63b4 = sym on_light_at_63b4,
    marker_target = sym LIGHT_MARKER_TARGET,
    target_5120 = sym LIGHT_5120_TARGET,
    target_63b4 = sym LIGHT_63B4_TARGET,
);

/// RAII safety net for a lighting-split task inside `lpt_exec_task`: guarantees that
/// whether Part A/A1/A2 or Part B exits normally, early-returns before its hook site,
/// or unwinds, all downstream waiters are unblocked and TLS role state is reset.
struct LightingExitGuard {
    light_kind: u8,
    is_4way: bool,
}

impl Drop for LightingExitGuard {
    fn drop(&mut self) {
        if self.light_kind == 1 {
            light_signal_part_a1_done();
            if !self.is_4way {
                light_signal_part_a_done();
            }
        } else if self.light_kind == 5 {
            light_signal_part_a_done();
        } else if self.light_kind == 2 {
            light_signal_part_b_done();
        }
        TLS_LIGHT_ROLE.with(|c| c.set(0));
    }
}

/// Returns true when the dynamic ready-aware subrender pop scheduler is
/// installed, so `hooks::render_phases` defers static `VIVIVI_PHASE_ORDER`.
pub fn lpt_dynamic_pop_installed() -> bool {
    LPT_POP_INSTALLED.load(Ordering::Acquire)
}

#[inline]
fn now_us() -> u64 {
    static T0: OnceLock<std::time::Instant> = OnceLock::new();
    T0.get_or_init(std::time::Instant::now).elapsed().as_micros() as u64
}

/// Deadlock invariant (`cap6`): always reserve >=2 strict FIFO workers so
/// the transient descriptor ring (`0x4d9f49c`) never starves.
#[inline]
fn hoist_room(workers: u32, active: u32) -> usize {
    workers.saturating_sub(2).saturating_sub(active) as usize
}

#[inline]
fn wave_workers(pending: usize, threads: u32) -> u32 {
    pending.min(threads as usize).min(8) as u32
}

fn begin_wave_credits(
    active: &AtomicU32,
    initial: &AtomicU32,
    wave_workers_out: &AtomicU32,
    previous_pops: u32,
    workers: u32,
    credit_tracking: bool,
) -> (usize, usize) {
    wave_workers_out.store(workers, Ordering::Relaxed);
    if !credit_tracking {
        initial.store(0, Ordering::Relaxed);
        active.store(0, Ordering::Release);
        return (0, 0);
    }
    let carried = initial.load(Ordering::Relaxed).saturating_sub(previous_pops);
    initial.store(carried, Ordering::Relaxed);
    (hoist_room(workers, active.load(Ordering::Acquire)), carried as usize)
}

fn initial_hoist_limit(mode: LptMode, cap_hoist: usize, room: usize) -> usize {
    match mode {
        LptMode::Off => 0,
        LptMode::TopN(n) => n.min(room),
        LptMode::Dynamic | LptMode::All => cap_hoist.min(room),
    }
}

fn grant_initial_credits(active: &AtomicU32, initial: &AtomicU32, hoisted: u32, credit_tracking: bool) {
    if credit_tracking && hoisted > 0 {
        initial.fetch_add(hoisted, Ordering::Relaxed);
        active.fetch_add(hoisted, Ordering::AcqRel);
    }
}

fn release_credit(active: &AtomicU32) {
    let _ = active.fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| Some(v.saturating_sub(1)));
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PopCredit {
    InheritInitial,
    Fifo,
    MayHoist,
}

fn pop_credit(pop_idx: u32, initial: u32, workers: u32, active: u32, count: usize) -> PopCredit {
    if pop_idx < initial {
        PopCredit::InheritInitial
    } else if count <= 1 || count > 120 || pop_idx < workers || hoist_room(workers, active) == 0 {
        PopCredit::Fifo
    } else {
        PopCredit::MayHoist
    }
}

#[inline]
fn lpt_ema_slot(phase: usize, base: usize, fn_ptr: usize, pid: u32) -> usize {
    if phase == (&raw const PART_A2_PHASE) as usize {
        EMA_LIGHT_A2
    } else if phase == (&raw const PART_B_PHASE) as usize {
        EMA_LIGHT_B
    } else if phase == (&raw const PART_C_PHASE) as usize {
        EMA_LIGHT_C
    } else {
        let fn_rva = fn_ptr.wrapping_sub(base);
        if fn_rva == 0x015B_4AA0 && SPLIT_ACTIVE_THIS_FRAME.load(Ordering::Relaxed) {
            EMA_LIGHT_A
        } else {
            let h = ((pid as usize).wrapping_mul(0x9E37_79B9) ^ (fn_rva >> 4).wrapping_mul(0x85EB_CA6B)) >> 4;
            h % 499
        }
    }
}

#[inline]
fn lpt_ema_update(slot: usize, dt_us: u32) {
    let clamped = dt_us.min(50_000);
    let cell = &LPT_EMA_US[slot & 0x1FF];
    let old = cell.load(Ordering::Relaxed);
    let next = if old == 0 {
        clamped
    } else {
        ((u64::from(old) * 7 + u64::from(clamped)) >> 3) as u32
    };
    cell.store(next, Ordering::Relaxed);
}

#[inline]
fn lpt_phase_weight(pid: u32, fn_rva: usize) -> u16 {
    match fn_rva {
        0x015B_4AA0 => 230, // pid=1 lighting
        0x0125_8AD0 => 100, // pid=11 scene/water/SSR
        0x00F0_8D20 => 95,  // pid=76
        0x0111_C540 => match pid {
            25 => 92,
            24 => 62,
            _ => 37,
        },
        0x0093_CD10 => 79,  // pid=78 RT BVH
        0x00DC_0120 => 59,  // pid=69
        0x00FD_2D80 => 57,  // pid=67
        0x0047_DF60 => if pid == 84 { 55 } else { 25 },
        0x004A_DB60 => 41,  // pid=15 postfx
        0x0135_3D40 => 36,  // pid=65
        0x00D3_AC60 => 34,  // pid=36
        0x00C0_2530 => 30,  // pid=58
        0x0130_4DD0 => 28,  // pid=14
        0x011C_E190 => 25,  // pid=74
        0x0107_CBB0 => 24,  // pid=18
        0x0115_44B0 => 22,  // pid=13
        0x0122_D9C0 => 20,  // pid=42
        0x00D0_1B10 => 19,  // pid=81
        0x0065_7280 => 14,  // pid=21
        _ => 0,
    }
}

#[inline]
fn lpt_flush_pending_wakes() {
    let n = LPT_PENDING_LEN.swap(0, Ordering::AcqRel);
    if n == 0 {
        return;
    }
    let base = LPT_BASE.load(Ordering::Acquire);
    if base == 0 {
        return;
    }
    unsafe {
        let set_event: extern "system" fn(usize) -> usize = std::mem::transmute(base + 0x5930);
        for i in 0..n.min(16) {
            let ev = LPT_PENDING_EVENTS[i];
            if ev != 0 {
                set_event(ev);
            }
        }
    }
}

extern "system" fn lpt_defer_wake(event: usize) -> usize {
    let base = LPT_BASE.load(Ordering::Relaxed);
    if lpt_mode() == LptMode::Off || base == 0 {
        let set_event: extern "system" fn(usize) -> usize = unsafe { std::mem::transmute(base + 0x5930) };
        return set_event(event);
    }
    let idx = LPT_PENDING_LEN.load(Ordering::Relaxed);
    if idx < 16 {
        unsafe { LPT_PENDING_EVENTS[idx] = event };
        LPT_PENDING_LEN.store(idx + 1, Ordering::Release);
        1
    } else {
        let set_event: extern "system" fn(usize) -> usize = unsafe { std::mem::transmute(base + 0x5930) };
        set_event(event)
    }
}

#[inline]
unsafe fn lpt_eval_phase(phase: usize, base: usize, use_ema: bool) -> (bool, u32) {
    unsafe {
        if phase == 0 {
            return (true, 0);
        }
        let dep_sem = (phase as *const usize).read();
        let ready = if dep_sem == 0 {
            true
        } else {
            (*(dep_sem as *const std::sync::atomic::AtomicI32)).load(Ordering::Acquire) < 0
        };
        if !ready {
            return (false, 0);
        }
        let fn_ptr = ((phase + 0x08) as *const usize).read();
        let pid = ((phase + 0x1C) as *const u32).read();
        let ema = if use_ema {
            LPT_EMA_US[lpt_ema_slot(phase, base, fn_ptr, pid)].load(Ordering::Relaxed)
        } else {
            0
        };
        let w = if ema > 0 {
            ema
        } else if phase == (&raw const PART_A2_PHASE) as usize {
            6_000
        } else if phase == (&raw const PART_B_PHASE) as usize {
            if SPLIT_3WAY_ACTIVE_THIS_FRAME.load(Ordering::Acquire) { 7_500 } else { 22_500 }
        } else if phase == (&raw const PART_C_PHASE) as usize {
            5_500
        } else {
            let fn_rva = fn_ptr.wrapping_sub(base);
            if fn_rva == 0x015B_4AA0 && SPLIT_4WAY_ACTIVE_THIS_FRAME.load(Ordering::Acquire) {
                5_000
            } else if fn_rva == 0x015B_4AA0 && SPLIT_3WAY_ACTIVE_THIS_FRAME.load(Ordering::Acquire) {
                11_000
            } else {
                u32::from(lpt_phase_weight(pid, fn_rva)) * 100
            }
        };
        (true, w)
    }
}

extern "system" fn lpt_lock_and_wake(mutex: usize) -> usize {
    let base = LPT_BASE.load(Ordering::Relaxed);
    let lock_fn: extern "system" fn(usize) -> usize = unsafe { std::mem::transmute(base + 0x4E9_B640) };
    let res = lock_fn(mutex);

    let pending = LPT_PENDING_LEN.load(Ordering::Acquire);
    if pending == 0 || base == 0 {
        return res;
    }
    let previous_pops = LPT_WAVE_POPS.swap(0, Ordering::AcqRel);
    let credit_tracking = CREDIT_HOOKS_READY.load(Ordering::Relaxed);
    let workers = wave_workers(pending, LPT_THREADS.load(Ordering::Relaxed));
    let (room, carried) = begin_wave_credits(
        &ACTIVE_DYN_HOISTED,
        &INITIAL_HOISTS,
        &WAVE_WORKERS,
        previous_pops,
        workers,
        credit_tracking,
    );

    let mode = lpt_mode();
    let a1_first = a1_first_enabled() && SPLIT_3WAY_ACTIVE_THIS_FRAME.load(Ordering::Acquire);
    if mode != LptMode::Off && (room > 0 || a2_first_enabled() || a1_first) {
        unsafe {
            let ring = (base + 0x9C3_BA30) as *mut usize;
            let write_idx = ((base + 0x9C3_BE48) as *const u32).read_volatile() as usize;
            let read_idx = ((base + 0x9C3_BE4C) as *const u32).read_volatile() as usize;
            let count = ((base + 0x9C3_BE50) as *const u32).read_volatile() as usize;

            if count > 1 && count <= 120 && (read_idx + count) % 128 == write_idx % 128 {
                let bounded = (0..count)
                    .take_while(|&j| ring.add((read_idx + 1 + j) & 127).read() != 0)
                    .count();
                let pinned = carried.min(bounded);
                let read_idx = read_idx + pinned;
                let count = bounded - pinned;
                let use_ema = matches!(mode, LptMode::Dynamic | LptMode::All);

                static DEP_CFG: OnceLock<(bool, usize)> = OnceLock::new();
                let &(allow_dep, cap_hoist) = DEP_CFG.get_or_init(|| {
                    let s = std::env::var("VIVIVI_LPT_HOIST_DEP")
                        .ok()
                        .unwrap_or_else(|| "cap6".to_string())
                        .trim()
                        .to_ascii_lowercase();
                    match s.as_str() {
                        "0" | "off" | "false" | "no" => (false, 128),
                        "cap5" => (true, 5),
                        "cap7" => (true, 7),
                        "ready" => (true, 128),
                        _ => (true, 6),
                    }
                });
                let limit = initial_hoist_limit(mode, cap_hoist, room);

                let mut tasks: [(usize, u32, u8); 128] = [(0, 0, 0); 128];
                for j in 0..count {
                    let ptr = ring.add((read_idx + 1 + j) & 127).read();
                    let weight = if ptr != 0 {
                        let phase = (ptr as *const usize).read();
                        if phase != 0 {
                            let dep_sem = (phase as *const usize).read();
                            let (ready, w) = lpt_eval_phase(phase, base, use_ema);
                            if ready && (dep_sem == 0 || allow_dep) { w } else { 0 }
                        } else {
                            0
                        }
                    } else {
                        0
                    };
                    tasks[j] = (ptr, weight, j as u8);
                }

                let mut out: [usize; 128] = [0; 128];
                let mut initial = 0usize;
                match mode {
                    LptMode::Off => {}
                    LptMode::Dynamic | LptMode::All => {
                        const HEAVY_US: u32 = 1_200;
                        let mut heavy: [(usize, u32, u8); 128] = [(0, 0, 0); 128];
                        let mut heavy_n = 0usize;
                        for j in 0..count {
                            if tasks[j].1 >= HEAVY_US {
                                heavy[heavy_n] = tasks[j];
                                heavy_n += 1;
                            }
                        }
                        heavy[..heavy_n].sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.2.cmp(&b.2)));
                        let take_n = heavy_n.min(limit);
                        initial = take_n;
                        let mut chosen = [false; 128];
                        let mut out_len = 0usize;
                        for j in 0..take_n {
                            chosen[heavy[j].2 as usize] = true;
                            out[out_len] = heavy[j].0;
                            out_len += 1;
                        }
                        for j in 0..count {
                            if !chosen[j] {
                                out[out_len] = tasks[j].0;
                                out_len += 1;
                            }
                        }
                    }
                    LptMode::TopN(_) => {
                        let mut chosen = [false; 128];
                        let mut out_len = 0usize;
                        for _ in 0..limit.min(count) {
                            let mut best_j: Option<usize> = None;
                            let mut best_w = 0u32;
                            for j in 0..count {
                                if !chosen[j] && tasks[j].1 > best_w {
                                    best_w = tasks[j].1;
                                    best_j = Some(j);
                                }
                            }
                            let Some(bj) = best_j else { break };
                            chosen[bj] = true;
                            out[out_len] = tasks[bj].0;
                            out_len += 1;
                        }
                        initial = out_len;
                        for j in 0..count {
                            if !chosen[j] {
                                out[out_len] = tasks[j].0;
                                out_len += 1;
                            }
                        }
                    }
                }
                if a2_first_enabled() && SPLIT_4WAY_ACTIVE_THIS_FRAME.load(Ordering::Acquire) {
                    let mut a2 = None;
                    let mut b = None;
                    for &(task, weight, _) in &tasks[..count] {
                        if weight == 0 {
                            continue;
                        }
                        let phase = (task as *const usize).read();
                        if phase == (&raw const PART_A2_PHASE) as usize {
                            a2 = Some(task);
                        } else if phase == (&raw const PART_B_PHASE) as usize {
                            b = Some(task);
                        }
                    }
                    if let (Some(a2), Some(b)) = (a2, b) {
                        order_lighting_producer(&mut out[..count], a2, b);
                    }
                }
                if a1_first {
                    // Part A1 is the title's own `phase=1` task (`0x15b4aa0`); A2/B/C are ours.
                    let lighting = base + 0x015B_4AA0;
                    let a1 = tasks[..count].iter().map(|t| t.0).find(|&task| {
                        if task == 0 {
                            return false;
                        }
                        let phase = (task as *const usize).read();
                        phase != 0
                            && phase != (&raw const PART_A2_PHASE) as usize
                            && phase != (&raw const PART_B_PHASE) as usize
                            && phase != (&raw const PART_C_PHASE) as usize
                            && ((phase + 0x08) as *const usize).read() == lighting
                            && ((phase + 0x1C) as *const u32).read() == 1
                    });
                    if let Some(a1) = a1 {
                        order_lighting_first(&mut out[..count], a1);
                    }
                }
                grant_initial_credits(&ACTIVE_DYN_HOISTED, &INITIAL_HOISTS, initial as u32, credit_tracking);
                for j in 0..count {
                    ring.add((read_idx + 1 + j) & 127).write(out[j]);
                }
            }
        }
    }

    if !UNLOCK_WAKE_READY.load(Ordering::Acquire) {
        lpt_flush_pending_wakes();
    }
    res
}

extern "system" fn lpt_unlock_and_wake(mutex: usize) -> usize {
    let base = LPT_BASE.load(Ordering::Relaxed);
    let unlock_fn: extern "system" fn(usize) -> usize = unsafe { std::mem::transmute(base + 0x4E9_B630) };
    let res = unlock_fn(mutex);
    lpt_flush_pending_wakes();
    res
}

extern "system" fn lpt_worker_lock_and_pick(mutex: usize) -> usize {
    let base = LPT_BASE.load(Ordering::Relaxed);
    let lock_fn: extern "system" fn(usize) -> usize = unsafe { std::mem::transmute(base + 0x4E9_B640) };
    let res = lock_fn(mutex);

    if base == 0 || lpt_mode() == LptMode::Off || !CREDIT_HOOKS_READY.load(Ordering::Relaxed) {
        return res;
    }

    unsafe {
        let count = ((base + 0x9C3_BE50) as *const u32).read_volatile() as usize;
        if count == 0 {
            return res;
        }
        let read_idx = ((base + 0x9C3_BE4C) as *const u32).read_volatile() as usize;
        let ring = (base + 0x9C3_BA30) as *mut usize;
        let slot0 = (read_idx + 1) & 127;
        let head_ptr = ring.add(slot0).read();
        if head_ptr == 0 {
            return res;
        }

        let pop_idx = LPT_WAVE_POPS.fetch_add(1, Ordering::Relaxed);
        match pop_credit(
            pop_idx,
            INITIAL_HOISTS.load(Ordering::Relaxed),
            WAVE_WORKERS.load(Ordering::Relaxed),
            ACTIVE_DYN_HOISTED.load(Ordering::Acquire),
            count,
        ) {
            PopCredit::InheritInitial => {
                TLS_DYN_HOISTED.with(|c| c.set(true));
                return res;
            }
            PopCredit::Fifo => return res,
            PopCredit::MayHoist if !lpt_dynamic_pop_enabled() => return res,
            PopCredit::MayHoist => {}
        }

        const DYN_HEAVY_US: u32 = 3_000;
        let use_ema = matches!(lpt_mode(), LptMode::Dynamic | LptMode::All);
        let head_phase = (head_ptr as *const usize).read();
        let (head_ready, head_w) = lpt_eval_phase(head_phase, base, use_ema);
        let favor_a2 = a2_first_enabled() && SPLIT_4WAY_ACTIVE_THIS_FRAME.load(Ordering::Acquire);
        let a2 = (&raw const PART_A2_PHASE) as usize;
        let b = (&raw const PART_B_PHASE) as usize;

        let mut best_j = 0usize;
        let mut best_w = 0u32;
        let (mut a2_pick, mut b_pick) = (None, None);
        for j in 1..count {
            let ptr = ring.add((read_idx + 1 + j) & 127).read();
            if ptr == 0 {
                break;
            }
            let phase = (ptr as *const usize).read();
            let (ready, w) = lpt_eval_phase(phase, base, use_ema);
            if ready {
                if favor_a2 {
                    if phase == a2 {
                        a2_pick = Some((j, w));
                    }
                    if phase == b {
                        b_pick = Some(j);
                    }
                }
                if w > best_w {
                    best_w = w;
                    best_j = j;
                }
            }
        }
        let mut prioritize_producer = false;
        if let Some((a2_j, a2_w)) = a2_pick {
            prioritize_producer = head_ready && head_phase == b;
            if prioritize_producer || b_pick == Some(best_j) {
                best_j = a2_j;
                if prioritize_producer {
                    best_w = a2_w;
                }
            }
        } else if favor_a2 && head_ready && head_phase == a2 && b_pick == Some(best_j) {
            return res;
        }
        let should_hoist = best_j > 0
            && (prioritize_producer || !head_ready || (best_w >= DYN_HEAVY_US && best_w > head_w));
        if should_hoist {
            let best_ptr = ring.add((read_idx + 1 + best_j) & 127).read();
            for k in (1..=best_j).rev() {
                let src = (read_idx + 1 + k - 1) & 127;
                let dst = (read_idx + 1 + k) & 127;
                ring.add(dst).write(ring.add(src).read());
            }
            ring.add(slot0).write(best_ptr);
            ACTIVE_DYN_HOISTED.fetch_add(1, Ordering::AcqRel);
            TLS_DYN_HOISTED.with(|c| c.set(true));
            if !head_ready {
                DYN_UNREADY_SKIP.fetch_add(1, Ordering::Relaxed);
            } else {
                DYN_HOIST_COUNT.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
    res
}

extern "system" fn lpt_exec_task(task: usize, gctx: usize, async_ctx: usize) -> u64 {
    use windows_sys::Win32::System::Threading::{GetCurrentThread, GetThreadPriority, SetThreadPriority};
    const THREAD_PRIORITY_ERROR_RETURN: i32 = i32::MAX;

    let base = LPT_BASE.load(Ordering::Relaxed);
    // light_kind: 0 = normal, 1 = Part A / A1, 2 = Part B, 3 = Part C, 4 = Lighting unsplit, 5 = Part A2 (4-way)
    let mut light_kind: u8 = 0;
    let mut ema_slot: Option<usize> = None;
    let mut is_rt_bvh = false;
    if task != 0 && base != 0 {
        unsafe {
            let phase = (task as *const usize).read();
            if phase != 0 {
                let fn_ptr = ((phase + 0x08) as *const usize).read();
                let pid = ((phase + 0x1C) as *const u32).read();
                ema_slot = Some(lpt_ema_slot(phase, base, fn_ptr, pid));
                if phase == (&raw const PART_A2_PHASE) as usize {
                    light_kind = 5;
                } else if phase == (&raw const PART_B_PHASE) as usize {
                    light_kind = 2;
                } else if phase == (&raw const PART_C_PHASE) as usize {
                    light_kind = 3;
                } else {
                    let fn_rva = fn_ptr.wrapping_sub(base);
                    if fn_rva == 0x015B_4AA0 {
                        light_kind = if SPLIT_ACTIVE_THIS_FRAME.load(Ordering::Acquire) { 1 } else { 4 };
                    } else if pid == 0x4E && fn_rva == 0x0093_CD10 {
                        is_rt_bvh = true;
                    }
                }
            }
        }
    }
    let is_lighting = light_kind != 0;
    let rt_boost = is_rt_bvh && rt_phase_boost_enabled();
    let is_4way = SPLIT_4WAY_ACTIVE_THIS_FRAME.load(Ordering::Acquire);
    let prev_prio = if rt_boost || (is_lighting && lighting_boost_enabled() && light_kind != 3) {
        unsafe {
            let h = GetCurrentThread();
            let old = GetThreadPriority(h);
            let target = boost_priority();
            if old != THREAD_PRIORITY_ERROR_RETURN && old < target {
                SetThreadPriority(h, target);
                Some(old)
            } else {
                None
            }
        }
    } else {
        None
    };

    let lighting_guard = if is_lighting {
        let tls_role = match light_kind {
            1 => 1,
            2 => 2,
            3 => 3,
            5 => 4,
            _ => 0,
        };
        TLS_LIGHT_ROLE.with(|c| c.set(tls_role));
        TLS_LIGHT_EPOCH.with(|c| c.set(SPLIT_EPOCH.load(Ordering::Acquire)));
        Some(LightingExitGuard { light_kind, is_4way })
    } else {
        None
    };

    if light_kind == 2 {
        TLS_B_BLOCKED_US.with(|wait| wait.set(0));
    }

    let track_ema = ema_slot.is_some() && matches!(lpt_mode(), LptMode::Dynamic | LptMode::All);
    let t0 = if track_ema || (is_lighting && lighting_prof_enabled()) {
        now_us()
    } else {
        0
    };
    let exec: extern "system" fn(usize, usize, usize) -> u64 = unsafe { std::mem::transmute(base + 0x43C_4370) };
    let res = exec(task, gctx, async_ctx);
    // Unblock waiters and clear TLS immediately upon return (also runs on unwind).
    drop(lighting_guard);

    let dt = if t0 != 0 { now_us().saturating_sub(t0) } else { 0 };
    if track_ema && let Some(slot) = ema_slot {
        let elapsed = if is_4way && light_kind == 2 && a2_first_enabled() {
            dt.saturating_sub(TLS_B_BLOCKED_US.with(std::cell::Cell::get))
        } else {
            dt
        };
        lpt_ema_update(slot, elapsed.min(u64::from(u32::MAX)) as u32);
    }
    if is_lighting && lighting_prof_enabled() && dt >= 1000 {
        if light_kind == 5 {
            LIGHT_PROF_A2_US.fetch_add(dt, Ordering::Relaxed);
        } else if light_kind == 2 {
            LIGHT_PROF_B_US.fetch_add(dt, Ordering::Relaxed);
        } else if light_kind == 3 {
            LIGHT_PROF_C_US.fetch_add(dt, Ordering::Relaxed);
        } else {
            LIGHT_PROF_A_US.fetch_add(dt, Ordering::Relaxed);
            let fr = LIGHT_PROF_FRAMES.fetch_add(1, Ordering::Relaxed) + 1;
            if fr % 120 == 0 {
                let a_ms = LIGHT_PROF_A_US.swap(0, Ordering::Relaxed) as f64 / 120_000.0;
                let a2_ms = LIGHT_PROF_A2_US.swap(0, Ordering::Relaxed) as f64 / 120_000.0;
                let b_ms = LIGHT_PROF_B_US.swap(0, Ordering::Relaxed) as f64 / 120_000.0;
                let c_ms = LIGHT_PROF_C_US.swap(0, Ordering::Relaxed) as f64 / 120_000.0;
                let wb_ms = LIGHT_PROF_B_WAIT_US.swap(0, Ordering::Relaxed) as f64 / 120_000.0;
                let wc_ms = LIGHT_PROF_C_WAIT_US.swap(0, Ordering::Relaxed) as f64 / 120_000.0;
                tracing::info!(
                    "LIGHTING_SPLIT_PROF (120fr): partA1={a_ms:.2}ms partA2={a2_ms:.2}ms partB={b_ms:.2}ms(wait={wb_ms:.2}ms) partC={c_ms:.2}ms(wait4e={wc_ms:.2}ms)"
                );
            }
        }
    }
    if let Some(old) = prev_prio {
        unsafe { SetThreadPriority(GetCurrentThread(), old) };
    }
    if TLS_DYN_HOISTED.with(|c| c.replace(false)) {
        release_credit(&ACTIVE_DYN_HOISTED);
    }
    res
}

fn install_lpt_scheduler(s: &Subrender, base: usize, threads: usize) {
    if s.run_phases != 0x43C_38A0 {
        tracing::warn!("subrender LPT: unexpected run_phases RVA {:#x}; skipped", s.run_phases);
        return;
    }
    let dyn_pop_on = lpt_dynamic_pop_enabled();
    LPT_THREADS.store(threads as u32, Ordering::Relaxed);
    LPT_BASE.store(base, Ordering::Release);
    let tls_idx = vivivi_loader::title_tls_index();
    if let Some(idx) = tls_idx {
        TITLE_TLS_INDEX.store(idx as usize, Ordering::Release);
    }
    LIGHT_MARKER_TARGET.store(base + 0x0036_9A50, Ordering::Release);
    LIGHT_5120_TARGET.store(base + 0x050C_CB70, Ordering::Release);
    LIGHT_63B4_TARGET.store(base + 0x052D_22E0, Ordering::Release);

    const WAKE_OLD: [u8; 5] = [0xE8, 0xB1, 0x18, 0xC4, 0xFB];
    const LOCK_OLD: [u8; 5] = [0xE8, 0xFA, 0x7A, 0xAD, 0x00];
    const UNLOCK_OLD: [u8; 5] = [0xE8, 0x95, 0x7A, 0xAD, 0x00];
    const UNLOCK_FULL_OLD: [u8; 5] = [0xE8, 0x23, 0x7A, 0xAD, 0x00];
    const POP_LOCK_OLD: [u8; 5] = [0xE8, 0x8F, 0x73, 0xAD, 0x00];
    const EXEC_OLD: [u8; 5] = [0xE8, 0x5C, 0x00, 0x00, 0x00];

    unsafe {
        if let Err(e) = vivivi_loader::call_site(base + 0x43C_3B41, &LOCK_OLD, lpt_lock_and_wake as *const () as usize) {
            tracing::warn!("subrender LPT: lock hook at 0x43c3b41 not placed: {e}");
            return;
        }
        if let Err(e) = vivivi_loader::call_site(base + 0x43C_407A, &WAKE_OLD, lpt_defer_wake as *const () as usize) {
            tracing::warn!("subrender LPT: wake hook at 0x43c407a not placed: {e}");
            return;
        }
        if unlock_wake_enabled() {
            let unlock = vivivi_loader::call_site(base + 0x43C_3B96, &UNLOCK_OLD, lpt_unlock_and_wake as *const () as usize);
            let unlock_full = vivivi_loader::call_site(base + 0x43C_3C08, &UNLOCK_FULL_OLD, lpt_unlock_and_wake as *const () as usize);
            let ready = unlock.is_ok() && unlock_full.is_ok();
            UNLOCK_WAKE_READY.store(ready, Ordering::Release);
            if ready {
                tracing::info!("subrender LPT: wake-after-unlock active (VIVIVI_SUBRENDER_UNLOCK_WAKE=1)");
            } else {
                tracing::warn!("subrender LPT: unlock hooks not placed ({unlock:?}, {unlock_full:?}); wakes stay under lock");
            }
        }
        let pop = vivivi_loader::call_site(base + 0x43C_42AC, &POP_LOCK_OLD, lpt_worker_lock_and_pick as *const () as usize);
        let exec = vivivi_loader::call_site(base + 0x43C_430F, &EXEC_OLD, lpt_exec_task as *const () as usize);
        let ready = pop.is_ok() && exec.is_ok();
        CREDIT_HOOKS_READY.store(ready, Ordering::Release);
        LPT_POP_INSTALLED.store(ready && dyn_pop_on, Ordering::Release);
        if let Err(e) = pop {
            tracing::warn!("subrender LPT: pop-lock hook at 0x43c42ac not placed: {e}");
        }
        if let Err(ref e) = exec {
            tracing::warn!("subrender LPT: exec hook at 0x43c430f not placed: {e}");
        }

        // Wave 19C: 2-way / 3-way / 4-way Lighting Split (`phase=1`, `0x15b4aa0`/`0x15b4ab0`).
        // Requires `run_phases` detour, `lpt_exec_task`, and a valid title TLS index.
        if lighting_split_enabled() && RUN_PHASES.load(Ordering::Acquire) != 0 && exec.is_ok() && tls_idx.is_some() {
            const FREE_PHASE_OLD: [u8; 7] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20];
            const AT_3F_OLD: [u8; 5] = [0xE8, 0xDA, 0x4E, 0xDB, 0xFE];
            const AT_5120_OLD: [u8; 5] = [0xE8, 0x4B, 0x7A, 0xB1, 0x03];
            const AT_47_OLD: [u8; 5] = [0xE8, 0x9D, 0x41, 0xDB, 0xFE];
            const AT_48_OLD: [u8; 5] = [0xE8, 0x37, 0x3E, 0xDB, 0xFE];
            const AT_49_OLD: [u8; 5] = [0xE8, 0xE5, 0x3D, 0xDB, 0xFE];
            const AT_49B_OLD: [u8; 5] = [0xE8, 0x04, 0x23, 0xCE, 0x01];
            const AT_63B4_OLD: [u8; 5] = [0xE8, 0x27, 0xBF, 0xD1, 0x03];
            const AT_4E_OLD: [u8; 5] = [0xE8, 0x01, 0x36, 0xDB, 0xFE];

            let bytes_match = |rva: usize, expected: &[u8]| {
                std::slice::from_raw_parts((base + rva) as *const u8, expected.len()) == expected
            };

            // Fail-closed pre-check of all required 2-way sites + `safe_free_phase` before mutating.
            let base_verified = bytes_match(0x04EA_5B20, &FREE_PHASE_OLD)
                && bytes_match(0x015B_4B71, &AT_3F_OLD)
                && bytes_match(0x015B_58AE, &AT_47_OLD)
                && bytes_match(0x015B_5C66, &AT_49_OLD)
                && bytes_match(0x015B_6207, &AT_49B_OLD)
                && bytes_match(0x015B_644A, &AT_4E_OLD);

            if !base_verified {
                tracing::warn!("lighting split: byte verification failed on required sites; disabled");
            } else {
                let free_ok = vivivi_loader::detour_found(
                    base + 0x04EA_5B20,
                    base + 0x04EA_5B74,
                    safe_free_phase as *const () as usize,
                    &ORIG_FREE_PHASE,
                );
                let h1 = vivivi_loader::call_site(base + 0x015B_4B71, &AT_3F_OLD, vivivi_light_at_3f as *const () as usize);
                let h2 = vivivi_loader::call_site(base + 0x015B_58AE, &AT_47_OLD, light_at_47 as *const () as usize);
                let h3 = vivivi_loader::call_site(base + 0x015B_5C66, &AT_49_OLD, vivivi_light_at_49 as *const () as usize);
                let h4 = vivivi_loader::call_site(base + 0x015B_6207, &AT_49B_OLD, light_at_49b as *const () as usize);
                let h5 = vivivi_loader::call_site(base + 0x015B_644A, &AT_4E_OLD, light_at_4e as *const () as usize);
                match (&free_ok, h1, h2, h3, h4, h5) {
                    (Ok(()), Ok(()), Ok(()), Ok(()), Ok(()), Ok(())) => {
                        SPLIT_INSTALLED.store(true, Ordering::Release);
                        let three_verified = bytes_match(0x015B_5C14, &AT_48_OLD)
                            && bytes_match(0x015B_63B4, &AT_63B4_OLD);
                        if three_verified {
                            let h6 = vivivi_loader::call_site(base + 0x015B_5C14, &AT_48_OLD, light_at_48 as *const () as usize);
                            let h7 = vivivi_loader::call_site(base + 0x015B_63B4, &AT_63B4_OLD, vivivi_light_at_63b4 as *const () as usize);
                            if h6.is_ok() && h7.is_ok() {
                                SPLIT_3WAY_INSTALLED.store(true, Ordering::Release);
                                let h8 = if bytes_match(0x015B_5120, &AT_5120_OLD) {
                                    vivivi_loader::call_site(base + 0x015B_5120, &AT_5120_OLD, vivivi_light_at_5120 as *const () as usize)
                                } else {
                                    Err(vivivi_loader::DetourError::OtherCode(base + 0x015B_5120))
                                };
                                if h8.is_ok() {
                                    SPLIT_4WAY_INSTALLED.store(true, Ordering::Release);
                                }
                                tracing::info!(
                                    "lighting split: installed (3-way={} 4-way={} a1_first={} c_after_a1={} sync={:?}: A1=0x3e..0x15b511b, A2=0x15b5120..0x48, B=0x49..0x4b, C=0x15b63ab..0x53)",
                                    lighting_split_3way_enabled(),
                                    h8.is_ok() && lighting_split_4way_enabled(),
                                    a1_first_enabled(),
                                    c_after_a1_enabled(),
                                    lighting_3way_sync(),
                                );
                            } else {
                                tracing::warn!("lighting split: 3-way hooks failed ({h6:?}, {h7:?}); falling back to 2-way");
                            }
                        } else {
                            tracing::warn!("lighting split: 3-way site byte mismatch; falling back to 2-way");
                        }
                    }
                    res => {
                        tracing::warn!("lighting split: hook failed, disabled: {res:?}");
                    }
                }
            }
        }
    }
    tracing::info!(
        "subrender LPT: scheduler installed (threads={threads}, mode={:?}, dyn_pop={dyn_pop_on}, rt_boost={}, lighting_split={})",
        lpt_mode(),
        rt_phase_boost_enabled(),
        lighting_split_installed(),
    );
}

/// The function of `reset` as it was.
static RESET: AtomicUsize = AtomicUsize::new(0);

/// In place of the function that sets every element of an array to -1: the
/// function, then the same for the added threads' elements.
extern "system" fn reset(a: usize, b: usize, c: usize, d: usize) -> u64 {
    // SAFETY: the address the detour stored, of the function's moved start.
    let original: extern "system" fn(usize, usize, usize, usize) -> u64 = unsafe { std::mem::transmute(RESET.load(Ordering::Acquire)) };
    let result = original(a, b, c, d);
    if let Some(live) = LIVE.get() {
        let i = live.table.reset.1;
        let stride = live.table.tables[i].stride;
        // SAFETY: elements of an array of ours.
        live.added_elements(i, |element, _| unsafe { std::ptr::write_bytes(element as *mut u8, 0xFF, stride) });
    }
    result
}

/// After call `k` of `built`, whose rcx was `first`: the same for each
/// added thread's element, which lies as far behind the build's last as
/// its index says.
fn built(first: usize, k: usize) {
    let Some(live) = LIVE.get() else { return };
    let built = &live.table.built[k];
    let (count, _) = elements(built.by, 0);
    let rel = i32::from_le_bytes([built.call.bytes[1], built.call.bytes[2], built.call.bytes[3], built.call.bytes[4]]);
    let callee = (live.base + built.call.rva + 5).wrapping_add_signed(rel as isize);
    for &row in built.rows {
        let last = first.wrapping_add_signed(row);
        for (k, &index) in live.added.iter().enumerate() {
            let added = match built.into {
                Some(table) => live.homes[table] + element(built.by, k, index) * built.stride,
                None => last + (element(built.by, k, index) - (count - 1)) * built.stride,
            };
            // SAFETY: an element of an array of ours, or of an object the
            // title allocated as long as `grown` says; the function is the
            // one the title's call names, which takes the element only.
            unsafe {
                match built.act {
                    Act::Call => {
                        let call: extern "system" fn(usize) -> usize = std::mem::transmute(callee);
                        call(added);
                    }
                    Act::Copy => std::ptr::copy_nonoverlapping(last as *const u8, added as *mut u8, built.stride),
                }
            }
        }
    }
}

/// The functions that make and that refresh the slots' viewports, as they
/// were.
static VIEWPORTS_CREATE: AtomicUsize = AtomicUsize::new(0);
static VIEWPORTS_REFRESH: AtomicUsize = AtomicUsize::new(0);

/// The added threads' viewports of the table of seven: allocated if the
/// build's last is and they are not, and its bytes.
fn slot_viewports() {
    let Some(live) = LIVE.get() else { return };
    let v = &live.table.slot_viewports;
    let table = live.homes[v.table] as *mut usize;
    // SAFETY: the table of ours, as long as the highest index needs; the
    // title's allocator, on a thread of the title's.
    unsafe {
        let last = table.add(BUILT + 1).read();
        if last == 0 {
            return;
        }
        let allocate: extern "system" fn(usize) -> usize = std::mem::transmute(live.base + v.allocate);
        for &index in live.added {
            // A thread's slot, and the one after it.
            for entry in [index as usize + 1, index as usize + 2] {
                let mut viewport = table.add(entry).read();
                if viewport == 0 {
                    viewport = allocate(v.size);
                    if viewport == 0 {
                        continue;
                    }
                }
                std::ptr::copy_nonoverlapping(last as *const u8, viewport as *mut u8, v.size);
                table.add(entry).write(viewport);
            }
        }
    }
}

extern "system" fn viewports_create(a: usize, b: usize, c: usize, d: usize) -> u64 {
    // SAFETY: the address the detour stored, of the function's moved start.
    let original: extern "system" fn(usize, usize, usize, usize) -> u64 = unsafe { std::mem::transmute(VIEWPORTS_CREATE.load(Ordering::Acquire)) };
    let result = original(a, b, c, d);
    slot_viewports();
    result
}

extern "system" fn viewports_refresh(a: usize, b: usize, c: usize, d: usize) -> u64 {
    // SAFETY: the address the detour stored, of the function's moved start.
    let original: extern "system" fn(usize, usize, usize, usize) -> u64 = unsafe { std::mem::transmute(VIEWPORTS_REFRESH.load(Ordering::Acquire)) };
    let result = original(a, b, c, d);
    slot_viewports();
    result
}

/// The particle manager's three arrays at its end: (offset, bytes, fill).
fn particle_arrays(s: &Subrender) -> ([(usize, usize, u8); 3], usize) {
    let all = *s.added.iter().max().unwrap_or(&0) as usize + 1;
    let mut at = s.particles.size;
    let arrays = s.particles.arrays.map(|(_, stride, fill)| {
        let array = (at, all * stride, fill);
        at += (all * stride).next_multiple_of(8);
        array
    });
    (arrays, at.next_multiple_of(16))
}

/// The particle manager's constructor as it was.
static PARTICLES: AtomicUsize = AtomicUsize::new(0);

/// In place of the particle manager's constructor: the constructor, then
/// the arrays at the object's end filled as it fills the build's.
extern "system" fn particles(this: usize, b: usize, c: usize, d: usize) -> usize {
    // SAFETY: the address the detour stored, of the function's moved start.
    let original: extern "system" fn(usize, usize, usize, usize) -> usize = unsafe { std::mem::transmute(PARTICLES.load(Ordering::Acquire)) };
    let result = original(this, b, c, d);
    if let Some(live) = LIVE.get() {
        for (at, bytes, fill) in particle_arrays(live.table).0 {
            // SAFETY: the object is allocated as long as these arrays need.
            unsafe { std::ptr::write_bytes((this + at) as *mut u8, fill, bytes) };
        }
    }
    result
}

/// The async queue's length with an event for every slot.
fn async_queue_size(s: &Subrender) -> usize {
    (s.async_queue.events_at + (*s.added.iter().max().unwrap_or(&0) as usize + 2) * 8).next_multiple_of(16)
}

/// In place of the call of the async queue's constructor: the call, then
/// an event for every slot behind the build's six.
extern "system" fn async_queue(this: usize, b: usize, c: usize, d: usize) -> usize {
    let Some(live) = LIVE.get() else { return 0 };
    let q = &live.table.async_queue;
    let rel = i32::from_le_bytes([q.construct.bytes[1], q.construct.bytes[2], q.construct.bytes[3], q.construct.bytes[4]]);
    let target = (live.base + q.construct.rva + 5).wrapping_add_signed(rel as isize);
    // SAFETY: the constructor the title's call names, and its own maker of
    // these events; the object is allocated as long as the events need.
    unsafe {
        let constructor: extern "system" fn(usize, usize, usize, usize) -> usize = std::mem::transmute(target);
        let result = constructor(this, b, c, d);
        let create: extern "system" fn() -> usize = std::mem::transmute(live.base + q.event_create);
        for slot in BUILT + 1..(async_queue_size(live.table) - q.events_at) / 8 {
            ((this + q.events_at + slot * 8) as *mut usize).write(create());
        }
        result
    }
}

/// `mov byte [rax + flag], 1` as the title has it, then the index byte:
/// the thread's number (sil) for the build's five, an added one's from
/// `added`, which are consecutive.
fn index_store_stub(s: &Subrender) -> Vec<u8> {
    let mut stub = s.index_store.old.to_vec();
    stub.extend([0x40, 0x80, 0xFE, BUILT as u8, 0x72, 0x04]); // cmp sil, 5; jb +4
    stub.extend([0x40, 0x80, 0xC6, s.added[0] - BUILT as u8]); // add sil, first - 5
    stub.extend([0x40, 0x88, 0xB0]); // mov [rax + index], sil
    stub.extend((s.index_at as u32).to_le_bytes());
    stub.push(0xC3);
    stub
}

/// `movzx r10d, byte [rax + index]` as the title has it, then the
/// thread's number from an added thread's index byte.
fn tag_stub(s: &Subrender) -> Vec<u8> {
    let mut stub = s.tag_index.old.to_vec();
    stub.extend([0x41, 0x80, 0xFA, s.added[0], 0x72, 0x04]); // cmp r10b, first; jb +4
    stub.extend([0x41, 0x83, 0xEA, s.added[0] - BUILT as u8]); // sub r10d, first - 5
    stub.push(0xC3);
    stub
}

/// The recording threads to run, if more than the build's: what
/// `VIVIVI_SUBRENDER_WORKERS` asks for, else `most`.
fn asked(most: usize) -> Option<usize> {
    let Ok(text) = std::env::var("VIVIVI_SUBRENDER_WORKERS") else {
        return (most > BUILT).then_some(most);
    };
    match text.trim().parse::<usize>() {
        Ok(n) if n == BUILT => None,
        Ok(n) if (BUILT + 1..=most).contains(&n) => Some(n),
        _ => {
            tracing::warn!("recording threads: VIVIVI_SUBRENDER_WORKERS={text} is not {BUILT} to {most}; the title keeps its {BUILT}");
            None
        }
    }
}

/// Gives the title in the image at `base` the recording threads
/// [`asked`] says, if it is a build we have the table
/// for. Call before any other hook is placed (a detour's moved
/// instructions would keep an address this aims elsewhere) and before the
/// title runs.
pub fn recording_threads(blake3_hex: &str, base: usize) {
    let Some(s) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.subrender) else {
        tracing::warn!("hook: none for this build (recording threads); the title keeps its {BUILT}");
        return;
    };
    // Eight at most: a recording thread's context takes a bit of a byte.
    let Some(threads) = asked((BUILT + s.added.len().min(vivivi_loader::MAX_ADDED)).min(8)) else {
        install_lpt_scheduler(s, base, BUILT);
        return;
    };
    let added = &s.added[..threads - BUILT];
    let Some(tls) = vivivi_loader::title_tls_index() else {
        tracing::warn!("recording threads: the title's TLS index is not known; the title keeps its {BUILT}");
        return;
    };
    let highest = *s.added.iter().max().unwrap_or(&0);

    // 1. The arrays.
    let moved: Vec<vivivi_loader::Moved> = s
        .tables
        .iter()
        .map(|t| vivivi_loader::Moved { rva: t.rva as u32, len: t.len as u32, room: room(t, highest) as u32, sites: t.sites, extra: t.extra, fields: t.fields })
        .collect();
    // SAFETY: the table is for this exact image (its hash), mapped at
    // `base`; no title code has run and no hook is placed.
    let homes = match unsafe { vivivi_loader::move_data(base, &moved) } {
        Ok(homes) => homes,
        Err(e) => {
            tracing::warn!("recording threads: the title's arrays not moved: {e}; the title keeps its {BUILT}");
            return;
        }
    };
    let sites: u32 = s.tables.iter().map(|t| t.sites).sum();
    tracing::debug!("hook: recording threads: {} arrays moved, {sites} instructions aimed at them", s.tables.len());
    let live = LIVE.get_or_init(|| Live { table: s, base, homes, added });
    for (i, t) in s.tables.iter().enumerate() {
        if t.fill == Fill::Ones {
            // SAFETY: elements of an array of ours.
            live.added_elements(i, |element, _| unsafe { std::ptr::write_bytes(element as *mut u8, 0xFF, t.stride) });
        }
    }

    match place(s, base, tls, threads) {
        Ok(replayed) => {
            install_lpt_scheduler(s, base, threads);
            tracing::info!(
                "recording threads: {threads} (index bytes {added:?} for the added ones), {replayed} setters reach each; async compute off"
            );
        }
        Err(e) => tracing::warn!("recording threads: {e}; the title keeps its {BUILT}"),
    }
}

#[cfg(test)]
std::arch::global_asm!(
    "
    .globl vivivi_test_light_redirect_rdi
vivivi_test_light_redirect_rdi:
    push rbx
    push rdi
    mov rbx, rcx
    mov rdi, rdx
    mov r11b, r8b
    ",
    light_redirect_rdi!(),
    "
    mov rax, rdi
    pop rdi
    pop rbx
    ret
    ",
);

#[cfg(test)]
mod lpt_tests {
    use super::*;

    #[test]
    fn cap6_keeps_two_fifo_workers_for_all_counts() {
        for workers in 5..=8u32 {
            let active = AtomicU32::new(0);
            let initial = AtomicU32::new(0);
            let wave = AtomicU32::new(workers);
            let (room, _) = begin_wave_credits(&active, &initial, &wave, 0, workers, true);
            assert_eq!(room, (workers - 2) as usize);
            let hoisted = initial_hoist_limit(LptMode::Dynamic, 6, room);
            assert!(hoisted <= (workers - 2) as usize);
            grant_initial_credits(&active, &initial, hoisted as u32, true);
            for pop_idx in 0..workers * 2 {
                let c = pop_credit(pop_idx, initial.load(Ordering::Relaxed), workers, active.load(Ordering::Acquire), 40);
                if c == PopCredit::MayHoist {
                    assert!(active.load(Ordering::Acquire) < workers - 2);
                }
            }
            for _ in 0..hoisted {
                release_credit(&active);
            }
            assert_eq!(active.load(Ordering::Acquire), 0);
        }
    }

    #[test]
    fn ema_slot_stays_in_0_to_498_and_maps_split_phases_to_500_503() {
        let base = 0x1_4000_0000usize;
        for pid in 0..128u32 {
            for rva in [0x015B_4AA0, 0x0093_CD10, 0x0125_8AD0, 0x00F0_8D20, 0x0111_C540] {
                assert!(lpt_ema_slot(0, base, base + rva, pid) < 499);
            }
        }
        assert_eq!(lpt_ema_slot((&raw const PART_A2_PHASE) as usize, base, 0, 1), EMA_LIGHT_A2);
        assert_eq!(lpt_ema_slot((&raw const PART_B_PHASE) as usize, base, 0, 1), EMA_LIGHT_B);
        assert_eq!(lpt_ema_slot((&raw const PART_C_PHASE) as usize, base, 0, 1), EMA_LIGHT_C);
        SPLIT_ACTIVE_THIS_FRAME.store(true, Ordering::Release);
        assert_eq!(lpt_ema_slot(0x1000, base, base + 0x015B_4AA0, 1), EMA_LIGHT_A);
        SPLIT_ACTIVE_THIS_FRAME.store(false, Ordering::Release);
    }

    #[test]
    fn ema_update_converges_and_clamps() {
        let slot = 498;
        LPT_EMA_US[slot].store(0, Ordering::Relaxed);
        lpt_ema_update(slot, 100_000); // clamped to 50_000
        assert_eq!(LPT_EMA_US[slot].load(Ordering::Relaxed), 50_000);
        lpt_ema_update(slot, 2_000);
        assert_eq!(LPT_EMA_US[slot].load(Ordering::Relaxed), (50_000 * 7 + 2_000) / 8);
    }

    #[test]
    fn four_way_lighting_takes_part_a1_first_and_keeps_the_others_in_order() {
        let mut tasks = [13, 22, 17, 12, 93];
        order_lighting_first(&mut tasks, 12);
        assert_eq!(tasks, [12, 13, 22, 17, 93]);
        order_lighting_first(&mut tasks, 12);
        assert_eq!(tasks, [12, 13, 22, 17, 93], "already first");
        order_lighting_first(&mut tasks, 93);
        assert_eq!(tasks, [93, 12, 13, 22, 17], "from the tail");
        order_lighting_first(&mut tasks, 27);
        assert_eq!(tasks, [93, 12, 13, 22, 17]);
        let mut batch = [99, 20 /* B */, 30 /* A2 */, 10 /* A1 */, 40 /* C */];
        order_lighting_producer(&mut batch, 30, 20);
        order_lighting_first(&mut batch, 10);
        assert_eq!(batch, [10, 99, 30, 20, 40]);
    }

    #[test]
    fn lighting_a2_keeps_the_retail_shadow_predicate_for_aligned_this() {
        unsafe extern "system" {
            fn vivivi_test_light_redirect_rdi(this: usize, rdi: usize, redirect_dil: u8) -> usize;
        }

        #[repr(C, align(256))]
        struct LightingState {
            before_count: u64,
            lights: u32,
            pad: [u8; 0x248 - 12],
            shadow_state: u64,
        }

        let incoming_rdi = 0x1234_ff;
        for (shadow_state, lights, expected) in [(1 << 32, 1 << 16, true), (0, 1, false), (1, 0, false)] {
            let lighting = LightingState { before_count: 0, lights, pad: [0; 0x248 - 12], shadow_state };
            let state = (&raw const lighting).cast::<u8>();
            let this = state as usize;
            assert_eq!(this & 0xff, 0);
            let dil = unsafe { lighting_dil_snapshot(&raw const state) }.unwrap();
            assert_eq!(dil, expected);
            let resumed = unsafe { vivivi_test_light_redirect_rdi(this, incoming_rdi, u8::from(dil)) };
            assert_eq!(resumed, (incoming_rdi & !0xff) | usize::from(expected));
            let unaligned = this + 1;
            assert_eq!(unsafe { vivivi_test_light_redirect_rdi(unaligned, incoming_rdi, 2) }, unaligned);
        }
        assert_eq!(unsafe { lighting_dil_snapshot(&std::ptr::null()) }, None);
    }

    #[test]
    fn deferred_mirror_cbv_layout_and_blend() {
        let flags = deferred_mirror_flags(0x1234_5678);
        assert_eq!(size_of_val(&flags), 16);
        assert_eq!(flags.0.as_ptr().align_offset(16), 0);
        assert_eq!(flags.0, [0x1234_5678, 0, 0, 0]);

        let weights = [0.125, 0.25, 0.5, 1.0, 2.0];
        let mut taus = [4.0, 2.0].into_iter();
        let blend = deferred_mirror_blend(weights, 1.0, || taus.next().unwrap(), f32::exp);
        assert_eq!(taus.next(), None);
        assert_eq!(size_of_val(&blend), 48);
        assert_eq!(blend.0.as_ptr().align_offset(16), 0);
        assert_eq!(&blend.0[..5], &weights);
        assert_eq!(&blend.0[5..8], &[0.0; 3]);
        assert_eq!(blend.0[8], (-0.25_f32).exp());
        assert_eq!(blend.0[9], (-1.0_f32).exp());
        assert_eq!(&blend.0[10..], &[0.0; 2]);
    }

    #[test]
    fn lighting_split_switches_default_on_with_kill_switch() {
        for on in [None, Some(""), Some("1"), Some(" 1 "), Some("true"), Some("on"), Some("yes"), Some("auto")] {
            assert!(parse_default_on_switch(on), "default-on {on:?}");
        }
        for off in ["0", " 0 ", "false", "FALSE", "off", "OFF", "no", "No"] {
            assert!(!parse_default_on_switch(Some(off)), "kill-switch {off}");
        }
    }

    #[test]
    fn four_way_part_c_waits_for_part_a1_and_never_deadlocks() {
        fn waiter(epoch: u64) -> (std::sync::mpsc::Receiver<()>, std::thread::JoinHandle<()>) {
            let (said, heard) = std::sync::mpsc::channel();
            let thread = std::thread::spawn(move || {
                TLS_LIGHT_EPOCH.with(|c| c.set(epoch));
                light_wait_part_a1();
                said.send(()).unwrap();
            });
            (heard, thread)
        }
        let soon = std::time::Duration::from_millis(80);
        let late = std::time::Duration::from_secs(10);

        // 1. 4-way: Part C is held until Part A1 ends.
        let epoch = light_sync_reset(true);
        let (heard, thread) = waiter(epoch);
        assert!(heard.recv_timeout(soon).is_err(), "Part C waits while Part A1 records");
        light_signal_part_a1_done();
        heard.recv_timeout(late).expect("Part C goes on when Part A1 ends");
        thread.join().unwrap();

        // 2. Part A1 first (head-of-batch order): zero wait.
        let epoch = light_sync_reset(true);
        light_signal_part_a1_done();
        let (heard, thread) = waiter(epoch);
        heard.recv_timeout(late).expect("nothing to wait for");
        thread.join().unwrap();

        // 3. Early-abort / unwind of Part A1 via LightingExitGuard unblocks Part C and resets TLS.
        let epoch = light_sync_reset(true);
        let (heard, thread) = waiter(epoch);
        assert!(heard.recv_timeout(soon).is_err());
        let panicked = std::panic::catch_unwind(|| {
            TLS_LIGHT_ROLE.with(|c| c.set(1));
            let _guard = LightingExitGuard { light_kind: 1, is_4way: true };
            panic!("simulated Part A1 early abort");
        });
        assert!(panicked.is_err());
        assert_eq!(TLS_LIGHT_ROLE.with(|c| c.get()), 0, "TLS role cleared on unwind");
        heard.recv_timeout(late).expect("Part C unblocked when Part A1 aborts");
        thread.join().unwrap();

        // 4. run_phases exit safety net (`light_sync_release_all`) unblocks Part C even if Part A1 never ran.
        let epoch = light_sync_reset(true);
        let (heard, thread) = waiter(epoch);
        assert!(heard.recv_timeout(soon).is_err());
        light_sync_release_all();
        heard.recv_timeout(late).expect("Part C released at run_phases exit");
        thread.join().unwrap();

        // 5. Next frame's epoch reset releases a stranded waiter from the previous epoch.
        let epoch = light_sync_reset(true);
        let (heard, thread) = waiter(epoch);
        assert!(heard.recv_timeout(soon).is_err());
        light_sync_reset(true);
        heard.recv_timeout(late).expect("released at next frame reset");
        thread.join().unwrap();
        light_signal_part_a1_done();

        // 6. 3-way fallback early exit: LightingExitGuard with is_4way=false must still unblock Part C.
        let epoch = light_sync_reset(true);
        let (heard, thread) = waiter(epoch);
        assert!(heard.recv_timeout(soon).is_err());
        {
            TLS_LIGHT_ROLE.with(|c| c.set(1));
            let _guard = LightingExitGuard { light_kind: 1, is_4way: false };
        }
        assert_eq!(TLS_LIGHT_ROLE.with(|c| c.get()), 0, "TLS role cleared on 3-way exit");
        heard.recv_timeout(late).expect("Part C unblocked when 3-way Part A exits early");
        thread.join().unwrap();

        // 7. Control: 2-way frames (`three_or_four_way=false`, no Part C) never wait for Part A1.
        let epoch = light_sync_reset(false);
        let (heard, thread) = waiter(epoch);
        heard.recv_timeout(late).expect("no wait in 2-way");
        thread.join().unwrap();
        light_sync_release_all();
    }

    #[test]
    fn four_way_a1_head_move_preserves_credit_balance_across_worker_counts() {
        for workers in [5u32, 6, 7, 8] {
            let active = AtomicU32::new(0);
            let initial = AtomicU32::new(0);
            let wave = AtomicU32::new(workers);
            let (room, carried) = begin_wave_credits(&active, &initial, &wave, 0, workers, true);
            assert_eq!(carried, 0);
            assert_eq!(room, (workers - 2) as usize);
            let limit = initial_hoist_limit(LptMode::Dynamic, 6, room);
            let hoisted = limit.min(4);
            let mut out = [101usize, 102, 103, 104, 201, 202, 10 /* A1 */, 203];
            order_lighting_first(&mut out, 10);
            assert_eq!(out[0], 10, "Part A1 must be first for {workers} workers");
            grant_initial_credits(&active, &initial, hoisted as u32, true);
            assert_eq!(active.load(Ordering::Acquire), hoisted as u32);
            let mut inherited = 0u32;
            for pop_idx in 0..workers {
                let credit = pop_credit(
                    pop_idx,
                    initial.load(Ordering::Relaxed),
                    workers,
                    active.load(Ordering::Acquire),
                    out.len() - pop_idx as usize,
                );
                if pop_idx < hoisted as u32 {
                    assert_eq!(credit, PopCredit::InheritInitial);
                    inherited += 1;
                } else {
                    assert_eq!(credit, PopCredit::Fifo);
                }
            }
            assert_eq!(inherited, hoisted as u32);
            for _ in 0..inherited {
                release_credit(&active);
            }
            assert_eq!(active.load(Ordering::Acquire), 0, "credits balanced for {workers} workers");
        }
    }
}

/// Steps 3 to 5, the count last: with any of them missing the title keeps
/// its five threads.
fn place(s: &'static Subrender, base: usize, tls: u32, threads: usize) -> Result<usize, String> {
    // SAFETY (every call below): the table is for this exact image (its
    // hash), mapped at `base`; each patch compares the bytes it replaces,
    // each detour decodes the function it is placed in, and no title code
    // runs yet.
    let patch = |what: &str, rva: usize, old: &[u8], new: &[u8]| unsafe {
        vivivi_loader::patch(base + rva, old, new).map_err(|e| format!("{what} at title+{rva:#x} not patched: {e}"))
    };
    let ends = |starts: &[usize]| -> Result<Vec<(usize, usize)>, String> {
        let rvas: Vec<u32> = starts.iter().map(|&f| f as u32).collect();
        unsafe { vivivi_loader::function_ends(base, &rvas) }
            .iter()
            .zip(starts)
            .map(|(end, &start)| end.map(|end| (base + start, base + end as usize)).ok_or(format!("title+{start:#x} is no function of the image")))
            .collect()
    };
    let detour = |what: &str, rva: usize, hook: usize, original: &AtomicUsize| -> Result<(), String> {
        let (start, end) = ends(&[rva])?[0];
        unsafe { vivivi_loader::detour_found(start, end, hook, original) }.map_err(|e| format!("{what} at title+{rva:#x} not placed: {e}"))
    };
    let with_last = |site: &vivivi_game::subrender::Site, last: &[u8]| -> Vec<u8> {
        let mut new = site.old.to_vec();
        let at = new.len() - last.len();
        new[at..].copy_from_slice(last);
        new
    };

    // 3. The setters.
    vivivi_loader::replay_bytes(tls, s.flag_at, s.index_at);
    let dirty = LIVE.get().map_or(0, |live| live.homes[s.dirty_words]);
    vivivi_loader::replay_dirty(std::array::from_fn(|row| dirty + s.tables[s.dirty_words].rows[row]));
    let starts: Vec<usize> = s.replay.iter().map(|&(start, _)| start).collect();
    let functions: Vec<(usize, usize, u32)> = ends(&starts)?.iter().zip(s.replay).map(|(&(start, end), &(_, dirty))| (start, end, dirty)).collect();
    let failed = unsafe { vivivi_loader::replay_install(&functions) };
    if let Some((at, e)) = failed.first() {
        return Err(format!("{} of {} setters not detoured, the first at {at:#x}: {e}", failed.len(), s.replay.len()));
    }

    // 5. Arrays inside objects, and elements the title constructs.
    let p = &s.particles;
    let (arrays, size) = particle_arrays(s);
    patch("the particle manager's size", p.alloc.rva, p.alloc.old, &with_last(&p.alloc, &(size as u32).to_le_bytes()))?;
    patch("the particle manager's size", p.free.rva, p.free.old, &with_last(&p.free, &(size as u32).to_le_bytes()))?;
    detour("the particle manager's constructor", p.constructor, particles as *const () as usize, &PARTICLES)?;
    for &(rva, array) in p.uses {
        patch("a particle array's offset", rva, &(p.arrays[array].0 as u32).to_le_bytes(), &(arrays[array].0 as u32).to_le_bytes())?;
    }
    let q = &s.async_queue;
    let size = (async_queue_size(s) as u32).to_le_bytes();
    patch("the async queue's size", q.alloc.rva, q.alloc.old, &with_last(&q.alloc, &size))?;
    patch("the async queue's size", q.free.rva, q.free.old, &with_last(&q.free, &size))?;
    unsafe { vivivi_loader::call_site(base + q.construct.rva, &q.construct.bytes, async_queue as *const () as usize) }
        .map_err(|e| format!("the async queue's constructor call not replaced: {e}"))?;
    for (k, b) in s.built.iter().enumerate() {
        unsafe { vivivi_loader::call_after(base + b.call.rva, &b.call.bytes, built, k) }
            .map_err(|e| format!("the call at title+{:#x} not replaced: {e}", b.call.rva))?;
    }
    for (site, size) in s.grown {
        patch("an object's size", site.rva, site.old, &with_last(site, &size.to_le_bytes()))?;
    }
    detour("the slot viewports' maker", s.slot_viewports.create, viewports_create as *const () as usize, &VIEWPORTS_CREATE)?;
    detour("the slot viewports' refresh", s.slot_viewports.refresh, viewports_refresh as *const () as usize, &VIEWPORTS_REFRESH)?;
    detour("the reset of an array", s.reset.0, reset as *const () as usize, &RESET)?;

    // 4. Counted or encoded by thread.
    unsafe { vivivi_loader::call_stub(base + s.tag_index.rva, s.tag_index.old, &tag_stub(s)) }
        .map_err(|e| format!("the waiter's tag at title+{:#x} not patched: {e}", s.tag_index.rva))?;
    unsafe { vivivi_loader::call_stub(base + s.index_store.rva, s.index_store.old, &index_store_stub(s)) }
        .map_err(|e| format!("the index byte's store at title+{:#x} not patched: {e}", s.index_store.rva))?;
    // Every rank the table of ours has an entry for; the title fills as
    // many as it has threads and the rest stay 0, which is what a rank
    // without an entry gets.
    for bound in &s.rank_bounds {
        patch("a rank bound", bound.rva, bound.old, &with_last(bound, &[(BUILT + s.added.len() - 1) as u8]))?;
    }
    let routines: [unsafe extern "C" fn(); 6] = [
        vivivi_track_load_first,
        vivivi_track_store_first,
        vivivi_track_clear_second,
        vivivi_track_load_second,
        vivivi_track_store_second,
        vivivi_track_clear_first,
    ];
    for (site, routine) in s.track_slots.iter().zip(routines) {
        // `jmp [rip]` and the routine's address: the title's call of the
        // stub goes on into the routine, which returns to the title.
        let mut stub = vec![0xFF, 0x25, 0, 0, 0, 0];
        stub.extend((routine as usize as u64).to_le_bytes());
        unsafe { vivivi_loader::call_stub(base + site.rva, site.old, &stub) }
            .map_err(|e| format!("a state record's slot at title+{:#x} not patched: {e}", site.rva))?;
    }
    let views: [unsafe extern "C" fn(); 2] = [vivivi_shadow_view_r12, vivivi_shadow_view_r15];
    for (site, routine) in s.shadow_views.iter().zip(views) {
        let mut stub = vec![0xFF, 0x25, 0, 0, 0, 0];
        stub.extend((routine as usize as u64).to_le_bytes());
        unsafe { vivivi_loader::call_stub(base + site.rva, site.old, &stub) }
            .map_err(|e| format!("a shadow map's view at title+{:#x} not patched: {e}", site.rva))?;
    }
    unsafe { vivivi_loader::call_after(base + s.track_made.rva, &s.track_made.bytes, track_made, 0) }
        .map_err(|e| format!("the state record's clearing at title+{:#x} not replaced: {e}", s.track_made.rva))?;
    patch("the contexts' slot mask", s.context_slots.rva, s.context_slots.old, &with_last(&s.context_slots, &[((1u32 << threads) - 1) as u8]))?;
    detour("frame_run_render_phases", s.run_phases, run_phases as *const () as usize, &RUN_PHASES)?;
    patch("async compute's switch", s.async_compute.rva, s.async_compute.old, &with_last(&s.async_compute, &[0]))?;
    patch("the count", s.count.rva, s.count.old, &with_last(&s.count, &(threads as u32).to_le_bytes()))?;
    Ok(s.replay.len())
}
