//! Buffers whose card memory follows their use: ray tracing's structure memory and positions'
//! pool (`crate::rt`) and the buffers of streamed geometry's pieces (`crate::pieces`), named by
//! addresses that must not change but used in a part of their size.
//!
//! A [`Sparse`] is a D3D12 reserved buffer (`CreateReservedResource`): its address range is its
//! whole size, and card memory is mapped into it chunk by chunk, a chunk a whole number of
//! 64 KiB tiles (`ID3D12CommandQueue::UpdateTileMappings`, whose ranges count "in tiles (not
//! bytes)"; a reserved resource may "have tiles from multiple heaps"). The memory of a chunk is
//! a piece of a heap of `crate::heaps` (kind `Card`, [`crate::heaps::Tiles`]), counted in the
//! memory account (`crate::hostmem`, the pool of the buffer's [`Class`]) while the chunk holds
//! it and back in the heaps when it does not. A buffer's layout is row-major, reserved or not, so its bytes
//! are where a whole buffer's are.
//!
//! Reserved resources need tiled resources tier 1 (`D3D12_FEATURE_D3D12_OPTIONS`); below it
//! they "cannot be used, not even for buffers". There, or where the creation fails,
//! [`Sparse::new`] makes nothing and the caller makes the buffer whole.
//!
//! "Mappings start off all NULL when a resource is initially created", and on tier 1 "GPU
//! reads or writes to NULL mappings are undefined": nothing may touch a chunk that is not
//! mapped. So what uses bytes of a buffer holds a [`Span`] of them ([`Sparse::span`]): each
//! chunk it touches counts one more user, and a chunk with no memory takes its piece then, at
//! the call, so that a want of heap memory is known where the work can still be refused. The
//! span's drop counts the users down. A chunk is unmapped (no memory), taken (its piece, the
//! mapping not yet on a queue) or mapped. A taken chunk whose users go to none gives its piece
//! back at once: nothing on a queue maps it. A mapped chunk with no user for [`IDLE_US`] is
//! unmapped: a structure freed and another built in its place a frame later costs no queue
//! operation. With `VIVIVI_RT_TILES=keep` a chunk of the structure memory is never unmapped
//! while its buffer lives ([`kept`]).
//!
//! Acceleration structures (the ray-tracing specification, "Acceleration structure memory
//! restrictions"): "if a tile is ever mapped into an ASB and a non-ASB simultaneously ... this
//! is an error", so a piece is in one buffer at a time: it goes back to the heaps only after
//! its mapping to NULL has run ([`send`]), and a buffer that ends maps its chunks to NULL
//! before its pieces go. "Mapping a tile into or out of an acceleration structure invalidates
//! that tile's contents": a chunk is mapped before the first build into it, and unmapped only
//! with no user, so with no structure that lies in it.
//!
//! The queue operations ([`send`], from `Host::submit` beside the layer's other sends, ahead of
//! the submission's lists and under the submission lock): every taken chunk is mapped, on the
//! graphics queue, the send marked so that every compute submission from here on goes behind
//! it; every chunk to be unmapped is mapped to NULL there, behind every compute flight in the
//! air, and its piece goes back once the submission has finished (`crate::host::retire`). All
//! of a buffer's mappings go to the one queue, so they run in the order they were decided. A
//! span taken while a list is recorded has its chunks mapped at the start of the next
//! submission, whichever it is, ahead of that submission's lists; the list is submitted then or
//! later, behind the mapping in the graphics queue's order or by the compute queue's wait for
//! the sends.
//!
//! The pieces' buffers ([`Class::Geometry`]) are written from the copy queue (a piece's bytes
//! going up, `Host::pieces_send`), which nothing above orders against the graphics queue. So
//! every send that maps a chunk of theirs is followed by a signal of a fence of its own on the
//! graphics queue (`Host::geometry_tiles_sent`), and the copy queue waits for it before the
//! copies of that submission or any later one (`Host::copies_behind_tiles`): a copy into a
//! piece runs with the piece's chunks mapped. An unmapping needs no such wait: a chunk is
//! unmapped only when no piece holds it, and one a piece takes after that is mapped anew, behind
//! the unmapping on the same queue. A copy queued for a piece released since
//! may run with its chunk unmapped, and is dropped there: such a buffer is reserved only from
//! tier 2, where "writes to NULL mappings are discarded" and reads of them give zeros (a read
//! rounded up past a piece's end may reach a chunk with no memory).
//!
//! Lock order: [`SPARSE`] is taken under any of `crate::rt`'s locks (a span dropped with a
//! structure's record, a range of the positions' pool, what a top level holds or what a heap
//! slot shows, under the lock of what held it) and under `crate::pieces`' state (a piece's
//! span taken and dropped), never before one; under it only the heaps'
//! lock is taken (a chunk's piece taken or given back), and under that the list of what was
//! made (`crate::made`, a new heap). The submission lock is held around
//! [`send`] and never taken under [`SPARSE`]; nothing is retired under it.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
use windows::core::Interface;

