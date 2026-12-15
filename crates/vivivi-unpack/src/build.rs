//! `build`: the unpack-ahead store (`vivivi_formats::ahead`), and `check`: the store against
//! play's decode, byte for byte.
//!
//!     vivivi-unpack build <game dir> <store dir> [--threads N] [--only <text>] [--log <file>] [--keep-free-gb G]
//!     vivivi-unpack check <game dir> <store dir> [--threads N] [--only <text>] [--every K]
//!
//! Every compressed chunk of every archive (zlib and BCPack; not encrypted entries, whose
//! requests have a memory source, nor stored chunks, read plain) is decoded with play's code
//! (`today`), its CRC-32 taken, and stored as policy "mix A": LZ4-HC for zlib chunks, zstd for
//! BCPack chunks, raw where the encoding is not smaller. Levels ([`LZ4HC_LEVEL`], [`ZSTD_LEVEL`]):
//! the `levels` probe (15 Dec) found LZ4-HC 9 within 0.4% of 12 in size at 3-6x the speed, and
//! zstd 17 as small as 19 on BCn output at 1.8x; decoding does not depend on the level. Each stored chunk is decoded again
//! with the decoder play uses (`ahead::decode`) and compared with play's bytes before it is
//! written; one that does not match is stored raw. A chunk play's decode fails is not stored
//! (play fails it as before).
//!
//! Per archive, the records go to `.idx.part` in offset order after their bytes are in `.dat`;
//! a stopped build continues an archive after its last whole record (the data cut back to it),
//! and the part is renamed `.idx` when the archive is done. The process runs at below-normal
//! priority and holds its work while a timed batch owns the machine (`.batch-owner` says
//! "timing"/"timed") or a `vivivi.exe` runs from `E:\VIVIVI-play`, looked at every 2 s (each worker before each chunk); it stops
//! before its drive would have less than `--keep-free-gb` (100) free.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use vivivi_formats::ahead::{self, Header, Record};
use vivivi_formats::bcpack::Tables;

use crate::enumerate::{self, Row};
use crate::read_at;
use crate::rpf;
use crate::today::{self, Codec};

/// Seconds between two looks at the batch owner and the play folder's processes.
const LOOK_S: u64 = 2;
const LZ4HC_LEVEL: i32 = 9;
const ZSTD_LEVEL: i32 = 17;
const BATCH_SOURCE: u64 = 128 << 20;
const BATCH_DECODED: u64 = 512 << 20;
const BATCH_CHUNKS: usize = 4096;

static PAUSED: AtomicBool = AtomicBool::new(false);
/// Seconds spent paused, as the watcher saw it.
static HELD_S: AtomicU64 = AtomicU64::new(0);
static LOG: OnceLock<Mutex<Option<File>>> = OnceLock::new();

fn log(line: &str) {
    let stamp = {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        format!("[{}]", t)
    };
    eprintln!("{stamp} {line}");
    if let Some(f) = LOG.get().and_then(|m| m.lock().ok()).as_mut().and_then(|f| f.as_mut()) {
        let _ = writeln!(f, "{stamp} {line}");
        let _ = f.flush();
    }
}

struct Options {
    threads: usize,
    only: Option<String>,
    keep_free: u64,
    every: usize,
}

fn options(rest: &[String]) -> Result<Options, String> {
    let mut o = Options { threads: 8, only: None, keep_free: 100 << 30, every: 1 };
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--threads" => o.threads = val()?.parse::<usize>().map_err(|_| "--threads")?.clamp(1, 8),
            "--only" => o.only = Some(val()?.to_lowercase()),
            "--keep-free-gb" => o.keep_free = val()?.parse::<u64>().map_err(|_| "--keep-free-gb")? << 30,
            "--every" => o.every = val()?.parse::<usize>().map_err(|_| "--every")?.max(1),
            "--log" => {
                let f = OpenOptions::new().create(true).append(true).open(val()?).map_err(|e| e.to_string())?;
                let _ = LOG.set(Mutex::new(Some(f)));
            }
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(o)
}

