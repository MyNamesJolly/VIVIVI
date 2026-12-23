//! Host buffers cut from heaps of ours, for the buffers a frame makes and
//! lets go.
//!
//! A committed buffer is an allocation of the graphics kernel's on
//! Microsoft's runtime (`crate::made`): made and freed every frame by the
//! hundred, they keep the card at paging work. A placed buffer is a piece of
//! a heap that stays: making one maps nothing, and letting it go gives its
//! piece back for the next. vkd3d-proton cuts its buffers so by itself.
//!
//! A piece is whole multiples of 64 KiB, the alignment D3D12 places a
//! buffer on; it is given back when the host destroys the buffer, by a
//! private-data object of the buffer's that the host releases then (as
//! `crate::host`'s `Gone`). The layer lets a buffer go only once the
//! submissions that name it have finished (`crate::host::retire`, a list's
//! reset), so a piece is never taken again while the card may use it.
//!
//! What a piece holds when it is taken again is what the buffer before it
//! held: a committed buffer starts zeroed, a placed one does not. So only
//! buffers whose taker writes every byte it reads later are cut here: upload
//! memory the CPU fills, read-back buffers a copy fills, ray tracing's
//! structures, scratch, decoded inputs, instance arrays and compacted sizes
//! (zeroed by their maker), and a list's indirect arguments. Host copies of
//! title memory, which are read where nothing was written, stay committed
//! (the fed graphics heap's is placed over a heap of its own, new and
//! zeroed: `Host::uav_buffer_in_heap`).
//!
//! A piece may also be taken with no buffer in it ([`Tiles`]): the memory
//! that tiles of a reserved buffer are mapped to, ray tracing's structure
//! memory and positions' pool (`crate::sparse`), whose takers write every
//! byte before it is read too.
//!
//! **Heaps go back.** A piece is taken from the fullest heap that has room
//! for it, so that pieces gather in few heaps and the others empty. A heap
//! with every piece free is released once it has stayed empty for 600 s
//! ([`hold_secs`]; at once without the hold), but for one spare of each kind kept
//! empty for the next buffers: made and let go every frame, they would
//! otherwise make and release a heap at the boundary, also while the card's
//! use is past the layer's target, where it stays on a small card. With
//! `VIVIVI_HEAP_SPARE_SECS` set (off by default), the spare too is released
//! once it has stayed empty that long ([`second`]), so a kind whose buffers
//! stopped coming holds no heap.
//! A heap's number stays its own while it lives (pieces name it); a released
//! one's number is taken by the next heap made. Releasing is safe once every
//! piece is free: a buffer's piece is given back when the host destroys the
//! buffer, and a [`Tiles`] only once no tile is mapped to it and no
//! submission may use it.
//!
//! **The lock.** `POOLS` protects the table of heaps and their free pieces.
//! The driver call that makes a heap is made with no lock held; the heap is
//! installed under the lock afterwards, its number looked for again there
//! ([`take`]). A heap is released after the lock is let go ([`put_back`]).

use std::collections::BTreeMap;
use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
use windows::core::{GUID, HRESULT, IUnknown, Interface};

/// A heap's size: 128 MiB, as before, or 64 with `VIVIVI_VRAM_LEAN=1`
/// (`crate::vramlean`, upstream larp-amd #711): at 128 a drive on an RX
/// 7700 XT left about 600 MB free in these heaps on the card, each heap kept
/// for the long-lived pieces in it (ray tracing's structures, positions'
/// pool).
fn heap_bytes() -> u64 {
    static SIZE: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *SIZE.get_or_init(|| if crate::vramlean::on() { 64 << 20 } else { 128 << 20 })
}
/// The largest buffer cut from a heap (larger ones are committed, as before).
const MOST: u64 = 32 << 20;

/// A heap's size for `kind`: [`Kind::Zeroed`]'s are smaller
/// (`VIVIVI_ZEROED_HEAP_MB`, 4 to 64, 16 by default; they exist only with
/// `VIVIVI_ZEROED_UPLOAD_HEAPS=1`). Their pieces are at most
/// [`ZEROED_MOST`] and mostly live long (the host copies of title memory), so
/// one left in a heap keeps the whole heap: the smaller the heaps, the less a
/// few such pieces hold.
fn heap_size(kind: Kind) -> u64 {
    if kind != Kind::Zeroed {
        return heap_bytes();
    }
    static SIZE: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *SIZE.get_or_init(|| {
        std::env::var("VIVIVI_ZEROED_HEAP_MB")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .filter(|mb| (4..=64).contains(mb))
            .unwrap_or(16)
            << 20
    })
}

/// How long a kind's spare heap may stay empty before it is released
/// (`VIVIVI_HEAP_SPARE_SECS`, `crate::vramlean`; unset or `0` keeps it, as
/// before; upstream's default is 5).
fn spare_secs() -> u64 {
    crate::vramlean::spare_secs()
}
/// What a buffer is placed on (`D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT`).
const STEP: u64 = 64 << 10;

/// Idle hold TTL for standing PC-memory copy slab pools: 30s on <= 24 GiB RAM
/// systems, 60s otherwise.
pub(crate) fn idle_pool_ttl() -> std::time::Duration {
    static TTL: std::sync::OnceLock<std::time::Duration> = std::sync::OnceLock::new();
    *TTL.get_or_init(|| {
        use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        let mut memory: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        memory.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        let total = if unsafe { GlobalMemoryStatusEx(&mut memory) } != 0 {
            memory.ullTotalPhys
        } else {
            0
        };
        let low_ram = (1..=(24u64 << 30)).contains(&total);
        std::time::Duration::from_secs(if low_ram { 30 } else { 60 })
    })
}

