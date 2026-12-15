//! Compiled host pipelines kept on disk, one cached blob each.
//!
//! Each host pipeline's own cache, `GetCachedBlob`, is kept in a file of
//! its own, named by a hash of all that its host description holds
//! ([`name`]: kind, root signature, the translated shaders' code, which
//! changes when a translation does, and the graphics state), and handed
//! back at creation as `D3D12_CACHED_PIPELINE_STATE`. A pipeline is
//! written once, when it is made, and nothing written is written again.
//!
//! The host's pipeline library, which this replaced, is written whole at
//! every save: 5.35 GB with the pipelines of earlier translations in it,
//! over 79 s under Proton, and a run that ended before a save did lost all
//! it had compiled (two runs compiled the same 2,500 one after
//! the other).
//!
//! - An entry is `blobs/<first two hex digits>/<the rest>` beside the
//!   library's file: a header of ours (a tag, the blob's length and a hash
//!   of it), then the host's blob. A file that is short, of another tag or
//!   whose hash does not match is counted as damaged and taken as absent.
//! - Entries are written once, by one writer thread below normal priority
//!   fed by a channel, to a temporary name and renamed when complete: a
//!   file under an entry's name is always whole. The one lock shared with
//!   creation is the map of blobs still queued, held for a lookup, an
//!   insert or a removal and never over a disk call. What the queue holds
//!   when the process is killed is lost and compiled again by the next run.
//! - The host refuses a blob of another adapter, driver or vkd3d-proton
//!   build (`D3D12_ERROR_ADAPTER_NOT_FOUND`, `D3D12_ERROR_DRIVER_VERSION_MISMATCH`,
//!   also for a blob it finds damaged) or of another description
//!   (`E_INVALIDARG`): vkd3d-proton's `d3d12_cached_pipeline_state_validate`.
//!   The pipeline is then created without it, the code counted, and the
//!   entry replaced.
//!   Under vkd3d-proton each such host has a folder of its own
//!   ([`vkd3d_host`]), so only a blob it finds damaged is refused there.
//! - Under vkd3d-proton a pipeline made without a library has a
//!   `VkPipelineCache` of its own, and its blob holds that cache's data and
//!   the pipeline's SPIR-V, while vkd3d-proton keeps no cache of its own
//!   ([`prepare_host`]); with its own cache a blob holds no driver data.
//! - The list of the title's creations (`created`) is appended to by the
//!   writer (at most every 20 s, from the sweep), and at the end.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D12::*;

/// The cache's folder for pipelines: the entries in `blobs/` under it, the
/// lists of the title's creations (`super::created`) beside them.
static DIR: OnceLock<PathBuf> = OnceLock::new();

/// Keeps compiled pipelines and the lists of the title's creations in
/// `dir` from now on.
pub fn use_pipeline_cache(dir: PathBuf) {
    let _ = DIR.set(dir);
}

/// The folder they are kept in, if any.
pub(crate) fn dir() -> Option<&'static PathBuf> {
    DIR.get()
}

/// The entries' folder ([`entries`]), for the made index beside them
/// (`super::index`): emptied with them.
pub(crate) fn entries_dir() -> Option<PathBuf> {
    entries()
}

/// The entries' folder: one of its own with the GPU capture library in
/// the process, which the host takes no other run's pipelines with
/// (`crate::pix`), and under vkd3d-proton one for each host the blobs are
/// made for ([`vkd3d_host`]).
fn entries() -> Option<PathBuf> {
    static ENTRIES: OnceLock<PathBuf> = OnceLock::new();
    let dir = DIR.get()?;
    Some(
        ENTRIES
            .get_or_init(|| {
                if crate::pix::capturing() {
                    dir.join("blobs-pix")
                } else if let Some(host) = vkd3d_host() {
                    dir.join(format!("blobs-{host}"))
                } else {
                    dir.join("blobs")
                }
            })
            .clone(),
    )
}

/// Under vkd3d-proton, what it takes a cached blob by, as 16 hex digits:
/// a hash of the blob header's version, vendor and device, its build, its
/// shader interface key and the driver's cache UUID
/// (`struct vkd3d_pipeline_blob`, `d3d12_cached_pipeline_state_validate`:
/// a blob that differs in one of them is refused), read from the blob of
/// a pipeline of our own (`crate::indirect::own_pipeline`). `None` on
/// Windows, where a blob's layout is the driver's own, and if that
/// pipeline or its blob is not to be had.
///
/// The entries of each such host are in a folder of their own, so a run
/// of one neither is refused the other's nor writes its own over them:
/// the interface key differs by `VKD3D_CONFIG` (`fault`,
/// `descriptor_qa_checks`) and by the extensions left to vkd3d-proton
/// (`VKD3D_DISABLE_EXTENSIONS`), the UUID by driver version. In one folder,
/// 818 compute pipelines of one run were refused the blobs an earlier run
/// of another interface key had written under their names, and compiled
/// for 5 s each at the load.
fn vkd3d_host() -> Option<&'static str> {
    static HOST: OnceLock<Option<String>> = OnceLock::new();
    HOST.get_or_init(|| {
        if !crate::host::on_wine() {
            return None;
        }
        let Some(pso) = crate::indirect::own_pipeline() else {
            tracing::warn!("pipeline blobs: no pipeline of ours to read the host from, the entries are in `blobs`");
            return None;
        };
        // SAFETY: a live pipeline; the header is copied out before the blob is let go.
        let header = unsafe { pso.GetCachedBlob() }.ok().and_then(|blob| {
            // SAFETY: the blob's own bytes, alive until it is released.
            let bytes =
                unsafe { std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize()) };
            // Version, vendor, device (12 bytes), a checksum of the
            // contents (4), then build, interface key and UUID (32).
            (bytes.len() >= 48).then(|| [&bytes[..12], &bytes[16..48]].concat())
        });
        let Some(header) = header else {
            tracing::warn!("pipeline blobs: no cached blob of our own pipeline to read the host from, the entries are in `blobs`");
            return None;
        };
        // FNV-1a, 64 bits.
        let hash = header.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
        let word = |at: usize| u64::from_le_bytes(header[at..at + 8].try_into().unwrap_or_default());
        let host = format!("{hash:016x}");
        tracing::info!(
            folder = %format!("blobs-{host}"),
            build = %format!("{:x}", word(12)),
            interface_key = %format!("{:x}", word(20)),
            cache_uuid = %header[28..44].iter().map(|b| format!("{b:02x}")).collect::<String>(),
            "pipeline blobs: this host's entries (vkd3d-proton's build, its shader interface key and the driver's cache UUID)"
        );
        Some(host)
    })
    .as_deref()
}