/// The archives under the game folder (relative path lower case, full path), with their chunks
/// the store holds: zlib or BCPack, not encrypted, in offset order.
fn archives(game: &Path, only: Option<&str>) -> Result<(rpf::Keys, Vec<(String, PathBuf)>), String> {
    let exe = std::fs::read(game.join("game_scarlett_master.exe")).map_err(|e| format!("the title's exe: {e}"))?;
    let keys = rpf::Keys::from_exe(&exe, &rpf::LAYOUT_1_0_2_1).map_err(|e| e.to_string())?;
    let mut files = Vec::new();
    enumerate::walk_dir(game, &mut files).map_err(|e| e.to_string())?;
    files.sort();
    let list = files
        .into_iter()
        .map(|p| (p.strip_prefix(game).unwrap_or(&p).to_string_lossy().to_lowercase(), p))
        .filter(|(rel, _)| only.is_none_or(|o| rel.contains(o)))
        .collect();
    Ok((keys, list))
}

fn chunks_of(path: &Path, keys: &rpf::Keys) -> Result<Vec<Row>, String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let size = file.metadata().map_err(|e| e.to_string())?.len();
    let mut rows = Vec::new();
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("ttpf")) {
        enumerate::ttpf_chunks(&file, size, &mut rows)?;
    } else {
        let mut nested = 0;
        enumerate::rpf_chunks(&file, 0, keys, &mut rows, &mut nested, 0)?;
    }
    rows.retain(|r| !r.encrypted && matches!(r.codec, Codec::Zlib | Codec::BcPack(_)));
    rows.sort_by_key(|r| r.offset);
    rows.dedup_by_key(|r| r.offset);
    Ok(rows)
}

fn codec_bits(c: Codec) -> u8 {
    match c {
        Codec::Zlib => 1,
        Codec::BcPack(bc) => bc << 1,
        Codec::ZlibBcPack(bc) => 1 | bc << 1,
        _ => 0,
    }
}

fn header_of(path: &Path) -> std::io::Result<Header> {
    let meta = std::fs::metadata(path)?;
    Ok(Header { archive_size: meta.file_size(), archive_time: meta.last_write_time(), identity: ahead::identity() })
}

fn store_paths(store: &Path, rel: &str) -> (PathBuf, PathBuf, PathBuf) {
    let base = store.join(rel);
    let with = |suffix: &str| {
        let mut s = base.clone().into_os_string();
        s.push(suffix);
        PathBuf::from(s)
    };
    (with(".idx"), with(".idx.part"), with(".dat"))
}

fn whole_idx(idx: &Path, header: &Header) -> bool {
    let mut b = [0u8; ahead::HEADER];
    File::open(idx).and_then(|f| read_at(&f, &mut b, 0)).is_ok() && Header::parse(&b).as_ref() == Some(header)
}

fn disk_free(dir: &Path) -> u64 {
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0u64;
    // SAFETY: a NUL-terminated path; out-pointers to locals.
    let ok = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut())
    };
    if ok == 0 { 0 } else { free }
}

/// Whether a `vivivi.exe` runs from `E:\VIVIVI-play` (the user playing).
fn play_running() -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
    // SAFETY: plain Win32 calls on handles we open and close here.
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return false;
        }
        let mut e: PROCESSENTRY32W = std::mem::zeroed();
        e.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut found = false;
        let mut ok = Process32FirstW(snap, &mut e);
        while ok != 0 {
            let n = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
            if String::from_utf16_lossy(&e.szExeFile[..n]).eq_ignore_ascii_case("vivivi.exe") {
                let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, e.th32ProcessID);
                if !h.is_null() {
                    let mut buf = [0u16; 1024];
                    let mut len = buf.len() as u32;
                    if QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) != 0 {
                        let path = String::from_utf16_lossy(&buf[..len as usize]).to_lowercase();
                        if path.starts_with(r"e:\vivivi-play\") {
                            found = true;
                        }
                    }
                    CloseHandle(h);
                }
            }
            ok = Process32NextW(snap, &mut e);
        }
        CloseHandle(snap);
        found
    }
}