/// One take at a time makes a heap of a kind; the others short of room wait
/// for it and cut from it (`VIVIVI_HEAP_ONE_MAKER=0`: each makes a heap of
/// its own, as before). Measured on the boat's scene change, 9 Dec: loads
/// landing at once each made a 128 MiB upload heap for one 32 MiB piece, up
/// to 13 at a time, each taking up to 168 ms where one alone takes 11 to
/// 33, and the frame's own buffers waited behind them in the graphics
/// kernel's queue: a frame of 290 to 860 ms in 10 of 26 runs.
fn one_maker() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let on = !std::env::var("VIVIVI_HEAP_ONE_MAKER").is_ok_and(|v| matches!(v.trim(), "0" | "off" | "false"));
        if !on {
            tracing::info!("heaps of placed buffers: every take short of room makes a heap of its own (VIVIVI_HEAP_ONE_MAKER=0)");
        }
        on
    })
}

/// A heap left empty is released only once it has stayed empty this many
/// seconds ([`second`]): 600, or `VIVIVI_HEAP_HOLD_SECS=<n>`; `0`: released
/// at once when its kind has another empty one, as before. Measured with
/// [`one_maker`]: of 38 heaps released in a boat run, 32 were released
/// within 3 s of being made (most within 7 ms), to be made again for the
/// next load; with a hold of 5 s, none. With 5 s a streaming burst minutes
/// later still made its heaps anew: 13 heaps in 431 ms while driving (7 upload
/// heaps in 399 ms, up to 162 ms each, four at once), behind which the submit
/// thread's driver allocations waited in the graphics kernel's queue; with 600 s,
/// 1 and 3 small ones, and 30 to 70 MB more commit (12 December, drives of 420 s).
fn hold_secs() -> u64 {
    static SECS: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *SECS.get_or_init(|| {
        let secs = std::env::var("VIVIVI_HEAP_HOLD_SECS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(600);
        if secs != 600 {
            tracing::info!(secs, "heaps of placed buffers: seconds an empty heap is held before it is released (VIVIVI_HEAP_HOLD_SECS; 0: not held)");
        }
        secs
    })
}

/// `VIVIVI_HEAP_LOG=1`: a line for each heap made and each released.
fn heap_log() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VIVIVI_HEAP_LOG").is_ok_and(|v| v.trim() == "1"))
}

/// Since the last [`frame_stats`]: heaps made, of them upload heaps, heaps
/// released, of them within 3 s of being made, the most bytes those
/// released ever had taken (KiB, summed), the most takes making a heap at
/// once, takes that waited for another's heap.
static STATS: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];
/// Takes making a heap now.
static MAKERS: AtomicU64 = AtomicU64::new(0);
/// Wakes the takes waiting for a heap being made ([`one_maker`]).
static MADE_ONE: std::sync::Condvar = std::sync::Condvar::new();

/// The counts of [`STATS`] since the last call (the slow-frames row).
pub(crate) fn frame_stats() -> [u64; 7] {
    std::array::from_fn(|i| STATS[i].swap(0, Ordering::Relaxed))
}

/// The take that is making its kind's heap ([`one_maker`]): lets the next
/// make one, and wakes the waiting, when it is done however it ends.
struct Making(Option<usize>);

impl Making {
    /// With `POOLS` held: the heap is in, or will not be.
    fn done(&mut self, pool: &mut Pool) {
        if self.0.take().is_some() {
            pool.making = false;
            MADE_ONE.notify_all();
        }
    }
}

impl Drop for Making {
    fn drop(&mut self) {
        if let Some(kind) = self.0.take() {
            pools()[kind].making = false;
            MADE_ONE.notify_all();
        }
    }
}

/// Where a buffer's memory is and how it is reached.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum Kind {
    /// The card's memory; shaders may write it.
    Card = 0,
    /// Upload memory, mapped for writing.
    Upload = 1,
    /// Read-back memory.
    ReadBack = 2,
    /// System memory the CPU maps (write-back) and shaders read and write
    /// (`Host::shared_buffer`'s).
    Shared = 3,
    /// The card's memory the CPU can also write (a GPU upload heap, with
    /// resizable BAR): pieces for buffers that must start zeroed
    /// ([`zeroed_buffer`]), cleared through the heap's mapping as they are
    /// taken.
    Zeroed = 4,
    /// The card's memory, as [`Kind::Card`], for buffers that live a
    /// submission or two (ray tracing's scratch, decoded inputs and
    /// instance arrays), in heaps of their own: among the long-lived pieces
    /// (structures, the tiles of reserved buffers) they left holes, and a
    /// heap made for a burst of them kept the long-lived pieces placed in
    /// it meanwhile. Only with `VIVIVI_RT_SCRATCH_HEAPS=1`; off, they are
    /// placed with the others, as before.
    Brief = 5,
}

const KINDS: usize = 6;

impl Kind {
    /// Where its heaps lie, for `crate::hostmem`.
    fn place(self) -> crate::hostmem::Place {
        if matches!(self, Kind::Card | Kind::Zeroed | Kind::Brief) {
            crate::hostmem::Place::Card
        } else {
            crate::hostmem::Place::Pc
        }
    }

    /// The kind whose heaps it is cut from: [`Kind::Brief`] is
    /// [`Kind::Card`] unless `VIVIVI_RT_SCRATCH_HEAPS=1`.
    fn heaps(self) -> Kind {
        if self == Kind::Brief && !crate::vramlean::rt_scratch_heaps() {
            return Kind::Card;
        }
        self
    }
}

