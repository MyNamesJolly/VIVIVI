//! Verified inline CPU micro-patches for the retail 1.0.2.1 title image.
//!
//! Every patch byte-verifies the exact expected instructions in memory before
//! mutating a single byte (fails open with a warning on any mismatch) and is
//! independently gated behind a `VIVIVI_*` env var (default ON; set to
//! `0`/`off`/`false`/`no` to disable):
//!
//! - `VIVIVI_TURN_LIMIT_OFF`: RVA `0x0087_52D4`, 6-byte `ja +0x326 -> nop`
//!   (preserves full motion vectors on fast camera flicks).
//! - `VIVIVI_DIV4_PATCH`: RVA `0x04D9_F200` (`0x4d9f2c9/ce/df/f8`), `div rcx -> shr eax, 2`.
//! - `VIVIVI_FAST_TANF`: IAT `0x0679_4710` (thunk `0x05F4_0840`) -> <0.5 ULP Padé `[7/6]`.
//! - `VIVIVI_PSO_CACHE`: per-thread 2-way 256-entry L1 cache over `0x00B5_A5D0`
//!   (`gfxPsoCache::Lookup`), invalidated on `0x0248_2C70` teardown generation
//!   (plus opt-in `VIVIVI_PSO_CACHE_VERIFY=1`, default OFF).
//! - `VIVIVI_CAS_TO_LOCK_ADD`: exact 44-site `[gfxContext+0x12198]` CAS loop
//!   replacement with atomic `LOCK ADD` (12) / `LOCK XADD` (31) / `LOCK XADD`
//!   no-cmp at `0x325B229` (1). Preserves atomicity.
//! - `tupdate.rs` 3 zero-bridge inline patches:
//!   - `VIVIVI_TUPDATE_PREFETCH`: `0x04EE_A9A0` (`prefetcht0 [rax+0x40]`).
//!   - `VIVIVI_ANIM_LPT_PRIO`: `0x0007_487B` (anim post-job priority promotion).
//!   - `VIVIVI_STREAM_BIT_TEST_OR`: `0x04D9_EDF0` (test-before-`lock or`).
//! - Wave 21C native CPU wins (byte-verified against live PE):
//!   - `VIVIVI_OPT_FENCE_WAIT`: `0x04FB_0AD0` (`SpinWaitFence` — fixes AMD `mwaitx`
//!     QPC-vs-TSC ~350x short timeout with 64-iter spin + `WaitOnAddress(25ms)`).
//!   - `VIVIVI_RT_COLLECTOR_PREFETCH`: `0x0326_2703` (4-record / 96 B `prefetcht0`
//!     lookahead in Scarlett's serial RT scene collector `RayTracing_GatherInstances`).
//!   - `VIVIVI_TTAS_SPINFIX`: `0x0000_4B40` (`CritSec_Enter` TTAS + inline TLS +
//!     exponential `PAUSE` backoff) & `0x04D9_DA60` (`sysTaskQueue_Pop` `PAUSE` on
//!     contention retry; leaves `0x0003_1E30` to `hooks::wave13_helpers`).
//!
//! Note: `0x04DA_9EC0` (`VIVIVI_FAST_SCAN_4DA9EC0`) is implemented directly in
//! `hooks.rs` (`page_sweep_release_avx2_entry`, upgraded to 128 B/iter `vptest`)
//! so there is no double-hook conflict with `VIVIVI_W13_HELPER_HOOKS`.

use std::cell::RefCell;
use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};

const TITLE_IMAGE_BLAKE3: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

// ---------------------------------------------------------------------------
// Env helpers
// ---------------------------------------------------------------------------

fn parse_env_bool(name: &str) -> Option<bool> {
    let v = std::env::var(name).ok()?;
    match v.trim().to_ascii_lowercase().as_str() {
        "0" | "false" | "off" | "no" => Some(false),
        "1" | "true" | "on" | "yes" => Some(true),
        _ => None,
    }
}

fn env_default_on(name: &str) -> bool {
    parse_env_bool(name).unwrap_or(true)
}

fn env_opt_in(name: &str) -> bool {
    parse_env_bool(name).unwrap_or(false)
}

// ---------------------------------------------------------------------------
// 1. VIVIVI_TURN_LIMIT_OFF (`0x0087_52D4`, 6-byte `ja +0x326 -> nop`)
// ---------------------------------------------------------------------------

const TURN_LIMIT_RVA: usize = 0x0087_52D4;
const TURN_LIMIT_OLD: [u8; 6] = [0x0F, 0x87, 0x26, 0x03, 0x00, 0x00];
const TURN_LIMIT_NEW: [u8; 6] = [0x90; 6];

fn install_turn_limit_off(base: usize) {
    match unsafe { vivivi_loader::patch(base + TURN_LIMIT_RVA, &TURN_LIMIT_OLD, &TURN_LIMIT_NEW) } {
        Ok(()) => tracing::info!(
            "title_opt: motion vectors follow fast camera turns at title+{TURN_LIMIT_RVA:#x} (VIVIVI_TURN_LIMIT_OFF=1)"
        ),
        Err(e) => tracing::warn!(
            "title_opt: turn limit patch skipped at title+{TURN_LIMIT_RVA:#x}: {e}"
        ),
    }
}

// ---------------------------------------------------------------------------
// 2. VIVIVI_PSO_CACHE (per-thread 2-way 256-entry L1 cache over 0x00B5_A5D0)
// ---------------------------------------------------------------------------

const PSO_LOOKUP_RVA: usize = 0x00B5_A5D0;
const PSO_LOOKUP_PROLOGUE: [u8; 6] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x55];

const PSO_TEARDOWN_RVA: usize = 0x0248_2C70;
const PSO_TEARDOWN_PROLOGUE: [u8; 6] = [0x41, 0x56, 0x56, 0x57, 0x55, 0x53];

const PSO_TABLE_CAP_RVA: usize = 0x075D_5AD8;
const PSO_TABLE_PTR_RVA: usize = 0x075D_5AE0;
const BLEND_TBL_RVA: usize = 0x075A_7EE0;
const DS_TBL_RVA: usize = 0x075A_58D0;
const RS_TBL_RVA: usize = 0x075A_5080;
const DS_FALLBACK_RVA: usize = 0x09DD_6F40;

const BLEND_TBL_CAP: usize = 512;
const DS_TBL_CAP: usize = 270;
const RS_TBL_CAP: usize = 78;

const PSO_SETS: usize = 128;
const PSO_GEN_MASK: u64 = (1u64 << 40) - 1;

static TITLE_BASE: AtomicUsize = AtomicUsize::new(0);
static ORIG_PSO_LOOKUP: AtomicUsize = AtomicUsize::new(0);
static ORIG_PSO_TEARDOWN: AtomicUsize = AtomicUsize::new(0);
static ORIG_TANF: AtomicUsize = AtomicUsize::new(0);

static PSO_GEN: AtomicU64 = AtomicU64::new(1);
static TABLE_WAS_NONEMPTY: AtomicBool = AtomicBool::new(false);
static PSO_CACHE_VERIFY: AtomicBool = AtomicBool::new(false);
static PSO_PARITY_OK: AtomicU64 = AtomicU64::new(0);
static PSO_PARITY_MISMATCH: AtomicU64 = AtomicU64::new(0);

#[inline(always)]
fn bump_pso_gen(counter: &AtomicU64) -> u64 {
    loop {
        let cur = counter.load(Ordering::Acquire);
        let mut next = (cur.wrapping_add(1)) & PSO_GEN_MASK;
        if next == 0 {
            next = 1;
        }
        if counter
            .compare_exchange_weak(cur, next, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            return next;
        }
    }
}

#[inline(always)]
fn load_pso_gen(counter: &AtomicU64) -> u64 {
    let g = counter.load(Ordering::Acquire) & PSO_GEN_MASK;
    if g == 0 { 1 } else { g }
}

#[repr(C, align(64))]
#[derive(Clone, Copy, Default)]
struct PsoEntry {
    prog_hash: u64,
    blend_hash: u64,
    ds_hash: u64,
    rs_hash: u64,
    tail_hi: u64,
    tail_lo_gen: u64,
    pso: usize,
    _pad: usize,
}

const _: () = {
    assert!(std::mem::size_of::<PsoEntry>() == 64);
    assert!(std::mem::align_of::<PsoEntry>() == 64);
};

#[derive(Clone, Copy, PartialEq, Eq)]
struct PsoKey {
    prog_hash: u64,
    blend_hash: u64,
    ds_hash: u64,
    rs_hash: u64,
    tail_hi: u64,
    tail_lo_gen: u64,
}

impl PsoKey {
    #[inline(always)]
    fn set_index(&self) -> usize {
        let mut h = self.prog_hash
            ^ self.blend_hash.wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ self.ds_hash.wrapping_mul(0xBF58_476D_1CE4_E5B9)
            ^ self.rs_hash.wrapping_mul(0x94D0_49BB_1331_11EB)
            ^ self.tail_hi.wrapping_mul(0x517C_C1B7_2722_0A95)
            ^ (self.tail_lo_gen & 0x00FF_FFFF).wrapping_mul(0x2545_F491_4F6C_DD1D);
        h ^= h >> 32;
        h ^= h >> 16;
        (h as usize) & (PSO_SETS - 1)
    }

    #[inline(always)]
    fn matches(&self, e: &PsoEntry) -> bool {
        e.tail_lo_gen == self.tail_lo_gen
            && e.prog_hash == self.prog_hash
            && e.blend_hash == self.blend_hash
            && e.ds_hash == self.ds_hash
            && e.rs_hash == self.rs_hash
            && e.tail_hi == self.tail_hi
    }
}

struct PsoCache {
    sets: [[PsoEntry; 2]; PSO_SETS],
    lru: [u8; PSO_SETS],
}

impl PsoCache {
    fn new() -> Self {
        Self {
            sets: [[PsoEntry::default(); 2]; PSO_SETS],
            lru: [0; PSO_SETS],
        }
    }

    #[inline(always)]
    fn lookup(&mut self, key: &PsoKey) -> usize {
        let set_idx = key.set_index();
        let set = &self.sets[set_idx];
        if key.matches(&set[0]) {
            self.lru[set_idx] = 1;
            return set[0].pso;
        }
        if key.matches(&set[1]) {
            self.lru[set_idx] = 0;
            return set[1].pso;
        }
        0
    }

    #[inline(always)]
    fn insert(&mut self, key: &PsoKey, pso: usize) {
        let set_idx = key.set_index();
        let way = if key.matches(&self.sets[set_idx][0]) {
            0
        } else if key.matches(&self.sets[set_idx][1]) {
            1
        } else {
            (self.lru[set_idx] & 1) as usize
        };
        self.sets[set_idx][way] = PsoEntry {
            prog_hash: key.prog_hash,
            blend_hash: key.blend_hash,
            ds_hash: key.ds_hash,
            rs_hash: key.rs_hash,
            tail_hi: key.tail_hi,
            tail_lo_gen: key.tail_lo_gen,
            pso,
            _pad: 0,
        };
        self.lru[set_idx] = (way ^ 1) as u8;
    }
}

thread_local! {
    static TL_PSO_CACHE: RefCell<Option<Box<PsoCache>>> = const { RefCell::new(None) };
}

