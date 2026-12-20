//! `VIVIVI_DSTORAGE_AHEAD=<dir>` (off unless set): requests served from the unpack-ahead store
//! (`vivivi_formats::ahead`, built offline by `vivivi-unpack build`; native/unpack-ahead.md).
//!
//! When the title opens an archive, its store files are looked up under `<dir>` by the archive's
//! path on the title's drive (`G:\levels.rpf` -> `<dir>\levels.rpf.idx` and `.dat`). An index made
//! from another size or modification time of the archive is not used; one made by another BCPack
//! decoder ([`vivivi_formats::ahead::identity`]) serves its zlib chunks only. The index is mapped
//! read-only (its pages come in as lookups touch them).
//!
//! A request from a file with a store is looked up by its source offset; a record that names the
//! same source size, decoded size and codec bits serves it: the stored bytes are read (through a
//! handle of the store's own, one per worker at a time) and decoded straight into the destination
//! (LZ4 or zstd, or a copy), with no inflate and no BCPack decode. Anything else (no record, other
//! sizes, a memory source, a read or decode that fails) goes the usual way, so the switch on never
//! changes a request's bytes. Nothing is written. `VIVIVI_DSTORAGE_AHEAD_CHECK=1` decodes each
//! served request the usual way as well and compares (counted and said; for checks, not play).
//! Counts are logged every 30 s while requests are served.

use std::collections::{HashMap, VecDeque};
use std::hash::{BuildHasherDefault, Hasher};
use std::os::windows::fs::{FileExt, MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering::{Acquire, Relaxed, Release}};
use std::sync::{Arc, Mutex, OnceLock};

use vivivi_formats::ahead::{self, Header, Record};
use vivivi_formats::bcpack::Tables;
use vivivi_gpu::mips::Destination;

use super::stats::{self, Phase, Served};
use super::{BCPACK, INVALID_DATA, MEMORY_SOURCE, Request, ZLIB};

/// An archive's store: its index, mapped, its coarse offset directory, and its data file.
pub(crate) struct Archive {
    /// Small monotonic identifier used for direct per-worker reader indexing and chunk caching.
    id: usize,
    idx: &'static [u8],
    dir: Vec<u64>,
    data: PathBuf,
    /// Alignment (in bytes, power of two >= 4096) for `FILE_FLAG_NO_BUFFERING` reads.
    align: u64,
    /// The index was made by this build's BCPack decoder.
    bcpack: bool,
}

static NEXT_ARCHIVE_ID: AtomicUsize = AtomicUsize::new(0);
static HITS: AtomicU64 = AtomicU64::new(0);
static HIT_BYTES: AtomicU64 = AtomicU64::new(0);
static CACHE_HITS: AtomicU64 = AtomicU64::new(0);
static CACHE_MISSES: AtomicU64 = AtomicU64::new(0);
static NO_RECORD: AtomicU64 = AtomicU64::new(0);
static OTHER: AtomicU64 = AtomicU64::new(0);
static FAILED: AtomicU64 = AtomicU64::new(0);
static CHECKED: AtomicU64 = AtomicU64::new(0);
static DIFFERENT: AtomicU64 = AtomicU64::new(0);
static LAST_SAID: AtomicU64 = AtomicU64::new(0);

/// The store's folder, if the switch is on.
fn dir() -> Option<&'static PathBuf> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| {
        let v = std::env::var_os("VIVIVI_DSTORAGE_AHEAD")?;
        let dir = PathBuf::from(v);
        if dir.as_os_str().is_empty() {
            return None;
        }
        tracing::info!(dir = %dir.display(), check = check(), "dstorage: requests are served from the unpack-ahead store (VIVIVI_DSTORAGE_AHEAD)");
        Some(dir)
    })
    .as_ref()
}

/// Whether `VIVIVI_DSTORAGE_AHEAD` is enabled.
pub(super) fn enabled() -> bool {
    dir().is_some()
}

/// Whether unpack-ahead `.dat` reads bypass Windows' file cache via `FILE_FLAG_NO_BUFFERING`
/// (`VIVIVI_DSTORAGE_UNBUFFERED`, default ON). Prevents 40+ GB of streaming reads from
/// thrashing the Standby List and causing kernel `CcCopyRead` / hard-fault spikes.
fn unbuffered() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = !std::env::var("VIVIVI_DSTORAGE_UNBUFFERED")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"));
        if !on {
            tracing::info!("dstorage ahead: buffered I/O forced (VIVIVI_DSTORAGE_UNBUFFERED=0)");
        }
        on
    })
}

/// Queries the volume's sector alignment for `path`, floored to 4096 bytes.
fn volume_align(path: &std::path::Path) -> u64 {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceW;
    let root = path
        .components()
        .next()
        .map(|c| {
            let mut s = c.as_os_str().to_os_string();
            s.push("\\");
            s
        });
    let Some(root) = root else { return 4096 };
    let wide: Vec<u16> = root.encode_wide().chain(std::iter::once(0)).collect();
    let (mut spc, mut bps, mut free, mut total) = (0u32, 0u32, 0u32, 0u32);
    // SAFETY: null-terminated UTF-16 root path and valid out pointers.
    let ok = unsafe { GetDiskFreeSpaceW(wide.as_ptr(), &mut spc, &mut bps, &mut free, &mut total) };
    if ok != 0 && bps.is_power_of_two() && bps >= 512 {
        u64::from(bps).max(4096)
    } else {
        4096
    }
}

fn check() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("VIVIVI_DSTORAGE_AHEAD_CHECK").is_ok_and(|v| v.trim() == "1"))
}

/// The archive's path under the game folder, as the store names it: the title's path, lower
/// case, without its drive and `.` parts (`G:\.\data\x.ttpf` -> `data\x.ttpf`).
pub(crate) fn rel_path(title_path: &str) -> Option<String> {
    let lower = title_path.to_lowercase();
    let mut parts = lower.split(['\\', '/']).filter(|p| !p.is_empty() && *p != ".").peekable();
    if parts.peek().is_some_and(|p| p.ends_with(':')) {
        parts.next();
    }
    let rel = parts.collect::<Vec<_>>().join("\\");
    (!rel.is_empty() && !rel.split('\\').any(|p| p == "..")).then_some(rel)
}

