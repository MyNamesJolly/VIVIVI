//! The made index: the title pipelines (by key, `make::key_of`) whose host
//! pipeline has its entry on disk (`super::blobs`), kept beside the entries
//! for one build, one set of translation settings and one host
//! ([`fingerprint`]).
//!
//! At a start after the first the hold made every listed graphics pipeline
//! only to find its entry on disk and pass it over (`blobs::unless_on_disk`):
//! 97,800 times in one run, each a translation fetched from the shader cache,
//! a root signature made, the code copied and hashed, and a file looked at,
//! for nothing kept. The entry's name follows from the translations, the root
//! signature and the state, which follow from the title's key and what the
//! fingerprint holds; so a key in the index stands for an entry on disk, and
//! `make::listed` leaves its pipeline as one passed over already: not made at
//! the menu, made from its entry at its first draw, as one passed over is.
//!
//! The file, `made-index-<16 hex digits of the fingerprint>.bin` in the
//! entries' folder: [`TAG`], the fingerprint's length (u32) and text, then 16
//! bytes for each key, appended as entries are written ([`flush`]). A torn last
//! key is passed over. The last [`KEPT_FILES`] of them are kept (a switch set
//! and unset again finds its own). Emptying the entries' folder empties it.
//!
//! `VIVIVI_PIPELINE_INDEX=0` (or `off`): no index is read or written, every
//! listed pipeline is made at the menu, as before.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use super::Shader;

const TAG: &[u8; 8] = b"VICIDX01";
/// Index files kept in the entries' folder, the newest.
const KEPT_FILES: usize = 8;

/// `VIVIVI_PIPELINE_INDEX` (default on; `0` or `off`).
pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| switch("VIVIVI_PIPELINE_INDEX"))
}

/// `VIVIVI_PIPELINE_INDEX_PREFETCH` (default on; `0` or `off`): the
/// translations of the pipelines the index left out at the menu are fetched
/// after the hold ([`start_prefetch`]).
fn prefetch_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| switch("VIVIVI_PIPELINE_INDEX_PREFETCH"))
}

fn switch(name: &str) -> bool {
    parse_switch(std::env::var(name).ok().as_deref())
}

fn parse_switch(value: Option<&str>) -> bool {
    !value.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"))
}

/// What the entries' names follow from beside the title's key, as text: this
/// executable (its name, size and time), the translation settings
/// (`shader_cache::host_signature`), the shader replacements, the learned list
/// and stale marks in the shader cache's folder, the host (`blobs::host_fingerprint`)
/// and every `VIVIVI_` switch set (but the log's). `None` where the host is not known.
fn fingerprint() -> Option<String> {
    use std::fmt::Write;
    let mut text = String::from("pipe-index-v1\n");
    let exe = std::env::current_exe().ok()?;
    let _ = writeln!(text, "exe {}", exe.file_name()?.to_string_lossy().to_lowercase());
    // The settings read the host's limits, probed first (as the cache's key does).
    crate::descriptor::host::probe_view_limit();
    let _ = writeln!(text, "translation {}", crate::shader_cache::host_signature());
    let _ = writeln!(text, "replacements {}", crate::shader_replace::digest());
    // The shader cache's folder is `shaders` beside `pipelines` (`d3d12x::use_shader_cache`).
    let shaders = super::blobs::dir()?.with_file_name("shaders");
    let learned = std::fs::read(shaders.join("no-live-quads-learned.txt")).unwrap_or_default();
    let _ = writeln!(text, "learned {}", &blake3::hash(&learned).to_hex()[..32]);
    let mut stale: Vec<String> = std::fs::read_dir(&shaders)
        .map(|dir| {
            dir.flatten()
                .filter_map(|e| e.file_name().to_str().map(str::to_owned))
                .filter(|n| n.starts_with("stale-translations-"))
                .collect()
        })
        .unwrap_or_default();
    stale.sort();
    let _ = writeln!(text, "stale {}", stale.join(","));
    let host = match super::blobs::host_fingerprint() {
        Some(host) => host.to_owned(),
        None if crate::host::on_wine() => "wine (the entries' folder is the host's)".to_owned(),
        None => return None,
    };
    let _ = writeln!(text, "host {host}");
    let mut switches: Vec<(String, String)> = std::env::vars_os()
        .filter_map(|(k, v)| Some((k.into_string().ok()?.to_ascii_uppercase(), v.to_string_lossy().into_owned())))
        .filter(|(k, _)| counted_switch(k))
        .collect();
    switches.sort();
    for (k, v) in switches {
        let _ = writeln!(text, "{k}={v}");
    }
    Some(text)
}

