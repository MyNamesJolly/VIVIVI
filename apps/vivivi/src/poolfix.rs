//! Boot-time expansion of the title's 48-byte render record pool
//! (`g_heap_events_pool` in GPU slab R3) and 32-byte GPU record pool
//! (`DAT_148f23608[9]`, stride 32 in GPU slab R4).
//!
//! Composes cleanly with `hooks.rs::cmdbuf_chunks_hook` on `0x05C5_FF00`
//! (`cmdbuf_pool_init`) via `poolfix::on_gpu_slabs_init` so there is never a
//! double-hook conflict on `0x05C5_FF00`.
//!
//! Env var: `VIVIVI_RECORD_POOL` (default ON -> 40,000 entries;
//! `0`/`off`/`false`/`no` disables; integer clamped to `20_000..=40_000`).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const TITLE_IMAGE_BLAKE3: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

#[derive(Debug, Clone, Copy)]
struct HookFn {
    rva: usize,
    entry: &'static [u8],
    rip_relative: &'static [usize],
}

const R3_SLAB_SIZE_RVA: usize = 0xA94_3918;
const R4_SLAB_SIZE_RVA: usize = 0xA94_3920;

const FRAMEHEAP_LAYOUT_INIT: HookFn = HookFn {
    rva: 0x0CC_8170,
    entry: &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53],
    rip_relative: &[],
};
const RECORD48_COUNT_OFFSET: usize = 0x18;

const GPUPOOL_COUNT_LOOKUP: HookFn = HookFn {
    rva: 0x50C_EF10,
    entry: &[0x48, 0x8B, 0x05, 0xD9, 0xFF, 0xAE, 0x05],
    rip_relative: &[3],
};
const RECORD32_POOL_INDEX: u32 = 9;

const R3_EXTRA_BYTES: u64 = 4 * 1024 * 1024;
const R4_EXTRA_BYTES: u64 = 4 * 1024 * 1024;
const SLAB_HEADROOM_BYTES: u64 = 1024 * 1024;
const RECORD48_STRIDE: u64 = 48;
const RECORD32_STRIDE: u64 = 32;
const MIN_RECORD_COUNT: u32 = 20_000;
const DEFAULT_RECORD_COUNT: u32 = 40_000;
const MAX_RECORD_COUNT: u32 = 40_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PoolConfig {
    Default,
    Explicit(u32),
}

struct At {
    base: usize,
    cfg: PoolConfig,
}

static AT: OnceLock<At> = OnceLock::new();
static ENABLED: AtomicBool = AtomicBool::new(false);
static SLABS_GROWN: AtomicBool = AtomicBool::new(false);
static LOGGED_RECORD32: AtomicBool = AtomicBool::new(false);

static ORIG_FRAMEHEAP_LAYOUT_INIT: AtomicUsize = AtomicUsize::new(0);
static ORIG_GPUPOOL_COUNT_LOOKUP: AtomicUsize = AtomicUsize::new(0);

/// Returns true once `poolfix::install` succeeded and `hooks.rs` should wrap
/// `cmdbuf_pool_init` (`0x05C5_FF00`) through [`on_gpu_slabs_init`].
pub(crate) fn active() -> bool {
    ENABLED.load(Ordering::Acquire)
}

fn parse_config(value: Option<&str>) -> Result<Option<PoolConfig>, String> {
    let Some(raw) = value else {
        return Ok(Some(PoolConfig::Default));
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(Some(PoolConfig::Default));
    }
    match trimmed.to_ascii_lowercase().as_str() {
        "0" | "off" | "false" | "no" => Ok(None),
        "1" | "on" | "true" | "auto" | "yes" => Ok(Some(PoolConfig::Default)),
        _ => match trimmed.parse::<u32>() {
            Ok(0) => Ok(None),
            Ok(n) => Ok(Some(PoolConfig::Explicit(n.clamp(MIN_RECORD_COUNT, MAX_RECORD_COUNT)))),
            Err(_) => Err(format!("invalid VIVIVI_RECORD_POOL={raw:?}")),
        },
    }
}

