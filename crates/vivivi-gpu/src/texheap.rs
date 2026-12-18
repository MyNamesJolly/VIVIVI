//! Host textures for the textures the title places, cut from heaps that
//! stay.
//!
//! A committed texture is an allocation of the graphics kernel's on
//! Microsoft's runtime, and the title places textures by the thousand a
//! second while it streams: a capture of a drive had 171,774 of them in
//! 150 s at 0.31 ms each on the title's render thread, 72% of the time of
//! its long frames. A texture placed in a heap that
//! is there already asks the kernel for nothing.
//!
//! The heaps and their pieces are D3D12 Memory Allocator's (`d3d12ma/`,
//! built by `build.rs`), behind the functions here: heaps of [`block`]
//! bytes in two pools of the layer's, by what they may hold
//! (`d3d12ma/shim.cpp` has why the pools are the layer's and their heaps of
//! one size), and a piece taken back when the host destroys the texture
//! placed in it (the piece is the texture's private data).
//!
//! Whether a heap may be made for a texture is the budget's word
//! (`crate::cardmem::may_grow`): while the card's use with one more heap is
//! at or under the target, it may; from there a texture takes free space of
//! the heaps there are, which `crate::mips` holds free by dropping kept
//! textures. A texture that finds no room there has a heap made all the
//! same, counted: it is one the title shows. A texture larger than a heap
//! has a heap of its own, counted.
//!
//! A texture that takes 128 KiB or less at the default 64 KiB is placed
//! on 4 KiB instead where the host allows it and it then takes less
//! (`d3d12ma/shim.cpp` `on_4k`): the title streams tens of thousands of
//! textures smaller than 64 KiB, and at the default each takes that. They
//! have heaps of their own, so that their coming and going leaves the
//! larger textures' heaps whole spaces.
//! Counted with the budget's line (`crate::cardmem`).
//!
//! The layer lets a texture go only once the submissions that name
//! it have finished, so a piece is not taken again while the card may use
//! it. A piece holds what the texture before it held: the levels a
//! placement shows are uploaded before they are read
//! (`crate::texevents`).

use std::ffi::c_void;
use std::sync::OnceLock;

use windows::Win32::Graphics::Direct3D12::{D3D12_RESOURCE_DESC, D3D12_RESOURCE_STATES, ID3D12Resource};
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory2, DXGI_CREATE_FACTORY_FLAGS, IDXGIAdapter, IDXGIFactory4};
use windows::core::{HRESULT, Interface};

/// The bytes of the allocator's heaps, its heaps of one texture with them
/// (`crate::vramtrace`).
fn heap_bytes(allocator: &Allocator) -> u64 {
    let (mut all, mut taken) = (0u64, 0u64);
    // SAFETY: a live allocator; the out pointers are ours.
    unsafe { vivivi_d3d12ma_bytes(allocator.0, &mut all, &mut taken) };
    all
}

unsafe extern "C" {
    fn vivivi_d3d12ma_create(device: *mut c_void, adapter: *mut c_void, block: u64, heaps: *mut *mut c_void) -> HRESULT;
    fn vivivi_d3d12ma_texture(
        heaps: *mut c_void,
        device: *mut c_void,
        desc: *const D3D12_RESOURCE_DESC,
        state: i32,
        grow: i32,
        texture: *mut *mut c_void,
        bytes: *mut u64,
        how: *mut u32,
        saved: *mut u64,
    ) -> HRESULT;
    fn vivivi_d3d12ma_bytes(heaps: *mut c_void, all: *mut u64, taken: *mut u64);
    fn vivivi_d3d12ma_timed(on: i32);
    fn vivivi_d3d12ma_times(out: *mut u64);
    fn vivivi_d3d12ma_fast(on: i32);
    fn vivivi_d3d12ma_floor(level: i32);
    fn vivivi_d3d12ma_keep(heaps: *mut c_void, pool: i32, count: u32);
    fn vivivi_d3d12ma_spare(heaps: *mut c_void, pool: i32, want: u32) -> HRESULT;
    fn vivivi_d3d12ma_blocks(heaps: *mut c_void, count: *mut u64, bytes: *mut u64);
}