/// D3D12's tile.
const TILE: u64 = D3D12_TILED_RESOURCE_TILE_SIZE_IN_BYTES as u64;

/// How long a mapped chunk stands with no user before it is unmapped, in microseconds.
const IDLE_US: u64 = 2_000_000;

/// What a buffer is for, for the counts.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum Class {
    /// The positions' pool.
    Positions = 0,
    /// The title's structure memory.
    Structures = 1,
    /// The buffers of streamed geometry's pieces.
    Geometry = 2,
}

/// How many [`Class`]es there are.
const CLASSES: usize = 3;

impl Class {
    /// The pool of the memory account its chunks' memory is counted in.
    fn pool(self) -> crate::hostmem::Pool {
        match self {
            Class::Positions | Class::Structures => crate::hostmem::Pool::RayTracing,
            Class::Geometry => crate::hostmem::Pool::Geometry,
        }
    }

    /// The least tiled resources tier a buffer of it is reserved at: where nothing touches a
    /// chunk that is not mapped, the first; where a read or a late write may (module comment,
    /// the pieces' buffers), the second.
    fn tier(self) -> i32 {
        match self {
            Class::Positions | Class::Structures => D3D12_TILED_RESOURCES_TIER_1.0,
            Class::Geometry => D3D12_TILED_RESOURCES_TIER_2.0,
        }
    }
}