/// The file beside the entries' folder that says what host the entries of
/// `blobs` were made on, under Windows ([`host_trusted`]).
const HOST_FILE: &str = "blobs-host.txt";

/// `VIVIVI_BLOBS_HOST_CHECK` (default on; `0` or `off`): whether an entry on
/// disk stands for the driver's code only on the host it was made on
/// ([`host_trusted`]). Off, every entry on disk is taken as made, as before.
fn host_check_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("VIVIVI_BLOBS_HOST_CHECK")
            .map_or(true, |v| v.trim() != "0" && !v.trim().eq_ignore_ascii_case("off"))
    })
}

/// This host as the Windows driver keys its own cache: the card, the
/// user-mode driver's version and the executable's file name (AMD keeps a
/// pipeline cache per executable name, DxcCache). `None` if the host or the
/// executable cannot say.
pub(crate) fn host_fingerprint() -> Option<&'static str> {
    static PRINT: OnceLock<Option<String>> = OnceLock::new();
    PRINT
        .get_or_init(|| {
            let host = crate::host::host()?;
            let (vendor, device) = host.adapter_ids()?;
            let driver = crate::amdgen::driver_version(host.umd_version()?);
            let exe = std::env::current_exe().ok()?.file_name()?.to_string_lossy().to_lowercase();
            Some(format!("windows-blobs-v1 card={vendor:04x}:{device:04x} driver={driver} exe={exe}"))
        })
        .as_deref()
}

/// The fingerprint to write once every queued pipeline is made
/// ([`confirm_host`]), when the one on disk is another host's.
static HOST_PENDING: Mutex<Option<String>> = Mutex::new(None);

/// Whether an entry on disk stands for code the host's driver has, so that a
/// pipeline made only for its blob is passed over ([`unless_on_disk`]).
///
/// Under Windows an entry holds no driver code: AMD's cached blob is a
/// reference of under 1 KB (986 bytes in every one of 142,633 entries), and
/// the code is in the driver's own cache, kept per driver and per executable
/// name. After a driver update, a new executable name or the driver's cache
/// emptied, an entry on disk says nothing; passed over, the pipeline was
/// compiled at its first draw, on the title's thread. So `blobs-host.txt`
/// beside the entries names the host they were made on ([`host_fingerprint`]):
/// - no file (the first start with this check): it is written, and the
///   entries are taken as this host's: none is thrown away;
/// - the same host: taken as made;
/// - another: nothing is passed over this run; every listed pipeline is
///   created at the menu (with its blob: the driver compiles what its cache
///   lacks, or refuses the blob and the entry is replaced), and the file is
///   written once every queued one is made ([`confirm_host`]). A run ended
///   before then does it again, quickly for what the driver has by then.
///
/// Under vkd3d-proton each host has a folder of its own ([`vkd3d_host`]).
pub(crate) fn host_trusted() -> bool {
    static TRUSTED: OnceLock<bool> = OnceLock::new();
    *TRUSTED.get_or_init(|| {
        if crate::host::on_wine() || !host_check_on() {
            return true;
        }
        let Some(dir) = DIR.get() else { return true };
        let Some(now) = host_fingerprint() else {
            tracing::warn!(
                "pipeline blobs: this host's driver and executable are not known; the entries on disk are taken as made"
            );
            return true;
        };
        let path = dir.join(HOST_FILE);
        match std::fs::read_to_string(&path) {
            Ok(was) if was.trim() == now => {
                tracing::info!(now, "pipeline blobs: made on this host (VIVIVI_BLOBS_HOST_CHECK)");
                true
            }
            Ok(was) => {
                tracing::warn!(
                    was = was.trim(),
                    now,
                    "pipeline blobs: made on another host (driver or executable name): this run passes none over, every \
                     listed pipeline is created at the menu and the driver compiles what its cache lacks; the host is \
                     noted once every queued one is made (VIVIVI_BLOBS_HOST_CHECK)"
                );
                *HOST_PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(now.to_owned());
                false
            }
            Err(_) => {
                write_host(&path, now);
                tracing::info!(
                    now,
                    "pipeline blobs: the host they are made on is noted from now on; the entries on disk are taken as \
                     this host's (VIVIVI_BLOBS_HOST_CHECK)"
                );
                true
            }
        }
    })
}

fn write_host(path: &Path, text: &str) {
    let tmp = path.with_extension("tmp");
    let written = std::fs::write(&tmp, format!("{text}\n")).and_then(|()| std::fs::rename(&tmp, path));
    if let Err(e) = written {
        tracing::warn!(error = %e, path = %path.display(), "pipeline blobs: the host file is not written");
    }
}

/// Every queued pipeline is made: a host noted as another's
/// ([`host_trusted`]) is this one's from now on.
pub(crate) fn confirm_host() {
    let Some(now) = HOST_PENDING.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    let Some(dir) = DIR.get() else { return };
    write_host(&dir.join(HOST_FILE), &now);
    tracing::info!(now, "pipeline blobs: every queued pipeline is made on this host, which is noted (VIVIVI_BLOBS_HOST_CHECK)");
}