/// The store of the archive the title opened as `title_path` (`file`), if the switch is on and
/// a whole index made from this archive is there.
pub(crate) fn attach(title_path: &str, file: &std::fs::File) -> Option<Arc<Archive>> {
    let dir = dir()?;
    let rel = rel_path(title_path)?;
    static OPENED: OnceLock<Mutex<HashMap<String, Option<Arc<Archive>>>>> = OnceLock::new();
    let mut opened = OPENED.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    if let Some(known) = opened.get(&rel) {
        return known.clone();
    }
    let meta = file.metadata().ok()?;
    let archive = open(dir, &rel, meta.file_size(), meta.last_write_time());
    opened.insert(rel, archive.clone());
    archive
}

pub(super) fn open(dir: &std::path::Path, rel: &str, size: u64, time: u64) -> Option<Arc<Archive>> {
    let path = |suffix: &str| {
        let mut p = dir.join(rel).into_os_string();
        p.push(suffix);
        PathBuf::from(p)
    };
    let (idx_path, data) = (path(".idx"), path(".dat"));
    let idx_file = std::fs::File::open(&idx_path).ok()?;
    let idx = map(&idx_file)?;
    let header = Header::parse(idx)?;
    if header.archive_size != size || header.archive_time != time {
        tracing::warn!(archive = rel, "dstorage ahead: the store was made from another copy of this archive; not used");
        return None;
    }
    let bcpack = header.identity == ahead::identity();
    if !bcpack {
        tracing::warn!(archive = rel, "dstorage ahead: the store was made by another BCPack decoder; its BCPack chunks are not served");
    }
    let dir = ahead::build_dir(idx);
    let align = volume_align(&data);
    let id = NEXT_ARCHIVE_ID.fetch_add(1, Relaxed);
    tracing::debug!(
        id,
        archive = rel,
        records = (idx.len() - ahead::HEADER) / ahead::RECORD,
        dir_entries = dir.len(),
        align,
        unbuffered = unbuffered(),
        "dstorage ahead: store attached"
    );
    Some(Arc::new(Archive { id, idx, dir, data, align, bcpack }))
}

/// The whole file mapped read-only, for the rest of the process.
fn map(file: &std::fs::File) -> Option<&'static [u8]> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Memory::{CreateFileMappingW, FILE_MAP_READ, MapViewOfFile, PAGE_READONLY};
    let len = usize::try_from(file.metadata().ok()?.len()).ok()?;
    if len < ahead::HEADER {
        return None;
    }
    // SAFETY: a file we opened for reading; the view stays mapped for the process's life and the
    // store's files are not written while play runs (the builder writes `.idx.part` and renames).
    unsafe {
        let mapping = CreateFileMappingW(file.as_raw_handle(), std::ptr::null(), PAGE_READONLY, 0, 0, std::ptr::null());
        if mapping.is_null() {
            return None;
        }
        let view = MapViewOfFile(mapping, FILE_MAP_READ, 0, 0, 0);
        CloseHandle(mapping);
        if view.Value.is_null() {
            return None;
        }
        Some(std::slice::from_raw_parts(view.Value.cast::<u8>(), len))
    }
}

/// A 4 KiB-aligned reusable scratch buffer per dstorage worker for `FILE_FLAG_NO_BUFFERING` reads.
struct AlignedScratch {
    ptr: *mut u8,
    cap: usize,
    align: usize,
}

impl AlignedScratch {
    const START_CAP: usize = 4 << 20;
    const MAX_KEEP: usize = 64 << 20;

    const fn new() -> Self {
        Self { ptr: std::ptr::null_mut(), cap: 0, align: 4096 }
    }

    fn ensure(&mut self, need: usize, align: usize) -> Option<&mut [u8]> {
        let align = align.max(4096);
        debug_assert!(align.is_power_of_two());
        if self.ptr.is_null() || self.cap < need || self.align < align {
            self.release();
            let cap = need.max(Self::START_CAP).next_multiple_of(align);
            let layout = std::alloc::Layout::from_size_align(cap, align).ok()?;
            // SAFETY: non-zero `cap` and power-of-two `align`.
            let ptr = unsafe { std::alloc::alloc(layout) };
            if ptr.is_null() {
                return None;
            }
            self.ptr = ptr;
            self.cap = cap;
            self.align = align;
        }
        // SAFETY: `self.ptr` is allocated for `self.cap >= need` bytes.
        Some(unsafe { std::slice::from_raw_parts_mut(self.ptr, need) })
    }

    fn trim_if_huge(&mut self) {
        if self.cap > Self::MAX_KEEP {
            self.release();
        }
    }

    fn release(&mut self) {
        if !self.ptr.is_null() && self.cap > 0 {
            if let Ok(layout) = std::alloc::Layout::from_size_align(self.cap, self.align) {
                // SAFETY: matches allocation in `ensure`.
                unsafe { std::alloc::dealloc(self.ptr, layout) };
            }
            self.ptr = std::ptr::null_mut();
            self.cap = 0;
        }
    }
}

impl Drop for AlignedScratch {
    fn drop(&mut self) {
        self.release();
    }
}

#[derive(Default)]
struct FxHasher(u64);

impl FxHasher {
    const K: u64 = 0x517c_c1b7_2722_0a95;

    #[inline]
    fn add_to_hash(&mut self, i: u64) {
        self.0 = (self.0.rotate_left(5) ^ i).wrapping_mul(Self::K);
    }
}

impl Hasher for FxHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }

    #[inline]
    fn write(&mut self, mut bytes: &[u8]) {
        while let Some((chunk, rest)) = bytes.split_first_chunk::<8>() {
            self.add_to_hash(u64::from_ne_bytes(*chunk));
            bytes = rest;
        }
        if let Some((chunk, rest)) = bytes.split_first_chunk::<4>() {
            self.add_to_hash(u64::from(u32::from_ne_bytes(*chunk)));
            bytes = rest;
        }
        for &b in bytes {
            self.add_to_hash(u64::from(b));
        }
    }

    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.add_to_hash(u64::from(i));
    }

    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.add_to_hash(i);
    }

    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.add_to_hash(i as u64);
    }
}

type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<FxHasher>>;
type CacheKey = (usize, u64, u32);

struct CacheShard {
    entries: FastMap<CacheKey, Arc<[u8]>>,
    order: VecDeque<CacheKey>,
    bytes: usize,
    budget: usize,
}