/// A reserved buffer, mapped where it is used. Its memory is let go when the last holder drops
/// it: the owner and every [`Span`] of it.
pub(crate) struct Sparse {
    id: u64,
    resource: ID3D12Resource,
    width: u64,
    /// A chunk's bytes: whole tiles.
    chunk: u64,
    class: Class,
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Sparse {}
// SAFETY: as above.
unsafe impl Sync for Sparse {}

/// Chunks `first` to `last` of a [`Sparse`] in use: mapped from the next submission on, and not
/// unmapped while the span is held.
pub(crate) struct Span {
    sparse: Arc<Sparse>,
    first: u32,
    last: u32,
}

/// A chunk with memory: its users, its piece, whether its mapping was sent, and since when it
/// has had no user (the time its last user went, in [`crate::host::now_us`]'s microseconds).
struct Chunk {
    users: u32,
    tiles: crate::heaps::Tiles,
    mapped: bool,
    idle_at: Option<u64>,
    /// Host submissions started when its last user went (`crate::host::started`), for
    /// `VIVIVI_TILES_CHECK`'s count of the submissions between that and its unmapping.
    idle_sub: u64,
}

/// A buffer alive, by its id: its chunks with memory, by index. `dead`: its owner and spans are
/// gone; its mapped chunks are mapped to NULL at the next [`send`], then it goes.
struct Entry {
    resource: ID3D12Resource,
    chunk: u64,
    width: u64,
    class: Class,
    chunks: BTreeMap<u32, Chunk>,
    dead: bool,
}

/// The buffers alive and the work for the next [`send`]: chunks taken (to be mapped), chunks
/// whose last user went (by that time, oldest first; one used again since is passed over), and
/// buffers ended with chunks mapped.
struct Registry {
    buffers: BTreeMap<u64, Entry>,
    next: u64,
    to_map: BTreeSet<(u64, u32)>,
    idle: VecDeque<(u64, u64, u32)>,
    dead: Vec<u64>,
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Registry {}

static SPARSE: Mutex<Registry> =
    Mutex::new(Registry { buffers: BTreeMap::new(), next: 0, to_map: BTreeSet::new(), idle: VecDeque::new(), dead: Vec::new() });

fn registry() -> std::sync::MutexGuard<'static, Registry> {
    SPARSE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether [`send`] has work: set under [`SPARSE`]'s lock, read without it.
static PENDING: AtomicBool = AtomicBool::new(false);

/// The device's tiled resources tier, asked once (-1: not yet).
static TIER: AtomicI32 = AtomicI32::new(-1);

/// Per [`Class`]: reserved buffers alive, their bytes, bytes of chunks with memory, chunks
/// mapped; buffers made whole in place of reserved ones and spans refused for want of heap
/// memory, since the start; chunks mapped and unmapped since the last report.
static BUFFERS: [AtomicU64; CLASSES] = [const { AtomicU64::new(0) }; CLASSES];
static RESERVED: [AtomicU64; CLASSES] = [const { AtomicU64::new(0) }; CLASSES];
static HELD: [AtomicU64; CLASSES] = [const { AtomicU64::new(0) }; CLASSES];
static MAPPED: [AtomicU64; CLASSES] = [const { AtomicU64::new(0) }; CLASSES];
static WHOLE: [AtomicU64; CLASSES] = [const { AtomicU64::new(0) }; CLASSES];
static REFUSED: [AtomicU64; CLASSES] = [const { AtomicU64::new(0) }; CLASSES];
static MAPS: [AtomicU64; CLASSES] = [const { AtomicU64::new(0) }; CLASSES];
static UNMAPS: [AtomicU64; CLASSES] = [const { AtomicU64::new(0) }; CLASSES];

/// The device's tiled resources tier (0 where it is not known).
fn tier(device: &ID3D12Device) -> i32 {
    let known = TIER.load(Ordering::Relaxed);
    if known >= 0 {
        return known;
    }
    let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS::default();
    // SAFETY: a plain query into a struct of its size.
    let asked = unsafe {
        device.CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS, (&raw mut options).cast(), size_of_val(&options) as u32)
    };
    let mut tier = if asked.is_ok() { options.TiledResourcesTier.0 } else { 0 };
    // `VIVIVI_RT_WHOLE`: the buffers are made whole whatever the device has, for a frame
    // capture: a replay builds the structures again in buffers it maps itself, and one of a
    // capture with reserved buffers stopped the card in a structure build (NVIDIA Nsight
    // Graphics 2026.4 under Proton; whether the mappings are why is not shown).
    // A list of classes ([`whole_classes`]) makes only those whole, in [`Sparse::new`].
    if tier >= D3D12_TILED_RESOURCES_TIER_1.0 && std::env::var_os("VIVIVI_RT_WHOLE").is_some() && whole_classes().is_none() {
        tracing::info!(
            tier,
            "VIVIVI_RT_WHOLE: ray tracing's structure memory and positions' pool are made whole although the host \
             device has tiled resources"
        );
        tier = 0;
        TIER.store(tier, Ordering::Relaxed);
        return tier;
    }
    TIER.store(tier, Ordering::Relaxed);
    if tier < D3D12_TILED_RESOURCES_TIER_1.0 {
        tracing::warn!(
            tier,
            "no tiled resources on the host device: ray tracing's structure memory and positions' pool and the buffers of \
             streamed geometry are made whole"
        );
    } else {
        tracing::info!(
            tier,
            "tiled resources on the host device: ray tracing's structure memory and positions' pool are reserved buffers, \
             mapped where they are used; the buffers of streamed geometry too from tier 2"
        );
    }
    tier
}

/// `VIVIVI_RT_WHOLE` as a list of classes (`structures`, `positions`, `geometry`, joined by
/// commas): only those are made whole ([`Sparse::new`]), the others stay reserved where the
/// device can; `0`, `off` or `none`: no class. `None` when the switch is neither; then
/// [`tier`] makes every class whole, as before.
///
/// **Unset: the structure memory is made whole** (the other classes reserved). With its tiles
/// mapped and unmapped as they are used, porch runs under CPU load lost the device 4 times in
/// 8 (page faults and multi-second stalls; one DRED report stopped inside a batch of structure
/// builds); with it whole, 0 in 8, interleaved (SY, 7 Dec), for about 300 MB more card memory.
/// `off` restores the reserved structure memory.
fn whole_classes() -> Option<[bool; CLASSES]> {
    static PICKED: std::sync::OnceLock<Option<[bool; CLASSES]>> = std::sync::OnceLock::new();
    *PICKED.get_or_init(|| {
        let mut picked = [false; CLASSES];
        let Ok(v) = std::env::var("VIVIVI_RT_WHOLE") else {
            picked[Class::Structures as usize] = true;
            return Some(picked);
        };
        // `0`, `off` or `none`: no class is made whole (every one reserved where the device can).
        if matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "none") {
            return Some(picked);
        }
        for name in v.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let class = match name.to_ascii_lowercase().as_str() {
                "structures" => Class::Structures,
                "positions" => Class::Positions,
                "geometry" => Class::Geometry,
                _ => return None,
            };
            picked[class as usize] = true;
        }
        picked.iter().any(|&p| p).then_some(picked)
    })
}

/// `VIVIVI_RT_TILES=keep`: a chunk of the structure memory ([`Class::Structures`]), once mapped,
/// stays mapped while its buffer lives, users or none; it is mapped to NULL only when the
/// buffer ends. So the structure memory holds the chunks ever used (not the 561 MB a whole
/// buffer would), and an idle chunk is never unmapped and mapped again: with its tiles
/// unmapped after [`IDLE_US`] idle (the default where the memory is reserved,
/// `VIVIVI_RT_WHOLE=off`), porch runs under CPU load lost the device about 1 run in 2 (SY + SZ,
/// 7 Dec). Unset (or anything else): idle chunks are unmapped as before. Only what is mapped
/// and when changes; nothing the card draws.
fn kept(class: Class) -> bool {
    static KEEP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    class == Class::Structures
        && *KEEP.get_or_init(|| {
            let keep = std::env::var("VIVIVI_RT_TILES").is_ok_and(|v| v.trim().eq_ignore_ascii_case("keep"));
            if keep {
                tracing::info!(
                    "VIVIVI_RT_TILES=keep: chunks of ray tracing's structure memory stay mapped while their buffer \
                     lives (idle chunks are not unmapped)"
                );
            }
            keep
        })
}