/// The size of a heap of the pools': textures of up to this are cut from
/// such heaps, larger ones get a heap of their own. 64 MiB (the allocator's
/// own default), as before, unless `VIVIVI_VRAM_LEAN=1` (`crate::vramlean`):
/// then 16 MiB by default, `VIVIVI_TEX_BLOCK_MB` (4 to 256) for another
/// (upstream larp-amd #711): at 64, a drive on an RX 7700 XT left 787 to
/// 860 MB free in these heaps, every heap kept for a few textures in it, and
/// one empty heap a pool kept.
pub(crate) fn block() -> u64 {
    static BLOCK: OnceLock<u64> = OnceLock::new();
    *BLOCK.get_or_init(|| {
        if !crate::vramlean::on() {
            return 64 << 20;
        }
        // On 16+ GB cards (budget >= 14 GiB), keep 64 MiB blocks even under
        // `VIVIVI_VRAM_LEAN=1` so D3D12MA scans 4x fewer blocks under `m_Mutex`
        // and calls CreateHeap 4x less often; still overridable via `VIVIVI_TEX_BLOCK_MB`.
        let default_mb = if crate::cardmem::figures().is_some_and(|f| f.budget >= 14 << 30) {
            64
        } else {
            16
        };
        std::env::var("VIVIVI_TEX_BLOCK_MB")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .filter(|mb| (4..=256).contains(mb))
            .unwrap_or(default_mb)
            << 20
    })
}

/// The allocator and its pools (the shim's `Heaps`), kept for the run.
struct Allocator(*mut c_void);
// SAFETY: D3D12 Memory Allocator's allocator is made for use from any
// thread (its own locks).
unsafe impl Send for Allocator {}
// SAFETY: as above.
unsafe impl Sync for Allocator {}

static ALLOCATOR: OnceLock<Option<Allocator>> = OnceLock::new();

fn allocator(host: &crate::host::Host) -> Option<&'static Allocator> {
    ALLOCATOR
        .get_or_init(|| {
            // SAFETY: plain queries and object creation; the allocator
            // holds the device and the adapter it is given.
            let made = unsafe {
                (|| -> windows::core::Result<Allocator> {
                    let adapter: IDXGIAdapter = CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0))?
                        .EnumAdapterByLuid(host.device.GetAdapterLuid())?;
                    let mut allocator = std::ptr::null_mut();
                    vivivi_d3d12ma_create(host.device.as_raw(), adapter.as_raw(), block(), &mut allocator).ok()?;
                    Ok(Allocator(allocator))
                })()
            };
            match made {
                Ok(allocator) => {
                    tracing::info!(
                        "placed textures: host textures cut from D3D12 Memory Allocator's heaps of {} MB in the \
                         layer's pools, a heap made while the card's budget allows",
                        block() >> 20
                    );
                    ahead_start(&allocator);
                    if floor_on() {
                        // SAFETY: sets a level of the shim's.
                        unsafe { vivivi_d3d12ma_floor(2) };
                        tracing::info!(
                            "placed textures: a thread below highest priority is raised to it while it places a texture, and the \
                             thread that releases retired objects runs at highest (VIVIVI_TEX_PRIORITY_FLOOR)"
                        );
                    }
                    Some(allocator)
                }
                Err(e) => {
                    tracing::error!(error = %e, "placed textures: no allocator for their host textures: none is made");
                    None
                }
            }
        })
        .as_ref()
}

/// `VIVIVI_TEX_HEAPS_AHEAD=<n>` (0 to 16; 4 unless said, 0: off): each pool of streamed textures
/// has `n` empty heaps ready (the targets' pool one), made by a thread of the layer's with no
/// lock of the pool's held, while the card's budget allows a heap
/// ([`crate::cardmem::may_grow`]); that many empty heaps are kept when textures leave, in place
/// of one; and the allocator asks the system for nothing under a pool's lock.
///
/// A placement that finds no room makes a heap while it holds its pool's lock, about 2.5 ms
/// on this card, and every other placement in the pool waits for it. Scripted drives of 420 s
/// (12 December, one each): without, 206 heaps made under the lock, placements of 0.25 ms or
/// more 9.4 s together, the waits for a pool's lock 8.3 s; with 4 ahead, 1 heap under the lock,
/// 4.9 s, 3.4 s; with 4 ahead and the priority floor ([`floor_on`]), 0.11 s and 0.5 s, the
/// longest placement 6.7 ms against 32 ms.
fn ahead() -> u32 {
    static AHEAD: OnceLock<u32> = OnceLock::new();
    *AHEAD.get_or_init(|| {
        std::env::var("VIVIVI_TEX_HEAPS_AHEAD").ok().and_then(|v| v.trim().parse::<u32>().ok()).filter(|n| *n <= 16).unwrap_or(4)
    })
}