/// Whether the switch `name` (upper case) goes into the [`fingerprint`]:
/// every `VIVIVI_` switch except those that only affect runtime scheduling,
/// streaming, storage, telemetry, windowing, or run-specific paths (none of
/// which alter pipeline blob keys or shader translations).
fn counted_switch(name: &str) -> bool {
    const RUN_ONLY: [&str; 61] = [
        "LOG", "DIR", "CSV", "RECT", "CAPTURE", "INPUT", "OUT", "FILE", "PATH", "SAVE", "DUMP",
        "PHASE_", "MODEL_", "MIP_", "MIPS_", "DSTORAGE_", "FLOOR_", "STREAM_", "SAMPLE",
        "TICK_GAPS", "DISPLAY_GAPS", "QUAD_LATER", "PAGER_", "HEAP_HOLD", "PACE_",
        "SLOW_FRAMES", "FRAME_RATE", "CARD_TIMES", "FEED_", "GLOBAL_TABLE", "TRANSIENT_",
        "KEEP_ONCE", "KEEP_STREAMED_RAM", "RENDER_PRIORITY", "TEX_", "PIECES_", "LOCK_", "SUBRENDER",
        "RECORD_PRIORITY", "XMA_", "APU_", "OPUS", "DISCORD", "CORES",
        "COPIES_FIRST", "COPY_SIGNAL_EARLY", "RT_SCRATCH", "RT_MARKS", "RT_CACHE", "FED_GPU_UPLOAD",
        "MEMO_SLOTS", "CARRY_MOVED", "TABLE_CACHE", "ONE_QUEUE", "ASYNC_",
        "CONTROLS", "DISPLAY_MODE", "NO_ADVISOR", "NO_MODS", "RESOLUTION", "UPSCALER",
    ];
    name.strip_prefix("VIVIVI_").is_some_and(|rest| !RUN_ONLY.iter().any(|w| rest.contains(w)))
}

/// A key's 16 bytes (`make::key_of`: 32 hex digits).
fn key_bytes(key: &str) -> Option<[u8; 16]> {
    if key.len() != 32 {
        return None;
    }
    let mut out = [0u8; 16];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(key.get(2 * i..2 * i + 2)?, 16).ok()?;
    }
    Some(out)
}

/// The file's head for `fingerprint`.
fn head(fingerprint: &str) -> Vec<u8> {
    let mut head = TAG.to_vec();
    head.extend_from_slice(&(fingerprint.len() as u32).to_le_bytes());
    head.extend_from_slice(fingerprint.as_bytes());
    head
}

/// The keys of a file's `bytes`, if its head is `head`; a torn last key is
/// passed over.
fn parse(bytes: &[u8], head: &[u8]) -> Option<HashSet<[u8; 16]>> {
    let keys = bytes.strip_prefix(head)?;
    Some(keys.chunks_exact(16).map(|c| c.try_into().unwrap_or_default()).collect())
}

struct Loaded {
    path: PathBuf,
    head: Vec<u8>,
    keys: HashSet<[u8; 16]>,
}

/// The index for this run, read once (`None`: off, no entries' folder, or
/// the host not known).
fn loaded() -> Option<&'static Loaded> {
    static LOADED: OnceLock<Option<Loaded>> = OnceLock::new();
    LOADED
        .get_or_init(|| {
            if !on() {
                tracing::info!("pipelines: no made index, every listed pipeline is made at the menu (VIVIVI_PIPELINE_INDEX=0)");
                return None;
            }
            let dir = super::blobs::entries_dir()?;
            let Some(fingerprint) = fingerprint() else {
                tracing::info!("pipelines: no made index, the host is not known (VIVIVI_PIPELINE_INDEX)");
                return None;
            };
            let name = blake3::hash(fingerprint.as_bytes()).to_hex()[..16].to_owned();
            let path = dir.join(format!("made-index-{name}.bin"));
            let head = head(&fingerprint);
            let keys = match std::fs::read(&path) {
                Ok(bytes) => parse(&bytes, &head).unwrap_or_else(|| {
                    tracing::warn!(path = %path.display(), "pipelines: the made index is of another fingerprint or damaged, begun again");
                    let _ = std::fs::remove_file(&path);
                    HashSet::new()
                }),
                Err(_) => HashSet::new(),
            };
            prune(&dir, &path);
            tracing::info!(
                keys = keys.len(),
                file = %path.file_name().unwrap_or_default().to_string_lossy(),
                "pipelines: the made index (title pipelines with their entry on disk for this build, settings and \
                 host; VIVIVI_PIPELINE_INDEX)"
            );
            tracing::debug!(fingerprint = %fingerprint.replace('\n', "; "), "pipelines: the made index's fingerprint");
            Some(Loaded { path, head, keys })
        })
        .as_ref()
}