#[derive(Clone, Copy)]
struct GuestPsoTables {
    table_cap: *const u32,
    table_ptr: *const usize,
    blend_tbl: *const *const u8,
    ds_tbl: *const *const u8,
    rs_tbl: *const *const u8,
    ds_fallback: *const u16,
}

impl GuestPsoTables {
    #[inline(always)]
    fn from_base(base: usize) -> Self {
        Self {
            table_cap: (base + PSO_TABLE_CAP_RVA) as *const u32,
            table_ptr: (base + PSO_TABLE_PTR_RVA) as *const usize,
            blend_tbl: (base + BLEND_TBL_RVA) as *const *const u8,
            ds_tbl: (base + DS_TBL_RVA) as *const *const u8,
            rs_tbl: (base + RS_TBL_RVA) as *const *const u8,
            ds_fallback: (base + DS_FALLBACK_RVA) as *const u16,
        }
    }

    #[inline(always)]
    unsafe fn table_live(&self) -> bool {
        let cap = unsafe { self.table_cap.read_volatile() };
        let ptr = unsafe { self.table_ptr.read_volatile() };
        cap != 0 && ptr != 0
    }

    #[inline(always)]
    unsafe fn extract_key(&self, desc: *const u8, pso_gen: u64) -> Option<PsoKey> {
        if desc.is_null() {
            return None;
        }
        let prog = unsafe { (desc as *const *const u8).read() };
        if prog.is_null() {
            return None;
        }
        let extra = unsafe { (desc.add(8) as *const *const u8).read() };
        if !extra.is_null() {
            let prog8 = unsafe { (prog.add(8) as *const *const u8).read() };
            if !prog8.is_null() && unsafe { (*prog8.add(0x56) & 0x10) == 0 } {
                return None;
            }
        }
        let blend_slot = usize::from(unsafe { (desc.add(0x10) as *const u16).read_unaligned() });
        if blend_slot >= BLEND_TBL_CAP {
            return None;
        }
        let tail_hi = unsafe { (desc.add(0x18) as *const u64).read_unaligned() };
        let dsv_format = (tail_hi >> 56) as u8;
        let ds_slot = if dsv_format == 0 {
            usize::from(unsafe { self.ds_fallback.read_volatile() })
        } else {
            usize::from(unsafe { (desc.add(0x12) as *const u16).read_unaligned() })
        };
        if ds_slot >= DS_TBL_CAP {
            return None;
        }
        let rs_slot = usize::from(unsafe { *desc.add(0x14) });
        if rs_slot >= RS_TBL_CAP {
            return None;
        }
        let blend_ptr = unsafe { self.blend_tbl.add(blend_slot).read_volatile() };
        if blend_ptr.is_null() {
            return None;
        }
        let ds_ptr = unsafe { self.ds_tbl.add(ds_slot).read_volatile() };
        if ds_ptr.is_null() {
            return None;
        }
        let rs_ptr = unsafe { self.rs_tbl.add(rs_slot).read_volatile() };
        if rs_ptr.is_null() {
            return None;
        }
        let prog_hash = unsafe { (prog.add(0x68) as *const u64).read() };
        let blend_hash = unsafe { (blend_ptr.add(8) as *const u64).read() };
        let ds_hash = unsafe { (ds_ptr.add(8) as *const u64).read() };
        let rs_hash = unsafe { (rs_ptr.add(8) as *const u64).read() };

        let b15 = u64::from(unsafe { *desc.add(0x15) & 0x7F });
        let b16 = u64::from(unsafe { *desc.add(0x16) });
        let b17 = u64::from(unsafe { *desc.add(0x17) });
        let tail_lo_gen = b15 | (b16 << 8) | (b17 << 16) | (pso_gen << 24);
        Some(PsoKey { prog_hash, blend_hash, ds_hash, rs_hash, tail_hi, tail_lo_gen })
    }
}

trait PsoCacheAccess {
    fn try_with_cache<R>(&mut self, f: impl FnOnce(&mut PsoCache) -> R) -> Option<R>;
}

struct TlsPsoCache;

impl PsoCacheAccess for TlsPsoCache {
    #[inline(always)]
    fn try_with_cache<R>(&mut self, f: impl FnOnce(&mut PsoCache) -> R) -> Option<R> {
        TL_PSO_CACHE
            .try_with(|cell| {
                let mut guard = cell.try_borrow_mut().ok()?;
                let cache = guard.get_or_insert_with(|| Box::new(PsoCache::new()));
                Some(f(cache))
            })
            .ok()
            .flatten()
    }
}

#[cfg(test)]
impl PsoCacheAccess for &mut PsoCache {
    #[inline(always)]
    fn try_with_cache<R>(&mut self, f: impl FnOnce(&mut PsoCache) -> R) -> Option<R> {
        Some(f(self))
    }
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
unsafe fn pso_lookup_with<C, FO>(
    tables: &GuestPsoTables,
    pso_gen: &AtomicU64,
    was_nonempty: &AtomicBool,
    verify_parity: bool,
    cache: &mut C,
    desc: *const u8,
    sync_compile: u8,
    orig: FO,
) -> usize
where
    C: PsoCacheAccess,
    FO: FnOnce(*const u8, u8) -> usize,
{
    if !unsafe { tables.table_live() } {
        if was_nonempty.swap(false, Ordering::AcqRel) {
            bump_pso_gen(pso_gen);
        }
        return orig(desc, sync_compile);
    }
    if sync_compile != 0 {
        return orig(desc, sync_compile);
    }
    if !was_nonempty.load(Ordering::Relaxed) {
        was_nonempty.store(true, Ordering::Relaxed);
    }
    let gen_before = load_pso_gen(pso_gen);
    let Some(key) = (unsafe { tables.extract_key(desc, gen_before) }) else {
        return orig(desc, sync_compile);
    };
    let hit = cache.try_with_cache(|c| c.lookup(&key)).unwrap_or(0);
    if hit != 0 && load_pso_gen(pso_gen) == gen_before {
        if !verify_parity {
            return hit;
        }
        let actual = orig(desc, sync_compile);
        if actual == hit {
            PSO_PARITY_OK.fetch_add(1, Ordering::Relaxed);
        } else {
            let n = PSO_PARITY_MISMATCH.fetch_add(1, Ordering::Relaxed) + 1;
            if n <= 16 {
                tracing::warn!(
                    cached = format_args!("{hit:#x}"),
                    actual = format_args!("{actual:#x}"),
                    mismatches = n,
                    "title_opt: VIVIVI_PSO_CACHE_VERIFY mismatch"
                );
            }
        }
        return actual;
    }
    let pso = orig(desc, sync_compile);
    if pso != 0 && unsafe { tables.table_live() } {
        let gen_after = load_pso_gen(pso_gen);
        if gen_after == gen_before
            && let Some(key_after) = (unsafe { tables.extract_key(desc, gen_after) })
            && key_after == key
        {
            let _ = cache.try_with_cache(|c| c.insert(&key, pso));
        }
    }
    pso
}

unsafe extern "C" fn hook_pso_lookup(desc: *const u8, sync_compile: u8) -> usize {
    let orig: unsafe extern "C" fn(*const u8, u8) -> usize =
        unsafe { std::mem::transmute(ORIG_PSO_LOOKUP.load(Ordering::Acquire)) };
    let tables = GuestPsoTables::from_base(TITLE_BASE.load(Ordering::Relaxed));
    unsafe {
        pso_lookup_with(
            &tables,
            &PSO_GEN,
            &TABLE_WAS_NONEMPTY,
            PSO_CACHE_VERIFY.load(Ordering::Relaxed),
            &mut TlsPsoCache,
            desc,
            sync_compile,
            |d, sc| orig(d, sc),
        )
    }
}

unsafe extern "C" fn hook_pso_teardown() {
    bump_pso_gen(&PSO_GEN);
    TABLE_WAS_NONEMPTY.store(false, Ordering::Release);
    let orig: unsafe extern "C" fn() =
        unsafe { std::mem::transmute(ORIG_PSO_TEARDOWN.load(Ordering::Acquire)) };
    unsafe { orig() };
    bump_pso_gen(&PSO_GEN);
}

fn install_pso_cache(base: usize) {
    let lookup_target = base + PSO_LOOKUP_RVA;
    let teardown_target = base + PSO_TEARDOWN_RVA;
    let lookup_ok = unsafe {
        std::slice::from_raw_parts(lookup_target as *const u8, PSO_LOOKUP_PROLOGUE.len())
    } == PSO_LOOKUP_PROLOGUE;
    let teardown_ok = unsafe {
        std::slice::from_raw_parts(teardown_target as *const u8, PSO_TEARDOWN_PROLOGUE.len())
    } == PSO_TEARDOWN_PROLOGUE;
    if !lookup_ok || !teardown_ok {
        tracing::warn!(lookup_ok, teardown_ok, "title_opt: prologue mismatch; VIVIVI_PSO_CACHE skipped");
        return;
    }
    if let Err(e) = unsafe {
        vivivi_loader::detour(
            teardown_target,
            &PSO_TEARDOWN_PROLOGUE,
            &[],
            hook_pso_teardown as *const () as usize,
            &ORIG_PSO_TEARDOWN,
        )
    } {
        tracing::warn!("title_opt: PSO teardown detour skipped: {e}");
        return;
    }
    match unsafe {
        vivivi_loader::detour(
            lookup_target,
            &PSO_LOOKUP_PROLOGUE,
            &[],
            hook_pso_lookup as *const () as usize,
            &ORIG_PSO_LOOKUP,
        )
    } {
        Ok(()) => tracing::info!(
            "title_opt: 2-way 256-entry L1 PSO cache active at title+{PSO_LOOKUP_RVA:#x} / teardown title+{PSO_TEARDOWN_RVA:#x} (VIVIVI_PSO_CACHE=1)"
        ),
        Err(e) => tracing::warn!("title_opt: PSO lookup detour skipped: {e}"),
    }
}

// ---------------------------------------------------------------------------
// 3. VIVIVI_CAS_TO_LOCK_ADD (44 verified atomic CAS -> LOCK ADD/XADD sites)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CasPatchKind {
    DirectAdd,
    XaddFull,
    XaddNoCmp,
}

struct CasSite {
    #[cfg_attr(not(test), allow(dead_code))]
    lea_rva: usize,
    span_rva: usize,
    kind: CasPatchKind,
    #[cfg_attr(not(test), allow(dead_code))]
    delta: i32,
    expected: &'static [u8],
    patch: &'static [u8],
}

include!("cas_sites.rs.inc");