struct Heap {
    heap: ID3D12Heap,
    /// [`Kind::Zeroed`]: a buffer over the whole heap, mapped for writing,
    /// that pieces are cleared through; nothing on the card uses it.
    span: Option<(ID3D12Resource, *mut u8)>,
    /// Free pieces: offset to length, none touching another.
    free: BTreeMap<u64, u64>,
    /// Their bytes.
    free_bytes: u64,
    /// Its size ([`heap_size`]).
    size: u64,
    /// Since when every piece of it has been free.
    empty_since: Option<std::time::Instant>,
    /// When it was made, and the least of it that was ever free.
    made_at: std::time::Instant,
    least_free: u64,
}

impl Heap {
    fn empty(&self) -> bool {
        self.free_bytes == self.size
    }
}

#[derive(Default)]
struct Pool {
    /// By number; `None`: released, the number free for the next heap made.
    heaps: Vec<Option<Heap>>,
    /// Said once: no more heaps of this kind can be made.
    refused: bool,
    /// After a refusal for E_OUTOFMEMORY (larpcity #4620): when one more heap may be
    /// tried. `None`: the refusal stands (another error, or not refused).
    retry_at: Option<std::time::Instant>,
    /// That one try is under way (the heap is being made with the lock let go).
    retrying: bool,
    /// A take is making a heap of this kind ([`one_maker`]).
    making: bool,
    /// The free bytes of its heaps, and the least they were since the last
    /// [`line`]: what stayed free all that while.
    free: u64,
    low: u64,
}

impl Pool {
    fn less_free(&mut self, len: u64) {
        self.free -= len;
        self.low = self.low.min(self.free);
    }
}
// SAFETY: D3D12 heaps are free-threaded.
unsafe impl Send for Pool {}

static POOLS: Mutex<[Pool; KINDS]> = Mutex::new([const { Pool { heaps: Vec::new(), refused: false, retry_at: None, retrying: false, making: false, free: 0, low: 0 } }; KINDS]);

/// Buffers placed, buffers given back, pieces lost (a buffer that took no
/// private data), heaps released.
static COUNT: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

fn pools() -> std::sync::MutexGuard<'static, [Pool; KINDS]> {
    POOLS.lock().unwrap_or_else(|e| e.into_inner())
}

/// A piece of `len` bytes of a heap of `kind`: the heap, its number and the
/// offset. Taken from the fullest heap with a free piece that long (module
/// comment, "Heaps go back"), first fit within it; a heap is made when none
/// has room.
///
/// `POOLS` protects the table only: the heap is made with no lock held, so
/// that a creation (a driver call of 128 MiB) never holds up the buffers the
/// host gives back ([`put_back`]) or another take that finds room. The made
/// heap is then installed under the lock, in a free number looked for again
/// (one may have been released meanwhile), with its first piece cut from it.
/// A heap is in `POOLS` only once installed, so nothing cuts from it or
/// releases it before. Of takes short of room at once, one makes the heap and
/// the others wait for it and cut from it ([`one_maker`]; two waits at
/// most, then a heap of their own); a heap that empties goes by the rule for
/// empty heaps, as any other.
#[track_caller]
fn take(device: &ID3D12Device, kind: Kind, len: u64) -> Option<(ID3D12Heap, usize, u64)> {
    let (heap, number, at, _) = take_mapped(device, kind, len)?;
    Some((heap, number, at))
}