fn batch_owner_timed() -> Option<String> {
    let owner = std::fs::read_to_string(r"C:\Users\User\victory-fork\.batch-owner").unwrap_or_default();
    let low = owner.to_ascii_lowercase();
    (low.contains("timing") || low.contains("timed")).then(|| owner.trim().to_string())
}

/// Looks every [`LOOK_S`] and sets [`PAUSED`]; every worker looks at it before each chunk, so a
/// hold takes effect within [`LOOK_S`] plus the chunks then running (at most 32 MiB decoded each: about a second).
fn start_watcher() {
    std::thread::spawn(|| {
        let mut was = false;
        loop {
            let why = batch_owner_timed().map(|o| format!("a timed batch owns the machine ({o})")).or_else(|| {
                play_running().then(|| r"vivivi.exe runs from E:\VIVIVI-play".to_string())
            });
            let now = why.is_some();
            if now != was {
                log(&match why {
                    Some(w) => format!("holding: {w}"),
                    None => "going on".into(),
                });
                was = now;
            }
            PAUSED.store(now, Relaxed);
            std::thread::sleep(Duration::from_secs(LOOK_S));
            if now {
                HELD_S.fetch_add(LOOK_S, Relaxed);
            }
        }
    });
    // The first look before any work.
    let first = batch_owner_timed().is_some() || play_running();
    PAUSED.store(first, Relaxed);
}

/// Waits while paused; the time spent waiting.
fn hold() -> Duration {
    let t = Instant::now();
    while PAUSED.load(Relaxed) {
        std::thread::sleep(Duration::from_millis(100));
    }
    t.elapsed()
}

fn set_below_normal() {
    use windows_sys::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, GetCurrentProcess, SetPriorityClass};
    // SAFETY: the process's own pseudo handle.
    unsafe { SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS) };
}

/// One chunk's result: its record (without `at`) and stored bytes; `None`: play's decode failed.
fn encode_chunk(row: &Row, source: &[u8], tables: &Tables, stats: &Counts) -> Option<(Record, Vec<u8>)> {
    let mut decoded = vec![0u8; row.decoded as usize];
    let mut stage = Vec::new();
    match today::decode(row.codec, source, &mut decoded, &mut stage, tables) {
        Ok(n) if n == decoded.len() => {}
        _ => {
            stats.failed.fetch_add(1, Relaxed);
            return None;
        }
    }
    let crc = zlib_rs::crc32::crc32(0, &decoded);
    let (mut store, mut bytes) = match row.codec {
        Codec::BcPack(_) => (ahead::ZSTD, zstd::bulk::compress(&decoded, ZSTD_LEVEL).unwrap_or_default()),
        _ => (
            ahead::LZ4,
            lz4::block::compress(&decoded, Some(lz4::block::CompressionMode::HIGHCOMPRESSION(LZ4HC_LEVEL)), false).unwrap_or_default(),
        ),
    };
    let good = !bytes.is_empty() && bytes.len() < decoded.len() && {
        let mut back = vec![0u8; decoded.len()];
        ahead::decode(store, &bytes, &mut back) == Ok(decoded.len()) && back == decoded
    };
    if !good {
        if !bytes.is_empty() && bytes.len() < decoded.len() {
            stats.unverified.fetch_add(1, Relaxed);
        }
        store = ahead::RAW;
        bytes = decoded;
    }
    let record = Record {
        offset: row.offset,
        at: 0,
        source_size: row.compressed as u32,
        decoded_size: row.decoded as u32,
        stored_size: bytes.len() as u32,
        codec: codec_bits(row.codec),
        store,
        crc,
    };
    Some((record, bytes))
}

#[derive(Default)]
struct Counts {
    failed: AtomicU64,
    unverified: AtomicU64,
}