fn verify_pdata_no_split_cas(base: usize, info: &vivivi_pe::ImageInfo) -> Result<(), String> {
    const UNW_FLAG_CHAININFO: u8 = 0x04;
    let Some(psec) = info.sections.iter().find(|s| s.name == ".pdata") else {
        return Ok(());
    };
    let mapped_end = info
        .sections
        .iter()
        .map(|s| s.rva as usize + s.virtual_size as usize)
        .max()
        .unwrap_or(0);
    let mut spans: Vec<(u32, u32)> = CAS_SITES
        .iter()
        .map(|s| (s.span_rva as u32, (s.span_rva + s.expected.len()) as u32))
        .collect();
    spans.sort_unstable_by_key(|s| s.0);

    let hits = |target: u32| -> Option<(u32, u32)> {
        let idx = spans.partition_point(|s| s.1 <= target);
        if idx < spans.len() {
            let (s0, s1) = spans[idx];
            if target > s0 && target < s1 {
                return Some((s0, s1));
            }
        }
        None
    };

    let bytes = unsafe { std::slice::from_raw_parts((base + psec.rva as usize) as *const u8, psec.virtual_size as usize) };
    for chunk in bytes.chunks_exact(12) {
        let b = u32::from_le_bytes(chunk[0..4].try_into().unwrap());
        let e = u32::from_le_bytes(chunk[4..8].try_into().unwrap());
        let u = u32::from_le_bytes(chunk[8..12].try_into().unwrap());
        if b == 0 && e == 0 {
            break;
        }
        if e <= b {
            continue;
        }
        if let Some((s0, s1)) = hits(b) {
            return Err(format!(".pdata begin {b:#x} inside [{s0:#x}, {s1:#x})"));
        }
        if let Some((s0, s1)) = hits(e) {
            return Err(format!(".pdata end {e:#x} inside [{s0:#x}, {s1:#x})"));
        }
        if u != 0 && (u as usize) + 16 <= mapped_end {
            let hdr = unsafe { std::slice::from_raw_parts((base + u as usize) as *const u8, 4) };
            if (hdr[0] >> 3) & UNW_FLAG_CHAININFO != 0 {
                let aligned_codes = (hdr[2] as usize + 1) & !1;
                let off = u as usize + 4 + aligned_codes * 2;
                if off + 12 <= mapped_end {
                    let cb = unsafe { std::slice::from_raw_parts((base + off) as *const u8, 12) };
                    let c0 = u32::from_le_bytes(cb[0..4].try_into().unwrap());
                    let c1 = u32::from_le_bytes(cb[4..8].try_into().unwrap());
                    if c1 > c0 && (hits(c0).is_some() || hits(c1).is_some()) {
                        return Err(format!("chained unwind [{c0:#x}, {c1:#x}) splits CAS span"));
                    }
                }
            }
        }
    }
    Ok(())
}

fn install_cas_to_lock_add(base: usize, info: &vivivi_pe::ImageInfo) {
    if let Err(reason) = verify_pdata_no_split_cas(base, info) {
        tracing::warn!("title_opt: CAS unwind check failed ({reason}); skipping all 44 sites");
        return;
    }
    for site in &CAS_SITES {
        if site.expected.len() != site.patch.len() {
            tracing::warn!("title_opt: CAS site length mismatch; skipping all 44 sites");
            return;
        }
        let current = unsafe {
            std::slice::from_raw_parts((base + site.span_rva) as *const u8, site.expected.len())
        };
        if current != site.expected {
            tracing::warn!(
                span_rva = format_args!("{:#x}", site.span_rva),
                "title_opt: CAS site byte mismatch; aborting all 44 sites transactionally"
            );
            return;
        }
    }
    let mut applied: Vec<&CasSite> = Vec::with_capacity(CAS_SITES.len());
    let (mut direct_add, mut xadd_full, mut xadd_nocmp) = (0usize, 0usize, 0usize);
    for site in &CAS_SITES {
        match unsafe { vivivi_loader::patch(base + site.span_rva, site.expected, site.patch) } {
            Ok(()) => {
                applied.push(site);
                match site.kind {
                    CasPatchKind::DirectAdd => direct_add += 1,
                    CasPatchKind::XaddFull => xadd_full += 1,
                    CasPatchKind::XaddNoCmp => xadd_nocmp += 1,
                }
            }
            Err(e) => {
                tracing::warn!("title_opt: CAS patch failed at {:#x} ({e}); rolling back {}", site.span_rva, applied.len());
                for prev in applied.into_iter().rev() {
                    let _ = unsafe { vivivi_loader::patch(base + prev.span_rva, prev.patch, prev.expected) };
                }
                return;
            }
        }
    }
    tracing::info!(
        total = applied.len(),
        direct_add,
        xadd_full,
        xadd_nocmp,
        "title_opt: 44-site [gfxContext+0x12198] CAS -> atomic LOCK ADD/XADD active (VIVIVI_CAS_TO_LOCK_ADD=1)"
    );
}

// ---------------------------------------------------------------------------
// 4. VIVIVI_DIV4_PATCH (`0x04D9_F200`, div rcx -> shr eax, 2)
// ---------------------------------------------------------------------------

fn install_div4_patch(base: usize) {
    const HELPER_4D9F3C0: [u8; 23] = [
        0x84, 0xC9, 0x7E, 0x10, 0xFE, 0xC9, 0x48, 0x8D, 0x15, 0xEB, 0xE1, 0x44, 0x01,
        0x0F, 0xB6, 0xC1, 0x8B, 0x04, 0x82, 0xC3, 0x31, 0xC0, 0xC3,
    ];
    const PRE_DIV_WINDOW: [u8; 30] = [
        0x4C, 0x89, 0xF0, 0x31, 0xD2, 0xC1, 0xE9, 0x03,
        0x4C, 0x89, 0x44, 0x24, 0x20,
        0xC7, 0x44, 0x24, 0x28, 0x88, 0x16, 0x00, 0x00,
        0x48, 0xC7, 0x44, 0x24, 0x30, 0x00, 0x00, 0x00, 0x00,
    ];
    const POST_DIV_WINDOW: [u8; 26] = [
        0x48, 0xB9, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
        0x89, 0x44, 0x24, 0x38,
        0x48, 0x8B, 0x05, 0xB0, 0xE7, 0x07, 0x05,
        0x48, 0x89, 0x4C, 0x24, 0x3C,
    ];
    let checks_ok = unsafe {
        std::slice::from_raw_parts((base + 0x04D9_F28E) as *const u8, 2) == [0xB1, 0x27]
            && std::slice::from_raw_parts((base + 0x04D9_F2DA) as *const u8, PRE_DIV_WINDOW.len()) == PRE_DIV_WINDOW
            && std::slice::from_raw_parts((base + 0x04D9_F2FB) as *const u8, POST_DIV_WINDOW.len()) == POST_DIV_WINDOW
            && std::slice::from_raw_parts((base + 0x04D9_F3C0) as *const u8, HELPER_4D9F3C0.len()) == HELPER_4D9F3C0
            && ((base + 0x061E_D5B8 + 0x26 * 4) as *const u32).read_unaligned() == 32
    };
    if !checks_ok {
        tracing::warn!("title_opt: div4 patch skipped (context/helper/table mismatch)");
        return;
    }
    let sites: &[(usize, &[u8], &[u8])] = &[
        (0x04D9_F2C9, &[0xE8, 0xF2, 0x00, 0x00, 0x00], &[0x0F, 0x1F, 0x44, 0x00, 0x00]),
        (0x04D9_F2CE, &[0x89, 0xC1], &[0x66, 0x90]),
        (0x04D9_F2DF, &[0xC1, 0xE9, 0x03], &[0x0F, 0x1F, 0x00]),
        (0x04D9_F2F8, &[0x48, 0xF7, 0xF1], &[0xC1, 0xE8, 0x02]),
    ];
    for &(rva, old, _) in sites {
        if unsafe { std::slice::from_raw_parts((base + rva) as *const u8, old.len()) } != old {
            tracing::warn!("title_opt: div4 patch skipped (byte mismatch at title+{rva:#x})");
            return;
        }
    }
    for &(rva, old, new) in sites {
        if let Err(e) = unsafe { vivivi_loader::patch(base + rva, old, new) } {
            tracing::warn!("title_opt: div4 patch failed at title+{rva:#x}: {e}");
            return;
        }
    }
    tracing::info!("title_opt: 0x4d9f200 div-by-4 patched to shr eax, 2 (VIVIVI_DIV4_PATCH=1)");
}

// ---------------------------------------------------------------------------
// 5. VIVIVI_FAST_TANF (IAT 0x0679_4710 -> <0.5 ULP Padé [7/6])
// ---------------------------------------------------------------------------

const TANF_IAT_RVA: usize = 0x0679_4710;

#[inline(always)]
fn fast_tanf_core(x: f32) -> f32 {
    const INV_HALF_PI: f64 = 0.636_619_772_367_581_4;
    const HALF_PI_HI: f64 = 1.570_796_326_734_125_6;
    const HALF_PI_LO: f64 = 6.077_100_506_506_192e-11;

    let xd = x as f64;
    let kf = (xd * INV_HALF_PI).round();
    let k = kf as i64;
    let r = (xd - kf * HALF_PI_HI) - kf * HALF_PI_LO;
    let r2 = r * r;
    let num = r * (135_135.0 + r2 * (-17_325.0 + r2 * (378.0 - r2)));
    let den = 135_135.0 + r2 * (-62_370.0 + r2 * (3_150.0 - 28.0 * r2));
    if (k & 1) == 0 {
        (num / den) as f32
    } else {
        (-den / num) as f32
    }
}

extern "C" fn hook_fast_tanf(x: f32) -> f32 {
    if x.is_finite() && x.abs() <= 1.0e5 {
        fast_tanf_core(x)
    } else {
        let orig: extern "C" fn(f32) -> f32 =
            unsafe { std::mem::transmute(ORIG_TANF.load(Ordering::Acquire)) };
        orig(x)
    }
}

fn install_fast_tanf(base: usize) {
    let jmp_check = unsafe { std::slice::from_raw_parts((base + 0x05F4_0840) as *const u8, 6) };
    if jmp_check != [0xFF, 0x25, 0xCA, 0x3E, 0x85, 0x00] {
        tracing::warn!("title_opt: fast tanf skipped (0x5f40840 thunk mismatch)");
        return;
    }
    let iat_addr = base + TANF_IAT_RVA;
    let old_ptr = unsafe { (iat_addr as *const usize).read_unaligned() };
    if old_ptr == 0 {
        tracing::warn!("title_opt: fast tanf skipped (null IAT slot)");
        return;
    }
    ORIG_TANF.store(old_ptr, Ordering::Release);
    let old_bytes = old_ptr.to_le_bytes();
    let new_bytes = (hook_fast_tanf as *const () as usize).to_le_bytes();
    match unsafe { vivivi_loader::patch(iat_addr, &old_bytes, &new_bytes) } {
        Ok(()) => tracing::info!("title_opt: Padé [7/6] fast tanf active at IAT title+{TANF_IAT_RVA:#x} (VIVIVI_FAST_TANF=1)"),
        Err(e) => tracing::warn!("title_opt: fast tanf IAT patch failed: {e}"),
    }
}

// ---------------------------------------------------------------------------
// 6. tupdate.rs 3 zero-bridge inline patches
// ---------------------------------------------------------------------------

const TU_BODY: usize = 0x04EE_A9A0;
const TU_BODY_LEN: usize = 205;
const TU_BODY_HASH: &str = "45f47cb8dab55d69db4cbedb32a0707c35425df3fa9306bf026103bbe8940e01";
const TU_RECORD: usize = 0x04EE_AA03 - TU_BODY;
const TU_ABSENT: usize = 0x04EE_AA69 - TU_BODY;
const TU_BLOCK_LEN: usize = 0x04EE_AA1B - 0x04EE_AA03;

