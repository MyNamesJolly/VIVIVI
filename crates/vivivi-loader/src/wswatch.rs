//! Page faults by where they land (a measuring tool, any build):
//! `VIVIVI_WS_WATCH=<csv path>`. The kernel records each page this process
//! faults into its working set (`InitializeProcessForWsWatch`: soft and hard
//! faults alike, demand-zero pages too); a thread of ours reads the records
//! every millisecond (`GetWsChangesEx`) and counts them per frame by
//! - the memory the page is in: an image's module, a mapped view's file (or
//!   `mapped` for a section with no file, such as the title's memory), or
//!   `private`;
//! - the faulting thread: its name with any trailing number dropped
//!   (`dstorage 3` is `dstorage`), `unnamed` for a thread with none (the
//!   title's and the driver's);
//! - the module of the faulting instruction (`kernel` outside every module,
//!   for faults the kernel takes on a thread's behalf, as in a file read
//!   into a buffer).
//!
//! One row per frame and key with any faults: `frame,memory,thread,code,pages`;
//! records the kernel's buffer lost are counted under the memory `lost`.
//! Unset, nothing starts and nothing is recorded.

use std::collections::HashMap;
use std::io::Write;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{CloseHandle, ERROR_INSUFFICIENT_BUFFER, GetLastError, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW,
    GetModuleHandleExW,
};
use windows_sys::Win32::System::Memory::{MEM_IMAGE, MEM_MAPPED, MEMORY_BASIC_INFORMATION, VirtualQuery};
use windows_sys::Win32::System::ProcessStatus::{
    K32GetMappedFileNameW, K32GetWsChangesEx, K32InitializeProcessForWsWatch, PSAPI_WS_WATCH_INFORMATION_EX,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenThread, THREAD_QUERY_LIMITED_INFORMATION};

use crate::stacks::name_of;

/// The granule the memory and code lookups are kept by (the allocation
/// granularity: one allocation never shares one).
const GRANULE: usize = 64 << 10;
/// How long a granule's memory name is trusted before it is looked up again
/// (memory is freed and made again at the same addresses).
const FRESH: Duration = Duration::from_millis(500);

/// Reads `VIVIVI_WS_WATCH` and, if set, starts the watch (it needs the
/// sampler's frame clock, [`crate::sample_long_frames`]).
pub fn ws_watch_on_switch() {
    let clock = crate::sampler::frame_clock();
    let Some(path) = std::env::var_os("VIVIVI_WS_WATCH").filter(|p| !p.is_empty()) else {
        return;
    };
    let Some(clock) = clock else {
        tracing::warn!("VIVIVI_WS_WATCH: no frame clock; not started");
        return;
    };
    // SAFETY: a plain call on this process.
    if unsafe { K32InitializeProcessForWsWatch(GetCurrentProcess()) } == 0 {
        // SAFETY: a plain call.
        let error = unsafe { GetLastError() };
        tracing::warn!(error, "VIVIVI_WS_WATCH: InitializeProcessForWsWatch failed; not started");
        return;
    }
    let file = match std::fs::File::create(&path) {
        Ok(file) => file,
        Err(error) => {
            tracing::warn!(%error, ?path, "VIVIVI_WS_WATCH: the file could not be made; not started");
            return;
        }
    };
    let spawned = std::thread::Builder::new()
        .name("vivivi-ws-watch".into())
        .spawn(move || Watch::new(file).run(clock));
    match spawned {
        Ok(_) => tracing::info!(?path, "VIVIVI_WS_WATCH: page faults by memory, thread and code, per frame"),
        Err(error) => tracing::warn!(%error, "VIVIVI_WS_WATCH: no thread"),
    }
}

struct Watch {
    out: std::io::BufWriter<std::fs::File>,
    records: Vec<PSAPI_WS_WATCH_INFORMATION_EX>,
    memory: HashMap<usize, (u32, Instant)>,
    code: HashMap<usize, u32>,
    threads: HashMap<usize, (u32, Instant)>,
    names: Vec<String>,
    named: HashMap<String, u32>,
    frame: u64,
    counts: HashMap<(u32, u32, u32), u64>,
}

impl Watch {
    fn new(file: std::fs::File) -> Watch {
        let mut out = std::io::BufWriter::with_capacity(1 << 20, file);
        let _ = writeln!(out, "frame,memory,thread,code,pages");
        Watch {
            out,
            records: vec![PSAPI_WS_WATCH_INFORMATION_EX::default(); 1 << 16],
            memory: HashMap::new(),
            code: HashMap::new(),
            threads: HashMap::new(),
            names: Vec::new(),
            named: HashMap::new(),
            frame: 0,
            counts: HashMap::new(),
        }
    }

    fn id(&mut self, name: String) -> u32 {
        if let Some(&id) = self.named.get(&name) {
            return id;
        }
        let id = self.names.len() as u32;
        self.names.push(name.clone());
        self.named.insert(name, id);
        id
    }

