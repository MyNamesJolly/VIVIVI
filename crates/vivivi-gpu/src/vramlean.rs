//! Switches for the card-memory reductions ported from larp-amd #711, #712
//! and #713. Each is off by default, read once from the environment, and
//! `=1` turns it on; off, the layer makes, keeps and sizes everything as
//! before. Since 9 Dec the three below are ON by default (`0`/`off`/`false` turns one off).
//!
//! - `VIVIVI_VRAM_LEAN` (#711): compute pipelines no earlier run dispatched
//!   are released after making (`crate::pipeline::make`'s `keep_compute`;
//!   `VIVIVI_KEEP_COMPUTE=all` keeps them under it), occlusion query chunks
//!   go to a shared spare list at a list's reset (`crate::query`), buffer
//!   heaps are 64 MiB instead of 128 (`crate::heaps`) and the streamed
//!   textures' heaps 16 MiB instead of 64 (`crate::texheap`,
//!   `VIVIVI_TEX_BLOCK_MB`).
//! - `VIVIVI_ZEROED_UPLOAD_HEAPS` (#712): card buffers of up to 512 KiB that
//!   start zeroed are placed in GPU upload heaps (`crate::heaps::zeroed_buffer`;
//!   needs `GPUUploadHeapSupported`, i.e. resizable BAR), 16 MiB each
//!   (`VIVIVI_ZEROED_HEAP_MB`, #713).
//! - `VIVIVI_RT_SCRATCH_HEAPS` (#713): ray tracing's short-lived buffers
//!   (scratch, decoded inputs, instance arrays) are cut from card heaps of
//!   their own (`crate::heaps::Kind::Brief`).
//! - `VIVIVI_HEAP_SPARE_SECS=<n>` (#713, upstream's default 5): each kind's
//!   spare empty buffer heap is released once it has stayed empty `n`
//!   seconds; unset or `0` keeps it, as before.

use std::sync::OnceLock;

/// Whether the switch `name` is on: `1`, `on` or `true` (any case); unset,
/// empty, `0`, `off`, `false` or anything else is off.
pub(crate) fn env_on(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true"))
}

/// The three card-memory switches are ON by default since 9 Dec (VR A/B, boat, ABAB: card memory
/// 11.46 -> 9.94 GB, commit -2.1 GB, 1% low 13.2 -> 14.4 fps, frames over 60 ms 86 -> 53, captures
/// alike): unset is on; `0`, `off` or `false` turns one off.
fn switch(name: &str, what: &str) -> bool {
    let off = std::env::var(name)
        .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"));
    if !off {
        tracing::info!("card memory: {name} on: {what}");
    }
    !off
}

/// `VIVIVI_VRAM_LEAN=1` (larp-amd #711).
pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        switch(
            "VIVIVI_VRAM_LEAN",
            "undispatched compute pipelines released, query heaps shared, buffer heaps 64 MiB, streamed texture heaps 16 MiB",
        )
    })
}

/// `VIVIVI_ZEROED_UPLOAD_HEAPS=1` (larp-amd #712); the host's support is
/// asked for apart (`crate::heaps`).
pub(crate) fn zeroed_upload_heaps() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        switch(
            "VIVIVI_ZEROED_UPLOAD_HEAPS",
            "card buffers of up to 512 KiB that start zeroed go to GPU upload heaps where the host has them",
        )
    })
}

/// `VIVIVI_RT_SCRATCH_HEAPS=1` (larp-amd #713).
pub(crate) fn rt_scratch_heaps() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        switch(
            "VIVIVI_RT_SCRATCH_HEAPS",
            "ray tracing's scratch, decoded inputs and instance arrays are cut from card heaps of their own",
        )
    })
}

/// `VIVIVI_HEAP_SPARE_SECS=<n>` (larp-amd #713): seconds a kind's spare
/// empty heap is kept; 0 (unset) keeps it for good, as before.
pub(crate) fn spare_secs() -> u64 {
    static SECS: OnceLock<u64> = OnceLock::new();
    *SECS.get_or_init(|| {
        let secs = std::env::var("VIVIVI_HEAP_SPARE_SECS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0);
        if secs > 0 {
            tracing::info!("card memory: VIVIVI_HEAP_SPARE_SECS={secs}: a spare empty buffer heap is released after {secs} s");
        }
        secs
    })
}