const TU_OLD: [u8; TU_BLOCK_LEN] = [
    0x89, 0xC0, 0x48, 0xC1, 0xE0, 0x05, 0xF6, 0x44, 0x03, 0x0C, 0x01, 0x74,
    0x59, 0x48, 0x8B, 0x14, 0x03, 0x48, 0x8B, 0x4A, 0x28, 0x48, 0x01, 0xD8,
];
const TU_NEW: [u8; TU_BLOCK_LEN] = [
    0x48, 0xC1, 0xE0, 0x05, 0x48, 0x01, 0xD8, 0x0F, 0x18, 0x48, 0x40, 0xF6,
    0x40, 0x0C, 0x01, 0x74, 0x55, 0x48, 0x8B, 0x10, 0x48, 0x8B, 0x4A, 0x28,
];
const TU_OLD_ABSENT: [u8; 4] = [0x31, 0xD2, 0xEB, 0xA7];
const TU_NEW_ABSENT: [u8; 4] = [0x31, 0xD2, 0xEB, 0xAA];

fn install_tupdate_prefetch(base: usize, size: usize) {
    if size < TU_BODY + TU_BODY_LEN {
        tracing::warn!("title_opt: tupdate prefetch skipped (image too short)");
        return;
    }
    let body = unsafe { std::slice::from_raw_parts((base + TU_BODY) as *const u8, TU_BODY_LEN) };
    if blake3::hash(body).to_hex().as_str() != TU_BODY_HASH
        || body[TU_RECORD..TU_RECORD + TU_BLOCK_LEN] != TU_OLD
        || body[TU_ABSENT..TU_ABSENT + TU_OLD_ABSENT.len()] != TU_OLD_ABSENT
    {
        tracing::warn!("title_opt: tupdate prefetch skipped (body hash/bytes mismatch at 0x4eea9a0)");
        return;
    }
    let mut original = [0u8; TU_BODY_LEN];
    original.copy_from_slice(body);
    let mut patched = original;
    patched[TU_RECORD..TU_RECORD + TU_BLOCK_LEN].copy_from_slice(&TU_NEW);
    patched[TU_ABSENT..TU_ABSENT + TU_NEW_ABSENT.len()].copy_from_slice(&TU_NEW_ABSENT);
    match unsafe { vivivi_loader::patch(base + TU_BODY, &original, &patched) } {
        Ok(()) => tracing::info!("title_opt: pre-render prefetcht0 [rax+0x40] active at title+0x4eea9a0 (VIVIVI_TUPDATE_PREFETCH=1)"),
        Err(e) => tracing::warn!("title_opt: tupdate prefetch patch failed: {e}"),
    }
}

const LPT_BUILDER: usize = 0x0007_4780;
const LPT_BUILDER_LEN: usize = 1520;
const LPT_BUILDER_HASH: &str = "dea95f17a4b7029b159afcbfa73116a56407a9018d055d640e159ceecbefe6d4";
const LPT_SITE: usize = 0x0007_487B;
const LPT_SITE_LEN: usize = 7;
const LPT_SITE_ORIGINAL: [u8; LPT_SITE_LEN] = [0x45, 0x88, 0xBE, 0x9C, 0x00, 0x00, 0x00];
const LPT_SITE_HASH: &str = "7dbc61e3386fbbf8fe0b0efb5510981f4ab33f685f6a7efb791c21a68c5d808c";
const LPT_STUB_LEN: usize = 32;
const LPT_STUB_BODY: [u8; LPT_STUB_LEN - 5] = [
    0x41, 0x8D, 0x47, 0x01, 0x41, 0x83, 0xFF, 0x05, 0x41, 0x0F, 0x47, 0xC7, 0x80, 0x7F, 0x08, 0x02,
    0x41, 0x0F, 0x44, 0xC7, 0x41, 0x88, 0x86, 0x9C, 0x00, 0x00, 0x00,
];
const STUB_PAGE: usize = 4096;

fn rel32(next: usize, to: usize) -> Option<i32> {
    i32::try_from(to as i128 - next as i128).ok()
}

struct StubPage(usize);

impl StubPage {
    fn near(target: usize) -> Option<Self> {
        use windows_sys::Win32::System::Memory::{
            MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc,
        };
        const STEP: usize = 64 * 1024;
        const MAX_DIST: usize = 0x7000_0000;
        let origin = target & !(STEP - 1);
        (STEP..=MAX_DIST)
            .step_by(STEP)
            .flat_map(|d| [origin.checked_sub(d), origin.checked_add(d)])
            .flatten()
            .filter(|&candidate| candidate >= 0x1_0000)
            .find_map(|candidate| {
                let page = unsafe {
                    VirtualAlloc(
                        candidate as *const _,
                        STUB_PAGE,
                        MEM_RESERVE | MEM_COMMIT,
                        PAGE_EXECUTE_READWRITE,
                    )
                };
                (!page.is_null()).then_some(StubPage(page as usize))
            })
    }

    fn keep(self) -> usize {
        let at = self.0;
        std::mem::forget(self);
        at
    }
}

impl Drop for StubPage {
    fn drop(&mut self) {
        use windows_sys::Win32::System::Memory::{MEM_RELEASE, VirtualFree};
        unsafe { VirtualFree(self.0 as *mut _, 0, MEM_RELEASE) };
    }
}

fn install_anim_lpt_prio(base: usize, size: usize) {
    use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
    use windows_sys::Win32::System::Memory::{PAGE_EXECUTE_READ, VirtualProtect};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    if size < LPT_BUILDER + LPT_BUILDER_LEN {
        tracing::warn!("title_opt: anim_lpt_prio skipped (image too short)");
        return;
    }
    let builder = unsafe { std::slice::from_raw_parts((base + LPT_BUILDER) as *const u8, LPT_BUILDER_LEN) };
    if blake3::hash(builder).to_hex().as_str() != LPT_BUILDER_HASH {
        tracing::warn!("title_opt: anim_lpt_prio skipped (builder hash mismatch)");
        return;
    }
    let site_bytes = &builder[LPT_SITE - LPT_BUILDER..][..LPT_SITE_LEN];
    if site_bytes != LPT_SITE_ORIGINAL || blake3::hash(site_bytes).to_hex().as_str() != LPT_SITE_HASH {
        tracing::warn!("title_opt: anim_lpt_prio skipped (site mismatch at 0x7487b)");
        return;
    }
    let site = base + LPT_SITE;
    let Some(page) = StubPage::near(site) else {
        tracing::warn!("title_opt: anim_lpt_prio skipped (no near stub page)");
        return;
    };
    let stub = page.0;
    let (Some(to_stub), Some(back)) = (rel32(site + 5, stub), rel32(stub + LPT_STUB_LEN, site + LPT_SITE_LEN)) else {
        tracing::warn!("title_opt: anim_lpt_prio skipped (rel32 out of range)");
        return;
    };
    let mut code = [0u8; LPT_STUB_LEN];
    code[..LPT_STUB_BODY.len()].copy_from_slice(&LPT_STUB_BODY);
    code[LPT_STUB_BODY.len()] = 0xE9;
    code[LPT_STUB_BODY.len() + 1..].copy_from_slice(&back.to_le_bytes());
    let mut old = 0u32;
    unsafe {
        std::ptr::copy_nonoverlapping(code.as_ptr(), stub as *mut u8, LPT_STUB_LEN);
        if VirtualProtect(stub as *const _, STUB_PAGE, PAGE_EXECUTE_READ, &mut old) == 0 {
            tracing::warn!("title_opt: anim_lpt_prio skipped (VirtualProtect failed)");
            return;
        }
        FlushInstructionCache(GetCurrentProcess(), stub as *const _, LPT_STUB_LEN);
    }
    let mut jump = [0xE9, 0, 0, 0, 0, 0x66, 0x90];
    jump[1..5].copy_from_slice(&to_stub.to_le_bytes());
    match unsafe { vivivi_loader::patch(site, &LPT_SITE_ORIGINAL, &jump) } {
        Ok(()) => {
            let kept = page.keep();
            tracing::info!("title_opt: anim_lpt_prio active at title+{LPT_SITE:#x} -> stub {kept:#x} (VIVIVI_ANIM_LPT_PRIO=1)");
        }
        Err(e) => tracing::warn!("title_opt: anim_lpt_prio patch failed: {e}"),
    }
}

const STREAM_BIT_RVA: usize = 0x04D9_EDF0;
const STREAM_BIT_LEN: usize = 96;
const STREAM_BIT_HASH: &str = "c3c8c94dc718b100c53d7b577a05f3e390fde2e24e20468b07f0943c6ea1158c";

const STREAM_ORIG96: [u8; STREAM_BIT_LEN] = [
    0x81, 0xE2, 0xFF, 0xFF, 0xFF, 0x0F, 0x81, 0xFA, 0xFF, 0xFF, 0xFF, 0x0F, 0x74, 0x3C, 0x89, 0xD0,
    0x48, 0x69, 0xC0, 0xCD, 0x49, 0x49, 0x10, 0x49, 0x89, 0xC0, 0x48, 0xC1, 0xE8, 0x2A, 0x49, 0xC1,
    0xE8, 0x25, 0x45, 0x69, 0xC8, 0xF7, 0x01, 0x00, 0x00, 0x44, 0x29, 0xCA, 0x41, 0xB9, 0x01, 0x00,
    0x00, 0x00, 0x48, 0x8D, 0x14, 0x92, 0xC4, 0x42, 0x39, 0xF7, 0xC1, 0x48, 0xC1, 0xE2, 0x05, 0x48,
    0x8B, 0x4C, 0x11, 0x58, 0xF0, 0x44, 0x09, 0x04, 0x81, 0xC3, 0x48, 0x8B, 0x81, 0x78, 0x76, 0x00,
    0x00, 0xF0, 0x81, 0x88, 0x48, 0x49, 0x10, 0x00, 0x00, 0x40, 0x00, 0x00, 0xC3, 0xCC, 0xCC, 0xCC,
];

const STREAM_PATCH96: [u8; STREAM_BIT_LEN] = [
    0x81, 0xE2, 0xFF, 0xFF, 0xFF, 0x0F, 0x81, 0xFA, 0xFF, 0xFF, 0xFF, 0x0F, 0x74, 0x3E, 0x89, 0xD0,
    0x48, 0x69, 0xC0, 0xCD, 0x49, 0x49, 0x10, 0x49, 0x89, 0xC0, 0x48, 0xC1, 0xE8, 0x2A, 0x49, 0xC1,
    0xE8, 0x25, 0x45, 0x69, 0xC8, 0xF7, 0x01, 0x00, 0x00, 0x44, 0x29, 0xCA, 0x45, 0x31, 0xC9, 0x45,
    0x0F, 0xAB, 0xC1, 0x48, 0x8D, 0x14, 0x92, 0x48, 0xC1, 0xE2, 0x05, 0x48, 0x8B, 0x4C, 0x11, 0x58,
    0x44, 0x85, 0x0C, 0x81, 0x75, 0x05, 0xF0, 0x44, 0x09, 0x0C, 0x81, 0xC3, 0x48, 0x8B, 0x81, 0x78,
    0x76, 0x00, 0x00, 0xF0, 0x81, 0x88, 0x48, 0x49, 0x10, 0x00, 0x00, 0x40, 0x00, 0x00, 0xC3, 0xCC,
];