/// `VIVIVI_TEX_PRIORITY_FLOOR` (on unless `0`): no thread places a texture below highest
/// priority (it is raised for the placement and put back), and the thread that releases
/// retired objects (`vivivi-reaper`, below normal otherwise) runs at highest. A placement
/// holds its pool's lock and a release takes it; the title's streaming threads place textures
/// at priorities down to idle (110,181 of 148,373 placements of a drive were raised), and the
/// submit thread (time-critical) and the recording threads (highest) place them too. On a
/// processor the frame's threads keep full, a holder of low priority loses the processor at
/// once when one of them wakes, and every other placement waits until it runs again. Alone it
/// took the waits for a pool's lock from 8.3 s to 2.2 s in a 420 s drive (the figures with the
/// heaps made ahead: [`ahead`]).
pub(crate) fn floor_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| !std::env::var("VIVIVI_TEX_PRIORITY_FLOOR").is_ok_and(|v| matches!(v.trim(), "0" | "off" | "false")))
}

/// Heaps the thread of [`ahead`] made, and those the host refused it.
static AHEAD_MADE: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

/// [`AHEAD_MADE`] since the last call.
// (Read by the mip sends' timing line, `VIVIVI_MIPS_TIMES`, where that is built in.)
#[allow(dead_code)]
pub(crate) fn ahead_made() -> [u64; 2] {
    std::array::from_fn(|i| AHEAD_MADE[i].swap(0, std::sync::atomic::Ordering::Relaxed))
}

/// Wake signal for `vivivi-heaps` so it immediately refills spare heaps during
/// placement bursts instead of waiting up to 2 ms on `thread::sleep`.
static AHEAD_WAKE_NEEDED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static AHEAD_WAKE_TICK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static AHEAD_WAKE: OnceLock<(std::sync::Mutex<u64>, std::sync::Condvar)> = OnceLock::new();

fn ahead_wake_pair() -> &'static (std::sync::Mutex<u64>, std::sync::Condvar) {
    AHEAD_WAKE.get_or_init(|| (std::sync::Mutex::new(0), std::sync::Condvar::new()))
}

fn wake_ahead_thread() {
    if !AHEAD_WAKE_NEEDED.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    if (AHEAD_WAKE_TICK.fetch_add(1, std::sync::atomic::Ordering::Relaxed) & 7) != 0 {
        return;
    }
    if AHEAD_WAKE_NEEDED.swap(false, std::sync::atomic::Ordering::AcqRel) {
        let (lock, cvar) = ahead_wake_pair();
        let mut seq = lock.lock().unwrap_or_else(|e| e.into_inner());
        *seq = seq.wrapping_add(1);
        cvar.notify_one();
    }
}