/// `VIVIVI_TILES_CHECK=1`: a line every [`SAY_US`] with the reserved buffers' chunks per class
/// (mapped now, the most mapped, with users now, refused, mapped and unmapped since the start,
/// idle chunks kept) and, for idle chunks unmapped, the fewest host submissions and the most ms
/// between their last user and the unmapping, and how many came within [`FEW_SUBS`]
/// submissions. Off: nothing is said (the counts are kept either way, atomics only).
fn check() -> bool {
    static CHECK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CHECK.get_or_init(|| std::env::var("VIVIVI_TILES_CHECK").is_ok_and(|v| v.trim() == "1"))
}

/// How often [`check`]'s line is said, in microseconds.
const SAY_US: u64 = 10_000_000;
/// An idle chunk unmapped this few host submissions after its last user went is counted.
const FEW_SUBS: u64 = 16;
static LAST_SAID: AtomicU64 = AtomicU64::new(0);
static MAPPED_PEAK: [AtomicU64; CLASSES] = [const { AtomicU64::new(0) }; CLASSES];
static MAPS_ALL: [AtomicU64; CLASSES] = [const { AtomicU64::new(0) }; CLASSES];
static UNMAPS_ALL: [AtomicU64; CLASSES] = [const { AtomicU64::new(0) }; CLASSES];
static KEPT_IDLE: [AtomicU64; CLASSES] = [const { AtomicU64::new(0) }; CLASSES];
static IDLE_SUBS_LEAST: [AtomicU64; CLASSES] = [const { AtomicU64::new(u64::MAX) }; CLASSES];
static IDLE_FEW_SUBS: [AtomicU64; CLASSES] = [const { AtomicU64::new(0) }; CLASSES];
static IDLE_MS_MOST: [AtomicU64; CLASSES] = [const { AtomicU64::new(0) }; CLASSES];

/// Per class: spans whose end (`at + len`) and buffers whose width (size on chunks) pass u64's
/// range, counted whatever [`check`] says (the case larp-amd a5774df saturates).
static WRAPPED: [AtomicU64; CLASSES] = [const { AtomicU64::new(0) }; CLASSES];

/// A [`WRAPPED`] case: counted; the first 8 said (`what`: a span or a buffer).
fn wrapped(class: Class, what: &str, at: u64, len: u64, width: u64) {
    let n = WRAPPED[class as usize].fetch_add(1, Ordering::Relaxed);
    static SAID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    if SAID.fetch_add(1, Ordering::Relaxed) < 8 {
        tracing::warn!(
            class = class as usize,
            n,
            at = format_args!("{at:#x}"),
            len = format_args!("{len:#x}"),
            width = format_args!("{width:#x}"),
            "tiles check: a reserved {what}'s range passes u64's range and wraps (the first 8 are said)"
        );
    }
}

/// [`check`]'s line (under [`SPARSE`]'s lock, to count the chunks with users).
fn say(buffers: &BTreeMap<u64, Entry>) {
    for class in [Class::Structures, Class::Positions, Class::Geometry] {
        let i = class as usize;
        let alive = BUFFERS[i].load(Ordering::Relaxed);
        if alive == 0 {
            continue;
        }
        let (mut used, mut chunk) = (0u64, 0u64);
        for e in buffers.values().filter(|e| e.class == class) {
            used += e.chunks.values().filter(|k| k.users > 0).count() as u64;
            chunk = e.chunk;
        }
        let mb = |chunks: u64| (chunks * chunk) as f64 / (1 << 20) as f64;
        let (mapped, peak) = (MAPPED[i].load(Ordering::Relaxed), MAPPED_PEAK[i].load(Ordering::Relaxed));
        let least = IDLE_SUBS_LEAST[i].load(Ordering::Relaxed);
        tracing::info!(
            "tiles check, class {i} ({}): buffers {alive} ({:.1} MB reserved); chunks mapped {mapped} ({:.1} MB), \
             most {peak} ({:.1} MB), with users {used} ({:.1} MB); since the start: mapped {}, unmapped {}, idle kept {}, \
             refused {}, wrapped ranges {}; idle unmaps: fewest submissions since the last user {}, within {FEW_SUBS} {}, \
             most idle {} ms",
            match class {
                Class::Positions => "positions",
                Class::Structures => "structures",
                Class::Geometry => "geometry",
            },
            RESERVED[i].load(Ordering::Relaxed) as f64 / (1 << 20) as f64,
            mb(mapped),
            mb(peak),
            mb(used),
            MAPS_ALL[i].load(Ordering::Relaxed),
            UNMAPS_ALL[i].load(Ordering::Relaxed),
            KEPT_IDLE[i].load(Ordering::Relaxed),
            REFUSED[i].load(Ordering::Relaxed),
            WRAPPED[i].load(Ordering::Relaxed),
            if least == u64::MAX { "none".to_owned() } else { least.to_string() },
            IDLE_FEW_SUBS[i].load(Ordering::Relaxed),
            IDLE_MS_MOST[i].load(Ordering::Relaxed),
        );
    }
}