fn install_stream_bit_test_or(base: usize, size: usize) {
    if size < STREAM_BIT_RVA + STREAM_BIT_LEN {
        tracing::warn!("title_opt: stream_bit_test_or skipped (image too short)");
        return;
    }
    let at = base + STREAM_BIT_RVA;
    let live = unsafe { std::slice::from_raw_parts(at as *const u8, STREAM_BIT_LEN) };
    if live[0] == 0xE9 {
        tracing::info!("title_opt: stream_bit_test_or skipped (already detoured at 0x4d9edf0)");
        return;
    }
    if live != STREAM_ORIG96 || blake3::hash(live).to_hex().as_str() != STREAM_BIT_HASH {
        tracing::warn!("title_opt: stream_bit_test_or skipped (body hash/bytes mismatch at 0x4d9edf0)");
        return;
    }
    match unsafe { vivivi_loader::patch(at, &STREAM_ORIG96, &STREAM_PATCH96) } {
        Ok(()) => tracing::info!("title_opt: streaming bit test-before-lock-or active at title+0x4d9edf0 (VIVIVI_STREAM_BIT_TEST_OR=1)"),
        Err(e) => tracing::warn!("title_opt: stream_bit_test_or patch failed: {e}"),
    }
}

// ---------------------------------------------------------------------------
// 7. VIVIVI_OPT_FENCE_WAIT (`0x04FB_0AD0` SpinWaitFence: 64-spin + WaitOnAddress)
// ---------------------------------------------------------------------------
//
// Stock `0x04FB_0AD0` (`SpinWaitFence`) computes a 100 us timeout in QPC ticks
// (~1,000 ticks at 10 MHz) and passes it in `ebx` into AMD `mwaitx`, which
// counts TSC cycles (~0.25 us on a 4 GHz CPU — ~350-400x too short), dropping
// immediately into `Sleep(0)`/`Sleep(1)` spin loops (or #UD traps on Intel).
// Replacing `0x04FB_0AD0` with a 64-iteration `spin_loop()` fast path followed
// by `WaitOnAddress` (25 ms safety ceiling; woken immediately by
// `vivivi_gpu::fence::set`'s `WakeByAddressAll`) fixes both AMD and Intel and
// avoids kernel syscalls on sub-microsecond completions.

const FENCE_WAIT_RVA: usize = 0x04FB_0AD0;
/// `push r15..rbx; sub rsp, 0x58` (16 bytes, 0 RIP-relative operands).
const FENCE_WAIT_PROLOGUE: [u8; 16] = [
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54,
    0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x58,
];
const FENCE_DEFAULT_COMPARE_RVA: usize = 0x0010_A330;
/// `sub rcx, rdx; bt rcx, 0x37; setae al; ret` (12 bytes).
const FENCE_DEFAULT_COMPARE_BYTES: [u8; 12] = [
    0x48, 0x29, 0xD1, 0x48, 0x0F, 0xBA, 0xE1, 0x37, 0x0F, 0x93, 0xC0, 0xC3,
];
const FENCE_WAIT_TIMEOUT_MS: u32 = 25;
const FENCE_WAIT_SPIN_ITERS: usize = 64;

type WaitOnAddressFn = unsafe extern "system" fn(
    address: *const c_void,
    compare_address: *const c_void,
    address_size: usize,
    milliseconds: u32,
) -> i32;

static FENCE_WAIT_ACTIVE: AtomicBool = AtomicBool::new(false);
static FENCE_WAIT_ORIG: AtomicUsize = AtomicUsize::new(0);
static FENCE_DEFAULT_COMPARE_ADDR: AtomicUsize = AtomicUsize::new(0);
static FENCE_FAST_HITS: AtomicU64 = AtomicU64::new(0);
static FENCE_SPIN_HITS: AtomicU64 = AtomicU64::new(0);
static FENCE_WAKE_HITS: AtomicU64 = AtomicU64::new(0);
static FENCE_TIMEOUT_HITS: AtomicU64 = AtomicU64::new(0);
static FENCE_TIMEOUTS: AtomicU64 = AtomicU64::new(0);
static FENCE_FALLBACKS: AtomicU64 = AtomicU64::new(0);

/// Returns `true` when `VIVIVI_OPT_FENCE_WAIT` is installed on `0x04FB_0AD0`,
/// allowing `hooks::fence_wait` (`0x04FB_0A90`) to skip redundant double-hooking.
pub fn opt_fence_wait_active() -> bool {
    FENCE_WAIT_ACTIVE.load(Ordering::Acquire)
}

#[cfg(windows)]
fn resolve_wait_on_address() -> Option<WaitOnAddressFn> {
    static FN: OnceLock<Option<WaitOnAddressFn>> = OnceLock::new();
    *FN.get_or_init(|| {
        use windows_sys::Win32::System::LibraryLoader::{
            GetModuleHandleA, GetProcAddress, LoadLibraryA,
        };
        let dll = b"api-ms-win-core-synch-l1-2-0.dll\0";
        // SAFETY: NUL-terminated ASCII DLL and export names.
        unsafe {
            let mut module = GetModuleHandleA(dll.as_ptr());
            if module.is_null() {
                module = LoadLibraryA(dll.as_ptr());
            }
            if module.is_null() {
                return None;
            }
            let wait = GetProcAddress(module, b"WaitOnAddress\0".as_ptr())?;
            Some(std::mem::transmute::<_, WaitOnAddressFn>(wait))
        }
    })
}

#[cfg(not(windows))]
fn resolve_wait_on_address() -> Option<WaitOnAddressFn> {
    None
}

#[repr(C)]
struct FenceDesc {
    context: usize,
    compare: usize,
}

#[inline(always)]
fn fence_reached(observed: u64, expected: u64) -> bool {
    observed.wrapping_sub(expected) & 0x0080_0000_0000_0000 == 0
}

#[inline(always)]
unsafe fn fence_wait_core(
    obj: *const c_void,
    expected: u64,
    desc: *const FenceDesc,
    default_compare: usize,
    wait_fn: Option<WaitOnAddressFn>,
    fallback: impl FnOnce(),
) {
    if obj.is_null() || desc.is_null() {
        FENCE_FALLBACKS.fetch_add(1, Ordering::Relaxed);
        return fallback();
    }
    let Some(wait_on_address) = wait_fn else {
        FENCE_FALLBACKS.fetch_add(1, Ordering::Relaxed);
        return fallback();
    };
    // SAFETY: title passes a live `FenceDesc` for the duration of this call.
    let desc_ref = unsafe { &*desc };
    if desc_ref.context != 0 || desc_ref.compare != default_compare {
        FENCE_FALLBACKS.fetch_add(1, Ordering::Relaxed);
        return fallback();
    }
    type GetGpuAddress = extern "system" fn(*const c_void) -> u64;
    // SAFETY: live fence COM object has `GetGpuAddress` at vtable byte offset `0x60`.
    let get_address: GetGpuAddress = unsafe {
        let vtable = *obj.cast::<*const usize>();
        std::mem::transmute(*vtable.add(0x60 / std::mem::size_of::<usize>()))
    };
    let addr = get_address(obj);
    if addr == 0 || (addr & 7) != 0 {
        FENCE_FALLBACKS.fetch_add(1, Ordering::Relaxed);
        return fallback();
    }
    // SAFETY: fence owns this 8-byte aligned qword throughout the wait.
    let value = unsafe { &*(addr as *const AtomicU64) };
    let mut observed = value.load(Ordering::Acquire);
    if observed == u64::MAX {
        FENCE_FALLBACKS.fetch_add(1, Ordering::Relaxed);
        return fallback();
    }
    if fence_reached(observed, expected) {
        FENCE_FAST_HITS.fetch_add(1, Ordering::Relaxed);
        return;
    }
    for _ in 0..FENCE_WAIT_SPIN_ITERS {
        core::hint::spin_loop();
        observed = value.load(Ordering::Acquire);
        if observed == u64::MAX {
            FENCE_FALLBACKS.fetch_add(1, Ordering::Relaxed);
            return fallback();
        }
        if fence_reached(observed, expected) {
            FENCE_SPIN_HITS.fetch_add(1, Ordering::Relaxed);
            return;
        }
    }
    loop {
        // SAFETY: `addr` is an aligned live fence qword and `observed` is a local u64.
        let woken = unsafe {
            wait_on_address(
                addr as *const c_void,
                (&raw const observed).cast(),
                8,
                FENCE_WAIT_TIMEOUT_MS,
            ) != 0
        };
        observed = value.load(Ordering::Acquire);
        if observed == u64::MAX {
            FENCE_FALLBACKS.fetch_add(1, Ordering::Relaxed);
            return fallback();
        }
        if fence_reached(observed, expected) {
            let counter = if woken { &FENCE_WAKE_HITS } else { &FENCE_TIMEOUT_HITS };
            let hits = counter.fetch_add(1, Ordering::Relaxed) + 1;
            if hits == 1 || (hits >= 64 && hits.is_power_of_two()) || hits.is_multiple_of(4096) {
                tracing::debug!(
                    fast_hits = FENCE_FAST_HITS.load(Ordering::Relaxed),
                    spin_hits = FENCE_SPIN_HITS.load(Ordering::Relaxed),
                    wake_hits = FENCE_WAKE_HITS.load(Ordering::Relaxed),
                    timeout_hits = FENCE_TIMEOUT_HITS.load(Ordering::Relaxed),
                    timeouts = FENCE_TIMEOUTS.load(Ordering::Relaxed),
                    fallbacks = FENCE_FALLBACKS.load(Ordering::Relaxed),
                    "title_opt: VIVIVI_OPT_FENCE_WAIT counters"
                );
            }
            return;
        }
        if !woken {
            FENCE_TIMEOUTS.fetch_add(1, Ordering::Relaxed);
        }
    }
}

extern "system" fn hook_opt_fence_wait(
    obj: *const c_void,
    expected: u64,
    desc: *const FenceDesc,
    mode: u8,
) {
    // SAFETY: detour installed with matching 4-arg Win64 ABI and verified default compare RVA.
    unsafe {
        fence_wait_core(
            obj,
            expected,
            desc,
            FENCE_DEFAULT_COMPARE_ADDR.load(Ordering::Relaxed),
            resolve_wait_on_address(),
            || {
                type Original = extern "system" fn(*const c_void, u64, *const FenceDesc, u8);
                let orig: Original = std::mem::transmute(FENCE_WAIT_ORIG.load(Ordering::Acquire));
                orig(obj, expected, desc, mode);
            },
        );
    }
}