/// Runs `f` on every index on `threads` threads, results in order.
fn parallel<T: Send, R: Send>(items: &[T], threads: usize, f: impl Fn(&T) -> R + Sync) -> Vec<R>
where
    T: Sync,
{
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<Option<R>>> = Mutex::new((0..items.len()).map(|_| None).collect());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Relaxed);
                    if i >= items.len() {
                        break;
                    }
                    hold();
                    let r = f(&items[i]);
                    out.lock().unwrap()[i] = Some(r);
                }
            });
        }
    });
    out.into_inner().unwrap().into_iter().map(|r| r.expect("every item ran")).collect()
}

struct Progress {
    total: u64,
    done: u64,
    /// Done before this run (resumed): not in the rate.
    before: u64,
    written: u64,
    started: Instant,
    last: Instant,
}

impl Progress {
    fn line(&self, what: &str) -> String {
        let held = Duration::from_secs(HELD_S.load(Relaxed));
        let active = self.started.elapsed().saturating_sub(held).as_secs_f64().max(1.0);
        let rate = (self.done - self.before) as f64 / active;
        let eta = if rate > 0.0 { (self.total.saturating_sub(self.done)) as f64 / rate } else { 0.0 };
        format!(
            "{what}: {:.1} of {:.1} GB decoded done ({:.1}%), {:.1} GB written, {:.0} MB/s decoded, ETA {:.1} h (active time; held {:.0} min)",
            self.done as f64 / 1e9,
            self.total as f64 / 1e9,
            100.0 * self.done as f64 / self.total.max(1) as f64,
            self.written as f64 / 1e9,
            rate / 1e6,
            eta / 3600.0,
            held.as_secs_f64() / 60.0
        )
    }
}