/// A buffer of `class` was made whole where a reserved one was asked for (counted).
pub(crate) fn whole(class: Class) {
    WHOLE[class as usize].fetch_add(1, Ordering::Relaxed);
}

impl Sparse {
    /// A reserved buffer of `size` bytes (on `chunk`, whole tiles) starting in `state`, with
    /// unordered access, nothing mapped. `None` below the tiled resources tier its class needs
    /// ([`Class::tier`]) or where it cannot be made (said once): the caller makes the buffer
    /// whole.
    pub(crate) fn new(size: u64, chunk: u64, state: D3D12_RESOURCE_STATES, class: Class) -> Option<Arc<Sparse>> {
        let host = crate::host::host()?;
        if tier(&host.device) < class.tier() || chunk == 0 || !chunk.is_multiple_of(TILE) {
            return None;
        }
        if whole_classes().is_some_and(|w| w[class as usize]) {
            static SAID: [std::sync::Once; CLASSES] = [const { std::sync::Once::new() }; CLASSES];
            SAID[class as usize].call_once(|| {
                let what = match class {
                    Class::Positions => "ray tracing's positions' pool",
                    Class::Structures => "ray tracing's structure memory",
                    Class::Geometry => "the buffers of streamed geometry",
                };
                tracing::info!(
                    "VIVIVI_RT_WHOLE: {what} made whole although the host device has tiled resources (the structure \
                     memory by default; VIVIVI_RT_WHOLE=off keeps every class reserved)"
                );
            });
            return None;
        }
        if size.max(1).checked_next_multiple_of(chunk).is_none() {
            wrapped(class, "buffer", 0, size, chunk);
        }
        let width = size.max(1).next_multiple_of(chunk);
        if width / chunk > u64::from(u32::MAX) {
            return None;
        }
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: width,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let mut made: Option<ID3D12Resource> = None;
        // SAFETY: plain creation of a buffer.
        let r = { let _vt = crate::vramtrace::scope(crate::vramtrace::Site::Reserved); unsafe { host.device.CreateReservedResource(&desc, state, None, &mut made) } };
        let Some(resource) = r.as_ref().ok().and(made) else {
            static SAID: std::sync::Once = std::sync::Once::new();
            SAID.call_once(|| {
                tracing::warn!(error = ?r.err(), size, "a reserved buffer could not be made: made whole instead (said once)");
            });
            return None;
        };
        let id = {
            let mut r = registry();
            let id = r.next;
            r.next += 1;
            r.buffers.insert(
                id,
                Entry { resource: resource.clone(), chunk, width, class, chunks: BTreeMap::new(), dead: false },
            );
            id
        };
        BUFFERS[class as usize].fetch_add(1, Ordering::Relaxed);
        RESERVED[class as usize].fetch_add(width, Ordering::Relaxed);
        Some(Arc::new(Sparse { id, resource, width, chunk, class }))
    }

    /// The buffer (its width the size asked for, on its chunk).
    pub(crate) fn resource(&self) -> &ID3D12Resource {
        &self.resource
    }

    /// A span of the `len` bytes at `at` (from its start): every chunk they touch counts a user
    /// more, and one with no memory takes a piece of a heap now. `None` (counted, said once)
    /// where a piece cannot be had: nothing is taken. `None` too for bytes past its end (not
    /// reached: its users' ranges lie in it).
    pub(crate) fn span(self: &Arc<Self>, at: u64, len: u64) -> Option<Span> {
        if at >= self.width {
            return None;
        }
        // (an end past u64's range wraps below `at` in release, and the span then holds no
        // chunk or the wrong ones; larp-amd a5774df saturates it: counted, [`wrapped`])
        if at.checked_add(len.max(1)).is_none() {
            wrapped(self.class, "span", at, len, self.width);
        }
        let end = (at + len.max(1)).min(self.width);
        let (first, last) = ((at / self.chunk) as u32, ((end - 1) / self.chunk) as u32);
        let host = crate::host::host()?;
        let mut r = registry();
        let Registry { buffers, to_map, .. } = &mut *r;
        let entry = buffers.get_mut(&self.id)?;
        for c in first..=last {
            if let Some(k) = entry.chunks.get_mut(&c) {
                k.users += 1;
                k.idle_at = None;
                continue;
            }
            match crate::heaps::tiles(&host.device, crate::heaps::Kind::Card, self.class.pool(), self.chunk) {
                Some(tiles) => {
                    entry.chunks.insert(c, Chunk { users: 1, tiles, mapped: false, idle_at: None, idle_sub: 0 });
                    to_map.insert((self.id, c));
                    HELD[self.class as usize].fetch_add(self.chunk, Ordering::Relaxed);
                }
                None => {
                    if c > first {
                        release(&mut r, self.id, first, c - 1);
                    }
                    REFUSED[self.class as usize].fetch_add(1, Ordering::Relaxed);
                    static SAID: std::sync::Once = std::sync::Once::new();
                    SAID.call_once(|| {
                        tracing::warn!(
                            bytes = self.chunk,
                            "no heap memory for a chunk of a reserved buffer: what would use it is refused (said once, \
                             counted)"
                        );
                    });
                    return None;
                }
            }
        }
        if !r.to_map.is_empty() {
            PENDING.store(true, Ordering::Release);
        }
        Some(Span { sparse: self.clone(), first, last })
    }
}