/// As [`take`], with the piece's address in the heap's mapping for a
/// [`Kind::Zeroed`] heap.
#[track_caller]
fn take_mapped(device: &ID3D12Device, kind: Kind, len: u64) -> Option<(ID3D12Heap, usize, u64, Option<*mut u8>)> {
    // Kept for the heaps made ahead of the world ([`make_ahead`]).
    if DEVICE.get().is_none() {
        let _ = DEVICE.set(device.clone());
    }
    let mut making = Making(None);
    {
        let mut pools = pools();
        // How often this take has waited for another's heap: twice at most, each wait ended by a heap
        // of any kind coming in or by 200 ms. Not a bound by time on purpose: the frame that enters
        // the world makes some 30 heaps, and waiters held to a real 400 ms made it 60 to 170 ms longer
        // (9 Dec); falling through there, they make their heaps side by side as before.
        let mut waits = 0;
        loop {
        let pool = &mut pools[kind as usize];
        let fullest = pool
            .heaps
            .iter()
            .enumerate()
            .filter_map(|(i, h)| {
                let h = h.as_ref()?;
                let (&at, &n) = h.free.iter().find(|&(_, &n)| n >= len)?;
                Some((h.free_bytes, i, at, n))
            })
            .min_by_key(|&(free, ..)| free);
        if let Some((_, i, at, n)) = fullest
            && let Some(h) = pool.heaps[i].as_mut()
        {
            h.free.remove(&at);
            if n > len {
                h.free.insert(at + len, n - len);
            }
            h.free_bytes -= len;
            h.least_free = h.least_free.min(h.free_bytes);
            h.empty_since = None;
            // SAFETY: inside the heap's mapping.
            let data = h.span.as_ref().map(|&(_, d)| unsafe { d.add(at as usize) });
            let heap = h.heap.clone();
            pool.less_free(len);
            return Some((heap, i, at, data));
        }
        if pool.refused {
            // A transient out-of-memory: one more try once its cooldown has passed.
            match pool.retry_at {
                Some(at) if std::time::Instant::now() >= at => {
                    pool.retry_at = None;
                    pool.retrying = true;
                }
                _ => return None,
            }
        }
        if !one_maker() {
            break;
        }
        if !pool.making {
            pool.making = true;
            making.0 = Some(kind as usize);
            break;
        }
        if waits == 2 {
            // Long enough: a heap of its own, as without the switch.
            break;
        }
        if waits == 0 {
            STATS[6].fetch_add(1, Ordering::Relaxed);
        }
        waits += 1;
        pools = MADE_ONE
            .wait_timeout(pools, std::time::Duration::from_millis(200))
            .map_or_else(|e| e.into_inner().0, |(guard, _)| guard);
        }
    }
    let size = heap_size(kind);
    let desc = D3D12_HEAP_DESC {
        SizeInBytes: size,
        Properties: match kind {
            Kind::Card | Kind::Brief => D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
            Kind::Upload => D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_UPLOAD, ..Default::default() },
            Kind::ReadBack => D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() },
            Kind::Shared => D3D12_HEAP_PROPERTIES {
                Type: D3D12_HEAP_TYPE_CUSTOM,
                CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_WRITE_BACK,
                MemoryPoolPreference: D3D12_MEMORY_POOL_L0,
                ..Default::default()
            },
            Kind::Zeroed => D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_GPU_UPLOAD, ..Default::default() },
        },
        Alignment: 0,
        Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
    };
    let mut heap: Option<ID3D12Heap> = None;
    // Traced up to `counted` below.
    let vt = crate::vramtrace::scope(crate::vramtrace::Site::Heap);
    let began = std::time::Instant::now();
    let makers = MAKERS.fetch_add(1, Ordering::Relaxed) + 1;
    STATS[5].fetch_max(makers, Ordering::Relaxed);
    // SAFETY: plain creation.
    let made = unsafe { device.CreateHeap(&desc, &mut heap) };
    MAKERS.fetch_sub(1, Ordering::Relaxed);
    STATS[0].fetch_add(1, Ordering::Relaxed);
    if kind == Kind::Upload {
        STATS[1].fetch_add(1, Ordering::Relaxed);
    }
    if heap_log() {
        tracing::info!(
            kind = kind as usize,
            len_kib = len >> 10,
            ms = began.elapsed().as_secs_f64() * 1e3,
            makers,
            ok = made.is_ok(),
            "heap of placed buffers made"
        );
    }
    let oom = made.as_ref().is_err_and(|e| e.code() == windows::Win32::Foundation::E_OUTOFMEMORY);
    let Some(heap) = made.ok().and(heap) else {
        let mut pools = pools();
        let pool = &mut pools[kind as usize];
        // larpcity #4620: out of memory may pass (another heap released, the budget
        // grown): its buffers are committed for a second, then one heap is tried again.
        // Any other error: committed from now on, as before.
        pool.retrying = false;
        making.done(pool);
        if oom {
            pool.retry_at = Some(std::time::Instant::now() + std::time::Duration::from_secs(1));
        }
        if !pool.refused {
            pool.refused = true;
            if oom {
                tracing::warn!(
                    kind = kind as usize,
                    "no heap for placed buffers (out of memory): buffers of this kind are committed, a heap is tried again after 1 s"
                );
            } else {
                tracing::warn!(kind = kind as usize, "no heap for placed buffers: buffers of this kind are committed from now on");
            }
        }
        return None;
    };
    {
        // Made again after an out-of-memory refusal: heaps of this kind again.
        let mut pools = pools();
        let pool = &mut pools[kind as usize];
        if pool.retrying {
            pool.retrying = false;
            pool.refused = false;
            tracing::info!(kind = kind as usize, "heaps for placed buffers are made again after an out-of-memory refusal");
        }
    }
    crate::made::at("heap of placed buffers", size);
    crate::hostmem::heap_of_pieces(kind.place(), size);
    if kind.place() == crate::hostmem::Place::Card {
        crate::vramtrace::counted(size);
    }
    drop(vt);
    crate::host::name(&heap, || "a heap of placed buffers".into());
    let span = if kind == Kind::Zeroed {
        let Some(span) = span_of(device, &heap, size) else {
            let mut pools = pools();
            let pool = &mut pools[kind as usize];
            if !pool.refused {
                pool.refused = true;
                tracing::warn!("zeroed placed buffers: a heap could not be mapped: committed from now on");
            }
            making.done(pool);
            drop(pools);
            crate::hostmem::heap_of_pieces_gone(kind.place(), size);
            return None;
        };
        Some(span)
    } else {
        None
    };
    let data = span.as_ref().map(|&(_, d)| d);
    let mut free = BTreeMap::new();
    if size > len {
        free.insert(len, size - len);
    }
    let made = Heap {
        heap: heap.clone(),
        span,
        free,
        free_bytes: size - len,
        size,
        empty_since: None,
        made_at: std::time::Instant::now(),
        least_free: size - len,
    };
    let mut pools = pools();
    let pool = &mut pools[kind as usize];
    pool.free += size - len;
    let number = match pool.heaps.iter().position(Option::is_none) {
        Some(i) => {
            pool.heaps[i] = Some(made);
            i
        }
        None => {
            pool.heaps.push(Some(made));
            pool.heaps.len() - 1
        }
    };
    making.done(pool);
    Some((heap, number, 0, data))
}

/// A buffer over the whole of `heap` (a GPU upload heap), mapped for
/// writing: what [`Kind::Zeroed`] pieces are cleared through.
fn span_of(device: &ID3D12Device, heap: &ID3D12Heap, size: u64) -> Option<(ID3D12Resource, *mut u8)> {
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: size,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    let mut made: Option<ID3D12Resource> = None;
    let mut data = std::ptr::null_mut();
    // SAFETY: a heap of ours; the buffer is only mapped, never used on the card.
    unsafe {
        device.CreatePlacedResource(heap, 0, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut made).ok()?;
        let span = made?;
        // An empty read range: the CPU only writes through it.
        span.Map(0, Some(&D3D12_RANGE { Begin: 0, End: 0 }), Some(&mut data)).ok()?;
        (!data.is_null()).then_some((span, data.cast()))
    }
}