pub fn run(game: &str, store: &str, rest: &[String]) -> Result<(), String> {
    let o = options(rest)?;
    set_below_normal();
    start_watcher();
    // Not even the plan's reads while held.
    hold();
    let game = Path::new(game);
    let store = Path::new(store);
    let tables = Tables::builtin().map_err(|e| e.to_string())?;
    let (keys, list) = archives(game, o.only.as_deref())?;
    // What is left to do, for the ETA.
    let mut plan = Vec::new();
    let mut total = 0u64;
    for (rel, path) in &list {
        let header = header_of(path).map_err(|e| e.to_string())?;
        let (idx, _, _) = store_paths(store, rel);
        if whole_idx(&idx, &header) {
            continue;
        }
        let rows = chunks_of(path, &keys)?;
        if rows.is_empty() {
            continue;
        }
        total += rows.iter().map(|r| r.decoded).sum::<u64>();
        plan.push((rel.clone(), path.clone(), header, rows));
    }
    log(&format!(
        "build: {} archives to do ({} already whole), {:.1} GB decoded, {} threads, into {}",
        plan.len(),
        list.len() - plan.len(),
        total as f64 / 1e9,
        o.threads,
        store.display()
    ));
    let counts = Counts::default();
    // Holds before this point are not in the ETA's active time.
    HELD_S.store(0, Relaxed);
    let mut p = Progress { total, done: 0, before: 0, written: 0, started: Instant::now(), last: Instant::now() };
    for (n, (rel, path, header, rows)) in plan.iter().enumerate() {
        build_archive(store, rel, path, header, rows, &o, &tables, &counts, &mut p)?;
        log(&p.line(&format!("archive {} of {} done ({rel})", n + 1, plan.len())));
    }
    log(&format!(
        "build done: {:.1} GB written; chunks play's decode failed: {}; encodings that did not decode back (stored raw): {}",
        p.written as f64 / 1e9,
        counts.failed.load(Relaxed),
        counts.unverified.load(Relaxed)
    ));
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn build_archive(
    store: &Path,
    rel: &str,
    path: &Path,
    header: &Header,
    rows: &[Row],
    o: &Options,
    tables: &Tables,
    counts: &Counts,
    p: &mut Progress,
) -> Result<(), String> {
    let (idx, part, dat) = store_paths(store, rel);
    if let Some(dir) = idx.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let e = |e: std::io::Error| format!("{}: {e}", part.display());
    // Resume: the part's whole records that match the plan's chunks, in order.
    let (mut next, mut data_end) = (0usize, 0u64);
    let resumable = {
        let mut b = [0u8; ahead::HEADER];
        File::open(&part).and_then(|f| read_at(&f, &mut b, 0)).is_ok() && Header::parse(&b).as_ref() == Some(header)
    };
    let mut kept_records = 0usize;
    if resumable {
        let bytes = std::fs::read(&part).map_err(e)?;
        let dat_len = std::fs::metadata(&dat).map_or(0, |m| m.len());
        let mut last = None;
        for rec in bytes[ahead::HEADER..].chunks_exact(ahead::RECORD) {
            // Whole, in order, a chunk of the plan, its bytes right after the previous record's.
            let Some(r) = Record::parse(rec) else { break };
            let in_order = last.is_none_or(|l| r.offset > l);
            if !in_order || rows.binary_search_by_key(&r.offset, |row| row.offset).is_err() || r.at != data_end
                || r.at + u64::from(r.stored_size) > dat_len
            {
                break;
            }
            data_end = r.at + u64::from(r.stored_size);
            last = Some(r.offset);
            kept_records += 1;
        }
        // Chunks play's decode failed have no record: go on after the last record's chunk.
        next = last.map_or(0, |l| rows.partition_point(|r| r.offset <= l));
        log(&format!("{rel}: resuming after {next} of {} chunks ({:.2} GB stored)", rows.len(), data_end as f64 / 1e9));
    }
    let mut idx_file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&part).map_err(e)?;
    let dat_file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&dat).map_err(e)?;
    idx_file.set_len((ahead::HEADER + kept_records * ahead::RECORD) as u64).map_err(e)?;
    dat_file.set_len(data_end).map_err(e)?;
    if !resumable {
        use std::os::windows::fs::FileExt;
        idx_file.seek_write(&header.to_bytes(), 0).map_err(e)?;
    }
    use std::io::Seek;
    idx_file.seek(std::io::SeekFrom::End(0)).map_err(e)?;
    let mut dat_file = dat_file;
    // Appends after the data the kept records name (a resumed part: not from the start).
    dat_file.seek(std::io::SeekFrom::Start(data_end)).map_err(e)?;
    let mut idx_w = std::io::BufWriter::with_capacity(1 << 20, idx_file);
    let mut dat_w = std::io::BufWriter::with_capacity(8 << 20, dat_file);
    let source = File::open(path).map_err(|err| format!("{}: {err}", path.display()))?;
    // The chunks already done count as done for the ETA.
    let already: u64 = rows[..next].iter().map(|r| r.decoded).sum();
    p.done += already;
    p.before += already;
    let mut i = next;
    while i < rows.len() {
        let mut end = i;
        let (mut src, mut dec) = (0u64, 0u64);
        while end < rows.len() && end - i < BATCH_CHUNKS && src < BATCH_SOURCE && dec < BATCH_DECODED {
            src += rows[end].compressed;
            dec += rows[end].decoded;
            end += 1;
        }
        hold();
        let free = disk_free(store);
        if free < o.keep_free + dec {
            return Err(format!(
                "stopping: {} has {:.1} GB free, the next batch could leave less than {} GB",
                store.display(),
                free as f64 / 1e9,
                o.keep_free >> 30
            ));
        }
        let batch: Vec<(&Row, Vec<u8>)> = rows[i..end]
            .iter()
            .map(|r| {
                let mut b = vec![0u8; r.compressed as usize];
                read_at(&source, &mut b, r.offset).map(|()| (r, b))
            })
            .collect::<Result<_, _>>()
            .map_err(|err| format!("{}: {err}", path.display()))?;
        let results = parallel(&batch, o.threads, |(row, s)| encode_chunk(row, s, tables, counts));
        for (mut rec, bytes) in results.into_iter().flatten() {
            rec.at = data_end;
            dat_w.write_all(&bytes).map_err(e)?;
            data_end += bytes.len() as u64;
            p.written += bytes.len() as u64;
            idx_w.write_all(&rec.to_bytes()).map_err(e)?;
        }
        // Data before the records that name it.
        dat_w.flush().map_err(e)?;
        idx_w.flush().map_err(e)?;
        p.done += dec;
        i = end;
        if p.last.elapsed() > Duration::from_secs(60) {
            p.last = Instant::now();
            log(&p.line(&format!("{rel} {:.0}%", 100.0 * i as f64 / rows.len() as f64)));
        }
    }
    dat_w.into_inner().map_err(|err| err.to_string())?.sync_all().map_err(e)?;
    idx_w.into_inner().map_err(|err| err.to_string())?.sync_all().map_err(e)?;
    std::fs::rename(&part, &idx).map_err(e)?;
    Ok(())
}