impl Drop for Sparse {
    /// Its chunks that are not mapped give their pieces back now; those mapped are mapped to
    /// NULL at the next [`send`], and the buffer goes then. (No span of it is left: each holds
    /// it.)
    fn drop(&mut self) {
        let ended = {
            let mut r = registry();
            let Some(entry) = r.buffers.get_mut(&self.id) else { return };
            let before = entry.chunks.len() as u64;
            entry.chunks.retain(|_, k| k.mapped);
            let freed = before - entry.chunks.len() as u64;
            HELD[self.class as usize].fetch_sub(freed * self.chunk, Ordering::Relaxed);
            if entry.chunks.is_empty() {
                RESERVED[self.class as usize].fetch_sub(self.width, Ordering::Relaxed);
                BUFFERS[self.class as usize].fetch_sub(1, Ordering::Relaxed);
                r.buffers.remove(&self.id).map(|e| e.resource)
            } else {
                entry.dead = true;
                r.dead.push(self.id);
                PENDING.store(true, Ordering::Release);
                None
            }
        };
        // (a submission running now may have used it)
        if let Some(resource) = ended {
            crate::host::retire(resource);
        }
    }
}

impl Span {
    /// Its chunks: the buffer's id, the first and the last.
    pub(crate) fn chunks(&self) -> (u64, u32, u32) {
        (self.sparse.id, self.first, self.last)
    }
}

impl Drop for Span {
    fn drop(&mut self) {
        release(&mut registry(), self.sparse.id, self.first, self.last);
    }
}

/// Chunks `first` to `last` of buffer `id` count a user less (under [`SPARSE`]'s lock). One
/// left with none gives its piece back if it is not mapped (nothing on a queue maps it), else
/// stands idle from now.
fn release(r: &mut Registry, id: u64, first: u32, last: u32) {
    let Registry { buffers, to_map, idle, .. } = r;
    let Some(entry) = buffers.get_mut(&id) else { return };
    let now = crate::host::now_us();
    for c in first..=last {
        let Some(k) = entry.chunks.get_mut(&c) else { continue };
        k.users = k.users.saturating_sub(1);
        if k.users > 0 {
            continue;
        }
        if k.mapped {
            // `VIVIVI_RT_TILES=keep`: a chunk of a kept class stays mapped with no user, until
            // its buffer ends ([`kept`]); it is not put on the idle list, so never unmapped
            // while the buffer lives.
            if kept(entry.class) {
                KEPT_IDLE[entry.class as usize].fetch_add(1, Ordering::Relaxed);
                continue;
            }
            k.idle_at = Some(now);
            k.idle_sub = crate::host::started();
            idle.push_back((now, id, c));
            PENDING.store(true, Ordering::Release);
        } else {
            entry.chunks.remove(&c);
            to_map.remove(&(id, c));
            HELD[entry.class as usize].fetch_sub(entry.chunk, Ordering::Relaxed);
        }
    }
}

/// A mapping to send: tiles of `resource` from `tile`, `tiles` of them, to a heap's tiles from
/// the second of `heap`, or to NULL.
struct Op {
    resource: ID3D12Resource,
    tile: u32,
    tiles: u32,
    heap: Option<(ID3D12Heap, u32)>,
}