/// The allocator is made: with [`ahead`] set, its pools keep that many empty heaps and a
/// thread makes them ahead.
fn ahead_start(allocator: &Allocator) {
    let n = ahead();
    if n == 0 {
        return;
    }
    // [0] textures that are no targets, [1] targets, [2] textures placed on 4 KiB (the shim's pools).
    let wants = [n, 1, n];
    // SAFETY: the allocator just made, kept for the run; plain settings of its pools.
    unsafe {
        vivivi_d3d12ma_fast(1);
        for (pool, &want) in wants.iter().enumerate() {
            vivivi_d3d12ma_keep(allocator.0, pool as i32, want);
        }
    }
    let heaps = allocator.0 as usize;
    let made = std::thread::Builder::new().name("vivivi-heaps".to_owned()).spawn(move || {
        // Background 64 MiB CreateHeap calls must NOT run at TIME_CRITICAL (+15)
        // or they preempt HIGHEST (+2) render/recording/submit threads on 6C/12T CPUs.
        // With spare heaps buffered ahead, NORMAL (0) is ample.
        // SAFETY: this thread's own handle.
        unsafe {
            use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_NORMAL};
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_NORMAL);
        }
        let (lock, cvar) = ahead_wake_pair();
        loop {
            for (pool, &want) in wants.iter().enumerate() {
                let target_want = if crate::cardmem::may_grow(block()) {
                    want
                } else if pool != 1 && crate::cardmem::figures().is_none_or(|f| f.used < f.budget) {
                    // Keep 1 emergency spare heap even near VRAM target so
                    // texture placements do not synchronously call CreateHeap
                    // under the D3D12MA pool lock.
                    1
                } else {
                    0
                };
                // (At most `target_want` in one pass: a refusal is not asked again until the next.)
                for _ in 0..target_want {
                    // SAFETY: the allocator lives for the run and is made for use from any thread.
                    let hr = unsafe { vivivi_d3d12ma_spare(heaps as *mut c_void, pool as i32, target_want) };
                    match hr.0 {
                        1 => {
                            AHEAD_MADE[0].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        }
                        0 => break,
                        _ => {
                            AHEAD_MADE[1].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            break;
                        }
                    }
                }
            }
            let seq = lock.lock().unwrap_or_else(|e| e.into_inner());
            AHEAD_WAKE_NEEDED.store(true, std::sync::atomic::Ordering::Release);
            let _ = cvar.wait_timeout(seq, std::time::Duration::from_millis(50));
            AHEAD_WAKE_NEEDED.store(false, std::sync::atomic::Ordering::Relaxed);
        }
    });
    match made {
        Ok(_) => tracing::info!(
            "placed textures: {n} empty heaps kept ready in each pool of streamed textures (VIVIVI_TEX_HEAPS_AHEAD), made by \
             a thread of the layer's with no lock held; nothing asked of the system under a pool's lock"
        ),
        Err(e) => tracing::error!(error = %e, "placed textures: no thread for the heaps made ahead (VIVIVI_TEX_HEAPS_AHEAD)"),
    }
}

/// A host texture of `desc` (the host's layout) in `state`, placed in a
/// piece of a heap of the allocator's (module comment: whether one may be
/// made for it). `None`, said once, if the allocator or the host refuses
/// it.
#[track_caller]
pub(crate) fn texture(
    host: &crate::host::Host,
    desc: *const D3D12_RESOURCE_DESC,
    state: D3D12_RESOURCE_STATES,
) -> Option<ID3D12Resource> {
    texture_with_bytes(host, desc, state).map(|(t, _)| t)
}

/// As [`texture`], also returning the allocation size reported by the
/// allocator (avoiding a redundant `GetResourceAllocationInfo` call in the
/// caller).
#[track_caller]
pub(crate) fn texture_with_bytes(
    host: &crate::host::Host,
    desc: *const D3D12_RESOURCE_DESC,
    state: D3D12_RESOURCE_STATES,
) -> Option<(ID3D12Resource, u64)> {
    let allocator = allocator(host)?;
    let mut texture = std::ptr::null_mut();
    let (mut bytes, mut how, mut saved) = (0u64, 0u32, 0u64);
    let grow = crate::cardmem::may_grow(block());
    // SAFETY: the allocator and the device are live; `desc` is a whole
    // description the caller holds; the out pointers are ours.
    let traced = crate::vramtrace::scope(crate::vramtrace::Site::Streamed);
    let heaps_before = traced.as_ref().map(|_| heap_bytes(allocator));
    let made = unsafe {
        vivivi_d3d12ma_texture(
            allocator.0,
            host.device.as_raw(),
            desc,
            state.0,
            grow.into(),
            &mut texture,
            &mut bytes,
            &mut how,
            &mut saved,
        )
    };
    // Counted inside its own traced call (`crate::vramtrace::counted`).
    if let Some(before) = heaps_before {
        crate::vramtrace::counted(heap_bytes(allocator).saturating_sub(before));
    }
    drop(traced);
    if made.is_err() || texture.is_null() {
        static SAID: std::sync::Once = std::sync::Once::new();
        SAID.call_once(|| {
            tracing::error!(
                error = %windows::core::Error::from(made),
                bytes,
                "placed textures: a host texture could not be placed in a heap: none is made (said once)"
            );
        });
        return None;
    }
    match how & 3 {
        1 => crate::cardmem::add(crate::cardmem::PAST_TARGET, 1),
        2 => crate::cardmem::add(crate::cardmem::OWN_HEAP, 1),
        _ => {}
    }
    crate::cardmem::add(crate::cardmem::PLACED, 1);
    wake_ahead_thread();
    if how & 4 != 0 {
        crate::cardmem::add(crate::cardmem::PLACED_SMALL, 1);
        crate::cardmem::add(crate::cardmem::PLACED_SMALL_SAVED, saved);
    }
    crate::made::at("texture placed in a heap", bytes);
    // SAFETY: a reference the call gave us.
    Some((unsafe { ID3D12Resource::from_raw(texture) }, bytes))
}

