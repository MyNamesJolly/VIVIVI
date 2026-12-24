//! In-memory shader pack reader + unpacked blob cache for `engine:shader_unpack` (`0x0086_F8E0`).
//!
//! During cold pipeline creation, `shader_unpack` reads shader blobs one at a time
//! via `PackFileDevice` (`vtable+0x80` seek, `vtable+0x50` read -> `ReadFile`) while
//! holding the single global critical section `0x75e7600`. On a cold cache, that
//! causes thousands of samples of cross-thread contention on `0x75e7600`, hundreds
//! of `ReadFile` samples, and repeated `libdeflate` decompression of shared stages.
//!
//! How this works (100% lossless, exact same bytes):
//! 1. On the first miss for a given `(device, handle)` pack, acquire `0x75e7600`
//!    once and sequentially read the entire pack entry into an immutable memory
//!    buffer (`PACK_CACHE`, capped at 1024 MiB). All subsequent accesses to that
//!    pack never touch `0x75e7600` or `ReadFile` again.
//! 2. Uncompressed slices (`u16 != 0xdce7`) are returned directly from the in-memory
//!    pack with zero copy, zero lock, and zero scratch allocation.
//! 3. Compressed slices (`u16 == 0xdce7`) are looked up in `UNPACKED_CACHE`; on a
//!    miss they are decompressed in parallel across threads via the game's own
//!    stateless `0x51189f0` into an immutable cache entry (capped at 512 MiB).
//! 4. On every served hit, `orig(out, null, scratch_out, 0)` runs the game's exact
//!    native TLS init guard and `inc word ptr [tls + 0x780]` without allocating
//!    scratch, then populates `out = [ptr, len]`.
//!
//! - Controlled by `VIVIVI_SHADER_PACK_MEM` (default ON; `0`/`off` disables).
//! - Optional `VIVIVI_SHADER_PACK_MEM_VERIFY=1` (default OFF) calls the original
//!   and verifies byte-for-byte equality on every served shader.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock, RwLock};

const SHADER_UNPACK_RVA: usize = 0x0086_F8E0;
const SHADER_UNPACK_PROLOGUE: [u8; 8] = [
    0x41, 0x57, // push r15
    0x41, 0x56, // push r14
    0x56, // push rsi
    0x57, // push rdi
    0x55, // push rbp
    0x53, // push rbx
];

const CRITSEC_GLOBAL_RVA: usize = 0x075E_7600;
const CRITSEC_ENTER_RVA: usize = 0x0000_4B40;
const CRITSEC_LEAVE_RVA: usize = 0x04D9_DAB0;
const SHADER_DECOMPRESS_RVA: usize = 0x0511_89F0;