/// Appends the title's creations the list on disk lacks
/// (`super::created::save`), and says so.
pub(crate) fn save_created() {
    match super::created::save() {
        Some(Ok((new, listed))) if new > 0 => {
            tracing::debug!(new, listed, "pipeline creations: listed for the next start")
        }
        Some(Err(e)) => tracing::warn!(error = %e, "pipeline creations: the list for the next start is not saved"),
        _ => {}
    }
}

/// The option of vkd3d-proton's `VKD3D_CONFIG` that has it keep compiled
/// pipelines in the application's library.
const APP_CACHE: &str = "pipeline_library_app_cache";

/// Called before the host device is made: under Wine (vkd3d-proton), with
/// pipelines kept on disk, asks vkd3d-proton to keep no cache of its own,
/// so that a pipeline's cached blob holds what it is made from.
///
/// vkd3d-proton keeps a shader cache of its own (`vkd3d-proton.cache` in
/// the working folder) and then gives the application a library of names
/// only: it enforces `global_pipeline_cache` (`device_workarounds.c`,
/// "shader_cache is used, global_pipeline_cache is enforced"), with which
/// `CreatePipelineLibrary` stores neither the SPIR-V nor the driver's
/// compiled pipeline (`d3d12_device_CreatePipelineLibrary`). Its own cache
/// on an NVIDIA card holds shader module identifiers only (2,407 entries of
/// 200 bytes in one), which answer only while the driver's cache
/// still has the pipeline; else the DXIL is converted and compiled again.
/// Measured offline under Proton on the RTX 5090 with the driver's cache
/// off, 11 compute pipelines, made by one process and loaded by the next:
/// as before, a library of 1,816 bytes and every load as slow as a compile
/// (1.7-2.6 s for the 300 KB programs); with this option, 4.2 MB and each
/// load 1-23 ms. A pipeline made without a library then has a
/// `VkPipelineCache` of its own, and its cached blob holds that cache's
/// data and the pipeline's SPIR-V (`vkd3d_serialize_pipeline_state`).
/// vkd3d-proton reads `VKD3D_CONFIG` once, when the first
/// device is made, from this process's environment.
pub(crate) fn prepare_host() {
    if DIR.get().is_none() || !crate::host::on_wine() {
        return;
    }
    let config = std::env::var("VKD3D_CONFIG").unwrap_or_default();
    if config.split([',', ';']).any(|o| o.trim() == APP_CACHE) {
        return;
    }
    let config = if config.trim().is_empty() { APP_CACHE.to_owned() } else { format!("{config},{APP_CACHE}") };
    // SAFETY: on Windows the standard library sets the variable under its
    // own lock with SetEnvironmentVariableW, which is safe to call while
    // other threads run; nothing holds a pointer into the environment.
    unsafe { std::env::set_var("VKD3D_CONFIG", &config) };
    tracing::info!(
        config,
        "vkd3d-proton: keeps compiled pipelines in their cached blobs, not in a cache of its own"
    );
}

/// Host pipelines made, and created from their blobs, since the start.
pub(crate) static MADE: AtomicU64 = AtomicU64::new(0);
pub(crate) static LOADED: AtomicU64 = AtomicU64::new(0);

/// The pipeline creations running now: thread, what (load, make), the
/// pipeline, and since when (`crate::host::now_us`).
static CALLS: Mutex<Vec<(u32, &'static str, String, u64)>> = Mutex::new(Vec::new());

thread_local! {
    /// The pipeline this thread is making (its shaders), for [`CALLS`].
    static LABEL: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    /// The title pipeline key (`Pending::key`) this thread is making, for
    /// the compiler guard's log ([`invoke_create`]).
    static PIPELINE_KEY: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// Names the pipeline this thread makes next: its shaders.
pub(crate) fn label(text: String) {
    LABEL.with(|l| *l.borrow_mut() = text);
}

/// The pipeline this thread is making ([`label`]).
fn label_now() -> String {
    LABEL.with(|l| l.borrow().clone())
}

/// Records the title pipeline key (`Pending::key`) this thread is making
/// next, for the compiler guard's log ([`invoke_create`]).
pub(crate) fn pipeline_key(key: &str) {
    PIPELINE_KEY.with(|k| {
        let mut slot = k.borrow_mut();
        slot.clear();
        slot.push_str(key);
    });
}

/// The title pipeline key this thread is making ([`pipeline_key`]).
fn pipeline_key_now() -> String {
    PIPELINE_KEY.with(|k| k.borrow().clone())
}

/// A fault the SEH guard caught (`d3d12ma/seh_guard.c`).
#[repr(C)]
#[derive(Default, Debug)]
struct SehFault {
    code: u32,
    access_kind: u32,
    address: u64,
    access_address: u64,
}

// "C-unwind": the fault unwinds the frames between the driver and the
// guard's `__except`, ours among them (Rust frames of "C" functions would
// abort on that unwind instead).
unsafe extern "C-unwind" {
    fn vivivi_seh_call(
        f: unsafe extern "C-unwind" fn(*mut std::ffi::c_void),
        ctx: *mut std::ffi::c_void,
        fault: *mut SehFault,
    ) -> i32;
}

/// Whether `Create*PipelineState` calls are wrapped in the SEH guard
/// (`VIVIVI_COMPILER_GUARD`: `1`/`on` enables, `0`/`off` disables; default
/// on an AMD card). Not part of any cache key. (larp-amd fdfe2bd.)
fn compiler_guard_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = match std::env::var("VIVIVI_COMPILER_GUARD").ok().as_deref().map(str::trim) {
            Some(v) if v == "1" || v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true") => true,
            Some(v) if v == "0" || v.eq_ignore_ascii_case("off") || v.eq_ignore_ascii_case("false") => false,
            _ => crate::host::host().is_some_and(|h| h.is_amd()),
        };
        tracing::info!(on, "pipelines: SEH guard around host Create*PipelineState (VIVIVI_COMPILER_GUARD)");
        on
    })
}

