//! The processor time of each thread of the process, for the slow-frame
//! file (`crate::slowframes`; nothing when it is not asked for): per frame
//! the milliseconds of three kinds of thread and the busiest thread of each
//! kind, and every few seconds each thread's total, to a file beside it.
//!
//! The kinds, by where the thread started (its start address's module):
//! the title's (a title image, or no module: what the title made), ours
//! (our executable: what we started with a name), and the others (the
//! system's and the driver's modules, under the Windows directory, the
//! driver store or our executable's directory, such as the D3D12 runtime
//! beside it).
//!
//! The time is the thread's cycles (`QueryThreadCycleTime`), which the
//! system counts at each switch, so a frame's share is exact, not sampled
//! at the clock's tick as the process's processor time is. Cycles are the
//! processor's time-stamp counter's, turned into milliseconds by its rate
//! against our performance counter since the file was opened.
//!
//! Threads are found by a thread of ours, `vivivi-slow-threads`, which
//! looks at the system's list every half second (that list holds every
//! thread of the system and takes a while to walk); a frame only reads the
//! cycles of the threads found. The list is read into one buffer kept for
//! the process's life ([`ids`]): a Toolhelp snapshot, as before, made and
//! mapped a section of its own each time, and the pages it faulted (about
//! 600 a frame on average in run ws-b, 10 Dec, `VIVIVI_WS_WATCH`) were load
//! a timed run carried and play does not.

use std::sync::Mutex;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HMODULE};

/// The kinds of thread ([`Thread::class`]).
pub(crate) const TITLE: usize = 0;
pub(crate) const OURS: usize = 1;
pub(crate) const OTHER: usize = 2;

struct Thread {
    id: u32,
    handle: HANDLE,
    class: usize,
    /// Its name (`SetThreadDescription`), if any, and its start module.
    name: String,
    module: String,
    /// Its cycles at the last read, and those since it was found.
    cycles: u64,
    total: u64,
    /// Its kernel time at the last read (100 ns units).
    kernel: u64,
    /// Not in the system's list at the last look: read once more, then
    /// dropped.
    gone: bool,
}

// SAFETY: a thread handle may be used from any thread.
unsafe impl Send for Thread {}

static THREADS: Mutex<Vec<Thread>> = Mutex::new(Vec::new());

fn threads() -> std::sync::MutexGuard<'static, Vec<Thread>> {
    THREADS.lock().unwrap_or_else(|e| e.into_inner())
}

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn QueryThreadCycleTime(thread: HANDLE, cycles: *mut u64) -> i32;
}

#[link(name = "ntdll", kind = "raw-dylib")]
unsafe extern "system" {
    fn NtQueryInformationThread(thread: HANDLE, class: u32, info: *mut u8, length: u32, returned: *mut u32) -> i32;
    fn NtQuerySystemInformation(class: u32, info: *mut u8, length: u32, returned: *mut u32) -> i32;
}