/// Gives a placed buffer's piece back ([`put_back`]), counted.
fn give(kind: usize, heap: usize, at: u64, len: u64) {
    put_back(kind, heap, at, len);
    COUNT[1].fetch_add(1, Ordering::Relaxed);
}

/// A piece free again: joined with the free pieces beside it. A heap it
/// leaves empty is released unless it is its kind's spare (module comment,
/// "Heaps go back").
fn put_back(kind: usize, heap: usize, mut at: u64, mut len: u64) {
    // The piece's own bytes: `len` grows by the free pieces it joins.
    let given = len;
    let released = {
        let mut pools = pools();
        let pool = &mut pools[kind];
        let Some(Some(h)) = pool.heaps.get_mut(heap) else { return };
        h.free_bytes += len;
        if h.empty() {
            h.empty_since = Some(std::time::Instant::now());
        }
        if let Some((&before, &n)) = h.free.range(..at).next_back()
            && before + n == at
        {
            h.free.remove(&before);
            at = before;
            len += n;
        }
        if let Some(&n) = h.free.get(&(at + len)) {
            h.free.remove(&(at + len));
            len += n;
        }
        h.free.insert(at, len);
        pool.free += given;
        let other_empty = || pool.heaps.iter().enumerate().any(|(i, h)| i != heap && h.as_ref().is_some_and(Heap::empty));
        if hold_secs() == 0 && pool.heaps[heap].as_ref().is_some_and(Heap::empty) && other_empty() {
            let h = pool.heaps[heap].take();
            if let Some(h) = &h {
                pool.less_free(h.size);
            }
            h
        } else {
            None
        }
    };
    if let Some(h) = released {
        release(kind, h);
    }
}

/// Releases a heap taken out of its pool, with no lock held: the host's
/// release of the heap.
fn release(kind: usize, h: Heap) {
    crate::hostmem::heap_of_pieces_gone(KIND_OF[kind].place(), h.size);
    COUNT[3].fetch_add(1, Ordering::Relaxed);
    let (age, most) = (h.made_at.elapsed(), h.size - h.least_free);
    STATS[2].fetch_add(1, Ordering::Relaxed);
    if age.as_secs() < 3 {
        STATS[3].fetch_add(1, Ordering::Relaxed);
    }
    STATS[4].fetch_add(most >> 10, Ordering::Relaxed);
    if heap_log() {
        tracing::info!(kind, age_ms = age.as_millis() as u64, most_taken_kib = most >> 10, "heap of placed buffers released");
    }
    drop(h);
}

/// The device of the first take, for [`make_ahead`]'s thread.
static DEVICE: std::sync::OnceLock<ID3D12Device> = std::sync::OnceLock::new();

/// Where the heaps made ahead of the world stand ([`ahead_second`]).
static AHEAD: AtomicU32 = AtomicU32::new(AHEAD_NOT_YET);
const AHEAD_NOT_YET: u32 = 0;
/// The title is held at its menu.
const AHEAD_MENU: u32 = 1;
/// Made (or being made) and waiting for the world: no empty heap is released.
const AHEAD_HELD: u32 = 2;
const AHEAD_OVER: u32 = 3;
/// When the heaps made ahead began to be kept, and for how long at most.
static AHEAD_SINCE: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
const AHEAD_KEPT_SECS: u64 = 600;

/// `VIVIVI_HEAP_AHEAD=<zeroed>,<card>`: heaps made once the menu's hold
/// ends, before the world, of the zeroed kind and of the card's (24 and 6
/// by default; `0` or `off`: none, as before). Measured 9 Dec: the frame
/// that enters the world makes 29 to 33 heaps (a boat run: 24 zeroed, 6
/// card, 2 brief, 1 shared, 1 upload) and takes 740 to 945 ms.
fn ahead_counts() -> (usize, usize) {
    static COUNTS: std::sync::OnceLock<(usize, usize)> = std::sync::OnceLock::new();
    *COUNTS.get_or_init(|| {
        let Ok(text) = std::env::var("VIVIVI_HEAP_AHEAD") else { return (24, 6) };
        let text = text.trim().to_ascii_lowercase();
        if matches!(text.as_str(), "0" | "off" | "false") {
            return (0, 0);
        }
        let mut parts = text.split(',').map(|n| n.trim().parse::<usize>().ok());
        match (parts.next().flatten(), parts.next().flatten()) {
            (Some(zeroed), Some(card)) => (zeroed.min(64), card.min(16)),
            _ => (24, 6),
        }
    })
}