fn install_opt_fence_wait(base: usize, size: usize) {
    if resolve_wait_on_address().is_none() {
        tracing::warn!("title_opt: VIVIVI_OPT_FENCE_WAIT skipped (WaitOnAddress unavailable)");
        return;
    }
    if size < FENCE_WAIT_RVA + FENCE_WAIT_PROLOGUE.len()
        || size < FENCE_DEFAULT_COMPARE_RVA + FENCE_DEFAULT_COMPARE_BYTES.len()
    {
        tracing::warn!("title_opt: VIVIVI_OPT_FENCE_WAIT skipped (image too short)");
        return;
    }
    let cmp_addr = base + FENCE_DEFAULT_COMPARE_RVA;
    let cmp_live = unsafe {
        std::slice::from_raw_parts(cmp_addr as *const u8, FENCE_DEFAULT_COMPARE_BYTES.len())
    };
    if cmp_live != FENCE_DEFAULT_COMPARE_BYTES {
        tracing::warn!(
            "title_opt: VIVIVI_OPT_FENCE_WAIT skipped (default comparator mismatch at title+{FENCE_DEFAULT_COMPARE_RVA:#x})"
        );
        return;
    }
    FENCE_DEFAULT_COMPARE_ADDR.store(cmp_addr, Ordering::Release);
    match unsafe {
        vivivi_loader::detour(
            base + FENCE_WAIT_RVA,
            &FENCE_WAIT_PROLOGUE,
            &[],
            hook_opt_fence_wait as *const () as usize,
            &FENCE_WAIT_ORIG,
        )
    } {
        Ok(()) => {
            FENCE_WAIT_ACTIVE.store(true, Ordering::Release);
            tracing::info!(
                "title_opt: SpinWaitFence at title+{FENCE_WAIT_RVA:#x} uses 64-spin + WaitOnAddress({FENCE_WAIT_TIMEOUT_MS}ms) (VIVIVI_OPT_FENCE_WAIT=1)"
            );
        }
        Err(e) => tracing::warn!(
            "title_opt: VIVIVI_OPT_FENCE_WAIT skipped at title+{FENCE_WAIT_RVA:#x}: {e}"
        ),
    }
}

// ---------------------------------------------------------------------------
// 8. VIVIVI_TTAS_SPINFIX (`0x0000_4B40` TTAS critical section & `0x04D9_DA60` MPMC pause)
// ---------------------------------------------------------------------------
//
// - `0x0000_4B40` (`CritSec_Enter`, 13,168 callers): replaces the out-of-line
//   TLS redirect thunk + raw `LOCK CMPXCHG` spinloop + out-of-line `0x4f4b620`
//   `pause; ret` with inline `gs:[0x58]` TLS lookup, TTAS read-before-CAS, and
//   inline exponential `PAUSE` backoff (1->2->4). Preserves exact lock word
//   layout (`[lock+0x00] = (tid<<32)|owned_or_waiters`, unlocked =
//   `0xFFFF_FFFF_0000_0000`, `[lock+0x10] = depth`, `[lock+0x1c] = spin_cap`),
//   `0x00A7_C330` slow waiter, and `0x010D_65A0` TID initializer. Fully
//   compatible with `hooks::range_allocator`, `hooks::stream_pager`,
//   `hooks::wave17::g5`, and `vivivi_hle::water_order` (which call `base + 0x4B40`).
// - `0x04D9_DA60` (`sysTaskQueue_Pop`): adds `core::hint::spin_loop()` on
//   contention retries (complements `hooks::wave16::H7` on `0x04D9_D9F0` for
//   indirect callers or when `VIVIVI_W16_H7=0`).
// - Intentionally does NOT touch `0x0003_1E30` (`frameheap_alloc`), which is
//   already hooked by `hooks::wave13_helpers`.

const CRIT_LOCK_RVA: usize = 0x0000_4B40;
/// First 18 bytes of `0x4B40` — stops right before `mov rax, gs:[0x58]` at
/// `+0x4B52` so byte verification succeeds identically both before and after
/// `vivivi_loader::tls::redirect`.
const CRIT_LOCK_PROLOGUE: [u8; 18] = [
    0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x28,
    0x8B, 0x69, 0x1C, 0x48, 0x8B, 0x19,
];
const CRIT_SLOW_WAIT_RVA: usize = 0x00A7_C330;
const CRIT_SLOW_WAIT_BYTES: [u8; 5] = [0xE9, 0x0B, 0x00, 0x00, 0x00];
const GET_TID_RVA: usize = 0x010D_65A0;
const GET_TID_BYTES: [u8; 7] = [0x48, 0xFF, 0x25, 0x11, 0xCF, 0x6B, 0x05];
const TLS_TID_OFFSET: usize = 0x1454;

const MPMC_POP_RVA: usize = 0x04D9_DA60;
const MPMC_POP_PROLOGUE: [u8; 8] = [0x8B, 0x41, 0x04, 0x41, 0x89, 0xC0, 0x89, 0xC2];
const MPMC_RING_MASK: u32 = 0x7FF;
const MPMC_RING_STRIDE: u32 = 0x800;

const CS_FREE_OWNER: u64 = 0xFFFF_FFFF_0000_0000;
const CS_TTAS_SPIN_CAP_DEFAULT: u32 = 1024;
const CS_TTAS_SPIN_CAP_MAX: u32 = 16_384;

static SPINFIX_CLAIMED: AtomicBool = AtomicBool::new(false);
static SPINFIX_TLS_INDEX: AtomicU32 = AtomicU32::new(u32::MAX);
static SPINFIX_GET_TID: AtomicUsize = AtomicUsize::new(0);
static SPINFIX_SLOW_WAIT: AtomicUsize = AtomicUsize::new(0);

#[inline]
fn resolve_cs_ttas_spin_cap(override_raw: Option<&str>) -> u32 {
    override_raw
        .and_then(|s| s.trim().parse::<u32>().ok())
        .filter(|&v| v <= CS_TTAS_SPIN_CAP_MAX)
        .unwrap_or(CS_TTAS_SPIN_CAP_DEFAULT)
}