const MAX_PACK_BYTES: usize = 1024 << 20;
const MAX_TOTAL_PACK_BYTES: usize = 1024 << 20;
const MAX_UNPACKED_BYTES: usize = 512 << 20;
const SLURP_CHUNK: usize = 4 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct PackKey {
    device: u64,
    handle: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct BlobKey {
    device: u64,
    handle: u64,
    offset: u64,
    raw_size: u32,
}

type ShaderUnpackFn = unsafe extern "system" fn(*mut [u64; 2], *const u8, *mut u64, u8);
type CritSecFn = unsafe extern "system" fn(usize);
type DecompressFn = unsafe extern "system" fn(*const u8, *mut u8);
type SeekFn = unsafe extern "system" fn(u64, u64, u64, u32) -> i64;
type ReadFn = unsafe extern "system" fn(u64, u64, *mut u8, u32) -> u32;

static TITLE_BASE: AtomicUsize = AtomicUsize::new(0);
static ORIG_SHADER_UNPACK: AtomicUsize = AtomicUsize::new(0);
static VERIFY_PARITY: AtomicBool = AtomicBool::new(false);

static PACK_BYTES: AtomicUsize = AtomicUsize::new(0);
static UNPACKED_BYTES: AtomicUsize = AtomicUsize::new(0);
static PACK_SERVED_RAW: AtomicU64 = AtomicU64::new(0);
static PACK_SERVED_DECOMP_HIT: AtomicU64 = AtomicU64::new(0);
static PACK_SERVED_DECOMP_MISS: AtomicU64 = AtomicU64::new(0);
static FALLBACK_DISK: AtomicU64 = AtomicU64::new(0);
static BYPASS: AtomicU64 = AtomicU64::new(0);
static VERIFY_OK: AtomicU64 = AtomicU64::new(0);
static VERIFY_MISMATCH: AtomicU64 = AtomicU64::new(0);

enum PackEntry {
    Loaded(&'static [u8]),
    Failed,
}

static PACK_CACHE: OnceLock<RwLock<HashMap<PackKey, PackEntry>>> = OnceLock::new();
static PACK_LOAD_LOCK: Mutex<()> = Mutex::new(());
static UNPACKED_CACHE: OnceLock<RwLock<HashMap<BlobKey, &'static [u8]>>> = OnceLock::new();

#[inline]
fn pack_cache() -> &'static RwLock<HashMap<PackKey, PackEntry>> {
    PACK_CACHE.get_or_init(|| RwLock::new(HashMap::with_capacity(16)))
}

#[inline]
fn unpacked_cache() -> &'static RwLock<HashMap<BlobKey, &'static [u8]>> {
    UNPACKED_CACHE.get_or_init(|| RwLock::new(HashMap::with_capacity(16384)))
}

#[inline]
fn extract_key(desc: *const u8, which: u8) -> Option<BlobKey> {
    if desc.is_null() {
        return None;
    }
    let idx = usize::from(which != 0);
    // SAFETY: `desc` is a live shader stage descriptor passed to `0x86f8e0`
    // (verified offsets: +0x08/+0x10 in-mem ptr, +0x20/+0x2c size, +0x30 handle,
    // +0x38 device, +0x40 base offset).
    unsafe {
        let in_mem = (desc.add(8 + idx * 8) as *const u64).read_unaligned();
        if in_mem != 0 {
            return None;
        }
        let primary_size = (desc.add(0x20) as *const u32).read_unaligned();
        let raw_size = if idx == 0 {
            primary_size
        } else {
            (desc.add(0x2c) as *const u32).read_unaligned()
        };
        if raw_size == 0 {
            return None;
        }
        let handle = (desc.add(0x30) as *const u64).read_unaligned();
        let device = (desc.add(0x38) as *const u64).read_unaligned();
        let base_off = (desc.add(0x40) as *const u64).read_unaligned();
        if device == 0 {
            return None;
        }
        let offset = if idx == 0 {
            base_off
        } else {
            base_off.wrapping_add(u64::from(primary_size)).wrapping_add(4)
        };
        Some(BlobKey { device, handle, offset, raw_size })
    }
}

fn get_or_load_pack(pk: PackKey) -> Option<&'static [u8]> {
    {
        let map = pack_cache().read().unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = map.get(&pk) {
            return match entry {
                PackEntry::Loaded(s) => Some(*s),
                PackEntry::Failed => None,
            };
        }
    }
    let _load_guard = PACK_LOAD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    {
        let map = pack_cache().read().unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = map.get(&pk) {
            return match entry {
                PackEntry::Loaded(s) => Some(*s),
                PackEntry::Failed => None,
            };
        }
    }

    let base = TITLE_BASE.load(Ordering::Acquire);
    let loaded: Option<&'static [u8]> = (|| {
        if PACK_BYTES.load(Ordering::Relaxed) >= MAX_TOTAL_PACK_BYTES {
            return None;
        }
        let enter: CritSecFn = unsafe { std::mem::transmute(base + CRITSEC_ENTER_RVA) };
        let leave: CritSecFn = unsafe { std::mem::transmute(base + CRITSEC_LEAVE_RVA) };
        let cs = base + CRITSEC_GLOBAL_RVA;

        let mut data: Vec<u8> = Vec::with_capacity(SLURP_CHUNK);
        let mut buf: Vec<u8> = vec![0u8; SLURP_CHUNK];
        let mut failed: Option<&'static str> = None;

        // SAFETY: `pk.device` is a valid PackFileDevice* and `pk.handle` its open
        // handle; acquiring `0x75e7600` matches `0x86f8e0`'s exact locking protocol.
        unsafe {
            let vtable = *(pk.device as *const *const usize);
            let seek: SeekFn = std::mem::transmute(*vtable.add(0x80 / 8));
            let read: ReadFn = std::mem::transmute(*vtable.add(0x50 / 8));
            enter(cs);
            let _ = seek(pk.device, pk.handle, 0, 0);
            loop {
                let got = read(pk.device, pk.handle, buf.as_mut_ptr(), SLURP_CHUNK as u32) as usize;
                if got == 0 {
                    break;
                }
                if got > SLURP_CHUNK {
                    failed = Some("read returned error/oversized count");
                    break;
                }
                if data.len().saturating_add(got) > MAX_PACK_BYTES {
                    failed = Some("pack exceeds MAX_PACK_BYTES");
                    break;
                }
                data.extend_from_slice(&buf[..got]);
            }
            leave(cs);
        }

        if let Some(reason) = failed {
            tracing::warn!(
                device = format_args!("{:#x}", pk.device),
                handle = format_args!("{:#x}", pk.handle),
                read_mb = format_args!("{:.2}", data.len() as f64 / (1024.0 * 1024.0)),
                reason,
                "shader_pack_mem: pack slurp skipped, falling back to per-blob cache"
            );
            return None;
        }
        if data.is_empty() {
            tracing::warn!(
                device = format_args!("{:#x}", pk.device),
                handle = format_args!("{:#x}", pk.handle),
                "shader_pack_mem: pack slurp returned 0 bytes"
            );
            return None;
        }
        let len = data.len();
        let prev = PACK_BYTES.fetch_add(len, Ordering::Relaxed);
        if prev.saturating_add(len) > MAX_TOTAL_PACK_BYTES {
            PACK_BYTES.fetch_sub(len, Ordering::Relaxed);
            return None;
        }
        let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
        tracing::info!(
            device = format_args!("{:#x}", pk.device),
            handle = format_args!("{:#x}", pk.handle),
            pack_mb = format_args!("{:.2}", len as f64 / (1024.0 * 1024.0)),
            total_pack_mb = format_args!("{:.2}", (prev + len) as f64 / (1024.0 * 1024.0)),
            "shader_pack_mem: loaded shader pack into memory"
        );
        Some(leaked)
    })();

    let mut map = pack_cache().write().unwrap_or_else(|e| e.into_inner());
    match loaded {
        Some(s) => {
            map.insert(pk, PackEntry::Loaded(s));
            Some(s)
        }
        None => {
            map.insert(pk, PackEntry::Failed);
            None
        }
    }
}