/// Once a second ([`second`]): starts the heaps made ahead when the menu's
/// hold has ended and the world is not seen yet, and ends their keeping
/// when the world is seen. Until then no empty heap is released; from then
/// the empty ones age as any heap emptied at that moment (the hold, then
/// the spare's rule), so what the world's first frames did not take goes back.
fn ahead_second() {
    let world = crate::harness::world_seen();
    match AHEAD.load(Ordering::Relaxed) {
        AHEAD_NOT_YET => {
            if world {
                AHEAD.store(AHEAD_OVER, Ordering::Relaxed);
            } else if crate::pipeline::holding_input() {
                AHEAD.store(AHEAD_MENU, Ordering::Relaxed);
            }
        }
        AHEAD_MENU => {
            let (zeroed, card) = ahead_counts();
            if world || (zeroed == 0 && card == 0) || hold_secs() == 0 {
                AHEAD.store(AHEAD_OVER, Ordering::Relaxed);
                return;
            }
            if crate::pipeline::holding_input() {
                return;
            }
            let Some(device) = DEVICE.get().cloned() else { return };
            AHEAD.store(AHEAD_HELD, Ordering::Relaxed);
            let _ = AHEAD_SINCE.set(std::time::Instant::now());
            let spawned = std::thread::Builder::new()
                .name("vivivi-heaps-ahead".into())
                .spawn(move || make_ahead(&device, zeroed, card));
            if let Err(e) = spawned {
                tracing::warn!(error = %e, "heaps of placed buffers: no thread to make some ahead of the world");
                AHEAD.store(AHEAD_OVER, Ordering::Relaxed);
            }
        }
        // (or after ten minutes at the menu: the heaps are not kept for a world that does not come)
        AHEAD_HELD if world || AHEAD_SINCE.get().is_some_and(|t| t.elapsed().as_secs() >= AHEAD_KEPT_SECS) => {
            let now = std::time::Instant::now();
            let mut pools = pools();
            for h in pools.iter_mut().flat_map(|pool| pool.heaps.iter_mut().flatten()) {
                if h.empty() {
                    h.empty_since = Some(now);
                }
            }
            AHEAD.store(AHEAD_OVER, Ordering::Relaxed);
        }
        _ => {}
    }
}

/// Makes `zeroed` heaps of the zeroed kind and `card` of the card's, empty,
/// before the world's first frames take from them: a piece the size of a
/// whole heap is taken that many times (an empty heap there already counts)
/// and all are put back. A zeroed heap is written once through its mapping,
/// so its pages are there before the takes that clear their pieces. On its
/// own thread: a creation is a driver call of up to 128 MiB.
fn make_ahead(device: &ID3D12Device, zeroed: usize, card: usize) {
    let began = std::time::Instant::now();
    let mut held: Vec<(Kind, usize, u64, u64)> = Vec::new();
    let mut got = [0usize; 2];
    for (slot, (count, kind)) in [(zeroed, Kind::Zeroed), (card, Kind::Card)].into_iter().enumerate() {
        if kind == Kind::Zeroed && !zeroed_on(device) {
            continue;
        }
        let len = heap_size(kind);
        for _ in 0..count {
            if crate::harness::world_seen() {
                break;
            }
            let Some((_heap, number, at, data)) = take_mapped(device, kind, len) else { break };
            if let Some(data) = data {
                // SAFETY: the whole heap's bytes in its mapping, ours alone until put back.
                unsafe { std::ptr::write_bytes(data, 0, len as usize) };
            }
            held.push((kind, number, at, len));
            got[slot] += 1;
        }
    }
    crate::host::drain_write_combined();
    for (kind, number, at, len) in held {
        put_back(kind as usize, number, at, len);
    }
    tracing::info!(
        zeroed = got[0],
        card = got[1],
        ms = began.elapsed().as_millis() as u64,
        "heaps of placed buffers: made ahead of the world, kept empty until it is seen (VIVIVI_HEAP_AHEAD)"
    );
}

/// Once a second: releases each kind's spare heap that has stayed empty for
/// [`spare_secs`] (module comment, "Heaps go back").
pub(crate) fn second() {
    ahead_second();
    if AHEAD.load(Ordering::Relaxed) == AHEAD_HELD {
        return;
    }
    let (secs, hold) = (spare_secs(), hold_secs());
    if secs == 0 && hold == 0 {
        return;
    }
    let mut released = Vec::new();
    {
        let mut pools = pools();
        for (kind, pool) in pools.iter_mut().enumerate() {
            // With a hold: the heap emptied last is the spare, which goes by its own rule (`secs`, never if 0);
            // the other empty ones go once they have been empty for the hold.
            let spare = if hold == 0 {
                None
            } else {
                pool.heaps
                    .iter()
                    .enumerate()
                    .filter_map(|(i, h)| Some((h.as_ref().filter(|h| h.empty())?.empty_since?, i)))
                    .max()
                    .map(|(_, i)| i)
            };
            for i in 0..pool.heaps.len() {
                let after = if Some(i) == spare || hold == 0 { secs } else { hold };
                let old = after > 0
                    && pool.heaps[i]
                        .as_ref()
                        .is_some_and(|h| h.empty() && h.empty_since.is_some_and(|t| t.elapsed().as_secs() >= after));
                if old && let Some(h) = pool.heaps[i].take() {
                    pool.less_free(h.size);
                    released.push((kind, h));
                }
            }
        }
    }
    for (kind, h) in released {
        release(kind, h);
    }
}

/// For the memory line (`crate::hostmem`, `VIVIVI_MEM_LINE`): by kind with
/// heaps, how many and their size, their free bytes, the least they were
/// since the last line, the empty heaps, the largest free piece and the
/// count of free pieces. Starts the next span of the least free.
pub(crate) fn line() -> String {
    const NAMES: [&str; KINDS] = ["card", "upload", "read-back", "shared", "zeroed", "card, brief"];
    let mb = |b: u64| b >> 20;
    let mut pools = pools();
    let mut parts = Vec::new();
    for (kind, pool) in pools.iter_mut().enumerate() {
        let heaps: Vec<&Heap> = pool.heaps.iter().flatten().collect();
        if !heaps.is_empty() {
            let empty = heaps.iter().filter(|h| h.empty()).count();
            let largest = heaps.iter().flat_map(|h| h.free.values()).max().copied().unwrap_or(0);
            let holes: usize = heaps.iter().map(|h| h.free.len()).sum();
            let full = heaps.iter().filter(|h| h.free_bytes * 4 < h.size).count();
            parts.push(format!(
                "{} {} of {} MB, free {} (at least {} all the while), {empty} empty, {full} over 3/4 taken, largest free \
                 piece {} KiB, {holes} free pieces",
                NAMES[kind],
                heaps.len(),
                mb(heap_size(KIND_OF[kind])),
                mb(pool.free),
                mb(pool.low),
                largest >> 10,
            ));
        }
        pool.low = pool.free;
    }
    parts.join("; ")
}