/// The placement's parts are timed from now on (`d3d12ma/shim.cpp`; asked
/// for by `VIVIVI_MIPS_TIMES`).
// (Read by the mip sends' timing line, `VIVIVI_MIPS_TIMES`, where that is built in.)
#[allow(dead_code)]
pub(crate) fn timed() {
    // SAFETY: sets a flag of the shim's.
    unsafe { vivivi_d3d12ma_timed(1) };
}

/// The placement's times since the last call, by every thread: pieces
/// taken, their ns, those of 0.25 ms or more (a heap made for the piece, or
/// a wait for one another thread makes), their ns, the longest take's ns,
/// `CreatePlacedResource`'s ns, the ns of giving the piece to the texture,
/// textures the device refused (zeros unless [`timed`]); then the pools'
/// heaps made under their lock, their ns, heaps destroyed, their ns, heaps
/// made ahead ([`ahead`]), their ns (counted always); then the ns
/// placements waited for a pool's lock, waits of 0.25 ms or more, their
/// ns, the ns in the system's video memory queries, queries of 0.25 ms or
/// more, their ns (zeros unless [`timed`]); then the placements whose
/// thread was raised for them ([`floor_on`]).
// (Read by the mip sends' timing line, `VIVIVI_MIPS_TIMES`, where that is built in.)
#[allow(dead_code)]
pub(crate) fn times() -> [u64; 21] {
    let mut out = [0u64; 21];
    // SAFETY: twenty-one values, as the shim writes.
    unsafe { vivivi_d3d12ma_times(out.as_mut_ptr()) };
    out
}

/// The bytes of the heaps on the card and, of them, those in pieces taken
/// (the allocator's own counts); `None` before the first texture. A piece
/// given back is free space of its heap, for the next texture: the heap
/// itself goes back to the system only when it is empty, so letting
/// textures go lowers the second figure and, as a rule, not the card's
/// memory in use.
pub(crate) fn bytes() -> Option<[u64; 2]> {
    let allocator = ALLOCATOR.get()?.as_ref()?;
    let (mut heaps, mut taken) = (0u64, 0u64);
    // SAFETY: the allocator is live for the run; the out pointers are ours.
    unsafe { vivivi_d3d12ma_bytes(allocator.0, &mut heaps, &mut taken) };
    Some([heaps, taken])
}

/// The pools' heaps, their count and bytes, and the bytes of all the
/// allocator's heaps (the rest are heaps of one texture); `None` before
/// the first texture. A pass over the heaps: for a line, not a frame.
pub(crate) fn blocks() -> Option<[u64; 3]> {
    let allocator = ALLOCATOR.get()?.as_ref()?;
    let (mut count, mut pooled, mut all, mut taken) = (0u64, 0u64, 0u64, 0u64);
    // SAFETY: the allocator is live for the run; the out pointers are ours.
    unsafe {
        vivivi_d3d12ma_blocks(allocator.0, &mut count, &mut pooled);
        vivivi_d3d12ma_bytes(allocator.0, &mut all, &mut taken);
    }
    Some([count, pooled, all])
}