impl CacheShard {
    fn new(budget: usize) -> Self {
        Self {
            entries: FastMap::default(),
            order: VecDeque::new(),
            bytes: 0,
            budget,
        }
    }

    fn get(&self, key: &CacheKey) -> Option<Arc<[u8]>> {
        self.entries.get(key).cloned()
    }

    fn insert(&mut self, key: CacheKey, data: Arc<[u8]>, cached_hint: &[AtomicU32]) {
        let len = data.len();
        if len == 0 || len > self.budget || self.entries.contains_key(&key) {
            return;
        }
        while self.bytes + len > self.budget {
            let Some(old_key) = self.order.pop_front() else {
                break;
            };
            if let Some(old_val) = self.entries.remove(&old_key) {
                self.bytes = self.bytes.saturating_sub(old_val.len());
                cached_hint[ChunkCache::hint_slot(old_key)].fetch_sub(1, Release);
            }
        }
        self.bytes += len;
        cached_hint[ChunkCache::hint_slot(key)].fetch_add(1, Release);
        self.entries.insert(key, data);
        self.order.push_back(key);
    }
}

/// Bounded, sharded in-memory FIFO cache of compressed `.dat` chunks
/// (`VIVIVI_DSTORAGE_AHEAD_CACHE_MB`, default 256 MiB, `0` disables) gated by
/// a 2-hit direct-mapped admission filter so one-shot streaming chunks never
/// allocate `Arc<[u8]>` or churn cache shards.
/// Eliminates repeat NTFS + NVMe IRPs on city re-streaming without touching
/// the OS Standby List.
struct ChunkCache {
    shards: [Mutex<CacheShard>; Self::SHARDS],
    /// Direct-mapped "seen once" table of `(archive_id, offset)` hashes (0 = empty).
    seen: Box<[AtomicU64]>,
    /// Lock-free direct-mapped count of live cached entries hashing to each slot.
    /// Zero guarantees no matching entry exists in any shard (zero false misses).
    cached_hint: Box<[AtomicU32]>,
}

impl ChunkCache {
    const SHARDS: usize = 16;
    const ADMISSION_SLOTS: usize = 4096;
    const HINT_SLOTS: usize = 4096;
    /// Cap cached entries at 256 KiB (strictly below mimalloc's 512 KiB OS-alloc
    /// threshold) so cache churn stays 100% inside mimalloc's warm slab allocator
    /// and never triggers Windows `VirtualAlloc`/`VirtualFree` demand-zero fault storms.
    const MAX_ENTRY: usize = 256 << 10;

    fn new(total_bytes: usize) -> Self {
        let per_shard = total_bytes / Self::SHARDS;
        Self {
            shards: std::array::from_fn(|_| Mutex::new(CacheShard::new(per_shard))),
            seen: (0..Self::ADMISSION_SLOTS)
                .map(|_| AtomicU64::new(0))
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            cached_hint: (0..Self::HINT_SLOTS)
                .map(|_| AtomicU32::new(0))
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        }
    }

    #[inline]
    fn key_hash(key: CacheKey) -> u64 {
        let mut h = key.1
            ^ (key.0 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ u64::from(key.2);
        h ^= h >> 30;
        h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 27;
        h
    }

    #[inline]
    fn hint_slot(key: CacheKey) -> usize {
        (Self::key_hash(key) as usize) & (Self::HINT_SLOTS - 1)
    }

    #[inline]
    fn admission_slot_and_tag(archive_id: usize, offset: u64) -> (usize, u64) {
        let mut h = offset ^ (archive_id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        h ^= h >> 30;
        h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 27;
        h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
        h ^= h >> 31;
        ((h as usize) & (Self::ADMISSION_SLOTS - 1), h | 1)
    }

    /// Returns `true` only on the 2nd (or subsequent) observation of `(archive_id, offset)`
    /// in this direct-mapped slot, filtering out one-shot streaming chunks.
    #[inline]
    fn admit(&self, archive_id: usize, offset: u64) -> bool {
        let (idx, tag) = Self::admission_slot_and_tag(archive_id, offset);
        self.seen[idx].swap(tag, Relaxed) == tag
    }

    #[inline]
    fn shard_index(key: CacheKey) -> usize {
        (Self::key_hash(key) as usize) & (Self::SHARDS - 1)
    }

    fn get(&self, key: CacheKey) -> Option<Arc<[u8]>> {
        if self.cached_hint[Self::hint_slot(key)].load(Acquire) == 0 {
            return None;
        }
        let idx = Self::shard_index(key);
        let shard = self.shards[idx].lock().unwrap_or_else(|e| e.into_inner());
        shard.get(&key)
    }

    fn contains(&self, key: CacheKey) -> bool {
        if self.cached_hint[Self::hint_slot(key)].load(Acquire) == 0 {
            return false;
        }
        let idx = Self::shard_index(key);
        let shard = self.shards[idx].lock().unwrap_or_else(|e| e.into_inner());
        shard.entries.contains_key(&key)
    }

    fn insert(&self, key: CacheKey, data: Arc<[u8]>) {
        let idx = Self::shard_index(key);
        let mut shard = self.shards[idx].lock().unwrap_or_else(|e| e.into_inner());
        shard.insert(key, data, &self.cached_hint);
    }
}

fn chunk_cache() -> Option<&'static ChunkCache> {
    static CACHE: OnceLock<Option<ChunkCache>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            let mb: usize = match std::env::var("VIVIVI_DSTORAGE_AHEAD_CACHE_MB") {
                Ok(v) => v.trim().parse().unwrap_or(256),
                Err(_) => 256,
            };
            if mb == 0 {
                tracing::info!("dstorage ahead: compressed chunk cache disabled (VIVIVI_DSTORAGE_AHEAD_CACHE_MB=0)");
                return None;
            }
            let bytes = mb.saturating_mul(1024 * 1024);
            tracing::info!(
                mb,
                shards = ChunkCache::SHARDS,
                "dstorage ahead: compressed chunk cache enabled (VIVIVI_DSTORAGE_AHEAD_CACHE_MB)"
            );
            Some(ChunkCache::new(bytes))
        })
        .as_ref()
}

pub(super) const COALESCE_MAX_COUNT: usize = 16;
pub(super) const COALESCE_MAX_SPAN: u64 = 512 << 10;
pub(super) const COALESCE_MAX_GAP: u64 = 64 << 10;