fn bounded_target(stock: u32, desired: u32, stride: u64, extra_slab_bytes: u64) -> u32 {
    if stock == 0 {
        return 0;
    }
    let usable = extra_slab_bytes.saturating_sub(SLAB_HEADROOM_BYTES);
    let max_delta = (usable / stride).min(u64::from(u32::MAX)) as u32;
    let budget_cap = stock.saturating_add(max_delta).min(MAX_RECORD_COUNT);
    desired.min(budget_cap).max(stock)
}

fn record48_target_count(stock: u32, cfg: PoolConfig) -> u32 {
    let desired = match cfg {
        PoolConfig::Default => DEFAULT_RECORD_COUNT,
        PoolConfig::Explicit(n) => n,
    };
    bounded_target(stock, desired, RECORD48_STRIDE, R3_EXTRA_BYTES)
}

fn record32_target_count(stock: u32, cfg: PoolConfig) -> u32 {
    let desired = match cfg {
        PoolConfig::Default => DEFAULT_RECORD_COUNT.max(stock.saturating_mul(2)),
        PoolConfig::Explicit(n) => n,
    };
    bounded_target(stock, desired, RECORD32_STRIDE, R4_EXTRA_BYTES)
}

/// Called from `hooks.rs::cmdbuf_pool_init_detour` (`0x05C5_FF00`) to expand
/// GPU slabs R3 and R4 by +4 MiB each, falling back to stock sizes on failure.
pub(crate) fn on_gpu_slabs_init(mut call_orig: impl FnMut() -> usize) -> usize {
    let Some(t) = AT.get() else {
        return call_orig();
    };
    if !active() {
        return call_orig();
    }
    let r3_ptr = (t.base + R3_SLAB_SIZE_RVA) as *mut u64;
    let r4_ptr = (t.base + R4_SLAB_SIZE_RVA) as *mut u64;

    let (old_r3, old_r4) = unsafe { (r3_ptr.read_unaligned(), r4_ptr.read_unaligned()) };
    if old_r3 == 0 || old_r4 == 0 {
        return call_orig();
    }

    let new_r3 = old_r3.saturating_add(R3_EXTRA_BYTES);
    let new_r4 = old_r4.saturating_add(R4_EXTRA_BYTES);
    unsafe {
        r3_ptr.write_unaligned(new_r3);
        r4_ptr.write_unaligned(new_r4);
    }

    let ret = call_orig();
    if (ret as u8) != 0 {
        SLABS_GROWN.store(true, Ordering::Release);
        tracing::info!(
            "poolfix: grew GPU slabs R3 {} -> {} MiB, R4 {} -> {} MiB",
            old_r3 >> 20,
            new_r3 >> 20,
            old_r4 >> 20,
            new_r4 >> 20
        );
        return ret;
    }

    SLABS_GROWN.store(false, Ordering::Release);
    unsafe {
        r3_ptr.write_unaligned(old_r3);
        r4_ptr.write_unaligned(old_r4);
    }
    tracing::warn!("poolfix: expanded R3/R4 slab allocation failed; retrying with stock slab sizes");
    call_orig()
}

extern "system" fn hook_frameheap_layout_init(cfg_ptr: usize, r4_bytes: usize, param_3: i32) {
    let orig: extern "system" fn(usize, usize, i32) =
        unsafe { std::mem::transmute(ORIG_FRAMEHEAP_LAYOUT_INIT.load(Ordering::Acquire)) };

    if let Some(t) = AT.get()
        && SLABS_GROWN.load(Ordering::Acquire)
        && cfg_ptr != 0
    {
        let count_ptr = (cfg_ptr + RECORD48_COUNT_OFFSET) as *mut u32;
        let old_n = unsafe { count_ptr.read_unaligned() };
        let new_n = record48_target_count(old_n, t.cfg);
        if new_n > old_n {
            unsafe { count_ptr.write_unaligned(new_n) };
            let extra_kib = (u64::from(new_n - old_n) * RECORD48_STRIDE) >> 10;
            tracing::info!("poolfix: 48-byte render record pool {old_n} -> {new_n} (+{extra_kib} KiB in R3)");
        }
    }

    orig(cfg_ptr, r4_bytes, param_3);
}