fn maybe_log_stats(total: u64) {
    if total == 1000 || (total > 0 && total % 10000 == 0) {
        let raw = PACK_SERVED_RAW.load(Ordering::Relaxed);
        let d_hit = PACK_SERVED_DECOMP_HIT.load(Ordering::Relaxed);
        let d_miss = PACK_SERVED_DECOMP_MISS.load(Ordering::Relaxed);
        let disk = FALLBACK_DISK.load(Ordering::Relaxed);
        let bypass = BYPASS.load(Ordering::Relaxed);
        let pack_mb = PACK_BYTES.load(Ordering::Relaxed) as f64 / (1024.0 * 1024.0);
        let unp_mb = UNPACKED_BYTES.load(Ordering::Relaxed) as f64 / (1024.0 * 1024.0);
        tracing::info!(
            raw,
            decomp_hit = d_hit,
            decomp_miss = d_miss,
            disk_fallback = disk,
            bypass,
            pack_mb = format_args!("{pack_mb:.1}"),
            unpacked_mb = format_args!("{unp_mb:.1}"),
            verify_ok = VERIFY_OK.load(Ordering::Relaxed),
            verify_mismatch = VERIFY_MISMATCH.load(Ordering::Relaxed),
            "shader_pack_mem: stats"
        );
    }
}