/// Checks whether adding `next = (at, end)` to `spans` keeps the batch within
/// [`COALESCE_MAX_COUNT`] requests, [`COALESCE_MAX_SPAN`] total `.dat` bytes,
/// and [`COALESCE_MAX_GAP`] unrequested gap bytes (exact union accounting).
/// Returns `Some((min_at, max_end))` if coalescing is allowed.
pub(super) fn can_coalesce_span(spans: &[(u64, u64)], next: (u64, u64)) -> Option<(u64, u64)> {
    if spans.is_empty() || spans.len() >= COALESCE_MAX_COUNT {
        return None;
    }
    let (n_at, n_end) = next;
    if n_end <= n_at {
        return None;
    }
    let (mut min_at, mut max_end) = spans[0];
    let mut prev_a = min_at;
    let mut cur_e = max_end;
    let mut union_bytes = 0u64;
    let mut sorted = true;
    for &(a, e) in &spans[1..] {
        min_at = min_at.min(a);
        max_end = max_end.max(e);
        if sorted && a >= prev_a {
            if a <= cur_e {
                cur_e = cur_e.max(e);
            } else {
                union_bytes += cur_e - prev_a;
                prev_a = a;
                cur_e = e;
            }
        } else {
            sorted = false;
        }
    }
    min_at = min_at.min(n_at);
    max_end = max_end.max(n_end);
    let total_span = max_end.checked_sub(min_at)?;
    if total_span > COALESCE_MAX_SPAN {
        return None;
    }
    // Monotonic fast path: avoids stack copy and sort when offsets arrive sorted.
    if sorted && n_at >= prev_a {
        if n_at <= cur_e {
            cur_e = cur_e.max(n_end);
        } else {
            union_bytes += cur_e - prev_a;
            prev_a = n_at;
            cur_e = n_end;
        }
        union_bytes += cur_e - prev_a;
        return (total_span - union_bytes <= COALESCE_MAX_GAP).then_some((min_at, max_end));
    }
    let mut all = [(0u64, 0u64); COALESCE_MAX_COUNT];
    let n = spans.len() + 1;
    all[..spans.len()].copy_from_slice(spans);
    all[spans.len()] = next;
    all[..n].sort_unstable();
    let mut union_bytes = 0u64;
    let (mut cur_a, mut cur_e) = all[0];
    for &(a, e) in &all[1..n] {
        if a <= cur_e {
            cur_e = cur_e.max(e);
        } else {
            union_bytes += cur_e - cur_a;
            cur_a = a;
            cur_e = e;
        }
    }
    union_bytes += cur_e - cur_a;
    if total_span - union_bytes > COALESCE_MAX_GAP {
        return None;
    }
    Some((min_at, max_end))
}

struct WorkerReader {
    file: std::fs::File,
    unbuffered: bool,
}

impl Archive {
    #[inline]
    pub(super) fn id(&self) -> usize {
        self.id
    }

    /// Side-effect-free record lookup (does not bump `NO_RECORD`/`OTHER` counters),
    /// used while peeking consecutive lane entries for read coalescing.
    pub(super) fn find_record(&self, request: &Request) -> Option<Record> {
        let rec = ahead::find_with_dir(self.idx, &self.dir, request.offset, false)?;
        let codec = (request.options & (ZLIB | BCPACK)) as u8;
        let same = rec.source_size == request.source_size
            && rec.decoded_size == request.destination_size
            && rec.codec == codec;
        if !same || (codec & 0x1e != 0 && !self.bcpack) {
            return None;
        }
        Some(rec)
    }

    pub(super) fn is_cached(&self, rec: &Record) -> bool {
        let key = (self.id, rec.at, rec.stored_size);
        chunk_cache().is_some_and(|c| c.contains(key))
    }

    fn lookup(&self, request: &Request) -> Option<Record> {
        let Some(rec) = ahead::find_with_dir(self.idx, &self.dir, request.offset, check()) else {
            NO_RECORD.fetch_add(1, Relaxed);
            return None;
        };
        let codec = (request.options & (ZLIB | BCPACK)) as u8;
        let same = rec.source_size == request.source_size && rec.decoded_size == request.destination_size && rec.codec == codec;
        if !same || (codec & 0x1e != 0 && !self.bcpack) {
            OTHER.fetch_add(1, Relaxed);
            return None;
        }
        Some(rec)
    }