/// The ids of the process's threads now: the system's process list
/// (`NtQuerySystemInformation`, `SystemProcessInformation`) read into one
/// buffer, kept and grown as the list grows, never given back, so a look
/// after the first faults no new pages.
fn ids() -> Vec<u32> {
    use windows_sys::Win32::System::WindowsProgramming::{SYSTEM_PROCESS_INFORMATION, SYSTEM_THREAD_INFORMATION};
    const SYSTEM_PROCESS_INFORMATION_CLASS: u32 = 5;
    const STATUS_INFO_LENGTH_MISMATCH: i32 = 0xC000_0004_u32 as i32;
    // Words, so the records the system writes are aligned.
    static BUFFER: Mutex<Vec<u64>> = Mutex::new(Vec::new());
    let mut buffer = BUFFER.lock().unwrap_or_else(|e| e.into_inner());
    if buffer.is_empty() {
        buffer.resize((1 << 20) / 8, 0);
    }
    let me = std::process::id() as usize;
    for _ in 0..4 {
        let bytes = buffer.len() * 8;
        let mut returned = 0u32;
        // SAFETY: the buffer holds `bytes` bytes.
        let status = unsafe {
            NtQuerySystemInformation(SYSTEM_PROCESS_INFORMATION_CLASS, buffer.as_mut_ptr().cast(), bytes as u32, &mut returned)
        };
        if status == STATUS_INFO_LENGTH_MISMATCH {
            let wanted = (returned as usize).max(bytes) + bytes / 2;
            buffer.resize(wanted.div_ceil(8), 0);
            continue;
        }
        if status < 0 {
            return Vec::new();
        }
        let end = if returned == 0 { bytes } else { (returned as usize).min(bytes) };
        let at = buffer.as_ptr().cast::<u8>();
        let (process_size, thread_size) = (size_of::<SYSTEM_PROCESS_INFORMATION>(), size_of::<SYSTEM_THREAD_INFORMATION>());
        let mut offset = 0;
        while offset + process_size <= end {
            // SAFETY: a whole record inside what the system wrote; records are 8-byte aligned.
            let process = unsafe { &*at.add(offset).cast::<SYSTEM_PROCESS_INFORMATION>() };
            if process.UniqueProcessId as usize == me {
                let n = process.NumberOfThreads as usize;
                if offset + process_size + n * thread_size > end {
                    return Vec::new();
                }
                // SAFETY: the process's thread records follow it, all inside what was written.
                let threads = unsafe { at.add(offset + process_size).cast::<SYSTEM_THREAD_INFORMATION>() };
                // SAFETY: as above.
                return (0..n).map(|i| unsafe { (*threads.add(i)).ClientId.UniqueThread } as usize as u32).collect();
            }
            if process.NextEntryOffset == 0 {
                break;
            }
            offset += process.NextEntryOffset as usize;
        }
        return Vec::new();
    }
    Vec::new()
}

/// A module's path, lower case.
fn module_path(module: HMODULE) -> String {
    let mut buffer = [0u16; 520];
    // SAFETY: a sized buffer.
    let n = unsafe {
        windows_sys::Win32::System::LibraryLoader::GetModuleFileNameW(module, buffer.as_mut_ptr(), buffer.len() as u32)
    };
    String::from_utf16_lossy(&buffer[..n as usize]).to_lowercase()
}

/// A thread's kind ([`TITLE`], [`OURS`], [`OTHER`]) and its start
/// module's file name, by its start address.
fn classify(handle: HANDLE) -> (usize, String) {
    use windows_sys::Win32::System::LibraryLoader::{
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleHandleExW,
        GetModuleHandleW,
    };
    const THREAD_QUERY_SET_WIN32_START_ADDRESS: u32 = 9;
    let mut start = 0usize;
    // SAFETY: writes one pointer-sized start address.
    let status = unsafe {
        NtQueryInformationThread(
            handle,
            THREAD_QUERY_SET_WIN32_START_ADDRESS,
            (&raw mut start).cast(),
            size_of::<usize>() as u32,
            std::ptr::null_mut(),
        )
    };
    if status < 0 || start == 0 {
        return (OTHER, "(start unknown)".to_owned());
    }
    let mut module: HMODULE = std::ptr::null_mut();
    // SAFETY: looks up the module holding an address, taking no reference.
    let found = unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            start as *const u16,
            &mut module,
        )
    } != 0;
    if !found || module.is_null() {
        return (TITLE, "(no module)".to_owned());
    }
    // SAFETY: our executable's module.
    let exe = unsafe { GetModuleHandleW(std::ptr::null()) };
    let path = module_path(module);
    let file = path.rsplit('\\').next().unwrap_or(&path).to_owned();
    if module == exe {
        return (OURS, file);
    }
    let exe_path = module_path(exe);
    let exe_dir = exe_path.rsplit_once('\\').map_or("", |(dir, _)| dir);
    let windows = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_owned()).to_lowercase();
    if path.starts_with(&windows) || path.contains("\\driverstore\\") || (!exe_dir.is_empty() && path.starts_with(exe_dir)) {
        (OTHER, file)
    } else {
        (TITLE, file)
    }
}