/// Removes the index files of `dir` but `current` and the newest others, to
/// [`KEPT_FILES`] in all.
fn prune(dir: &Path, current: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut others: Vec<(std::time::SystemTime, PathBuf)> = entries
        .flatten()
        .filter(|e| e.file_name().to_str().is_some_and(|n| n.starts_with("made-index-") && n.ends_with(".bin")))
        .map(|e| e.path())
        .filter(|p| p != current)
        .filter_map(|p| Some((std::fs::metadata(&p).ok()?.modified().ok()?, p)))
        .collect();
    others.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, path) in others.into_iter().skip(KEPT_FILES - 1) {
        let _ = std::fs::remove_file(path);
    }
}

/// The keys known to have their entry on disk, for `make::listed` to leave
/// their pipelines to their first draw; `None` with the index off or empty,
/// or with the entries on disk not taken as made (`blobs::host_trusted`).
pub(crate) fn known() -> Option<&'static HashSet<[u8; 16]>> {
    let loaded = loaded()?;
    (!loaded.keys.is_empty() && super::blobs::host_trusted()).then_some(&loaded.keys)
}

/// Whether `keys` ([`known`]) holds `key`.
pub(crate) fn holds(keys: &HashSet<[u8; 16]>, key: &str) -> bool {
    key_bytes(key).is_some_and(|k| keys.contains(&k))
}

/// The keys noted this run and not in the file yet.
struct Noted {
    seen: HashSet<[u8; 16]>,
    unflushed: Vec<[u8; 16]>,
    /// Keys written to the file so far this run.
    flushed: u64,
}

static NOTED: Mutex<Option<Noted>> = Mutex::new(None);
/// Keys noted this run ([`note`]), in the order noted.
static NOTED_COUNT: AtomicU64 = AtomicU64::new(0);

/// The pipeline with `key` has its entry on disk or queued for the writer
/// (`blobs::entry_kept`): in the file at the next [`flush`] after the entry.
pub(crate) fn note(key: &str) {
    let Some(loaded) = loaded() else { return };
    let Some(k) = key_bytes(key) else { return };
    if loaded.keys.contains(&k) {
        return;
    }
    let mut noted = NOTED.lock().unwrap_or_else(|e| e.into_inner());
    let noted = noted.get_or_insert_with(|| Noted { seen: HashSet::new(), unflushed: Vec::new(), flushed: 0 });
    if noted.seen.insert(k) {
        noted.unflushed.push(k);
        NOTED_COUNT.fetch_add(1, Relaxed);
    }
}

/// How many keys were noted so far: a [`flush`] up to it writes those, each
/// noted after its entry was handed to the writer.
pub(crate) fn noted() -> u64 {
    NOTED_COUNT.load(Relaxed)
}

/// Whether keys wait to be written ([`flush`]).
pub(crate) fn waiting() -> bool {
    NOTED.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|n| !n.unflushed.is_empty())
}

/// Appends the keys noted before the `upto`-th ([`noted`]) to the file (the
/// blobs' writer, after the entries handed over before them; at the end, with
/// every entry written).
pub(crate) fn flush(upto: u64) {
    let Some(loaded) = loaded() else { return };
    let mut noted = NOTED.lock().unwrap_or_else(|e| e.into_inner());
    let Some(noted) = noted.as_mut() else { return };
    let n = (upto.saturating_sub(noted.flushed) as usize).min(noted.unflushed.len());
    if n == 0 {
        return;
    }
    let written = append(&loaded.path, &loaded.head, &noted.unflushed[..n]);
    if let Err(e) = written {
        static SAID: std::sync::Once = std::sync::Once::new();
        SAID.call_once(|| tracing::warn!(error = %e, "pipelines: the made index is not written; the next start makes those at the menu"));
    }
    noted.unflushed.drain(..n);
    noted.flushed += n as u64;
}

fn append(path: &Path, head: &[u8], keys: &[[u8; 16]]) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
    let mut bytes = Vec::with_capacity(head.len() + keys.len() * 16);
    if file.metadata()?.len() == 0 {
        bytes.extend_from_slice(head);
    }
    for k in keys {
        bytes.extend_from_slice(k);
    }
    file.write_all(&bytes)
}