const KIND_OF: [Kind; KINDS] = [Kind::Card, Kind::Upload, Kind::ReadBack, Kind::Shared, Kind::Zeroed, Kind::Brief];

/// The piece a placed buffer lies in, given back when the host destroys the
/// buffer: private data of the buffer, a minimal COM object (its first
/// field the table of `IUnknown`'s three methods). Its bytes are counted in
/// `pool` (`crate::hostmem`) while it is taken.
#[repr(C)]
struct Piece {
    methods: &'static Methods,
    refs: AtomicU32,
    pool: crate::hostmem::Pool,
    kind: Kind,
    heap: usize,
    at: u64,
    len: u64,
}

#[repr(C)]
struct Methods {
    query: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
}

static METHODS: Methods = Methods { query: Piece::query, add_ref: Piece::add_ref, release: Piece::release };

/// The key of a [`Piece`] in a buffer's private data.
const KEY: GUID = GUID::from_u128(0x8f3a_2c51_6d0b_4e7a_9c14_5b2e_71d8_a6f3);

impl Piece {
    unsafe extern "system" fn query(this: *mut c_void, iid: *const GUID, out: *mut *mut c_void) -> HRESULT {
        if out.is_null() {
            return windows::Win32::Foundation::E_POINTER;
        }
        // SAFETY: the caller's pointers; `this` is a live `Piece`.
        unsafe {
            if !iid.is_null() && *iid == IUnknown::IID {
                Piece::add_ref(this);
                *out = this;
                return windows::Win32::Foundation::S_OK;
            }
            *out = std::ptr::null_mut();
        }
        windows::Win32::Foundation::E_NOINTERFACE
    }

    unsafe extern "system" fn add_ref(this: *mut c_void) -> u32 {
        // SAFETY: a live `Piece`.
        unsafe { &*this.cast::<Piece>() }.refs.fetch_add(1, Ordering::Relaxed) + 1
    }

    unsafe extern "system" fn release(this: *mut c_void) -> u32 {
        // SAFETY: a live `Piece`.
        let left = unsafe { &*this.cast::<Piece>() }.refs.fetch_sub(1, Ordering::AcqRel) - 1;
        if left == 0 {
            // SAFETY: the last reference: made by `Box::into_raw` in `buffer`.
            let piece = unsafe { Box::from_raw(this.cast::<Piece>()) };
            crate::hostmem::piece_back(piece.pool, piece.kind.place(), piece.len);
            give(piece.kind as usize, piece.heap, piece.at, piece.len);
        }
        left
    }
}

/// A buffer of `size` bytes of `kind` for `pool`, placed in a heap of ours,
/// starting in `state` with `flags`; `None` where it is too large for one
/// or no heap can be made (the caller makes a committed one, as before).
/// Its bytes are not zeroed.
#[track_caller]
pub(crate) fn buffer(
    device: &ID3D12Device,
    kind: Kind,
    pool: crate::hostmem::Pool,
    size: u64,
    state: D3D12_RESOURCE_STATES,
    flags: D3D12_RESOURCE_FLAGS,
) -> Option<ID3D12Resource> {
    let len = size.max(1).next_multiple_of(STEP);
    if len > MOST {
        return None;
    }
    let kind = kind.heaps();
    let (heap, number, at) = take(device, kind, len)?;
    place_in(device, kind, pool, size, len, heap, number, at, state, flags)
}

/// Places a buffer of `size` in the piece `at`, `len` long, of heap `number`
/// of `kind`, with its [`Piece`]; the piece is given back where it cannot be.
#[allow(clippy::too_many_arguments)]
fn place_in(
    device: &ID3D12Device,
    kind: Kind,
    pool: crate::hostmem::Pool,
    size: u64,
    len: u64,
    heap: ID3D12Heap,
    number: usize,
    at: u64,
    state: D3D12_RESOURCE_STATES,
    flags: D3D12_RESOURCE_FLAGS,
) -> Option<ID3D12Resource> {
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: size.max(1),
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        Flags: flags,
        ..Default::default()
    };
    let mut made: Option<ID3D12Resource> = None;
    // SAFETY: a heap of ours and a piece of it nothing else lies in.
    let placed = unsafe { device.CreatePlacedResource(&heap, at, &desc, state, None, &mut made) };
    let Some(buffer) = placed.as_ref().ok().and(made) else {
        give(kind as usize, number, at, len);
        static SAID: std::sync::Once = std::sync::Once::new();
        SAID.call_once(|| {
            tracing::warn!(
                error = ?placed.err(),
                size,
                kind = kind as usize,
                "a buffer could not be placed in a heap of ours: committed instead (said once)"
            );
        });
        return None;
    };
    let piece = Box::into_raw(Box::new(Piece {
        methods: &METHODS,
        refs: AtomicU32::new(1),
        pool,
        kind,
        heap: number,
        at,
        len,
    }));
    // SAFETY: a COM object of ours, its first field its method table; the
    // `IUnknown` made here owns the reference it was made with.
    let unknown = unsafe { IUnknown::from_raw(piece.cast()) };
    // SAFETY: a plain call on a live buffer; the host takes a reference of
    // its own, and releases it when it destroys the buffer.
    if unsafe { buffer.SetPrivateDataInterface(&KEY, &unknown) }.is_err() {
        // The piece is given back when `unknown` goes, right here: keep it
        // out of the heap instead, so that nothing else is placed in it
        // while this buffer lives.
        std::mem::forget(unknown);
        COUNT[2].fetch_add(1, Ordering::Relaxed);
    }
    // Counted while taken; a lost piece stays counted, as it stays taken.
    crate::hostmem::piece(pool, kind.place(), len);
    COUNT[0].fetch_add(1, Ordering::Relaxed);
    Some(buffer)
}