/// The name a thread was given, if any.
fn name_of(handle: HANDLE) -> String {
    use windows_sys::Win32::System::Threading::GetThreadDescription;
    // SAFETY: the description is the system's string, freed with `LocalFree`.
    unsafe {
        let mut text: *mut u16 = std::ptr::null_mut();
        if GetThreadDescription(handle, &mut text) < 0 || text.is_null() {
            return String::new();
        }
        let mut n = 0;
        while *text.add(n) != 0 && n < 256 {
            n += 1;
        }
        let name = String::from_utf16_lossy(std::slice::from_raw_parts(text, n));
        windows_sys::Win32::Foundation::LocalFree(text.cast());
        name
    }
}

/// A thread's time in the kernel so far, in 100 ns units (the system counts it by clock ticks).
fn kernel_of(handle: HANDLE) -> u64 {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::GetThreadTimes;
    let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
    // SAFETY: an open handle with query rights and four valid out pointers.
    unsafe { GetThreadTimes(handle, &mut created, &mut exited, &mut kernel, &mut user) };
    (u64::from(kernel.dwHighDateTime) << 32) | u64::from(kernel.dwLowDateTime)
}

fn cycles_of(handle: HANDLE) -> u64 {
    let mut cycles = 0u64;
    // SAFETY: an open handle with query rights.
    unsafe { QueryThreadCycleTime(handle, &mut cycles) };
    cycles
}

/// Looks at the system's list once: threads not known yet are opened and
/// kept, those gone are marked.
fn look() {
    use windows_sys::Win32::System::Threading::{OpenThread, THREAD_QUERY_INFORMATION, THREAD_QUERY_LIMITED_INFORMATION};
    let now = ids();
    if now.is_empty() {
        return;
    }
    let known: std::collections::HashSet<u32> = threads().iter().map(|t| t.id).collect();
    let mut found = Vec::new();
    for &id in now.iter().filter(|id| !known.contains(id)) {
        // SAFETY: a thread of this process; the handle is kept and closed
        // when the thread is dropped.
        let handle = unsafe { OpenThread(THREAD_QUERY_INFORMATION | THREAD_QUERY_LIMITED_INFORMATION, 0, id) };
        if handle.is_null() {
            continue;
        }
        let (class, module) = classify(handle);
        found.push(Thread { id, handle, class, name: name_of(handle), module, cycles: cycles_of(handle), total: 0, kernel: kernel_of(handle), gone: false });
    }
    let now: std::collections::HashSet<u32> = now.into_iter().collect();
    let mut threads = threads();
    for t in threads.iter_mut() {
        if !now.contains(&t.id) {
            t.gone = true;
        }
    }
    threads.extend(found);
}

/// Starts the thread that finds threads, once, and looks once at once.
pub(crate) fn start() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        look();
        let _ = std::thread::Builder::new().name("vivivi-slow-threads".into()).spawn(|| {
            loop {
                std::thread::sleep(std::time::Duration::from_millis(500));
                look();
            }
        });
    });
}

/// One kind's cycles since the last [`read`]: all its threads', and its
/// busiest two threads' with their ids.
#[derive(Default, Clone, Copy)]
pub(crate) struct Kind {
    pub(crate) cycles: u64,
    pub(crate) top: (u64, u32),
    pub(crate) second: (u64, u32),
    pub(crate) threads: u32,
    /// Kernel time since the last read, 100 ns units: all its threads', and its busiest thread's.
    pub(crate) kernel: u64,
    pub(crate) top_kernel: u64,
}

/// The cycles of each kind since the last read; threads gone are dropped.
pub(crate) fn read() -> [Kind; 3] {
    let mut kinds = [Kind::default(); 3];
    let mut threads = threads();
    for t in threads.iter_mut() {
        let now = cycles_of(t.handle);
        let d = now.saturating_sub(t.cycles);
        (t.cycles, t.total) = (now.max(t.cycles), t.total + d);
        let kernel = kernel_of(t.handle);
        let dk = kernel.saturating_sub(t.kernel);
        t.kernel = kernel.max(t.kernel);
        let k = &mut kinds[t.class];
        k.cycles += d;
        k.kernel += dk;
        k.threads += 1;
        if d > k.top.0 {
            (k.second, k.top) = (k.top, (d, t.id));
            k.top_kernel = dk;
        } else if d > k.second.0 {
            k.second = (d, t.id);
        }
    }
    threads.retain(|t| {
        if t.gone {
            // SAFETY: our handle, not used again.
            unsafe { CloseHandle(t.handle) };
        }
        !t.gone
    });
    kinds
}