/// Runs `create` inside the SEH guard: its result, or the fault the guard
/// caught (a fault of the driver's shader compiler: access violation,
/// in-page error, illegal instruction, divide by zero, a C++ exception
/// escaping the driver).
fn seh_guarded<F, R>(create: F) -> Result<R, SehFault>
where
    F: FnOnce() -> R,
{
    struct Ctx<F, R> {
        func: Option<F>,
        result: Option<R>,
    }
    unsafe extern "C-unwind" fn trampoline<F: FnOnce() -> R, R>(raw: *mut std::ffi::c_void) {
        // SAFETY: `raw` points to a live `Ctx<F, R>` on `seh_guarded`'s stack.
        let ctx = unsafe { &mut *raw.cast::<Ctx<F, R>>() };
        if let Some(func) = ctx.func.take() {
            ctx.result = Some(func());
        }
    }
    let mut ctx = Ctx { func: Some(create), result: None };
    let mut fault = SehFault::default();
    // SAFETY: `trampoline::<F, R>` runs synchronously inside `vivivi_seh_call`'s
    // `__try` block with a valid pointer to `ctx`, which outlives the call.
    let ok = unsafe { vivivi_seh_call(trampoline::<F, R>, (&raw mut ctx).cast(), &raw mut fault) };
    match ctx.result {
        Some(result) if ok != 0 => Ok(result),
        _ => Err(fault),
    }
}

/// `module+offset` of `address`, or the address alone.
fn locate_fault_address(address: usize) -> String {
    use windows_sys::Win32::Foundation::HMODULE;
    use windows_sys::Win32::System::LibraryLoader::{
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW,
        GetModuleHandleExW,
    };
    let mut module: HMODULE = std::ptr::null_mut();
    // SAFETY: asks for the module holding `address`, its count unchanged.
    let found = unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            address as *const u16,
            &mut module,
        )
    };
    if found == 0 {
        return format!("{address:#x}");
    }
    let mut path = [0u16; 260];
    // SAFETY: a loaded module; the buffer's length is passed.
    let len = unsafe { GetModuleFileNameW(module, path.as_mut_ptr(), path.len() as u32) };
    let path = String::from_utf16_lossy(&path[..len as usize]);
    let name = path.rsplit('\\').next().unwrap_or(&path);
    format!("{name}+{:#x}", address.saturating_sub(module as usize))
}

/// `create()`, inside the SEH guard when it is on ([`compiler_guard_enabled`]):
/// a fault of the driver's compiler is logged (module+offset, pipeline key,
/// blob, shaders) and the pipeline is not made (`E_FAIL`), instead of the
/// fault ending the process. (larp-amd fdfe2bd: caught live on an RX 9070
/// XT, amdxc64.dll+0x861b9f; play went on.)
fn invoke_create<F>(name: &str, kind: &str, mode: &str, create: F) -> windows::core::Result<ID3D12PipelineState>
where
    F: FnOnce() -> windows::core::Result<ID3D12PipelineState>,
{
    if !compiler_guard_enabled() {
        return create();
    }
    let fault = match seh_guarded(create) {
        Ok(result) => return result,
        Err(fault) => fault,
    };
    let at = locate_fault_address(fault.address as usize);
    let access = if fault.code == 0xC000_0005 {
        let op = match fault.access_kind {
            0 => "read",
            1 => "write",
            _ => "execute",
        };
        format!("{op} {:#x}", fault.access_address)
    } else {
        String::new()
    };
    tracing::error!(
        tid = crate::host::thread_id(),
        mode,
        kind,
        pipeline = %pipeline_key_now(),
        blob = name,
        shaders = %label_now(),
        exception = %format_args!("{:#010x}", fault.code),
        at = %at,
        access = %access,
        "host pipeline: driver shader compiler fault caught by VIVIVI_COMPILER_GUARD; the pipeline is not made"
    );
    Err(windows::core::Error::from(windows::Win32::Foundation::E_FAIL))
}

/// A creation of this thread, listed in [`CALLS`] until dropped.
struct Call(u32, u64, #[allow(dead_code)] vivivi_tracy::Zone);

fn call(what: &'static str, name: &str) -> Call {
    let (thread, since) = (crate::host::thread_id(), crate::host::now_us());
    let label = LABEL.with(|l| l.borrow().clone());
    let zone = vivivi_tracy::Zone::at(match what {
        "load" => vivivi_tracy::location!("pipeline: load"),
        _ => vivivi_tracy::location!("pipeline: create"),
    });
    zone.text(format_args!("{label}"));
    CALLS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push((thread, what, format!("{name} {label}"), since));
    Call(thread, since, zone)
}

impl Drop for Call {
    fn drop(&mut self) {
        CALLS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|c| (c.0, c.3) != (self.0, self.1));
    }
}

/// For the report when the host device is removed: the pipeline creations
/// running at that moment.
pub(crate) fn removal_note() -> String {
    use std::fmt::Write;
    let now = crate::host::now_us();
    let mut text = String::from("pipelines: ");
    let calls = CALLS.lock().unwrap_or_else(|e| e.into_inner());
    if calls.is_empty() {
        text.push_str("no creation running");
    }
    for (i, (thread, what, name, since)) in calls.iter().enumerate() {
        let _ = write!(
            text,
            "{}{what} of {name} running for {:.1} ms on thread {thread}",
            if i == 0 { "" } else { ", " },
            now.saturating_sub(*since) as f64 / 1000.0
        );
    }
    text
}