fn resolve_from_pack(key: BlobKey) -> Option<&'static [u8]> {
    let pack = get_or_load_pack(PackKey { device: key.device, handle: key.handle })?;
    let start = usize::try_from(key.offset).ok()?;
    let end = start.checked_add(key.raw_size as usize)?;
    let raw = pack.get(start..end)?;

    // Check 0xdce7 magic (compressed shader blob).
    let is_compressed = raw.len() >= 12 && u16::from_le_bytes([raw[0], raw[1]]) == 0xDCE7;
    if !is_compressed {
        let n = PACK_SERVED_RAW.fetch_add(1, Ordering::Relaxed) + 1;
        maybe_log_stats(
            n + PACK_SERVED_DECOMP_HIT.load(Ordering::Relaxed) + PACK_SERVED_DECOMP_MISS.load(Ordering::Relaxed),
        );
        return Some(raw);
    }

    if let Some(cached) = unpacked_cache().read().unwrap_or_else(|e| e.into_inner()).get(&key).copied() {
        let n = PACK_SERVED_DECOMP_HIT.fetch_add(1, Ordering::Relaxed) + 1;
        maybe_log_stats(
            PACK_SERVED_RAW.load(Ordering::Relaxed) + n + PACK_SERVED_DECOMP_MISS.load(Ordering::Relaxed),
        );
        return Some(cached);
    }

    // Parallel lock-free decompression via the game's stateless `0x51189f0`.
    let uncomp_len = u32::from_le_bytes(raw[8..12].try_into().unwrap()) as usize;
    if uncomp_len == 0 || uncomp_len > 64 << 20 {
        return None;
    }
    let cur = UNPACKED_BYTES.load(Ordering::Relaxed);
    if cur.saturating_add(uncomp_len) > MAX_UNPACKED_BYTES {
        return None;
    }
    let mut dst = vec![0u8; uncomp_len].into_boxed_slice();
    let decomp: DecompressFn =
        unsafe { std::mem::transmute(TITLE_BASE.load(Ordering::Acquire) + SHADER_DECOMPRESS_RVA) };
    // SAFETY: `raw` is a verified 0xdce7 compressed blob of `raw.len()` bytes
    // and `dst` has exact `uncomp_len` capacity as read from `raw[8..12]`.
    unsafe { decomp(raw.as_ptr(), dst.as_mut_ptr()) };

    let mut map = unpacked_cache().write().unwrap_or_else(|e| e.into_inner());
    let slice = *map.entry(key).or_insert_with(|| {
        UNPACKED_BYTES.fetch_add(uncomp_len, Ordering::Relaxed);
        Box::leak(dst)
    });
    let n = PACK_SERVED_DECOMP_MISS.fetch_add(1, Ordering::Relaxed) + 1;
    maybe_log_stats(
        PACK_SERVED_RAW.load(Ordering::Relaxed) + PACK_SERVED_DECOMP_HIT.load(Ordering::Relaxed) + n,
    );
    Some(slice)
}

unsafe extern "system" fn shader_unpack_hook(
    out: *mut [u64; 2],
    desc: *const u8,
    scratch_out: *mut u64,
    which: u8,
) {
    let orig: ShaderUnpackFn =
        unsafe { std::mem::transmute(ORIG_SHADER_UNPACK.load(Ordering::Acquire)) };
    let Some(key) = extract_key(desc, which) else {
        BYPASS.fetch_add(1, Ordering::Relaxed);
        unsafe { orig(out, desc, scratch_out, which) };
        return;
    };

    if let Some(bytes) = resolve_from_pack(key) {
        if VERIFY_PARITY.load(Ordering::Relaxed) {
            unsafe { orig(out, desc, scratch_out, which) };
            let got = unsafe {
                let p = (*out)[0] as *const u8;
                let n = (*out)[1] as usize;
                if p.is_null() { &[] } else { std::slice::from_raw_parts(p, n) }
            };
            if got == bytes {
                VERIFY_OK.fetch_add(1, Ordering::Relaxed);
            } else {
                let m = VERIFY_MISMATCH.fetch_add(1, Ordering::Relaxed) + 1;
                if m <= 8 {
                    tracing::error!(
                        key = ?key,
                        cached_len = bytes.len(),
                        orig_len = got.len(),
                        "shader_pack_mem: parity mismatch!"
                    );
                }
            }
            return;
        }
        // Run `orig(out, null, scratch_out, 0)` for exact native TLS init guard,
        // `*scratch_out = 0`, and `inc word ptr [tls + 0x780]`.
        unsafe {
            orig(out, std::ptr::null(), scratch_out, 0);
            (*out)[0] = bytes.as_ptr() as u64;
            (*out)[1] = bytes.len() as u64;
        }
        return;
    }

    // Fallback when pack could not be slurped: still check/populate `UNPACKED_CACHE`.
    if let Some(bytes) = unpacked_cache().read().unwrap_or_else(|e| e.into_inner()).get(&key).copied() {
        if !VERIFY_PARITY.load(Ordering::Relaxed) {
            unsafe {
                orig(out, std::ptr::null(), scratch_out, 0);
                (*out)[0] = bytes.as_ptr() as u64;
                (*out)[1] = bytes.len() as u64;
            }
            PACK_SERVED_DECOMP_HIT.fetch_add(1, Ordering::Relaxed);
            return;
        }
    }

    FALLBACK_DISK.fetch_add(1, Ordering::Relaxed);
    unsafe { orig(out, desc, scratch_out, which) };
    let (ptr, len) = unsafe { ((*out)[0] as *const u8, (*out)[1] as usize) };
    if !ptr.is_null() && len > 0 {
        let cur = UNPACKED_BYTES.load(Ordering::Relaxed);
        if cur.saturating_add(len) <= MAX_UNPACKED_BYTES {
            let copied = unsafe { std::slice::from_raw_parts(ptr, len) }.to_vec().into_boxed_slice();
            let mut map = unpacked_cache().write().unwrap_or_else(|e| e.into_inner());
            map.entry(key).or_insert_with(|| {
                UNPACKED_BYTES.fetch_add(len, Ordering::Relaxed);
                Box::leak(copied)
            });
        }
    }
}