/// What threads are known to do, said by the layer's entry points that run on them
/// ([`role`]): the thread's id, the role and its calls so far. The title names none of its
/// threads, and all of them start in one routine, so this is what tells them apart in the
/// threads file.
static ROLES: Mutex<Vec<(u32, &'static str, std::sync::Arc<std::sync::atomic::AtomicU64>)>> = Mutex::new(Vec::new());

thread_local! {
    /// This thread's roles and their counters ([`ROLES`]).
    static MINE: std::cell::RefCell<Vec<(&'static str, std::sync::Arc<std::sync::atomic::AtomicU64>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// This thread does `name` (once more): counted for the threads file, where an unnamed
/// thread is listed by its roles.
pub(crate) fn role(name: &'static str) {
    MINE.with_borrow_mut(|mine| {
        if let Some((_, calls)) = mine.iter().find(|(n, _)| std::ptr::eq(n.as_ptr(), name.as_ptr())) {
            calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            return;
        }
        let calls = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(1));
        mine.push((name, calls.clone()));
        // SAFETY: no preconditions.
        let id = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
        ROLES.lock().unwrap_or_else(|e| e.into_inner()).push((id, name, calls));
    });
}

/// The roles of thread `id`, each with its calls so far.
fn roles_of(id: u32) -> String {
    let roles = ROLES.lock().unwrap_or_else(|e| e.into_inner());
    let mine: Vec<String> = roles
        .iter()
        .filter(|r| r.0 == id)
        .map(|r| format!("{} x{}", r.1, r.2.load(std::sync::atomic::Ordering::Relaxed)))
        .collect();
    mine.join(" / ")
}

/// Each thread's cycles since it was found, as lines of the threads file:
/// `frame,id,kind,module,name,ms` (`hz`: cycles a second). A thread without a name is
/// listed by its roles ([`role`]).
pub(crate) fn totals(frame: u64, hz: f64) -> String {
    let kind = ["title", "ours", "other"];
    let mut out = String::new();
    for t in threads().iter() {
        let name = if t.name.is_empty() { roles_of(t.id) } else { t.name.clone() };
        let name: String = name.chars().map(|c| if c == ',' || c.is_control() { ' ' } else { c }).collect();
        let module: String = t.module.chars().map(|c| if c == ',' { ' ' } else { c }).collect();
        out += &format!("{frame},{},{},{module},{name},{:.1}\n", t.id, kind[t.class], t.total as f64 * 1e3 / hz);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The process list's records are the sizes the system writes on x64.
    #[test]
    fn the_records_are_the_systems_sizes() {
        use windows_sys::Win32::System::WindowsProgramming::{SYSTEM_PROCESS_INFORMATION, SYSTEM_THREAD_INFORMATION};
        assert_eq!(size_of::<SYSTEM_PROCESS_INFORMATION>(), 0x100);
        assert_eq!(size_of::<SYSTEM_THREAD_INFORMATION>(), 0x50);
    }

    /// The look finds this thread and one started after it, and twice in a row.
    #[test]
    fn the_look_finds_this_process_threads() {
        // SAFETY: a plain call.
        let me = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
        let (tx, rx) = std::sync::mpsc::channel();
        let (stop_tx, stop_rx) = std::sync::mpsc::channel::<()>();
        let other = std::thread::spawn(move || {
            // SAFETY: a plain call.
            tx.send(unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() }).unwrap();
            let _ = stop_rx.recv();
        });
        let other_id = rx.recv().unwrap();
        for _ in 0..2 {
            let ids = ids();
            assert!(ids.contains(&me), "{me} not in {ids:?}");
            assert!(ids.contains(&other_id), "{other_id} not in {ids:?}");
        }
        stop_tx.send(()).unwrap();
        other.join().unwrap();
    }
}