/// A pipeline's name on disk: the hash of what its host
/// description holds.
pub(crate) fn name(kind: &str, root: &[u8], code: &[&[u8]], state: &str) -> String {
    let mut h = blake3::Hasher::new();
    for part in [kind.as_bytes(), root].into_iter().chain(code.iter().copied()).chain([state.as_bytes()]) {
        h.update(&(part.len() as u64).to_le_bytes());
        h.update(part);
    }
    h.finalize().to_hex()[..32].to_owned()
}

/// The entry's file for the pipeline named `name` ([`name`], 32 hex
/// digits).
fn path_of(dir: &Path, name: &str) -> PathBuf {
    let split = name.len().min(2);
    dir.join(&name[..split]).join(&name[split..])
}

/// An entry's header: [`TAG`], the blob's length (u64, little-endian) and
/// the first 16 bytes of its blake3 hash; the blob follows.
const TAG: &[u8; 8] = b"VICBLOB1";
const HEADER: usize = 8 + 8 + 16;

fn header(blob: &[u8]) -> [u8; HEADER] {
    let mut header = [0u8; HEADER];
    header[..8].copy_from_slice(TAG);
    header[8..16].copy_from_slice(&(blob.len() as u64).to_le_bytes());
    header[16..].copy_from_slice(&blake3::hash(blob).as_bytes()[..16]);
    header
}

thread_local! {
    /// This thread makes a pipeline only for its blob ([`unless_on_disk`]),
    /// and whether [`pipeline`] passed one over because it had one.
    static WARMING: std::cell::Cell<(bool, bool)> = const { std::cell::Cell::new((false, false)) };
}

/// `make`'s result and whether it was passed over: with `warming`, a
/// graphics or mesh pipeline [`pipeline`] is asked for on this thread
/// meanwhile is not created if its entry is on disk or queued for the
/// writer ([`on_disk`]); `make` then sees the creation fail, and says
/// nothing of it ([`passed_over`]). For a pipeline made at the menu for
/// its blob alone (`super::make`): at a start after the first, every one.
pub(crate) fn unless_on_disk<T>(warming: bool, make: impl FnOnce() -> T) -> (T, bool) {
    WARMING.set((warming, false));
    let made = make();
    let (_, passed) = WARMING.replace((false, false));
    (made, passed)
}

/// Whether [`pipeline`] passed over the creation it was last asked for on
/// this thread ([`unless_on_disk`]): not a failure, and not to be tried
/// another way.
pub(crate) fn passed_over() -> bool {
    WARMING.get().1
}

thread_local! {
    /// Whether the last pipeline [`pipeline`] was asked for on this thread
    /// has its entry on disk or queued for the writer ([`entry_kept`]).
    static ENTRY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Forgets what [`entry_kept`] says, before a pipeline is made.
pub(crate) fn entry_reset() {
    ENTRY.set(false);
}

/// Whether the pipeline last made on this thread (since [`entry_reset`])
/// has its entry on disk or queued for the writer: passed over for it,
/// created with it, or made and its blob queued (`super::index`).
pub(crate) fn entry_kept() -> bool {
    ENTRY.get()
}

/// Whether the entry named `name` is queued for the writer or on disk at
/// its full header's length (a damaged one is found when it is read).
fn on_disk(name: &str) -> bool {
    if QUEUED.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|q| q.contains_key(name)) {
        return true;
    }
    entries().is_some_and(|dir| std::fs::metadata(path_of(&dir, name)).is_ok_and(|m| m.len() > HEADER as u64))
}

/// What [`read`] found for a pipeline.
enum Found {
    /// The host's blob.
    Blob(Arc<[u8]>),
    /// No entry.
    Absent,
    /// An entry that is short, of another tag or whose hash does not match.
    Damaged,
}

/// The entry named `name`: still in the writer's queue, or on disk.
fn read(name: &str) -> Found {
    if let Some(blob) = QUEUED.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|q| q.get(name)) {
        return Found::Blob(blob.clone());
    }
    let Some(dir) = entries() else { return Found::Absent };
    let _zone = vivivi_tracy::zone!("pipeline blob: read");
    let began = Instant::now();
    let bytes = std::fs::read(path_of(&dir, name));
    let found = match bytes {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Found::Absent,
        Err(_) => Found::Damaged,
        Ok(bytes) => {
            let whole = bytes.len() >= HEADER
                && &bytes[..8] == TAG
                && u64::from_le_bytes(bytes[8..16].try_into().unwrap_or_default()) == (bytes.len() - HEADER) as u64
                && bytes[16..HEADER] == blake3::hash(&bytes[HEADER..]).as_bytes()[..16];
            if whole { Found::Blob(Arc::from(&bytes[HEADER..])) } else { Found::Damaged }
        }
    };
    COUNTS.read.add(began.elapsed());
    found
}

/// A time measured many times: how many, the total and the longest, in
/// microseconds.
struct Timed([AtomicU64; 3]);

impl Timed {
    const fn new() -> Timed {
        Timed([const { AtomicU64::new(0) }; 3])
    }

    fn add(&self, took: Duration) {
        let us = took.as_micros() as u64;
        self.0[0].fetch_add(1, Relaxed);
        self.0[1].fetch_add(us, Relaxed);
        self.0[2].fetch_max(us, Relaxed);
    }

    fn n(&self) -> u64 {
        self.0[0].load(Relaxed)
    }

    /// "<n> in <total> ms, longest <longest> ms".
    fn text(&self) -> String {
        let ms = |i: usize| self.0[i].load(Relaxed) as f64 / 1e3;
        format!("{} in {:.1} ms, longest {:.1} ms", self.n(), ms(1), ms(2))
    }
}

/// The kinds of pipeline [`pipeline`] is given.
const KINDS: [&str; 3] = ["compute", "graphics", "mesh"];