/// `check`: every K-th record of every whole index, its stored bytes decoded the way play reads
/// them against play's decode of the archive's chunk.
pub fn check(game: &str, store: &str, rest: &[String]) -> Result<(), String> {
    let o = options(rest)?;
    set_below_normal();
    start_watcher();
    let game = Path::new(game);
    let store = Path::new(store);
    let tables = Tables::builtin().map_err(|e| e.to_string())?;
    let (keys, list) = archives(game, o.only.as_deref())?;
    let (mut total, mut bad, mut missing) = (0u64, 0u64, 0u64);
    for (rel, path) in &list {
        let header = header_of(path).map_err(|e| e.to_string())?;
        let (idx, _, dat) = store_paths(store, rel);
        if !whole_idx(&idx, &header) {
            continue;
        }
        let bytes = std::fs::read(&idx).map_err(|e| e.to_string())?;
        let rows = chunks_of(path, &keys)?;
        let source = File::open(path).map_err(|e| e.to_string())?;
        let data = File::open(&dat).map_err(|e| e.to_string())?;
        // Every chunk of the plan has a record (or play's decode fails it).
        let picks: Vec<&Row> = rows.iter().step_by(o.every).collect();
        let results = parallel(&picks, o.threads, |row| {
            let Some(rec) = ahead::find(&bytes, row.offset) else { return Some("no record") };
            if rec.source_size as u64 != row.compressed || rec.decoded_size as u64 != row.decoded || rec.codec != codec_bits(row.codec) {
                return Some("record differs from the chunk");
            }
            let mut src = vec![0u8; row.compressed as usize];
            let mut stored = vec![0u8; rec.stored_size as usize];
            if read_at(&source, &mut src, row.offset).is_err() || read_at(&data, &mut stored, rec.at).is_err() {
                return Some("read failed");
            }
            let (mut live, mut ahead_out) = (vec![0u8; row.decoded as usize], vec![0u8; row.decoded as usize]);
            let mut stage = Vec::new();
            if today::decode(row.codec, &src, &mut live, &mut stage, &tables) != Ok(live.len()) {
                return Some("play's decode failed");
            }
            if ahead::decode(rec.store, &stored, &mut ahead_out) != Ok(ahead_out.len()) {
                return Some("stored bytes do not decode");
            }
            if ahead_out != live {
                return Some("BYTES DIFFER");
            }
            if zlib_rs::crc32::crc32(0, &live) != rec.crc {
                return Some("CRC differs");
            }
            None
        });
        let mut why = std::collections::BTreeMap::new();
        for r in results.iter().flatten() {
            *why.entry(*r).or_insert(0u64) += 1;
        }
        let n_bad: u64 = why.iter().filter(|(k, _)| **k != "no record").map(|(_, v)| v).sum();
        let n_missing = why.get("no record").copied().unwrap_or(0);
        log(&format!("check {rel}: {} chunks checked, {n_bad} bad, {n_missing} without a record {why:?}", picks.len()));
        total += picks.len() as u64;
        bad += n_bad;
        missing += n_missing;
    }
    log(&format!("check done: {total} chunks, {bad} bad, {missing} without a record"));
    if bad > 0 { Err(format!("{bad} chunks differ")) } else { Ok(()) }
}