/// The buffers' queue operations, ahead of the lists of the submission being prepared
/// (`Host::submit`, under the submission lock): every taken chunk mapped; every chunk idle for
/// [`IDLE_US`], and every mapped chunk of a buffer that ended, mapped to NULL, its piece going
/// back once this submission has finished (and an ended buffer with it).
pub(crate) fn send(host: &crate::host::Host) {
    if check() {
        let now = crate::host::now_us();
        let last = LAST_SAID.load(Ordering::Relaxed);
        if now >= last + SAY_US && LAST_SAID.compare_exchange(last, now, Ordering::Relaxed, Ordering::Relaxed).is_ok() {
            say(&registry().buffers);
        }
    }
    if !PENDING.load(Ordering::Acquire) {
        return;
    }
    let now = crate::host::now_us();
    let (mut maps, mut unmaps) = (Vec::new(), Vec::new());
    // Whether a chunk of the pieces' buffers is among those mapped (module comment).
    let mut geometry = false;
    let mut back: Vec<crate::heaps::Tiles> = Vec::new();
    let mut ended: Vec<ID3D12Resource> = Vec::new();
    {
        let mut r = registry();
        let Registry { buffers, to_map, idle, dead, .. } = &mut *r;
        for (id, c) in std::mem::take(to_map) {
            let Some(e) = buffers.get_mut(&id) else { continue };
            let Some(k) = e.chunks.get_mut(&c) else { continue };
            if k.mapped {
                continue;
            }
            k.mapped = true;
            geometry |= e.class == Class::Geometry;
            let tiles = (e.chunk / TILE) as u32;
            maps.push(Op {
                resource: e.resource.clone(),
                tile: c * tiles,
                tiles,
                heap: Some((k.tiles.heap().clone(), (k.tiles.at() / TILE) as u32)),
            });
            MAPPED[e.class as usize].fetch_add(1, Ordering::Relaxed);
            MAPS[e.class as usize].fetch_add(1, Ordering::Relaxed);
            MAPS_ALL[e.class as usize].fetch_add(1, Ordering::Relaxed);
        }
        while let Some(&(at, id, c)) = idle.front() {
            if at + IDLE_US > now {
                break;
            }
            idle.pop_front();
            let Some(e) = buffers.get_mut(&id).filter(|e| !e.dead) else { continue };
            if !e.chunks.get(&c).is_some_and(|k| k.mapped && k.users == 0 && k.idle_at == Some(at)) {
                continue;
            }
            let Some(k) = e.chunks.remove(&c) else { continue };
            let tiles = (e.chunk / TILE) as u32;
            unmaps.push(Op { resource: e.resource.clone(), tile: c * tiles, tiles, heap: None });
            back.push(k.tiles);
            let class = e.class as usize;
            // (`VIVIVI_TILES_CHECK`: how many submissions and ms stood between its last user and
            // this unmapping)
            let subs = crate::host::started().saturating_sub(k.idle_sub);
            IDLE_SUBS_LEAST[class].fetch_min(subs, Ordering::Relaxed);
            if subs <= FEW_SUBS {
                IDLE_FEW_SUBS[class].fetch_add(1, Ordering::Relaxed);
            }
            IDLE_MS_MOST[class].fetch_max((now - at) / 1000, Ordering::Relaxed);
            MAPPED[class].fetch_sub(1, Ordering::Relaxed);
            UNMAPS[class].fetch_add(1, Ordering::Relaxed);
            UNMAPS_ALL[class].fetch_add(1, Ordering::Relaxed);
            HELD[class].fetch_sub(e.chunk, Ordering::Relaxed);
        }
        for id in std::mem::take(dead) {
            let Some(e) = buffers.remove(&id) else { continue };
            let (tiles, class) = ((e.chunk / TILE) as u32, e.class as usize);
            for (c, k) in e.chunks {
                unmaps.push(Op { resource: e.resource.clone(), tile: c * tiles, tiles, heap: None });
                back.push(k.tiles);
                MAPPED[class].fetch_sub(1, Ordering::Relaxed);
                UNMAPS[class].fetch_add(1, Ordering::Relaxed);
                UNMAPS_ALL[class].fetch_add(1, Ordering::Relaxed);
                HELD[class].fetch_sub(e.chunk, Ordering::Relaxed);
            }
            RESERVED[class].fetch_sub(e.width, Ordering::Relaxed);
            BUFFERS[class].fetch_sub(1, Ordering::Relaxed);
            ended.push(e.resource);
        }
        PENDING.store(!to_map.is_empty() || !idle.is_empty() || !dead.is_empty(), Ordering::Release);
        for class in 0..CLASSES {
            let mapped = MAPPED[class].load(Ordering::Relaxed);
            MAPPED_PEAK[class].fetch_max(mapped, Ordering::Relaxed);
        }
    }
    if !unmaps.is_empty() {
        host.tiles_send(true, |queue| update(queue, &mut unmaps));
    }
    // `VIVIVI_TILEMAP_AFTER_COPY=1` (larp-amd be97eb5, issue 698): new mappings of the
    // pieces' buffers go behind the copies sent so far too, as unmappings always do
    // ([`crate::host::Host::tiles_send`]). The copy queue writes other chunks of those buffers
    // while the graphics queue maps theirs; D3D12's debug layer calls that a race (message
    // 1047; issue 698 saw 41 before a page fault on an RX 9070 XT). The copy queue only waits
    // for mappings signalled before this, so neither waits for the other. Off by default.
    if geometry && tilemap_after_copy() {
        host.tiles_behind_copies();
    }
    if !maps.is_empty() {
        host.tiles_send(false, |queue| update(queue, &mut maps));
    }
    if geometry {
        host.geometry_tiles_sent();
    }
    // The buffers before their pieces: no buffer left maps a piece given back.
    if !back.is_empty() || !ended.is_empty() {
        crate::host::retire((ended, back));
    }
}