struct Counts {
    /// Pipelines whose entry was not on disk, was damaged, or was refused
    /// by the host (and created without it).
    absent: AtomicU64,
    damaged: AtomicU64,
    /// Entries written, and their bytes (header included); writes that
    /// failed; `GetCachedBlob` calls that failed.
    written: AtomicU64,
    written_bytes: AtomicU64,
    write_failed: AtomicU64,
    blob_failed: AtomicU64,
    /// Entries in the writer's queue now, and the most at once.
    queue: AtomicU64,
    queue_peak: AtomicU64,
    write: Timed,
    get_blob: Timed,
    read: Timed,
    /// Creation by kind ([`KINDS`]): with a blob (accepted), and without.
    with_blob: [Timed; 3],
    without: [Timed; 3],
    /// The bytes of the blobs pipelines were created with, by kind: what a
    /// pipeline kept alive holds on the host's side is about its blob.
    blob_bytes: [AtomicU64; 3],
}

static COUNTS: Counts = Counts {
    absent: AtomicU64::new(0),
    damaged: AtomicU64::new(0),
    written: AtomicU64::new(0),
    written_bytes: AtomicU64::new(0),
    write_failed: AtomicU64::new(0),
    blob_failed: AtomicU64::new(0),
    queue: AtomicU64::new(0),
    queue_peak: AtomicU64::new(0),
    write: Timed::new(),
    get_blob: Timed::new(),
    read: Timed::new(),
    with_blob: [const { Timed::new() }; 3],
    without: [const { Timed::new() }; 3],
    blob_bytes: [const { AtomicU64::new(0) }; 3],
};

/// Blobs the host refused at creation, by result code.
static REFUSED: Mutex<BTreeMap<i32, u64>> = Mutex::new(BTreeMap::new());

/// Pipelines not created because their entry was there ([`unless_on_disk`]).
pub(crate) static PASSED_OVER: AtomicU64 = AtomicU64::new(0);

/// Blobs handed to the writer and not on disk yet, by name: a second
/// pipeline of the same name meanwhile is given this one.
static QUEUED: Mutex<Option<HashMap<String, Arc<[u8]>>>> = Mutex::new(None);

/// The pipeline named `name`, of `kind`: by `create` with its cached blob
/// if there is one, else (or if the host refuses it) by `create(None)`,
/// its blob then queued for the writer. Returned at once in every case.
pub(crate) fn pipeline(
    name: &str,
    kind: &str,
    create: impl Fn(Option<&[u8]>) -> windows::core::Result<ID3D12PipelineState>,
) -> windows::core::Result<ID3D12PipelineState> {
    ENTRY.set(false);
    if WARMING.get().0 && kind != "compute" && host_trusted() && on_disk(name) {
        WARMING.set((true, true));
        ENTRY.set(true);
        PASSED_OVER.fetch_add(1, Relaxed);
        return Err(windows::core::Error::from(windows::Win32::Foundation::E_ABORT));
    }
    let kind_name = kind;
    let kind = KINDS.iter().position(|&k| k == kind).unwrap_or(KINDS.len() - 1);
    let began = Instant::now();
    let (found, replace) = match read(name) {
        Found::Blob(blob) => {
            let created = Instant::now();
            let made = {
                let _call = call("load", name);
                invoke_create(name, kind_name, "load", || create(Some(&blob)))
            };
            match made {
                Ok(pso) => {
                    COUNTS.with_blob[kind].add(created.elapsed());
                    COUNTS.blob_bytes[kind].fetch_add(blob.len() as u64, Relaxed);
                    LOADED.fetch_add(1, Relaxed);
                    ENTRY.set(true);
                    crate::host::trail(|| {
                        format!(
                            "pipeline blobs: created {} from its blob in {:.1} ms",
                            label_now(),
                            began.elapsed().as_secs_f64() * 1e3
                        )
                    });
                    return Ok(pso);
                }
                Err(e) => {
                    let first = {
                        let mut refused = REFUSED.lock().unwrap_or_else(|e| e.into_inner());
                        let first = refused.is_empty();
                        *refused.entry(e.code().0).or_default() += 1;
                        first
                    };
                    if first {
                        tracing::debug!(
                            error = %e,
                            "pipeline blobs: the host refused a cached blob (another driver, adapter or vkd3d-proton \
                             build, or a damaged blob), the pipeline is made without it and its entry replaced; the \
                             counts line has them by code"
                        );
                    }
                    (format!("its blob refused: {e}"), true)
                }
            }
        }
        Found::Absent => {
            COUNTS.absent.fetch_add(1, Relaxed);
            ("no blob".to_owned(), false)
        }
        Found::Damaged => {
            COUNTS.damaged.fetch_add(1, Relaxed);
            ("its blob damaged".to_owned(), true)
        }
    };
    let created = Instant::now();
    let pso = {
        let _call = call("make", name);
        invoke_create(name, kind_name, "make", || create(None))?
    };
    COUNTS.without[kind].add(created.elapsed());
    MADE.fetch_add(1, Relaxed);
    crate::host::trail(|| {
        format!(
            "pipeline blobs: made {} in {:.1} ms ({found})",
            label_now(),
            began.elapsed().as_secs_f64() * 1e3
        )
    });
    if DIR.get().is_none() {
        return Ok(pso);
    }
    let asked = Instant::now();
    let getting = vivivi_tracy::zone!("pipeline blob: get from the host");
    // SAFETY: a live pipeline; the blob is copied out before it is let go.
    let blob = unsafe { pso.GetCachedBlob() }.map(|blob| {
        // SAFETY: the blob's own bytes, alive until it is released.
        let bytes = unsafe { std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize()) };
        Arc::<[u8]>::from(bytes)
    });
    drop(getting);
    COUNTS.get_blob.add(asked.elapsed());
    match blob {
        Ok(blob) if !blob.is_empty() => {
            queue(name, blob, replace);
            ENTRY.set(true);
        }
        Ok(_) => {
            COUNTS.blob_failed.fetch_add(1, Relaxed);
        }
        Err(e) => {
            if COUNTS.blob_failed.fetch_add(1, Relaxed) == 0 {
                tracing::warn!(error = %e, "pipeline blobs: the host gave none for a pipeline, it is compiled again by the next run");
            }
        }
    }
    Ok(pso)
}