/// The sizes [`zeroed_buffer`] takes: on an RX 7700 XT the driver gives a
/// committed buffer of over 60 and up to 256 KiB 256 KiB of the card's
/// memory, and one up to 512 KiB 512 (`crate::vramtrace`'s test); placed,
/// it takes its size on 64 KiB. Larger ones cost their size committed.
const ZEROED_MOST: u64 = 512 << 10;

/// A buffer of `size` bytes in the card's memory for `pool`, unordered
/// access, starting in the common state and zeroed as a committed one is:
/// placed in a [`Kind::Zeroed`] heap, its piece cleared through the heap's
/// mapping before it is placed. `None` outside [`ZEROED_MOST`], where the
/// host has no GPU upload heaps or none can be made (the caller makes a
/// committed one). Its piece was a buffer's that the host destroyed, so no
/// submission uses it; a later one sees the cleared bytes
/// (`ExecuteCommandLists` orders what the CPU wrote before it).
#[track_caller]
pub(crate) fn zeroed_buffer(device: &ID3D12Device, pool: crate::hostmem::Pool, size: u64) -> Option<ID3D12Resource> {
    let len = size.max(1).next_multiple_of(STEP);
    if len > ZEROED_MOST || !zeroed_on(device) {
        return None;
    }
    let (heap, number, at, data) = take_mapped(device, Kind::Zeroed, len)?;
    let Some(data) = data else {
        give(Kind::Zeroed as usize, number, at, len);
        return None;
    };
    // SAFETY: the piece's bytes in the heap's mapping, ours alone now.
    unsafe { std::ptr::write_bytes(data, 0, len as usize) };
    // The write-combined stores drained before the buffer is handed out
    // (a plain fence does not order them).
    crate::host::drain_write_combined();
    place_in(device, Kind::Zeroed, pool, size, len, heap, number, at, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS)
}

/// Whether [`zeroed_buffer`] places: `VIVIVI_ZEROED_UPLOAD_HEAPS`
/// (`crate::vramlean`; on by default since 9 Dec, `0` turns it off) and
/// the host has GPU upload heaps.
fn zeroed_on(device: &ID3D12Device) -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        if !crate::vramlean::zeroed_upload_heaps() {
            return false;
        }
        let on = crate::host::gpu_upload_heaps_of(device);
        tracing::info!(
            on,
            "zeroed placed buffers (VIVIVI_ZEROED_UPLOAD_HEAPS): buffers of up to 512 KiB that start zeroed are placed in GPU \
             upload heaps where on (the host has GPU upload heaps, i.e. resizable BAR)"
        );
        on
    })
}

/// A piece of a heap of ours with no buffer placed in it: memory that tiles of a reserved
/// resource are mapped to (`crate::sparse`). Counted in its pool (`crate::hostmem`) while it is
/// held, and given back when it is dropped: its holder drops it only once no tile is mapped to
/// it and no submission that may use it is running, so a piece is never another buffer's while
/// the card may reach it through a mapping.
/// A piece that was one buffer's is another's only in a later submission: D3D12 needs no
/// aliasing barrier there ("the synchronization definition of ExecuteCommandLists is equivalent
/// to an aliasing barrier", `CreatePlacedResource`), and a buffer needs no initialization.
pub(crate) struct Tiles {
    heap: ID3D12Heap,
    number: usize,
    at: u64,
    len: u64,
    kind: Kind,
    pool: crate::hostmem::Pool,
}

// SAFETY: D3D12 heaps are free-threaded.
unsafe impl Send for Tiles {}
// SAFETY: as above.
unsafe impl Sync for Tiles {}

impl Tiles {
    /// The heap it lies in.
    pub(crate) fn heap(&self) -> &ID3D12Heap {
        &self.heap
    }

    /// Its offset in the heap, in bytes (on 64 KiB, a tile's size).
    pub(crate) fn at(&self) -> u64 {
        self.at
    }
}

impl Drop for Tiles {
    fn drop(&mut self) {
        crate::hostmem::piece_back(self.pool, self.kind.place(), self.len);
        put_back(self.kind as usize, self.number, self.at, self.len);
    }
}

/// A piece of `len` bytes (whole 64 KiB tiles, at most the largest piece a buffer is cut from)
/// of a heap of `kind` for `pool`, with no buffer in it; `None` where it is larger or no heap
/// has room and none can be made.
pub(crate) fn tiles(device: &ID3D12Device, kind: Kind, pool: crate::hostmem::Pool, len: u64) -> Option<Tiles> {
    if len == 0 || !len.is_multiple_of(STEP) || len > MOST {
        return None;
    }
    let (heap, number, at) = take(device, kind, len)?;
    crate::hostmem::piece(pool, kind.place(), len);
    Some(Tiles { heap, number, at, len, kind, pool })
}

/// For the line of `crate::made`: buffers placed and given back since the
/// start, pieces lost, heaps held, heaps released since the start.
pub(crate) fn counts() -> [u64; 5] {
    let heaps = pools().iter().map(|p| p.heaps.iter().flatten().count() as u64).sum();
    [
        COUNT[0].load(Ordering::Relaxed),
        COUNT[1].load(Ordering::Relaxed),
        COUNT[2].load(Ordering::Relaxed),
        heaps,
        COUNT[3].load(Ordering::Relaxed),
    ]
}