/// Whether new mappings of the pieces' buffers go behind the copy queue's writes ([`send`]):
/// On by default since 9 Dec (r4 boat pairs: 1% low 12.8 -> 13.3, frames over 60 ms 74 -> 53,
/// fps 31.4 -> 32.3, no picture change possible); `VIVIVI_TILEMAP_AFTER_COPY=0` turns it off.
fn tilemap_after_copy() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| !std::env::var("VIVIVI_TILEMAP_AFTER_COPY").is_ok_and(|v| matches!(v.trim(), "0" | "off" | "false")))
}

/// `ops` on `queue`: one `UpdateTileMappings` a buffer and heap (to NULL: a buffer).
fn update(queue: &ID3D12CommandQueue, ops: &mut [Op]) {
    let key = |o: &Op| (o.resource.as_raw() as usize, o.heap.as_ref().map_or(0, |h| h.0.as_raw() as usize));
    ops.sort_by_key(key);
    for group in ops.chunk_by(|a, b| key(a) == key(b)) {
        let coords: Vec<D3D12_TILED_RESOURCE_COORDINATE> =
            group.iter().map(|o| D3D12_TILED_RESOURCE_COORDINATE { X: o.tile, Y: 0, Z: 0, Subresource: 0 }).collect();
        let sizes: Vec<D3D12_TILE_REGION_SIZE> =
            group.iter().map(|o| D3D12_TILE_REGION_SIZE { NumTiles: o.tiles, UseBox: false.into(), ..Default::default() }).collect();
        let flags: Vec<D3D12_TILE_RANGE_FLAGS> = group
            .iter()
            .map(|o| if o.heap.is_some() { D3D12_TILE_RANGE_FLAG_NONE } else { D3D12_TILE_RANGE_FLAG_NULL })
            .collect();
        let offsets: Vec<u32> = group.iter().map(|o| o.heap.as_ref().map_or(0, |h| h.1)).collect();
        let counts: Vec<u32> = group.iter().map(|o| o.tiles).collect();
        let n = group.len() as u32;
        // SAFETY: our queue, a live reserved buffer and heap; arrays of `n` each; the regions lie
        // in the buffer and the heap ranges in the heap (pieces of it).
        { let _vt = crate::vramtrace::scope(crate::vramtrace::Site::TileMapping); unsafe {
            queue.UpdateTileMappings(
                &group[0].resource,
                n,
                Some(coords.as_ptr()),
                Some(sizes.as_ptr()),
                group[0].heap.as_ref().map(|h| &h.0),
                n,
                Some(flags.as_ptr()),
                Some(offsets.as_ptr()),
                Some(counts.as_ptr()),
                D3D12_TILE_MAPPING_FLAG_NONE,
            );
        } }
    }
}

/// A class's counts for the ray-tracing report.
#[cfg(feature = "diagnostics")]
pub(crate) struct Counts {
    /// The device's tiled resources tier (0: none, or not asked yet).
    pub(crate) tier: i32,
    /// Reserved buffers alive, their bytes, bytes with memory (chunks taken or mapped), chunks
    /// mapped.
    pub(crate) buffers: u64,
    pub(crate) reserved: u64,
    pub(crate) held: u64,
    pub(crate) mapped: u64,
    /// Since the start: buffers made whole in place of reserved ones, spans refused for want
    /// of heap memory.
    pub(crate) whole: u64,
    pub(crate) refused: u64,
    /// Since the last report: chunks mapped, unmapped.
    pub(crate) maps: u64,
    pub(crate) unmaps: u64,
}

/// [`Counts`] of `class` (the report takes those since the last).
#[cfg(feature = "diagnostics")]
pub(crate) fn counts(class: Class) -> Counts {
    let i = class as usize;
    let get = |a: &[AtomicU64; CLASSES]| a[i].load(Ordering::Relaxed);
    Counts {
        tier: TIER.load(Ordering::Relaxed).max(0),
        buffers: get(&BUFFERS),
        reserved: get(&RESERVED),
        held: get(&HELD),
        mapped: get(&MAPPED),
        whole: get(&WHOLE),
        refused: get(&REFUSED),
        maps: MAPS[i].swap(0, Ordering::Relaxed),
        unmaps: UNMAPS[i].swap(0, Ordering::Relaxed),
    }
}
