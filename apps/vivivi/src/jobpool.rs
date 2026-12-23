//! Scales the frame task graph's pool of parallel-for batch contexts
//! (title+0x99AAD38, hash `0x2B868553`, element size `0x9660`).
//!
//! Prevents the `int3` assertion at title+0x8F67E7 when all batch contexts are
//! taken under heavy CPU load by retargeting the single call site at
//! `title+0x5ADA160 -> 0x50CEF40`.
//!
//! Env vars:
//! - `VIVIVI_JOBPOOL_SCALE`: default `4` (2..=64, capped at 4096 contexts / 150.4 MiB);
//!   `0`/`1`/`off`/`false`/`no` leaves stock count.
//! - `VIVIVI_JOBPOOL_LOG`: default OFF (`1` enables 5 s peak logging thread).

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const TITLE_IMAGE_BLAKE3: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

const SIZE_LOOKUP_RVA: usize = 0x5AD_A160;
const SIZE_LOOKUP_BYTES: [u8; 5] = [0xE8, 0xDB, 0x4D, 0x5F, 0xFF];
const LOOKUP_RVA: usize = 0x50C_EF40;
const POOL_HASH: u32 = 0x2B86_8553;
const POOL_GLOBAL_RVA: usize = 0x99A_AD38;
const ELEMENT_SIZE_AT: usize = 0x8;
const COUNT_AT: usize = 0xC;
const IN_USE_AT: usize = 0x10;
const ELEMENT_BYTES: u64 = 0x9660;
const MAX_COUNT: u32 = 4096;
const MAX_SCALE: u32 = 64;
const DEFAULT_SCALE: u32 = 4;
const SAMPLE_EVERY: Duration = Duration::from_millis(2);
const LINE_EVERY: Duration = Duration::from_secs(5);

static LOOKUP: AtomicUsize = AtomicUsize::new(0);
static SCALE: AtomicU32 = AtomicU32::new(1);

fn log_on(value: Option<&str>) -> bool {
    value.is_some_and(|v| v.trim() == "1")
}

fn parse_scale(value: Option<&str>) -> Result<Option<u32>, String> {
    let Some(v) = value.map(str::trim) else {
        return Ok(Some(DEFAULT_SCALE));
    };
    if matches!(v.to_ascii_lowercase().as_str(), "" | "off" | "false" | "no") {
        return Ok(None);
    }
    match v.parse::<u32>() {
        Err(_) => Err(format!("VIVIVI_JOBPOOL_SCALE={v} is not a whole number from 0 to {MAX_SCALE}")),
        Ok(0 | 1) => Ok(None),
        Ok(n) => Ok(Some(n.min(MAX_SCALE))),
    }
}

fn scaled(count: u32, scale: u32) -> u32 {
    count.saturating_mul(scale).min(MAX_COUNT).max(count)
}

fn mib(count: u32) -> f64 {
    (u64::from(count) * ELEMENT_BYTES) as f64 / f64::from(1u32 << 20)
}

extern "system" fn size_looked_up(table: usize, buckets: u32, hash: u32, default: u32) -> u32 {
    let lookup: extern "system" fn(usize, u32, u32, u32) -> u32 =
        unsafe { std::mem::transmute(LOOKUP.load(Ordering::Acquire)) };
    let count = lookup(table, buckets, hash, default);
    if hash != POOL_HASH {
        return count;
    }
    let scale = SCALE.load(Ordering::Relaxed);
    let made = if scale > 1 { scaled(count, scale) } else { count };
    tracing::info!(
        "jobpool: batch contexts (pool {hash:#010x}) {count} ({:.1} MiB) -> {made} ({:.1} MiB), VIVIVI_JOBPOOL_SCALE={scale}",
        mib(count),
        mib(made),
    );
    made
}

fn read_pool(global: usize) -> Option<[u32; 3]> {
    let pool = unsafe { (global as *const usize).read_volatile() };
    if pool == 0 {
        return None;
    }
    let read = |off: usize| unsafe { ((pool + off) as *const u32).read_volatile() };
    Some([read(ELEMENT_SIZE_AT), read(COUNT_AT), read(IN_USE_AT)])
}

fn sample(global: usize) {
    let mut seen = false;
    let mut peak = 0u32;
    let mut count = 0u32;
    let mut now = 0u32;
    let mut full = 0u32;
    let mut last = Instant::now();
    loop {
        match read_pool(global) {
            Some([size, ..]) if size != ELEMENT_BYTES as u32 => {
                tracing::warn!("jobpool: element size {size:#x} != {ELEMENT_BYTES:#x}; stopping log");
                return;
            }
            Some([_, c, u]) => {
                seen = true;
                count = c;
                now = u;
                peak = peak.max(u);
                if c != 0 && u >= c {
                    full += 1;
                }
            }
            None if !seen => std::thread::sleep(Duration::from_millis(50)),
            None => {}
        }
        if last.elapsed() >= LINE_EVERY {
            if seen {
                tracing::info!("jobpool: {now}/{count} batch contexts in use, peak {peak}, full_samples={full}");
            }
            peak = 0;
            full = 0;
            last = Instant::now();
        }
        std::thread::sleep(SAMPLE_EVERY);
    }
}

pub fn install(blake3_hex: &str, base: usize) {
    let log = log_on(std::env::var("VIVIVI_JOBPOOL_LOG").ok().as_deref());
    let scale = match parse_scale(std::env::var("VIVIVI_JOBPOOL_SCALE").ok().as_deref()) {
        Ok(scale) => scale,
        Err(e) => {
            tracing::warn!("jobpool: {e}; leaving stock count");
            None
        }
    };
    if !log && scale.is_none() {
        return;
    }
    if blake3_hex != TITLE_IMAGE_BLAKE3 {
        tracing::debug!("jobpool: unknown title build; skipped");
        return;
    }
    LOOKUP.store(base + LOOKUP_RVA, Ordering::Release);
    SCALE.store(scale.unwrap_or(1), Ordering::Relaxed);
    match unsafe { vivivi_loader::call_site(base + SIZE_LOOKUP_RVA, &SIZE_LOOKUP_BYTES, size_looked_up as *const () as usize) } {
        Ok(()) => tracing::info!(
            "jobpool: size lookup at title+{SIZE_LOOKUP_RVA:#x} hooked (VIVIVI_JOBPOOL_SCALE={})",
            scale.unwrap_or(1)
        ),
        Err(e) => tracing::warn!("jobpool: size lookup at title+{SIZE_LOOKUP_RVA:#x} not patched: {e}"),
    }
    if log {
        let global = base + POOL_GLOBAL_RVA;
        if let Err(e) = std::thread::Builder::new().name("vivivi-jobpool".into()).spawn(move || sample(global)) {
            tracing::warn!("jobpool: log thread failed: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_and_caps() {
        assert_eq!(parse_scale(None), Ok(Some(DEFAULT_SCALE)));
        assert_eq!(parse_scale(Some("0")), Ok(None));
        assert_eq!(parse_scale(Some("1")), Ok(None));
        assert_eq!(parse_scale(Some("off")), Ok(None));
        assert_eq!(parse_scale(Some("8")), Ok(Some(8)));
        assert_eq!(parse_scale(Some("999")), Ok(Some(MAX_SCALE)));
        assert!(parse_scale(Some("abc")).is_err());
        assert_eq!(scaled(64, 4), 256);
        assert_eq!(scaled(2000, 4), MAX_COUNT);
        assert!(u64::from(MAX_COUNT) * ELEMENT_BYTES <= u64::from(u32::MAX));
    }
}