/// What the writer is given.
enum Job {
    /// An entry: written unless one is there already, or over it
    /// (`replace`: the one there was refused or damaged).
    Entry { name: String, blob: Arc<[u8]>, replace: bool },
    /// The list of the title's creations, the made index's keys noted
    /// before the job was sent (`super::index::noted`), and the counts' line
    /// after them.
    Created { index_upto: u64 },
}

/// Hands `blob` to the writer.
fn queue(name: &str, blob: Arc<[u8]>, replace: bool) {
    QUEUED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(HashMap::new)
        .insert(name.to_owned(), blob.clone());
    COUNTS.queue_peak.fetch_max(COUNTS.queue.fetch_add(1, Relaxed) + 1, Relaxed);
    if !send(Job::Entry { name: name.to_owned(), blob, replace }) {
        forget(name);
    }
}

/// The entry named `name` is no longer in the queue.
fn forget(name: &str) {
    if let Some(queued) = QUEUED.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        queued.remove(name);
    }
    COUNTS.queue.fetch_sub(1, Relaxed);
}

/// Sends `job` to the writer, started on first use; whether it went.
fn send(job: Job) -> bool {
    static WRITER: OnceLock<Option<Mutex<Sender<Job>>>> = OnceLock::new();
    let writer = WRITER.get_or_init(|| {
        let (sender, jobs) = channel::<Job>();
        let spawned = std::thread::Builder::new().name("vivivi-pipeline-blobs".into()).spawn(move || {
            // Below the title's threads and ours that it waits for.
            // SAFETY: a plain call on our own thread.
            unsafe {
                use windows::Win32::System::Threading::*;
                let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
            }
            for job in jobs {
                match job {
                    Job::Entry { name, blob, replace } => {
                        write(&name, &blob, replace);
                        forget(&name);
                    }
                    Job::Created { index_upto } => {
                        save_created();
                        // The made index's keys noted before the job was
                        // sent, after the entries handed over before it: each
                        // key stands for an entry written.
                        super::index::flush(index_upto);
                        super::translate::flush();
                        say("a save of the list");
                    }
                }
            }
        });
        match spawned {
            Ok(_) => Some(Mutex::new(sender)),
            Err(e) => {
                tracing::warn!(error = %e, "pipeline blobs: no thread to write them, pipelines are not kept");
                None
            }
        }
    });
    writer
        .as_ref()
        .is_some_and(|sender| sender.lock().unwrap_or_else(|e| e.into_inner()).send(job).is_ok())
}

/// Writes the entry named `name` (the writer's thread): to a temporary
/// name beside it, renamed over it when whole.
fn write(name: &str, blob: &[u8], replace: bool) {
    let Some(dir) = entries() else { return };
    let _zone = vivivi_tracy::zone!("pipeline blob: write");
    let path = path_of(&dir, name);
    if !replace && path.is_file() {
        return;
    }
    let began = Instant::now();
    let tmp = path.with_extension("tmp");
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| {
            use std::io::Write;
            let mut file = std::fs::File::create(&tmp)?;
            file.write_all(&header(blob))?;
            file.write_all(blob)
        })
        .and_then(|()| std::fs::rename(&tmp, &path));
    COUNTS.write.add(began.elapsed());
    match written {
        Ok(()) => {
            COUNTS.written.fetch_add(1, Relaxed);
            COUNTS.written_bytes.fetch_add((HEADER + blob.len()) as u64, Relaxed);
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            if COUNTS.write_failed.fetch_add(1, Relaxed) == 0 {
                tracing::warn!(error = %e, path = %path.display(), "pipeline blobs: an entry was not written");
            }
        }
    }
}

/// Called once a second by the host's sweep: at most
/// every 20 s, when the title created pipelines the list lacks or
/// entries were written since the last time, the writer appends to the
/// list and says the counts.
pub(crate) fn save_soon() {
    static LAST: AtomicU64 = AtomicU64::new(0);
    static WRITTEN: AtomicU64 = AtomicU64::new(0);
    let now = crate::host::now_ms();
    if now < LAST.load(Relaxed) + 20_000 {
        return;
    }
    let written = COUNTS.written.load(Relaxed);
    if !super::created::waiting() && WRITTEN.load(Relaxed) == written && !super::index::waiting()
        && !super::translate::waiting()
    {
        return;
    }
    LAST.store(now, Relaxed);
    WRITTEN.store(written, Relaxed);
    send(Job::Created { index_upto: super::index::noted() });
}

/// At the end (`end_title`): waits up to 2 s for the
/// writer's queue to be written, then says the counts.
pub(crate) fn end() {
    let began = Instant::now();
    while COUNTS.queue.load(Relaxed) > 0 && began.elapsed() < Duration::from_secs(2) {
        std::thread::sleep(Duration::from_millis(10));
    }
    // Only with every entry written: a key stands for an entry on disk
    // (those left are made at the next start's menu, as before).
    if COUNTS.queue.load(Relaxed) == 0 {
        super::index::flush(u64::MAX);
    }
    super::translate::flush();
    say("the end");
}