    /// Reads `span_len` bytes starting at `span_start` into `scratch` (sector-aligned when
    /// `FILE_FLAG_NO_BUFFERING` is active) and returns the base offset of `span_start` inside `scratch`.
    fn read_span_into_scratch(&self, span_start: u64, span_len: usize, scratch: &mut AlignedScratch) -> Option<usize> {
        thread_local! {
            static LOCAL_READERS: std::cell::RefCell<Vec<Option<WorkerReader>>> =
                const { std::cell::RefCell::new(Vec::new()) };
        }
        if span_len == 0 {
            return Some(0);
        }
        let id = self.id;
        let want_unbuf = unbuffered();
        LOCAL_READERS.with_borrow_mut(|readers| {
            if readers.len() <= id {
                readers.resize_with(id + 1, || None);
            }
            let slot = &mut readers[id];
            if slot.is_none() {
                const FILE_SHARE_READ: u32 = 1;
                const FILE_FLAG_NO_BUFFERING: u32 = 0x2000_0000;
                const FILE_FLAG_RANDOM_ACCESS: u32 = 0x1000_0000;
                let opened = if want_unbuf {
                    std::fs::OpenOptions::new()
                        .read(true)
                        .share_mode(FILE_SHARE_READ)
                        .custom_flags(FILE_FLAG_NO_BUFFERING)
                        .open(&self.data)
                        .map(|file| WorkerReader { file, unbuffered: true })
                        .or_else(|_| {
                            std::fs::OpenOptions::new()
                                .read(true)
                                .share_mode(FILE_SHARE_READ)
                                .custom_flags(FILE_FLAG_RANDOM_ACCESS)
                                .open(&self.data)
                                .map(|file| WorkerReader { file, unbuffered: false })
                        })
                } else {
                    std::fs::OpenOptions::new()
                        .read(true)
                        .share_mode(FILE_SHARE_READ)
                        .custom_flags(FILE_FLAG_RANDOM_ACCESS)
                        .open(&self.data)
                        .map(|file| WorkerReader { file, unbuffered: false })
                };
                let Ok(wr) = opened else { return None };
                *slot = Some(wr);
            }
            let reader = slot.as_mut().unwrap();
            if reader.unbuffered {
                let align = self.align;
                let aligned_start = span_start & !(align - 1);
                let lead = (span_start - aligned_start) as usize;
                let need_end = lead + span_len;
                let aligned_len = need_end.next_multiple_of(align as usize);
                let buf = scratch.ensure(aligned_len, align as usize)?;
                let mut done = 0usize;
                while done < need_end {
                    match reader.file.seek_read(&mut buf[done..], aligned_start + done as u64) {
                        Ok(0) => break,
                        Ok(n) => done += n,
                        Err(_) => {
                            // Fall back to a buffered handle once if the filesystem rejects NO_BUFFERING.
                            const FILE_SHARE_READ: u32 = 1;
                            const FILE_FLAG_RANDOM_ACCESS: u32 = 0x1000_0000;
                            if let Ok(f) = std::fs::OpenOptions::new()
                                .read(true)
                                .share_mode(FILE_SHARE_READ)
                                .custom_flags(FILE_FLAG_RANDOM_ACCESS)
                                .open(&self.data)
                            {
                                reader.file = f;
                                reader.unbuffered = false;
                                break;
                            }
                            return None;
                        }
                    }
                }
                if done >= need_end {
                    return Some(lead);
                }
                if reader.unbuffered {
                    return None;
                }
            }
            let buf = scratch.ensure(span_len, 4096)?;
            let mut done = 0usize;
            while done < span_len {
                match reader.file.seek_read(&mut buf[done..], span_start + done as u64) {
                    Ok(0) | Err(_) => return None,
                    Ok(n) => done += n,
                }
            }
            Some(0)
        })
    }

    /// Reads `rec.stored_size` bytes at `rec.at` into `scratch` (sector-aligned when
    /// `FILE_FLAG_NO_BUFFERING` is active) and returns the `(start, end)` slice range inside `scratch`.
    fn read_into_scratch(&self, rec: &Record, scratch: &mut AlignedScratch) -> Option<(usize, usize)> {
        let base = self.read_span_into_scratch(rec.at, rec.stored_size as usize, scratch)?;
        Some((base, base + rec.stored_size as usize))
    }
}

impl AlignedScratch {
    #[inline]
    fn slice(&self, start: usize, end: usize) -> &[u8] {
        if start == end {
            return &[];
        }
        debug_assert!(!self.ptr.is_null() && end <= self.cap);
        // SAFETY: `start..end` lies within `[0, self.cap)` initialized by `read_into_scratch`.
        unsafe { std::slice::from_raw_parts(self.ptr.add(start), end - start) }
    }
}

thread_local! {
    /// A worker's 4 KiB-aligned reusable buffer for stored bytes.
    static STORED: std::cell::RefCell<AlignedScratch> = const { std::cell::RefCell::new(AlignedScratch::new()) };
}

/// Serves `request` from `archive` using a pre-resolved `rec` if present
/// (avoiding a second index binary search on the hot path); `None`: go the usual way.
pub(super) fn serve_with_record(
    request: &Request,
    archive: &Archive,
    pre_rec: Option<Record>,
    into: Option<&Destination>,
    bc: u8,
    tables: Option<&Tables>,
    scratch: bool,
) -> Option<Served> {
    if request.options & MEMORY_SOURCE != 0 {
        return None;
    }
    let rec = match pre_rec {
        Some(r) if !check() => r,
        _ => archive.lookup(request)?,
    };
    serve_record(request, archive, rec, into, bc, tables, scratch)
}

/// Serves `request` from `archive` if it has its chunk; `None`: go the usual way.
#[cfg(test)]
#[allow(dead_code)]
pub(super) fn serve(
    request: &Request,
    archive: &Archive,
    into: Option<&Destination>,
    bc: u8,
    tables: Option<&Tables>,
    scratch: bool,
) -> Option<Served> {
    serve_with_record(request, archive, None, into, bc, tables, scratch)
}

fn serve_record(
    request: &Request,
    archive: &Archive,
    rec: Record,
    into: Option<&Destination>,
    bc: u8,
    tables: Option<&Tables>,
    scratch: bool,
) -> Option<Served> {
    let size = request.destination_size as usize;
    let cache = chunk_cache();
    let cache_key = (archive.id, rec.at, rec.stored_size);
    let served = if let Some(cached) = cache.and_then(|c| c.get(cache_key)) {
        CACHE_HITS.fetch_add(1, Relaxed);
        if check() {
            compare(request, &rec, &cached, bc, tables, scratch);
        }
        stats::timed(Phase::Write, || {
            super::into_destination(request, into, size, |out| match ahead::decode(rec.store, &cached, out) {
                Ok(n) if n == size => Ok(n),
                _ => Err(INVALID_DATA),
            })
        })
        .is_ok()
    } else {
        if cache.is_some() {
            CACHE_MISSES.fetch_add(1, Relaxed);
        }
        STORED.with_borrow_mut(|stored_buf| {
            let Some((s, e)) = stats::timed(Phase::Read, || archive.read_into_scratch(&rec, stored_buf)) else {
                return false;
            };
            let stored = stored_buf.slice(s, e);
            if let Some(c) = cache {
                if !stored.is_empty() && stored.len() <= ChunkCache::MAX_ENTRY && c.admit(archive.id, rec.offset) {
                    c.insert(cache_key, Arc::<[u8]>::from(stored));
                }
            }
            if check() {
                compare(request, &rec, stored, bc, tables, scratch);
            }
            let ok = stats::timed(Phase::Write, || {
                super::into_destination(request, into, size, |out| match ahead::decode(rec.store, stored, out) {
                    Ok(n) if n == size => Ok(n),
                    _ => Err(INVALID_DATA),
                })
            })
            .is_ok();
            stored_buf.trim_if_huge();
            ok
        })
    };
    if !served {
        FAILED.fetch_add(1, Relaxed);
        return None;
    }
    let hits = HITS.fetch_add(1, Relaxed);
    HIT_BYTES.fetch_add(size as u64, Relaxed);
    if (hits & 4095) == 0 {
        say();
    }
    Some(Served::Stored)
}