extern "system" fn hook_gpupool_count_lookup(pool_idx: u32) -> u32 {
    let orig: extern "system" fn(u32) -> u32 =
        unsafe { std::mem::transmute(ORIG_GPUPOOL_COUNT_LOOKUP.load(Ordering::Acquire)) };
    let stock = orig(pool_idx);

    if let Some(t) = AT.get()
        && pool_idx == RECORD32_POOL_INDEX
        && SLABS_GROWN.load(Ordering::Acquire)
    {
        let grown = record32_target_count(stock, t.cfg);
        if grown > stock && !LOGGED_RECORD32.swap(true, Ordering::AcqRel) {
            let extra_kib = (u64::from(grown - stock) * RECORD32_STRIDE) >> 10;
            tracing::info!(
                "poolfix: 32-byte GPU record pool[{pool_idx}] {stock} -> {grown} (+{extra_kib} KiB in R4)"
            );
        }
        return grown;
    }

    stock
}

fn install_pair_atomic<FDetour, FRestore>(
    base: usize,
    detours: &[(&str, HookFn, usize, &AtomicUsize); 2],
    mut apply_detour: FDetour,
    mut restore_bytes: FRestore,
) -> Result<usize, String>
where
    FDetour: FnMut(usize, &[u8], &[usize], usize, &AtomicUsize) -> Result<(), String>,
    FRestore: FnMut(usize, &[u8]),
{
    let mut placed: Vec<(usize, &'static [u8], &AtomicUsize)> = Vec::with_capacity(detours.len());
    for &(name, f, hook, original) in detours {
        if let Err(e) = apply_detour(base + f.rva, f.entry, f.rip_relative, hook, original) {
            for (addr, orig_bytes, orig_tramp) in placed.into_iter().rev() {
                restore_bytes(addr, orig_bytes);
                orig_tramp.store(0, Ordering::Release);
            }
            return Err(format!("{name} at title+{:#x} not detoured: {e}; rolled back poolfix hooks", f.rva));
        }
        placed.push((base + f.rva, f.entry, original));
    }
    Ok(placed.len())
}

unsafe fn restore_code_bytes(target: usize, orig: &[u8]) {
    let mut current = vec![0u8; orig.len()];
    unsafe { core::ptr::copy_nonoverlapping(target as *const u8, current.as_mut_ptr(), orig.len()) };
    if current != orig
        && let Err(e) = unsafe { vivivi_loader::patch(target, &current, orig) }
    {
        tracing::error!("poolfix: rollback at {target:#x} failed: {e}");
    }
}

/// Must be called BEFORE `hooks::install_cmdbuf_chunks_hook` so `active()` is
/// visible when deciding whether to detour `0x05C5_FF00`.
pub fn install(blake3_hex: &str, base: usize) {
    let raw = std::env::var("VIVIVI_RECORD_POOL").ok();
    let cfg = match parse_config(raw.as_deref()) {
        Ok(Some(c)) => c,
        Ok(None) => {
            tracing::info!("poolfix: disabled (VIVIVI_RECORD_POOL=0/off)");
            return;
        }
        Err(why) => {
            tracing::warn!("poolfix: {why}; using default expansion");
            PoolConfig::Default
        }
    };

    if blake3_hex != TITLE_IMAGE_BLAKE3 {
        tracing::debug!("poolfix: unknown title build; skipped");
        return;
    }

    for (name, f) in [
        ("frameheap_layout_init", FRAMEHEAP_LAYOUT_INIT),
        ("gpupool_count_lookup", GPUPOOL_COUNT_LOOKUP),
    ] {
        let got = unsafe { core::slice::from_raw_parts((base + f.rva) as *const u8, f.entry.len()) };
        if got != f.entry {
            tracing::warn!("poolfix: title+{:#x} ({name}) bytes do not match; skipped", f.rva);
            return;
        }
    }

    let detours: [(&str, HookFn, usize, &AtomicUsize); 2] = [
        ("frameheap_layout_init", FRAMEHEAP_LAYOUT_INIT, hook_frameheap_layout_init as *const () as usize, &ORIG_FRAMEHEAP_LAYOUT_INIT),
        ("gpupool_count_lookup", GPUPOOL_COUNT_LOOKUP, hook_gpupool_count_lookup as *const () as usize, &ORIG_GPUPOOL_COUNT_LOOKUP),
    ];

    match install_pair_atomic(
        base,
        &detours,
        |addr, entry, rip_rel, hook, orig| {
            unsafe { vivivi_loader::detour(addr, entry, rip_rel, hook, orig) }.map_err(|e| e.to_string())
        },
        |addr, orig| unsafe { restore_code_bytes(addr, orig) },
    ) {
        Ok(placed) => {
            let _ = AT.set(At { base, cfg });
            ENABLED.store(true, Ordering::Release);
            tracing::info!("poolfix: record48 + 32-byte GPU pool expansion armed ({placed}/2 hooks + shared 0x5c5ff00, VIVIVI_RECORD_POOL)");
        }
        Err(why) => {
            tracing::warn!("poolfix: {why}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_config_parses() {
        assert_eq!(parse_config(None), Ok(Some(PoolConfig::Default)));
        assert_eq!(parse_config(Some("0")), Ok(None));
        assert_eq!(parse_config(Some("off")), Ok(None));
        assert_eq!(parse_config(Some("32000")), Ok(Some(PoolConfig::Explicit(32_000))));
        assert_eq!(parse_config(Some("999999")), Ok(Some(PoolConfig::Explicit(MAX_RECORD_COUNT))));
        assert!(parse_config(Some("bogus")).is_err());
    }

    #[test]
    fn targets_respect_bounds() {
        assert_eq!(record48_target_count(0, PoolConfig::Default), 0);
        assert_eq!(record48_target_count(20_000, PoolConfig::Default), 40_000);
        assert_eq!(record32_target_count(20_000, PoolConfig::Default), 40_000);
        assert_eq!(record48_target_count(50_000, PoolConfig::Default), 50_000);
    }

    #[test]
    fn rollback_on_partial_failure() {
        let origs: [AtomicUsize; 2] = std::array::from_fn(|_| AtomicUsize::new(0));
        let detours = [
            ("frameheap_layout_init", FRAMEHEAP_LAYOUT_INIT, 1, &origs[0]),
            ("gpupool_count_lookup", GPUPOOL_COUNT_LOOKUP, 2, &origs[1]),
        ];
        let patched = std::cell::RefCell::new(std::collections::BTreeMap::new());
        let mut calls = 0usize;
        let res = install_pair_atomic(
            0x2000_0000,
            &detours,
            |addr, entry, _, _, orig| {
                calls += 1;
                if calls == 2 {
                    return Err("boom".to_owned());
                }
                patched.borrow_mut().insert(addr, vec![0xE9; entry.len()]);
                orig.store(0xBEEF + calls, Ordering::Release);
                Ok(())
            },
            |addr, bytes| {
                patched.borrow_mut().insert(addr, bytes.to_vec());
            },
        );
        assert!(res.is_err());
        for orig in &origs {
            assert_eq!(orig.load(Ordering::Acquire), 0);
        }
        assert_eq!(
            patched.borrow().get(&(0x2000_0000 + FRAMEHEAP_LAYOUT_INIT.rva)).map(Vec::as_slice),
            Some(FRAMEHEAP_LAYOUT_INIT.entry)
        );
    }
}