fn env_default_on(name: &str) -> bool {
    !std::env::var(name)
        .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "false" | "off" | "no"))
}

fn env_opt_in(name: &str) -> bool {
    std::env::var(name)
        .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "on" | "yes"))
}

pub(crate) fn install(base: usize) {
    TITLE_BASE.store(base, Ordering::Release);
    if !env_default_on("VIVIVI_SHADER_PACK_MEM") {
        tracing::info!("title_opt: shader_pack_mem off (VIVIVI_SHADER_PACK_MEM=0)");
        return;
    }
    let verify = env_opt_in("VIVIVI_SHADER_PACK_MEM_VERIFY");
    VERIFY_PARITY.store(verify, Ordering::Release);
    let target = base + SHADER_UNPACK_RVA;
    // SAFETY: retail 1.0.2.1 title image verified by caller; 8-byte prologue has
    // no branches or RIP-relative operands and is byte-checked by `detour`.
    match unsafe {
        vivivi_loader::detour(
            target,
            &SHADER_UNPACK_PROLOGUE,
            &[],
            shader_unpack_hook as *const () as usize,
            &ORIG_SHADER_UNPACK,
        )
    } {
        Ok(()) => tracing::info!(
            verify,
            "title_opt: shader_pack_mem active at title+{SHADER_UNPACK_RVA:#x} (VIVIVI_SHADER_PACK_MEM=1)"
        ),
        Err(e) => tracing::warn!("title_opt: shader_pack_mem skipped: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_key_matches_primary_and_secondary_offsets() {
        let mut desc = [0u8; 0x50];
        desc[0x20..0x24].copy_from_slice(&0x120u32.to_le_bytes());
        desc[0x2c..0x30].copy_from_slice(&0x80u32.to_le_bytes());
        desc[0x30..0x38].copy_from_slice(&0xAABB_CCDDu64.to_le_bytes());
        desc[0x38..0x40].copy_from_slice(&0x1122_3344u64.to_le_bytes());
        desc[0x40..0x48].copy_from_slice(&0x5000u64.to_le_bytes());

        let k0 = extract_key(desc.as_ptr(), 0).expect("primary key");
        assert_eq!(k0, BlobKey { device: 0x1122_3344, handle: 0xAABB_CCDD, offset: 0x5000, raw_size: 0x120 });

        let k1 = extract_key(desc.as_ptr(), 1).expect("secondary key");
        assert_eq!(k1, BlobKey { device: 0x1122_3344, handle: 0xAABB_CCDD, offset: 0x5000 + 0x120 + 4, raw_size: 0x80 });

        desc[0x08..0x10].copy_from_slice(&0x7FFF_0000u64.to_le_bytes());
        assert!(extract_key(desc.as_ptr(), 0).is_none());
        assert!(extract_key(desc.as_ptr(), 1).is_some());
    }
}