pub(super) struct BatchItem<'a> {
    pub(super) request: &'a Request,
    pub(super) into: Option<&'a Destination>,
    pub(super) rec: Record,
}

/// Serves a coalesced batch of requests from `archive` using a single aligned `.dat`
/// read covering `[span_start, span_end)`. Items already in [`ChunkCache`] are decoded
/// directly; any item that fails to read or decode returns `None` so the worker falls
/// back to `execute` for that item alone.
pub(super) fn serve_batch(
    archive: &Archive,
    span_start: u64,
    span_end: u64,
    items: &[BatchItem<'_>],
    scratch: bool,
) -> [Option<Served>; COALESCE_MAX_COUNT] {
    debug_assert!(items.len() <= COALESCE_MAX_COUNT);
    let mut results = [None; COALESCE_MAX_COUNT];
    let mut uncached = [0usize; COALESCE_MAX_COUNT];
    let mut uncached_len = 0usize;
    let cache = chunk_cache();
    let do_check = check();
    let mut served_count = 0u64;
    let mut served_bytes = 0u64;

    for (i, item) in items.iter().enumerate() {
        let rec = &item.rec;
        let cache_key = (archive.id, rec.at, rec.stored_size);
        if let Some(cached) = cache.and_then(|c| c.get(cache_key)) {
            CACHE_HITS.fetch_add(1, Relaxed);
            let bc = ((item.request.options & BCPACK) >> 1) as u8;
            if do_check {
                let tables = if bc != 0 { super::bcpack_tables().ok() } else { None };
                compare(item.request, rec, &cached, bc, tables, scratch);
            }
            let size = item.request.destination_size as usize;
            let ok = stats::timed(Phase::Write, || {
                super::into_destination(item.request, item.into, size, |out| match ahead::decode(rec.store, &cached, out) {
                    Ok(n) if n == size => Ok(n),
                    _ => Err(INVALID_DATA),
                })
            })
            .is_ok();
            if ok {
                results[i] = Some(Served::Stored);
                served_count += 1;
                served_bytes += size as u64;
            } else {
                FAILED.fetch_add(1, Relaxed);
            }
        } else {
            if cache.is_some() {
                CACHE_MISSES.fetch_add(1, Relaxed);
            }
            uncached[uncached_len] = i;
            uncached_len += 1;
        }
    }

    let uncached = &uncached[..uncached_len];
    if !uncached.is_empty() {
        // Tighten the read window if leading/trailing items were satisfied from cache.
        let mut read_start = u64::MAX;
        let mut read_end = 0u64;
        for &i in uncached {
            let rec = &items[i].rec;
            read_start = read_start.min(rec.at);
            read_end = read_end.max(rec.at + u64::from(rec.stored_size));
        }
        let read_start = read_start.max(span_start);
        let read_end = read_end.min(span_end);
        let span_len = read_end.saturating_sub(read_start) as usize;
        STORED.with_borrow_mut(|stored_buf| {
            let Some(base) = stats::timed(Phase::Read, || archive.read_span_into_scratch(read_start, span_len, stored_buf)) else {
                for _ in uncached {
                    FAILED.fetch_add(1, Relaxed);
                }
                return;
            };
            for &i in uncached {
                let item = &items[i];
                let rec = &item.rec;
                let rel = (rec.at - read_start) as usize;
                let stored_len = rec.stored_size as usize;
                let stored = stored_buf.slice(base + rel, base + rel + stored_len);
                if let Some(c) = cache {
                    if !stored.is_empty() && stored.len() <= ChunkCache::MAX_ENTRY && c.admit(archive.id, rec.offset) {
                        c.insert((archive.id, rec.at, rec.stored_size), Arc::<[u8]>::from(stored));
                    }
                }
                let bc = ((item.request.options & BCPACK) >> 1) as u8;
                if do_check {
                    let tables = if bc != 0 { super::bcpack_tables().ok() } else { None };
                    compare(item.request, rec, stored, bc, tables, scratch);
                }
                let size = item.request.destination_size as usize;
                let ok = stats::timed(Phase::Write, || {
                    super::into_destination(item.request, item.into, size, |out| match ahead::decode(rec.store, stored, out) {
                        Ok(n) if n == size => Ok(n),
                        _ => Err(INVALID_DATA),
                    })
                })
                .is_ok();
                if ok {
                    results[i] = Some(Served::Stored);
                    served_count += 1;
                    served_bytes += size as u64;
                } else {
                    FAILED.fetch_add(1, Relaxed);
                }
            }
            stored_buf.trim_if_huge();
        });
    }

    if served_count > 0 {
        let prev = HITS.fetch_add(served_count, Relaxed);
        HIT_BYTES.fetch_add(served_bytes, Relaxed);
        if prev / 4096 != (prev + served_count) / 4096 {
            say();
        }
    }
    results
}

/// The check: the stored bytes decoded and the request decoded the usual way, compared.
fn compare(request: &Request, rec: &Record, stored: &[u8], bc: u8, tables: Option<&Tables>, scratch: bool) {
    let size = request.destination_size as usize;
    let mut from_store = vec![0u8; size];
    let mut live = vec![0u8; size];
    let a = ahead::decode(rec.store, stored, &mut from_store).ok();
    let b = super::with_unpacked_source(request, bc, scratch, |source| super::unpack(request, bc, tables, source, &mut live)).ok();
    CHECKED.fetch_add(1, Relaxed);
    if a != Some(size) || b.is_none_or(|n| live[..n] != from_store[..n]) || b != Some(size) {
        let n = DIFFERENT.fetch_add(1, Relaxed) + 1;
        if n <= 8 || n.is_power_of_two() {
            tracing::warn!(
                differences = n,
                offset = request.offset,
                options = format_args!("{:#x}", request.options),
                size,
                stored = ?a,
                live = ?b,
                "dstorage ahead: a stored chunk differs from its decode"
            );
        }
    }
}

/// The counts, at most every 30 s.
fn say() {
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    let now = START.get_or_init(std::time::Instant::now).elapsed().as_secs();
    let last = LAST_SAID.load(Relaxed);
    if now < last + 30 || LAST_SAID.compare_exchange(last, now, Relaxed, Relaxed).is_err() {
        return;
    }
    tracing::info!(
        "dstorage ahead (VIVIVI_DSTORAGE_AHEAD), in total: served {} ({:.1} MB, cache hits {} / misses {}), \
         not in the store {}, other sizes or codec {}, failed (went the usual way) {}; checked {}, different {}",
        HITS.load(Relaxed),
        HIT_BYTES.load(Relaxed) as f64 / 1e6,
        CACHE_HITS.load(Relaxed),
        CACHE_MISSES.load(Relaxed),
        NO_RECORD.load(Relaxed),
        OTHER.load(Relaxed),
        FAILED.load(Relaxed),
        CHECKED.load(Relaxed),
        DIFFERENT.load(Relaxed),
    );
}

#[cfg(test)]
mod tests {
    use super::super::{File, FILE_VTABLE, Instance, Object, execute_with, release};
    use super::*;
    use std::sync::atomic::AtomicBool;

    #[test]
    fn title_paths_name_the_store_files() {
        assert_eq!(rel_path(r"G:\levels.rpf").as_deref(), Some("levels.rpf"));
        assert_eq!(rel_path(r"G:\.\data\ttdb\maps\TTDB_maps_0_7.ttpf").as_deref(), Some(r"data\ttdb\maps\ttdb_maps_0_7.ttpf"));
        assert_eq!(rel_path(r"G:\pack\story000\story000.rpf").as_deref(), Some(r"pack\story000\story000.rpf"));
        assert_eq!(rel_path(r"G:\..\x.rpf"), None);
    }

    fn request(file: *const std::ffi::c_void, options: u64, offset: u64, source: u32, out: &mut [u8]) -> Request {
        Request {
            options,
            destination: out.as_mut_ptr().cast(),
            _page_offset: 0,
            destination_size: out.len() as u32,
            source: file,
            offset,
            source_size: source,
            intermediate_size: out.len() as u32,
            tag: 0,
            name: std::ptr::null(),
        }
    }

    fn file_object(path: &std::path::Path, archive: Option<Arc<Archive>>) -> *mut std::ffi::c_void {
        Instance::create(
            Object::new("dstorage file", &FILE_VTABLE),
            File {
                file: std::fs::File::open(path).unwrap(),
                readers: Mutex::new(Vec::new()),
                no_readers: AtomicBool::new(true),
                id: None,
                ahead: archive,
            },
        )
    }

    /// Chunks in the store are served from it (LZ4, zstd and raw records) with the bytes a
    /// decode gives; a chunk not in it, a request with other sizes and a record whose stored
    /// bytes are damaged all go the usual way and give the same bytes.
    #[test]
    fn the_store_serves_its_chunks_and_everything_else_goes_the_usual_way() {
        let dir = std::env::temp_dir().join(format!("vivivi-ahead-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let raws: Vec<Vec<u8>> = (0..5u32).map(|k| (0..70_000u32).map(|i| ((i / (3 + k)) % 199) as u8 ^ (k as u8)).collect()).collect();
        let mut archive = vec![0u8; 16];
        let mut chunks = Vec::new(); // (offset, compressed size)
        for raw in &raws {
            let mut out = vec![0u8; raw.len() + 1024];
            let (packed, rc) = zlib_rs::compress_slice(&mut out, raw, zlib_rs::DeflateConfig::new(6));
            assert!(matches!(rc, zlib_rs::ReturnCode::Ok));
            chunks.push((archive.len() as u64, packed.len() as u32));
            archive.extend_from_slice(packed);
            archive.extend_from_slice(&[0; 7]);
        }
        let path = dir.join("test.rpf");
        std::fs::write(&path, &archive).unwrap();
        let meta = std::fs::metadata(&path).unwrap();
        // The store: chunks 0-3 (LZ4, zstd, raw, and LZ4 with damaged bytes); chunk 4 left out.
        let header = Header { archive_size: meta.file_size(), archive_time: meta.last_write_time(), identity: ahead::identity() };
        let (mut idx, mut dat) = (header.to_bytes().to_vec(), Vec::new());
        for (k, store) in [ahead::LZ4, ahead::ZSTD, ahead::RAW, ahead::LZ4].into_iter().enumerate() {
            let mut bytes = ahead::encode_simple(store, &raws[k], 5);
            if k == 3 {
                bytes.iter_mut().for_each(|b| *b = !*b);
            }
            let rec = Record {
                offset: chunks[k].0,
                at: dat.len() as u64,
                source_size: chunks[k].1,
                decoded_size: raws[k].len() as u32,
                stored_size: bytes.len() as u32,
                codec: 1,
                store,
                crc: zlib_rs::crc32::crc32(0, &raws[k]),
            };
            dat.extend_from_slice(&bytes);
            idx.extend_from_slice(&rec.to_bytes());
        }
        std::fs::write(dir.join("test.rpf.idx"), &idx).unwrap();
        std::fs::write(dir.join("test.rpf.dat"), &dat).unwrap();
        let store = open(&dir, "test.rpf", header.archive_size, header.archive_time).expect("the store opens");
        assert!(open(&dir, "test.rpf", header.archive_size + 1, header.archive_time).is_none(), "another copy of the archive");
        let file = file_object(&path, Some(store));
        let hits = HITS.load(Relaxed);
        for (k, raw) in raws.iter().enumerate() {
            let mut out = vec![0xa5u8; raw.len()];
            let r = request(file.cast_const(), ZLIB, chunks[k].0, chunks[k].1, &mut out);
            let served = execute_with(&r, Some(&Destination::Title), false).expect("served");
            assert!(out == *raw, "chunk {k}: bytes differ");
            let from_store = matches!(served, Served::Stored);
            assert_eq!(from_store, k < 3, "chunk {k}: served from the store {from_store}");
        }
        assert_eq!(HITS.load(Relaxed) - hits, 3);
        // Other sizes than the record's: the usual way, same bytes.
        let mut out = vec![0u8; raws[0].len() + 100];
        let r = request(file.cast_const(), ZLIB, chunks[0].0, chunks[0].1, &mut out);
        assert!(matches!(execute_with(&r, Some(&Destination::Title), false), Ok(Served::Decoded)));
        assert!(out[..raws[0].len()] == raws[0][..]);
        release::<File>(file.cast());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The real store, if a test names it: `VIVIVI_AHEAD_TEST_GAME` (the game folder),
    /// `VIVIVI_AHEAD_TEST_STORE` (the store) and `VIVIVI_AHEAD_TEST_ARCHIVE` (`anim.rpf`): every
    /// `VIVIVI_AHEAD_TEST_EVERY`-th record (default 97) served through play's request path from the
    /// store and from the archive the usual way, compared.
    #[test]
    #[ignore = "needs the game and a built store"]
    fn the_real_store_serves_the_same_bytes_as_the_usual_way() {
        let var = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k} not set"));
        let (game, store_dir, rel) = (PathBuf::from(var("VIVIVI_AHEAD_TEST_GAME")), PathBuf::from(var("VIVIVI_AHEAD_TEST_STORE")), var("VIVIVI_AHEAD_TEST_ARCHIVE"));
        let every: usize = std::env::var("VIVIVI_AHEAD_TEST_EVERY").ok().and_then(|v| v.parse().ok()).unwrap_or(97);
        let path = game.join(&rel);
        let meta = std::fs::metadata(&path).unwrap();
        let store = open(&store_dir, &rel.to_lowercase(), meta.file_size(), meta.last_write_time()).expect("the store opens");
        let idx = store.idx;
        let with_store = file_object(&path, Some(store));
        let plain = file_object(&path, None);
        let (mut n, mut hits, mut bytes) = (0u64, 0u64, 0u64);
        let t = std::time::Instant::now();
        for rec in idx[ahead::HEADER..].chunks_exact(ahead::RECORD).step_by(every) {
            let rec = Record::parse(rec).expect("a whole record");
            let options = u64::from(rec.codec);
            let mut a = vec![0u8; rec.decoded_size as usize];
            let mut b = vec![0x5au8; rec.decoded_size as usize];
            let ra = request(with_store.cast_const(), options, rec.offset, rec.source_size, &mut a);
            let rb = request(plain.cast_const(), options, rec.offset, rec.source_size, &mut b);
            let sa = execute_with(&ra, Some(&Destination::Title), false).expect("from the store");
            let sb = execute_with(&rb, Some(&Destination::Title), false).expect("the usual way");
            assert!(matches!(sb, Served::Decoded));
            hits += u64::from(matches!(sa, Served::Stored));
            assert!(a == b, "offset {}: bytes differ", rec.offset);
            n += 1;
            bytes += a.len() as u64;
        }
        eprintln!("{rel}: {n} records, {hits} served from the store, {:.1} MB, all equal ({:.1} s)", bytes as f64 / 1e6, t.elapsed().as_secs_f64());
        assert_eq!(hits, n);
        release::<File>(with_store.cast());
        release::<File>(plain.cast());
    }

    #[test]
    fn coalesce_span_respects_count_span_and_gap() {
        // Adjacent spans coalesce and track exact bounds.
        assert_eq!(can_coalesce_span(&[(0, 4096)], (4096, 8192)), Some((0, 8192)));
        // Out-of-order span with gap == 64 KiB allowed; 64 KiB + 1 rejected.
        assert_eq!(
            can_coalesce_span(&[(100_000, 104_096)], (100_000 - COALESCE_MAX_GAP - 1024, 100_000 - COALESCE_MAX_GAP)),
            Some((100_000 - COALESCE_MAX_GAP - 1024, 104_096))
        );
        assert_eq!(
            can_coalesce_span(&[(100_000, 104_096)], (100_000 - COALESCE_MAX_GAP - 1025, 100_000 - COALESCE_MAX_GAP - 1)),
            None
        );
        // Overlapping spans contribute 0 gap bytes.
        assert_eq!(can_coalesce_span(&[(0, 8192)], (4096, 12288)), Some((0, 12288)));
        // Total span == 512 KiB allowed; 512 KiB + 1 rejected.
        let half = COALESCE_MAX_SPAN / 2;
        assert_eq!(can_coalesce_span(&[(0, half)], (half, COALESCE_MAX_SPAN)), Some((0, COALESCE_MAX_SPAN)));
        assert_eq!(can_coalesce_span(&[(0, half)], (half, COALESCE_MAX_SPAN + 1)), None);
        // Count cap: 15 -> 16 allowed; 16 -> 17 rejected.
        let fifteen: Vec<(u64, u64)> = (0..15).map(|i| (i * 1024, (i + 1) * 1024)).collect();
        assert_eq!(can_coalesce_span(&fifteen, (15 * 1024, 16 * 1024)), Some((0, 16 * 1024)));
        let sixteen: Vec<(u64, u64)> = (0..16).map(|i| (i * 1024, (i + 1) * 1024)).collect();
        assert_eq!(can_coalesce_span(&sixteen, (16 * 1024, 17 * 1024)), None);
    }

    #[test]
    fn chunk_cache_two_hit_admission_filter() {
        let cache = ChunkCache::new(1 << 20);
        // First sighting rejected; second sighting admitted; unrelated archive/offset stay rejected.
        assert!(!cache.admit(0, 0x1000));
        assert!(cache.admit(0, 0x1000));
        assert!(!cache.admit(1, 0x1000));
        assert!(!cache.admit(0, 0x2000));
        assert!(cache.admit(0, 0x2000));
        let key = (0, 0x4000, 4);
        assert!(!cache.contains(key));
        cache.insert(key, Arc::from(&b"abcd"[..]));
        assert!(cache.contains(key));
        assert_eq!(cache.get(key).as_deref(), Some(&b"abcd"[..]));
        // Eviction keeps cached_hint coherent with zero false misses.
        let small = ChunkCache::new(ChunkCache::SHARDS * 8);
        let k1 = (0, 0x1000, 8);
        let k2 = (0, 0x2000, 8);
        small.insert(k1, Arc::from(&b"01234567"[..]));
        assert!(small.contains(k1));
        assert_eq!(small.get(k1).as_deref(), Some(&b"01234567"[..]));
        let mut evicted_k1 = false;
        for i in 0..32u64 {
            let k = (0, 0x2000 + i * 0x1000, 8);
            small.insert(k, Arc::from(&b"abcdefgh"[..]));
            if ChunkCache::shard_index(k) == ChunkCache::shard_index(k1) {
                evicted_k1 = true;
                break;
            }
        }
        assert!(evicted_k1);
        assert!(!small.contains(k1));
        assert!(small.get(k1).is_none());
        let _ = k2;
    }
}