/// The translations of the pipelines left to their first draw at the menu
/// (`make::listed`), and whether each is a quad mask variant's, fetched
/// after the hold ([`start_prefetch`]).
static PREFETCH: Mutex<Option<Vec<(Arc<Shader>, bool)>>> = Mutex::new(None);

/// Threads that fetch them, below normal priority (the workers'; at the
/// lowest, the background workers of a `drawn` hold hardly ran beside the
/// world in one run).
const PREFETCH_THREADS: usize = 1;

/// Keeps `shaders` for [`start_prefetch`].
pub(crate) fn prefetch_later(shaders: Vec<(Arc<Shader>, bool)>) {
    *PREFETCH.lock().unwrap_or_else(|e| e.into_inner()) = Some(shaders);
}

/// At the hold's end: fetches the translations kept by [`prefetch_later`] on
/// [`PREFETCH_THREADS`] threads below normal priority, so a first draw of one
/// of those pipelines finds its translations as the menu's making left them
/// before (in memory), and makes it from its entry alone.
pub(crate) fn start_prefetch() {
    let Some(list) = PREFETCH.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    if list.is_empty() {
        return;
    }
    if !prefetch_on() {
        tracing::info!(
            shaders = list.len(),
            "pipelines: the translations of those the made index left out are fetched at their first draw \
             (VIVIVI_PIPELINE_INDEX_PREFETCH=0)"
        );
        return;
    }
    let list = Arc::new(list);
    let next = Arc::new(AtomicUsize::new(0));
    let left = Arc::new(AtomicUsize::new(PREFETCH_THREADS));
    let began = Instant::now();
    let (hits, misses) = crate::shader_cache::counts();
    for i in 0..PREFETCH_THREADS {
        let (list, next, left_here) = (list.clone(), next.clone(), left.clone());
        let spawned = std::thread::Builder::new().name(format!("vivivi-pipelines-prefetch-{i}")).spawn(move || {
            // SAFETY: a plain call on our own thread.
            unsafe {
                use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_IDLE};
                let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_IDLE);
            }
            while let Some((shader, quad)) = list.get(next.fetch_add(1, Relaxed)) {
                if *quad {
                    let _ = shader.quad_translated();
                } else {
                    let _ = shader.translated();
                }
            }
            if left_here.fetch_sub(1, Relaxed) == 1 {
                let (h, m) = crate::shader_cache::counts();
                tracing::info!(
                    shaders = list.len(),
                    ms = began.elapsed().as_millis() as u64,
                    cache_hits = h.saturating_sub(hits),
                    translated = m.saturating_sub(misses),
                    "pipelines: the translations of those the made index left out are fetched (after the hold)"
                );
            }
        });
        if let Err(e) = spawned {
            tracing::warn!(error = %e, "pipelines: no thread to fetch translations after the hold");
            left.fetch_sub(1, Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_parse_as_32_hex_digits() {
        assert_eq!(key_bytes("00112233445566778899aabbccddeeff").map(|k| k[15]), Some(0xff));
        assert_eq!(key_bytes("00112233445566778899aabbccddee"), None);
        assert_eq!(key_bytes("zz112233445566778899aabbccddeeff"), None);
    }

    #[test]
    fn file_reads_back_its_keys_and_passes_a_torn_one_over() {
        let head = head("fp");
        let mut bytes = head.clone();
        bytes.extend_from_slice(&[1u8; 16]);
        bytes.extend_from_slice(&[2u8; 16]);
        bytes.extend_from_slice(&[3u8; 7]);
        let keys = parse(&bytes, &head).expect("its own head");
        assert_eq!(keys.len(), 2);
        assert!(keys.contains(&[2u8; 16]));
        assert!(parse(&bytes, &super::head("other")).is_none());
    }

    #[test]
    fn run_only_switches_stay_out_of_the_fingerprint() {
        assert!(counted_switch("VIVIVI_PIPELINE_HOLD"));
        assert!(counted_switch("VIVIVI_MEMORY_MAP"));
        assert!(!counted_switch("VIVIVI_DATA_DIR"));
        assert!(!counted_switch("VIVIVI_FRAME_CSV"));
        assert!(!counted_switch("VIVIVI_WINDOW_RECT"));
        assert!(!counted_switch("VIVIVI_LOG"));
        assert!(!counted_switch("LARP_PIPELINE_HOLD"));
    }

    #[test]
    fn switch_parses() {
        assert!(parse_switch(None));
        assert!(parse_switch(Some("1")));
        assert!(!parse_switch(Some("0")));
        assert!(!parse_switch(Some(" OFF ")));
    }
}