/// The counts' line, said `at` a save of the list, the end, or the
/// diagnostics report.
fn say(at: &str) {
    let refused = {
        let refused = REFUSED.lock().unwrap_or_else(|e| e.into_inner());
        let n: u64 = refused.values().sum();
        let codes: Vec<String> = refused.iter().map(|(code, n)| format!("{n} with {:#x}", *code as u32)).collect();
        if codes.is_empty() { "0".to_owned() } else { format!("{n} ({})", codes.join(", ")) }
    };
    let by_kind = |timed: &[Timed; 3]| {
        KINDS.iter().zip(timed).map(|(kind, t)| format!("{kind} {}", t.text())).collect::<Vec<_>>().join("; ")
    };
    let blob_mb = KINDS
        .iter()
        .zip(&COUNTS.blob_bytes)
        .map(|(kind, b)| format!("{kind} {:.0}", b.load(Relaxed) as f64 / 1e6))
        .collect::<Vec<_>>()
        .join("; ");
    let loaded: u64 = COUNTS.with_blob.iter().map(Timed::n).sum();
    let made: u64 = COUNTS.without.iter().map(Timed::n).sum();
    tracing::debug!(
        at,
        loaded_with_blob = loaded,
        made_without = made,
        no_entry = COUNTS.absent.load(Relaxed),
        damaged = COUNTS.damaged.load(Relaxed),
        refused = %refused,
        written = COUNTS.written.load(Relaxed),
        written_mb = format_args!("{:.1}", COUNTS.written_bytes.load(Relaxed) as f64 / 1e6),
        write_failed = COUNTS.write_failed.load(Relaxed),
        no_blob_from_host = COUNTS.blob_failed.load(Relaxed),
        queue_now = COUNTS.queue.load(Relaxed),
        queue_peak = COUNTS.queue_peak.load(Relaxed),
        writes = %COUNTS.write.text(),
        get_cached_blob = %COUNTS.get_blob.text(),
        reads = %COUNTS.read.text(),
        create_with_blob = %by_kind(&COUNTS.with_blob),
        create_without = %by_kind(&COUNTS.without),
        blob_mb = %blob_mb,
        "pipeline blobs since the start: pipelines created with their blob and made without one (no entry \
         on disk, a damaged entry, or a blob the host refused, by result code), entries written by the writer \
         thread and their MB, its queue now and at most, and the times: writes, GetCachedBlob, reads, creation \
         with a blob and without by kind, and the MB of the blobs created with by kind"
    );
}

/// The diagnostics report's line (`copystat`).
#[cfg(feature = "diagnostics")]
pub(crate) fn report() {
    say("the diagnostics report");
}

#[cfg(test)]
mod seh_tests {
    use super::*;

    #[test]
    fn seh_guard_passes_normal_return() {
        unsafe extern "C-unwind" fn ok_fn(ctx: *mut std::ffi::c_void) {
            unsafe { *ctx.cast::<u32>() = 42 };
        }
        let mut out = 0u32;
        let mut fault = SehFault::default();
        let ok = unsafe { vivivi_seh_call(ok_fn, (&raw mut out).cast(), &raw mut fault) };
        assert_eq!(ok, 1);
        assert_eq!(out, 42);
        assert_eq!(fault.code, 0);
        assert_eq!(seh_guarded(|| 7u32).unwrap(), 7);
    }

    #[cfg(target_env = "msvc")]
    #[test]
    fn seh_guard_catches_null_read_access_violation() {
        unsafe extern "C-unwind" fn null_read(ctx: *mut std::ffi::c_void) {
            let p = ctx as *const u64;
            // A volatile read at 0x8, as amdxc64's null dereference.
            let _ = unsafe { std::ptr::read_volatile(p.byte_add(8)) };
        }
        let mut fault = SehFault::default();
        let ok = unsafe { vivivi_seh_call(null_read, std::ptr::null_mut(), &raw mut fault) };
        assert_eq!(ok, 0);
        assert_eq!(fault.code, 0xC000_0005);
        assert_eq!(fault.access_kind, 0);
        assert_eq!(fault.access_address, 0x8);
        assert_ne!(fault.address, 0);
    }

    /// The real path: the guard's trampoline, a closure that owns a value
    /// with a destructor, a Rust call below it and, below that, a foreign
    /// ("system") call that faults, as `create` calls the driver through
    /// `Create*PipelineState`. The fault unwinds those Rust frames back to
    /// the guard: the test process goes on (an abort here would end it).
    #[cfg(target_env = "msvc")]
    #[test]
    fn seh_guard_catches_a_fault_below_rust_frames() {
        #[inline(never)]
        unsafe extern "system" fn driver(p: *const u64) -> u64 {
            unsafe { std::ptr::read_volatile(p.byte_add(8)) }
        }
        #[inline(never)]
        fn create_like(p: *const u64) -> windows::core::Result<u64> {
            let v = std::hint::black_box(vec![1u8; 64]);
            // SAFETY: deliberately not: the fault is the test.
            let got = unsafe { driver(std::hint::black_box(p)) };
            Ok(got + u64::from(v[0]))
        }
        struct Dropped<'a>(&'a std::sync::atomic::AtomicU32);
        impl Drop for Dropped<'_> {
            fn drop(&mut self) {
                self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        }
        let drops = std::sync::atomic::AtomicU32::new(0);
        for _ in 0..3 {
            let owned = Dropped(&drops);
            let got = seh_guarded(move || {
                let _owned = owned;
                create_like(std::ptr::null())
            });
            let fault = got.expect_err("the fault is caught");
            assert_eq!(fault.code, 0xC000_0005);
            assert_eq!(fault.access_address, 0x8);
        }
        // And a call after the faults runs normally.
        let words = [0u64, 5];
        assert_eq!(seh_guarded(|| create_like(words.as_ptr())).expect("no fault").expect("ok"), 6);
        // (The owned values' destructors may or may not run on the unwind:
        // either is fine, the count is not asserted.)
        let _ = drops.load(std::sync::atomic::Ordering::Relaxed);
    }
}