#[inline]
fn cs_ttas_spin_cap() -> u32 {
    static CAP: OnceLock<u32> = OnceLock::new();
    *CAP.get_or_init(|| resolve_cs_ttas_spin_cap(std::env::var("VIVIVI_TTAS_SPIN_CAP").ok().as_deref()))
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
#[inline]
fn current_tls_array() -> usize {
    let array: usize;
    // SAFETY: reads `ThreadLocalStoragePointer` from Win64 TEB `gs:[0x58]`.
    unsafe { core::arch::asm!("mov {}, gs:[0x58]", out(reg) array, options(nostack, readonly)) };
    array
}

#[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
#[inline]
fn current_tls_array() -> usize {
    0
}

#[cold]
#[inline(never)]
fn fetch_title_tid(slot: *mut u32, thunk: &AtomicUsize) -> u32 {
    // SAFETY: installer publishes the verified `0x010D_65A0` TID thunk before
    // any title code runs; `slot` (when non-null) is this thread's TLS TID slot.
    let get_tid: extern "system" fn() -> u32 =
        unsafe { std::mem::transmute(thunk.load(Ordering::Relaxed)) };
    let tid = get_tid();
    if !slot.is_null() {
        unsafe { slot.write(tid) };
    }
    tid
}

#[inline(always)]
fn resolve_title_tid(
    index: u32,
    array: impl FnOnce() -> usize,
    offset: usize,
    thunk: &AtomicUsize,
) -> u32 {
    if index != u32::MAX {
        let tls = array();
        if tls != 0 {
            // SAFETY: OS-assigned title TLS index selects this thread's static TLS block.
            let block = unsafe { *((tls as *const usize).add(index as usize)) };
            if block != 0 {
                let slot = (block + offset) as *mut u32;
                let cached = unsafe { slot.read() };
                if cached != u32::MAX {
                    return cached;
                }
                return fetch_title_tid(slot, thunk);
            }
        }
    }
    fetch_title_tid(std::ptr::null_mut(), thunk)
}

#[inline(always)]
fn try_cs(lock: usize, tid: u32) -> Result<(), u64> {
    // SAFETY: guest critical section token is 8-byte aligned; only the owner mutates depth.
    let owner = unsafe { &*(lock as *const AtomicU64) };
    let depth = (lock + 0x10) as *mut u32;
    let seen = owner.load(Ordering::Relaxed);
    if (seen >> 32) as u32 == tid {
        unsafe { depth.write(depth.read().wrapping_add(1)) };
        return Ok(());
    }
    if seen != CS_FREE_OWNER {
        return Err(seen);
    }
    owner.compare_exchange(
        CS_FREE_OWNER,
        ((tid as u64) << 32) | 1,
        Ordering::Acquire,
        Ordering::Relaxed,
    )?;
    unsafe { depth.write(1) };
    Ok(())
}

#[cold]
#[inline(never)]
fn contended_cs(
    lock: usize,
    tid: u32,
    mut observed: u64,
    spin_cap_limit: u32,
    mut slow_wait: impl FnMut(usize, u32, u64) -> u64,
) {
    let owner_word = unsafe { &*(lock as *const AtomicU64) };
    let recursion = (lock + 0x10) as *mut u32;
    let spin_cap = unsafe { *((lock + 0x1c) as *const u32) };
    let desired = ((tid as u64) << 32) | 1;
    let mut rem = spin_cap.min(spin_cap_limit);
    let mut backoff = 1u32;

    while rem > 0 {
        if observed == CS_FREE_OWNER {
            match owner_word.compare_exchange_weak(
                CS_FREE_OWNER,
                desired,
                Ordering::Acquire,
                Ordering::Relaxed,
            ) {
                Ok(_) => {
                    // SAFETY: lock exclusively acquired by this thread.
                    unsafe { *recursion = 1 };
                    return;
                }
                Err(cur) => observed = cur,
            }
        } else {
            for _ in 0..backoff {
                core::hint::spin_loop();
            }
            if backoff < 4 {
                backoff <<= 1;
            }
            observed = owner_word.load(Ordering::Relaxed);
            rem -= 1;
        }
    }

    loop {
        while observed != CS_FREE_OWNER {
            let waited = slow_wait(lock, tid, observed);
            if (waited as u8) != 0 {
                return;
            }
            observed = owner_word.load(Ordering::Relaxed);
        }
        match owner_word.compare_exchange(
            CS_FREE_OWNER,
            desired,
            Ordering::Acquire,
            Ordering::Relaxed,
        ) {
            Ok(_) => {
                // SAFETY: lock exclusively acquired by this thread.
                unsafe { *recursion = 1 };
                return;
            }
            Err(cur) => observed = cur,
        }
    }
}

#[inline(always)]
fn acquire_critical_section_ttas(
    lock: usize,
    tid: u32,
    spin_cap_limit: u32,
    slow_wait: impl FnMut(usize, u32, u64) -> u64,
) {
    if let Err(observed) = try_cs(lock, tid) {
        contended_cs(lock, tid, observed, spin_cap_limit, slow_wait);
    }
}

extern "system" fn hook_critical_lock_ttas(lock: usize) {
    let tid = resolve_title_tid(
        SPINFIX_TLS_INDEX.load(Ordering::Acquire),
        current_tls_array,
        TLS_TID_OFFSET,
        &SPINFIX_GET_TID,
    );
    acquire_critical_section_ttas(lock, tid, cs_ttas_spin_cap(), |l, t, obs| {
        // SAFETY: verified `0x00A7_C330` slow waiter returns acquisition flag in `AL`.
        let slow_wait: extern "system" fn(usize, u32, u64) -> u64 =
            unsafe { std::mem::transmute(SPINFIX_SLOW_WAIT.load(Ordering::Relaxed)) };
        slow_wait(l, t, obs)
    });
}

/// Bounded 2048-slot Vyukov MPMC queue pop matching `0x04D9_DA60`, adding
/// `core::hint::spin_loop()` (`PAUSE`) on contention retries.
extern "system" fn hook_mpmc_pop_pause(queue: usize) -> u64 {
    // SAFETY: `queue` layout verified against `0x04D9_DA60` disassembly.
    let dequeue_pos = unsafe { &*((queue + 0x04) as *const AtomicU32) };
    let seqs = (queue + 0x08) as *const AtomicU32;
    let items = (queue + 0x2008) as *const u64;

    let mut pos = dequeue_pos.load(Ordering::Relaxed);
    loop {
        let idx = (pos & MPMC_RING_MASK) as usize;
        // SAFETY: `idx < 2048`.
        let seq_cell = unsafe { &*seqs.add(idx) };
        let expected = pos.wrapping_add(1);
        let seq = seq_cell.load(Ordering::Acquire);
        let diff = seq.wrapping_sub(expected) as i32;
        if diff == 0 {
            match dequeue_pos.compare_exchange_weak(
                pos,
                expected,
                Ordering::AcqRel,
                Ordering::Relaxed,
            ) {
                Ok(_) => {
                    // SAFETY: slot `idx` is exclusively claimed until `seq_cell` store.
                    let item = unsafe { *items.add(idx) };
                    seq_cell.store(pos.wrapping_add(MPMC_RING_STRIDE), Ordering::Release);
                    return item;
                }
                Err(new_pos) => {
                    core::hint::spin_loop();
                    pos = new_pos;
                }
            }
        } else if diff < 0 {
            return 0;
        } else {
            core::hint::spin_loop();
            pos = dequeue_pos.load(Ordering::Relaxed);
        }
    }
}

fn install_ttas_spinfix(base: usize, size: usize) {
    if SPINFIX_CLAIMED
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
        .is_err()
    {
        tracing::warn!("title_opt: VIVIVI_TTAS_SPINFIX already initialized");
        return;
    }
    if size < MPMC_POP_RVA + MPMC_POP_PROLOGUE.len()
        || size < GET_TID_RVA + GET_TID_BYTES.len()
        || size < CRIT_SLOW_WAIT_RVA + CRIT_SLOW_WAIT_BYTES.len()
    {
        tracing::warn!("title_opt: VIVIVI_TTAS_SPINFIX skipped (image too short)");
        return;
    }

    // Verify helper targets (`0x00A7_C330` and `0x010D_65A0`) before patching `0x4B40`.
    let slow_ok = unsafe {
        std::slice::from_raw_parts(
            (base + CRIT_SLOW_WAIT_RVA) as *const u8,
            CRIT_SLOW_WAIT_BYTES.len(),
        )
    } == CRIT_SLOW_WAIT_BYTES;
    let tid_ok = unsafe {
        std::slice::from_raw_parts((base + GET_TID_RVA) as *const u8, GET_TID_BYTES.len())
    } == GET_TID_BYTES;

    let lock_res = if slow_ok && tid_ok {
        SPINFIX_GET_TID.store(base + GET_TID_RVA, Ordering::Relaxed);
        SPINFIX_SLOW_WAIT.store(base + CRIT_SLOW_WAIT_RVA, Ordering::Relaxed);
        SPINFIX_TLS_INDEX.store(
            vivivi_loader::title_tls_index().unwrap_or(u32::MAX),
            Ordering::Release,
        );
        // SAFETY: verified exact 18-byte prologue before `gs:[0x58]` and verified helpers.
        unsafe {
            vivivi_loader::replace(
                base + CRIT_LOCK_RVA,
                &CRIT_LOCK_PROLOGUE,
                hook_critical_lock_ttas as *const () as usize,
            )
            .map_err(|e| e.to_string())
        }
    } else {
        Err(format!("helper mismatch (slow_ok={slow_ok}, tid_ok={tid_ok})"))
    };

    // SAFETY: verified exact 8-byte entry at `0x04D9_DA60`; non-overlapping with `wave16::H7` (`0x04D9_D9F0`).
    let mpmc_res = unsafe {
        vivivi_loader::replace(
            base + MPMC_POP_RVA,
            &MPMC_POP_PROLOGUE,
            hook_mpmc_pop_pause as *const () as usize,
        )
        .map_err(|e| e.to_string())
    };

    match (&lock_res, &mpmc_res) {
        (Ok(()), Ok(())) => tracing::info!(
            spin_cap = cs_ttas_spin_cap(),
            "title_opt: VIVIVI_TTAS_SPINFIX active (0x4b40 TTAS lock + inline TLS, 0x4d9da60 MPMC pause)"
        ),
        _ => tracing::warn!(
            "title_opt: VIVIVI_TTAS_SPINFIX partial status: lock={lock_res:?}, mpmc={mpmc_res:?}"
        ),
    }
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

pub fn install(blake3_hex: &str, base: usize, info: &vivivi_pe::ImageInfo) {
    if blake3_hex != TITLE_IMAGE_BLAKE3 {
        tracing::debug!("title_opt: unknown title build; skipping inline CPU micro-patches");
        return;
    }
    let size = info.size_of_image as usize;
    TITLE_BASE.store(base, Ordering::Release);

    let turn_off = env_default_on("VIVIVI_TURN_LIMIT_OFF");
    let pso_on = env_default_on("VIVIVI_PSO_CACHE");
    let pso_verify = env_opt_in("VIVIVI_PSO_CACHE_VERIFY");
    let cas_on = env_default_on("VIVIVI_CAS_TO_LOCK_ADD");
    let div4_on = env_default_on("VIVIVI_DIV4_PATCH");
    let tanf_on = env_default_on("VIVIVI_FAST_TANF");
    let tu_pref_on = env_default_on("VIVIVI_TUPDATE_PREFETCH");
    let anim_prio_on = env_default_on("VIVIVI_ANIM_LPT_PRIO");
    let stream_bit_on = env_default_on("VIVIVI_STREAM_BIT_TEST_OR");
    let opt_fence_wait_on = parse_env_bool("VIVIVI_OPT_FENCE_WAIT")
        .or_else(|| parse_env_bool("VIVIVI_FENCE_WAIT_ON_ADDR"))
        .unwrap_or(true);
    let rt_prefetch_on = env_default_on("VIVIVI_RT_COLLECTOR_PREFETCH");
    let ttas_spinfix_on = env_default_on("VIVIVI_TTAS_SPINFIX");

    PSO_CACHE_VERIFY.store(pso_verify, Ordering::Release);

    if turn_off {
        install_turn_limit_off(base);
    }
    if pso_on {
        install_pso_cache(base);
    }
    if cas_on {
        install_cas_to_lock_add(base, info);
    }
    if div4_on {
        install_div4_patch(base);
    }
    if tanf_on {
        install_fast_tanf(base);
    }
    if tu_pref_on {
        install_tupdate_prefetch(base, size);
    }
    if anim_prio_on {
        install_anim_lpt_prio(base, size);
    }
    if stream_bit_on {
        install_stream_bit_test_or(base, size);
    }
    if opt_fence_wait_on {
        install_opt_fence_wait(base, size);
    }
    if rt_prefetch_on {
        crate::rt_collector::install(base, info);
    }
    if ttas_spinfix_on {
        install_ttas_spinfix(base, size);
    }
    crate::shader_pack_mem::install(base);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::sync::atomic::{AtomicPtr, AtomicU16, AtomicU32};

    #[repr(C)]
    struct MockProg {
        _pad0: u64,
        prog8: *const u8,
        _pad1: [u8; 0x58],
        hash: u64,
    }

    #[repr(C)]
    struct MockState {
        _hdr: u64,
        content_hash: u64,
    }

    #[repr(C)]
    struct MockDesc {
        prog: *const u8,
        extra: *const u8,
        blend_slot: u16,
        ds_slot: u16,
        rs_slot: u8,
        b15: u8,
        b16: u8,
        b17: u8,
        rtv_and_dsv: [u8; 8],
    }

    #[test]
    fn cas_table_has_44_equal_length_sites() {
        assert_eq!(CAS_SITES.len(), 44);
        let (mut add_n, mut xadd_n, mut nocmp_n) = (0usize, 0usize, 0usize);
        for site in &CAS_SITES {
            assert_eq!(site.expected.len(), site.patch.len(), "len mismatch at {:#x}", site.lea_rva);
            assert!(site.delta == 0x0400_0000 || site.delta == -0x0400_0000);
            match site.kind {
                CasPatchKind::DirectAdd => add_n += 1,
                CasPatchKind::XaddFull => xadd_n += 1,
                CasPatchKind::XaddNoCmp => nocmp_n += 1,
            }
        }
        assert_eq!((add_n, xadd_n, nocmp_n), (12, 31, 1));
    }

    #[test]
    fn fast_tanf_matches_f32_tan_within_1_ulp() {
        let mut max_ulp = 0u32;
        for i in -50_000i32..=50_000 {
            let x = (i as f32) * 0.000_274;
            let got = fast_tanf_core(x);
            let want = x.tan();
            if want == 0.0 && got == 0.0 {
                continue;
            }
            assert_eq!(got.is_sign_negative(), want.is_sign_negative(), "sign mismatch at x={x}");
            let ulp = got.to_bits().abs_diff(want.to_bits());
            max_ulp = max_ulp.max(ulp);
            assert!(ulp <= 1, "x={x}: ulp={ulp}");
        }
        assert!(max_ulp <= 1);
    }

    #[test]
    fn pso_cache_invalidates_on_gen_bump_and_skips_sync_compile() {
        let table_cap = AtomicU32::new(64);
        let table_ptr = AtomicUsize::new(0x1000_0000);
        let ds_fallback = AtomicU16::new(0);
        let blend = MockState { _hdr: 0, content_hash: 0xAA };
        let ds = MockState { _hdr: 0, content_hash: 0xBB };
        let rs = MockState { _hdr: 0, content_hash: 0xCC };
        let blend_tbl = [AtomicPtr::new((&blend as *const MockState).cast::<u8>().cast_mut())];
        let ds_tbl = [(&ds as *const MockState).cast::<u8>()];
        let rs_tbl = [(&rs as *const MockState).cast::<u8>()];
        let prog = MockProg { _pad0: 0, prog8: std::ptr::null(), _pad1: [0; 0x58], hash: 0xDD };
        let desc = MockDesc {
            prog: (&prog as *const MockProg).cast(),
            extra: std::ptr::null(),
            blend_slot: 0,
            ds_slot: 0,
            rs_slot: 0,
            b15: 0,
            b16: 0,
            b17: 0,
            rtv_and_dsv: [0; 8],
        };
        let tables = GuestPsoTables {
            table_cap: table_cap.as_ptr(),
            table_ptr: table_ptr.as_ptr(),
            blend_tbl: blend_tbl.as_ptr().cast(),
            ds_tbl: ds_tbl.as_ptr(),
            rs_tbl: rs_tbl.as_ptr(),
            ds_fallback: ds_fallback.as_ptr(),
        };
        let pso_gen = AtomicU64::new(1);
        let was_nonempty = AtomicBool::new(false);
        let mut cache = PsoCache::new();
        let mut access = &mut cache;
        let calls = Cell::new(0usize);
        let desc_ptr = (&desc as *const MockDesc).cast::<u8>();

        let p1 = unsafe {
            pso_lookup_with(&tables, &pso_gen, &was_nonempty, false, &mut access, desc_ptr, 0, |_, _| {
                calls.set(calls.get() + 1);
                0x1111
            })
        };
        let p2 = unsafe {
            pso_lookup_with(&tables, &pso_gen, &was_nonempty, false, &mut access, desc_ptr, 0, |_, _| {
                calls.set(calls.get() + 1);
                0x2222
            })
        };
        assert_eq!((p1, p2, calls.get()), (0x1111, 0x1111, 1));

        // sync_compile == 1 must bypass cache
        let ps = unsafe {
            pso_lookup_with(&tables, &pso_gen, &was_nonempty, false, &mut access, desc_ptr, 1, |_, _| {
                calls.set(calls.get() + 1);
                0x3333
            })
        };
        assert_eq!((ps, calls.get()), (0x3333, 2));

        // Generation bump invalidates
        bump_pso_gen(&pso_gen);
        let p3 = unsafe {
            pso_lookup_with(&tables, &pso_gen, &was_nonempty, false, &mut access, desc_ptr, 0, |_, _| {
                calls.set(calls.get() + 1);
                0x4444
            })
        };
        assert_eq!((p3, calls.get()), (0x4444, 3));
    }

    #[test]
    fn tupdate_hashes_match_verified_constants() {
        assert_eq!(blake3::hash(&STREAM_ORIG96).to_hex().as_str(), STREAM_BIT_HASH);
        assert_eq!(blake3::hash(&LPT_SITE_ORIGINAL).to_hex().as_str(), LPT_SITE_HASH);
        assert_eq!(TU_OLD.len(), TU_BLOCK_LEN);
        assert_eq!(TU_NEW.len(), TU_BLOCK_LEN);
    }

    #[test]
    fn fence_wait_56bit_wrap_and_fallbacks() {
        assert!(fence_reached(0, 0));
        assert!(fence_reached(10, 5));
        assert!(!fence_reached(4, 5));
        // 56-bit wraparound: 0 is ahead of 0x00ff_ffff_ffff_ffff by 1.
        let top56 = (1u64 << 56) - 1;
        assert!(fence_reached(0, top56));
        assert!(!fence_reached(top56, 0));

        // Mock COM fence object with vtable slot 12 (`0x60`) returning `&value`.
        #[repr(C)]
        struct MockFence {
            vtable: *const usize,
            value: AtomicU64,
        }
        extern "system" fn mock_get_gpu_addr(obj: *const c_void) -> u64 {
            let f = unsafe { &*obj.cast::<MockFence>() };
            (&raw const f.value) as u64
        }
        let mut vtbl = [0usize; 16];
        vtbl[0x60 / std::mem::size_of::<usize>()] = mock_get_gpu_addr as *const () as usize;

        let fence = MockFence {
            vtable: vtbl.as_ptr(),
            value: AtomicU64::new(42),
        };
        let default_cmp = 0x10_A330usize;
        let desc = FenceDesc { context: 0, compare: default_cmp };

        // Fast hit: already reached -> no fallback.
        let fell_back = Cell::new(false);
        unsafe {
            fence_wait_core(
                (&raw const fence).cast(),
                42,
                &raw const desc,
                default_cmp,
                resolve_wait_on_address(),
                || fell_back.set(true),
            );
        }
        assert!(!fell_back.get());

        // Device-removed sentinel (`u64::MAX`) MUST fall back.
        fence.value.store(u64::MAX, Ordering::Release);
        fell_back.set(false);
        unsafe {
            fence_wait_core(
                (&raw const fence).cast(),
                42,
                &raw const desc,
                default_cmp,
                resolve_wait_on_address(),
                || fell_back.set(true),
            );
        }
        assert!(fell_back.get());

        // Custom comparator or non-zero context MUST fall back.
        fence.value.store(100, Ordering::Release);
        let custom_desc = FenceDesc { context: 1, compare: default_cmp };
        fell_back.set(false);
        unsafe {
            fence_wait_core(
                (&raw const fence).cast(),
                42,
                &raw const custom_desc,
                default_cmp,
                resolve_wait_on_address(),
                || fell_back.set(true),
            );
        }
        assert!(fell_back.get());

        // Cross-thread WaitOnAddress wakeup test.
        #[cfg(windows)]
        if let Some(wait_fn) = resolve_wait_on_address() {
            use std::sync::Arc;
            let shared = Arc::new(AtomicU64::new(10));
            #[repr(C)]
            struct SharedFence {
                _vtable: *const usize,
                ptr: *const AtomicU64,
            }
            extern "system" fn shared_get_addr(obj: *const c_void) -> u64 {
                let f = unsafe { &*obj.cast::<SharedFence>() };
                f.ptr as u64
            }
            let mut vtbl2 = [0usize; 16];
            vtbl2[0x60 / std::mem::size_of::<usize>()] = shared_get_addr as *const () as usize;
            let sf = SharedFence {
                _vtable: vtbl2.as_ptr(),
                ptr: Arc::as_ptr(&shared),
            };
            let producer = Arc::clone(&shared);
            let h = std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(2));
                producer.store(20, Ordering::Release);
                use windows_sys::Win32::System::LibraryLoader::GetModuleHandleA;
                use windows_sys::Win32::System::LibraryLoader::GetProcAddress;
                unsafe {
                    let m = GetModuleHandleA(b"api-ms-win-core-synch-l1-2-0.dll\0".as_ptr());
                    if let Some(p) = GetProcAddress(m, b"WakeByAddressAll\0".as_ptr()) {
                        let wake: unsafe extern "system" fn(*const c_void) = std::mem::transmute(p);
                        wake(Arc::as_ptr(&producer).cast());
                    }
                }
            });
            fell_back.set(false);
            unsafe {
                fence_wait_core(
                    (&raw const sf).cast(),
                    20,
                    &raw const desc,
                    default_cmp,
                    Some(wait_fn),
                    || fell_back.set(true),
                );
            }
            h.join().unwrap();
            assert!(!fell_back.get());
            assert_eq!(shared.load(Ordering::Acquire), 20);
        }
    }

    #[test]
    fn ttas_critical_section_reentrant_spin_cap_zero_and_contention() {
        #[repr(C, align(8))]
        struct MockCs {
            owner: AtomicU64,
            _pad0: u64,
            depth: u32,
            _pad1: [u32; 2],
            spin_cap: u32,
        }

        // 1. Uncontended acquire + reentrant lock.
        let cs = std::cell::UnsafeCell::new(MockCs {
            owner: AtomicU64::new(CS_FREE_OWNER),
            _pad0: 0,
            depth: 0,
            _pad1: [0; 2],
            spin_cap: 1000,
        });
        let lock_addr = cs.get() as usize;
        let slow_calls = Cell::new(0usize);
        acquire_critical_section_ttas(lock_addr, 7, CS_TTAS_SPIN_CAP_DEFAULT, |_, _, _| {
            slow_calls.set(slow_calls.get() + 1);
            1
        });
        unsafe {
            assert_eq!((*cs.get()).owner.load(Ordering::Acquire), (7u64 << 32) | 1);
            assert_eq!((*cs.get()).depth, 1);
        }
        assert_eq!(slow_calls.get(), 0);

        // Reentrant enter by same TID increments depth without CAS or slow wait.
        acquire_critical_section_ttas(lock_addr, 7, CS_TTAS_SPIN_CAP_DEFAULT, |_, _, _| {
            slow_calls.set(slow_calls.get() + 1);
            1
        });
        unsafe {
            assert_eq!((*cs.get()).depth, 2);
        }
        assert_eq!(slow_calls.get(), 0);

        // 2. spin_cap == 0 held by another TID goes straight to slow_wait.
        unsafe {
            (*cs.get()).spin_cap = 0;
        }
        let saw_obs = Cell::new(0u64);
        acquire_critical_section_ttas(lock_addr, 99, CS_TTAS_SPIN_CAP_DEFAULT, |_, t, obs| {
            assert_eq!(t, 99);
            saw_obs.set(obs);
            slow_calls.set(slow_calls.get() + 1);
            1
        });
        assert_eq!(slow_calls.get(), 1);
        assert_eq!(saw_obs.get(), (7u64 << 32) | 1);

        // 3. resolve_title_tid: missing TLS falls back to thunk; cached TLS avoids thunk.
        static THUNK_CALLS: AtomicU32 = AtomicU32::new(0);
        extern "system" fn mock_get_tid() -> u32 {
            THUNK_CALLS.fetch_add(1, Ordering::Relaxed);
            0x1234
        }
        let thunk = AtomicUsize::new(mock_get_tid as *const () as usize);
        assert_eq!(resolve_title_tid(u32::MAX, || 0, TLS_TID_OFFSET, &thunk), 0x1234);
        let calls_after_fallback = THUNK_CALLS.load(Ordering::Relaxed);
        assert!(calls_after_fallback >= 1);

        let mut fake_block = [0u8; TLS_TID_OFFSET + 8];
        fake_block[TLS_TID_OFFSET..TLS_TID_OFFSET + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        let tls_slots = [fake_block.as_mut_ptr() as usize];
        // First call populates TLS slot from thunk; second reads cache without calling thunk.
        assert_eq!(
            resolve_title_tid(0, || tls_slots.as_ptr() as usize, TLS_TID_OFFSET, &thunk),
            0x1234
        );
        let calls_after_init = THUNK_CALLS.load(Ordering::Relaxed);
        assert_eq!(calls_after_init, calls_after_fallback + 1);
        assert_eq!(
            resolve_title_tid(0, || tls_slots.as_ptr() as usize, TLS_TID_OFFSET, &thunk),
            0x1234
        );
        assert_eq!(THUNK_CALLS.load(Ordering::Relaxed), calls_after_init);

        // 4. Spin cap parser bounds check.
        assert_eq!(resolve_cs_ttas_spin_cap(None), CS_TTAS_SPIN_CAP_DEFAULT);
        assert_eq!(resolve_cs_ttas_spin_cap(Some("256")), 256);
        assert_eq!(resolve_cs_ttas_spin_cap(Some("999999")), CS_TTAS_SPIN_CAP_DEFAULT);
    }

    #[test]
    fn mpmc_pop_pause_handles_empty_pop_and_wraparound() {
        #[repr(align(16))]
        struct Ring([u8; 0x6008]);
        let mut ring = Box::new(Ring([0u8; 0x6008]));
        let base = ring.0.as_mut_ptr();
        unsafe {
            // Empty at u32::MAX (seq = u32::MAX, expected = 0 -> diff = -1).
            let slot = (u32::MAX & MPMC_RING_MASK) as usize;
            base.add(4).cast::<u32>().write(u32::MAX);
            base.add(8 + slot * 4).cast::<u32>().write(u32::MAX);
            assert_eq!(hook_mpmc_pop_pause(base as usize), 0);

            // Ready at wraparound: seq = 0 == u32::MAX.wrapping_add(1).
            base.add(8 + slot * 4).cast::<u32>().write(0);
            base.add(0x2008 + slot * 8).cast::<u64>().write(0xCAFE_BABE_1234_5678);
            assert_eq!(hook_mpmc_pop_pause(base as usize), 0xCAFE_BABE_1234_5678);
            assert_eq!(base.add(4).cast::<u32>().read(), 0);
            assert_eq!(
                base.add(8 + slot * 4).cast::<u32>().read(),
                u32::MAX.wrapping_add(MPMC_RING_STRIDE)
            );
        }
    }
}
