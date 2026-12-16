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

use std::collections::HashMap;
use std::os::windows::fs::{FileExt, MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};

use vivivi_formats::ahead::{self, Header, Record};
use vivivi_formats::bcpack::Tables;
use vivivi_gpu::mips::Destination;

use super::stats::{self, Phase, Served};
use super::{BCPACK, INVALID_DATA, MEMORY_SOURCE, Request, ZLIB};

/// An archive's store: its index, mapped, and its data file.
pub(crate) struct Archive {
    idx: &'static [u8],
    data: PathBuf,
    /// The index was made by this build's BCPack decoder.
    bcpack: bool,
}

static HITS: AtomicU64 = AtomicU64::new(0);
static HIT_BYTES: AtomicU64 = AtomicU64::new(0);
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
    tracing::debug!(archive = rel, records = (idx.len() - ahead::HEADER) / ahead::RECORD, "dstorage ahead: store attached");
    Some(Arc::new(Archive { idx, data, bcpack }))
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

impl Archive {
    fn lookup(&self, request: &Request) -> Option<Record> {
        let Some(rec) = ahead::find(self.idx, request.offset) else {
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

    fn read(&self, rec: &Record, out: &mut [u8]) -> bool {
        // Per-worker thread-local open file handle cache: each dstorage worker
        // keeps its own synchronous handle per `.dat` archive with zero mutex
        // locking or cross-thread contention. (`Archive`s stay in `OPENED` for
        // the process lifetime, so `self as *const Archive as usize` is stable.)
        thread_local! {
            static LOCAL_READERS: std::cell::RefCell<HashMap<usize, std::fs::File>> =
                std::cell::RefCell::new(HashMap::new());
        }
        let key = std::ptr::from_ref(self) as usize;
        LOCAL_READERS.with_borrow_mut(|map| {
            let reader = match map.entry(key) {
                std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::hash_map::Entry::Vacant(e) => {
                    const FILE_SHARE_READ: u32 = 1;
                    let Ok(f) = std::fs::OpenOptions::new().read(true).share_mode(FILE_SHARE_READ).open(&self.data) else {
                        return false;
                    };
                    e.insert(f)
                }
            };
            let mut done = 0;
            loop {
                if done == out.len() {
                    return true;
                }
                match reader.seek_read(&mut out[done..], rec.at + done as u64) {
                    Ok(0) | Err(_) => return false,
                    Ok(n) => done += n,
                }
            }
        })
    }
}

thread_local! {
    /// A worker's buffer for stored bytes.
    static STORED: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Serves `request` from `archive` if it has its chunk; `None`: go the usual way.
pub(super) fn serve(
    request: &Request,
    archive: &Archive,
    into: Option<&Destination>,
    bc: u8,
    tables: Option<&Tables>,
    scratch: bool,
) -> Option<Served> {
    if request.options & MEMORY_SOURCE != 0 {
        return None;
    }
    let rec = archive.lookup(request)?;
    let size = request.destination_size as usize;
    // Fast path for uncompressed (RAW) chunks: read straight into the destination
    // buffer with zero intermediate `STORED` copy.
    let served = if rec.store == ahead::RAW && rec.stored_size as usize == size && !check() {
        stats::timed(Phase::Read, || {
            super::into_destination(request, into, size, |out| {
                if archive.read(&rec, out) { Ok(size) } else { Err(INVALID_DATA) }
            })
        })
        .is_ok()
    } else {
        STORED.with_borrow_mut(|stored| {
            if stored.len() < rec.stored_size as usize {
                stored.resize(rec.stored_size as usize, 0);
            }
            let stored = &mut stored[..rec.stored_size as usize];
            if !stats::timed(Phase::Read, || archive.read(&rec, stored)) {
                return false;
            }
            if check() {
                compare(request, &rec, stored, bc, tables, scratch);
            }
            stats::timed(Phase::Write, || {
                super::into_destination(request, into, size, |out| match ahead::decode(rec.store, stored, out) {
                    Ok(n) if n == size => Ok(n),
                    _ => Err(INVALID_DATA),
                })
            })
            .is_ok()
        })
    };
    if !served {
        FAILED.fetch_add(1, Relaxed);
        return None;
    }
    HITS.fetch_add(1, Relaxed);
    HIT_BYTES.fetch_add(size as u64, Relaxed);
    say();
    Some(Served::Stored)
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
        "dstorage ahead (VIVIVI_DSTORAGE_AHEAD), in total: served {} ({:.1} MB), not in the store {}, other sizes or codec {}, \
         failed (went the usual way) {}; checked {}, different {}",
        HITS.load(Relaxed),
        HIT_BYTES.load(Relaxed) as f64 / 1e6,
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
}