    fn run(mut self, clock: fn() -> Option<(u64, u64)>) {
        let mut flushed = Instant::now();
        loop {
            let frame = clock().map_or(0, |(frame, _)| frame);
            if frame != self.frame {
                self.write_frame();
                self.frame = frame;
            }
            self.read();
            if flushed.elapsed() > Duration::from_secs(1) {
                let _ = self.out.flush();
                flushed = Instant::now();
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn read(&mut self) {
        let mut size = (self.records.len() * size_of::<PSAPI_WS_WATCH_INFORMATION_EX>()) as u32;
        // SAFETY: the buffer holds `size` bytes of records.
        let ok = unsafe { K32GetWsChangesEx(GetCurrentProcess(), self.records.as_mut_ptr(), &mut size) };
        if ok == 0 {
            // SAFETY: a plain call.
            if unsafe { GetLastError() } == ERROR_INSUFFICIENT_BUFFER {
                let wanted = size as usize / size_of::<PSAPI_WS_WATCH_INFORMATION_EX>() + 1024;
                self.records.resize(wanted.max(self.records.len() * 2), PSAPI_WS_WATCH_INFORMATION_EX::default());
            }
            return;
        }
        let now = Instant::now();
        let mut i = 0;
        while i < self.records.len() {
            let record = self.records[i];
            let (pc, va) = (record.BasicInfo.FaultingPc as usize, record.BasicInfo.FaultingVa as usize);
            if pc == 0 {
                // The end; its address field counts the records lost.
                if va != 0 {
                    let lost = self.id("lost".into());
                    *self.counts.entry((lost, lost, lost)).or_default() += va as u64;
                }
                break;
            }
            let memory = self.memory_of(va, now);
            let thread = self.thread_of(record.FaultingThreadId);
            let code = self.code_of(pc);
            *self.counts.entry((memory, thread, code)).or_default() += 1;
            i += 1;
        }
        // Cleared, so that what a later read leaves unwritten is never read as a record.
        let end = (i + 1).min(self.records.len());
        self.records[..end].fill(PSAPI_WS_WATCH_INFORMATION_EX::default());
    }

    fn write_frame(&mut self) {
        let frame = self.frame;
        for ((memory, thread, code), pages) in self.counts.drain() {
            let names = &self.names;
            let _ = writeln!(
                self.out,
                "{frame},{},{},{},{pages}",
                names[memory as usize], names[thread as usize], names[code as usize]
            );
        }
    }

    fn memory_of(&mut self, va: usize, now: Instant) -> u32 {
        let granule = va / GRANULE;
        if let Some(&(id, at)) = self.memory.get(&granule)
            && now.duration_since(at) < FRESH
        {
            return id;
        }
        let name = memory_name(va);
        let id = self.id(name);
        self.memory.insert(granule, (id, now));
        id
    }

    fn code_of(&mut self, pc: usize) -> u32 {
        let granule = pc / GRANULE;
        if let Some(&id) = self.code.get(&granule) {
            return id;
        }
        let name = module_name(pc).unwrap_or_else(|| "kernel".into());
        let id = self.id(name);
        self.code.insert(granule, id);
        id
    }

    fn thread_of(&mut self, tid: usize) -> u32 {
        let now = Instant::now();
        // An unnamed thread is asked again after a second: threads name themselves after they start.
        if let Some(&(id, at)) = self.threads.get(&tid)
            && (self.names[id as usize] != "unnamed" || now.duration_since(at) < Duration::from_secs(1))
        {
            return id;
        }
        // SAFETY: opens a thread of this process for its name; closed below.
        let handle = unsafe { OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, tid as u32) };
        let name = if handle.is_null() {
            String::new()
        } else {
            let name = name_of(handle);
            // SAFETY: opened above.
            unsafe { CloseHandle(handle) };
            name
        };
        let name = name.trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ').to_owned();
        let named = !name.is_empty();
        let id = self.id(if named { name } else { "unnamed".into() });
        self.threads.insert(tid, (id, now));
        id
    }
}

/// The module of an image's page, the file of a mapped view's (`mapped`
/// with none), or `private`.
fn memory_name(va: usize) -> String {
    // SAFETY: a zeroed MEMORY_BASIC_INFORMATION is valid; the query reads no memory.
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: as above.
    let got = unsafe { VirtualQuery(va as *const _, &mut info, size_of::<MEMORY_BASIC_INFORMATION>()) };
    if got == 0 {
        return "gone".into();
    }
    if info.Type == MEM_IMAGE {
        return module_name(va).map_or_else(|| "image".into(), |m| format!("image {m}"));
    }
    if info.Type == MEM_MAPPED {
        let mut path = [0u16; 520];
        // SAFETY: the buffer's length is passed.
        let len = unsafe { K32GetMappedFileNameW(GetCurrentProcess(), va as *const _, path.as_mut_ptr(), path.len() as u32) };
        if len == 0 {
            return "mapped".into();
        }
        let path = String::from_utf16_lossy(&path[..len as usize]);
        return format!("mapped {}", path.rsplit('\\').next().unwrap_or(&path));
    }
    "private".into()
}

/// The file name of the module holding `address`.
fn module_name(address: usize) -> Option<String> {
    let mut module: HMODULE = std::ptr::null_mut();
    // SAFETY: looks up the module containing `address`; no reference taken.
    let found = unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            address as *const u16,
            &mut module,
        )
    };
    if found == 0 {
        return None;
    }
    let mut path = [0u16; 260];
    // SAFETY: a loaded module; the buffer's length is passed.
    let len = unsafe { GetModuleFileNameW(module, path.as_mut_ptr(), path.len() as u32) };
    let path = String::from_utf16_lossy(&path[..len as usize]);
    Some(path.rsplit('\\').next().unwrap_or(&path).to_owned())
}
