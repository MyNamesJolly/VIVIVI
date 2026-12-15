//! Where the time goes, by sampling (diagnostics builds): `VIVIVI_SAMPLE=1`
//! starts a thread that reads every thread's stack some 200 times a second
//! (`VIVIVI_SAMPLE=<hz>` for another rate), the way [`crate::stacks`] does
//! for a single dump. Every `VIVIVI_SAMPLE_REPORT` seconds (10) it prints
//! which threads were busy and, for the busiest, the functions their time
//! went to (on their own and with what they called), and where they waited.
//! It also writes every stack seen so far as folded stacks
//! (`thread;outer;...;inner count`, the input of flamegraph tools such as
//! inferno or speedscope) to `samples-<start>.folded` in the run's data
//! folder (`VIVIVI_SAMPLE_OUT` names another folder).
//!
//! A thread that used no processor time since the last tick is waiting:
//! its stack is read only every tenth such tick and counted ten times, so
//! waits cost little and still weigh what they took. Names come from the
//! PDBs dbghelp finds (ours, the system's); code without one (the title's
//! image) is named by module and the start of its function
//! (`module!fn_<rva>`, from the image's unwind table), which is the same
//! name every time the function is hit.
//!
//! A thread is suspended only while its context is read and the top of its
//! stack copied; the walk runs on the copy once it is resumed ([`Walker`]).

use std::collections::HashMap;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::Debug::{
    IMAGEHLP_LINEW64, RtlLookupFunctionEntry, SYMBOL_INFOW, SYMOPT_DEFERRED_LOADS, SYMOPT_LOAD_LINES, SYMOPT_UNDNAME,
    SymFromAddrW, SymGetLineFromAddrW64,
    SymInitializeW, SymRefreshModuleList, SymSetOptions,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentProcessId, GetCurrentThreadId, OpenThread, THREAD_GET_CONTEXT,
    THREAD_QUERY_INFORMATION, THREAD_SUSPEND_RESUME,
};
use windows_sys::Win32::System::WindowsProgramming::QueryThreadCycleTime;

use crate::crash::{MAX_FRAMES, locate};
use crate::stacks::name_of;

/// A waiting thread's stack is read every this many ticks, and counts this
/// many samples.
const WAIT_EVERY: u32 = 10;
/// Processor cycles since the last tick above which a thread was working,
/// not just woken by the last stack read (some 50 µs at 5 GHz).
const BUSY_CYCLES: u64 = 250_000;
/// Threads, and functions per thread, in a report.
const TOP_THREADS: usize = 6;
const TOP_FUNCTIONS: usize = 14;
const TOP_WAITS: usize = 5;

/// The frame clock of the long-frame capture: the frame being built and its
/// age in microseconds ([`sample_long_frames`]).
type FrameClock = fn() -> Option<(u64, u64)>;
static FRAME_CLOCK: std::sync::OnceLock<FrameClock> = std::sync::OnceLock::new();

/// Gives the sampler the frame clock that `VIVIVI_SAMPLE_LONG=<ms>` needs:
/// with it the sampler reads no stacks until a frame has run that long,
/// then reads every thread's until the frame ends and writes that frame's
/// stacks alone to `<out stem>-long-f<frame>-<ms>ms.folded`.
pub fn sample_long_frames(clock: FrameClock) {
    let _ = FRAME_CLOCK.set(clock);
}

/// The frame clock [`sample_long_frames`] was given, if any.
pub(crate) fn frame_clock() -> Option<FrameClock> {
    FRAME_CLOCK.get().copied()
}

/// Reads `VIVIVI_SAMPLE` and, if set, starts the sampler; `data_dir` is
/// where the folded stacks go unless `VIVIVI_SAMPLE_OUT` says otherwise.
pub fn sample_on_switch(data_dir: &std::path::Path) {
    let long = std::env::var("VIVIVI_SAMPLE_LONG")
        .ok()
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|&ms| ms >= 1.0 || ms == 0.0)
        .zip(FRAME_CLOCK.get().copied());
    let switch = match std::env::var("VIVIVI_SAMPLE") {
        Ok(switch) => switch,
        Err(_) if long.is_some() => "250".to_owned(),
        Err(_) => return,
    };
    let hz = match switch.trim().parse::<f64>() {
        Ok(n) if n > 1.0 => n.min(2000.0),
        Ok(n) if n > 0.0 => 200.0,
        _ => return,
    };
    let every = std::env::var("VIVIVI_SAMPLE_REPORT")
        .ok()
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|&s| s >= 1.0)
        .unwrap_or(10.0);
    let dir = std::env::var_os("VIVIVI_SAMPLE_OUT").map_or_else(|| data_dir.to_owned(), Into::into);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let out = dir.join(format!("samples-{stamp}.folded"));
    let spawned = std::thread::Builder::new()
        .name("vivivi-sampler".into())
        .spawn(move || {
            let sampler = Sampler::new(hz, Duration::from_secs_f64(every), out);
            match long {
                Some((ms, clock)) => sampler.run_long(clock, (ms * 1e3) as u64),
                None => sampler.run(),
            }
        });
    if let Err(e) = spawned {
        tracing::warn!(error = %e, "VIVIVI_SAMPLE: no sampler thread");
    }
}

struct Tracked {
    handle: HANDLE,
    name: String,
    cycles: u64,
    idle: u32,
    /// Ticks this window: on the processor, and samples counted waiting.
    ran: u64,
    waited: u64,
}

/// One window's samples: (thread, waiting, stack leaf first) -> count.
type Window = HashMap<(u32, bool, Vec<u64>), u64>;

struct Sampler {
    period: Duration,
    report_every: Duration,
    out: std::path::PathBuf,
    threads: HashMap<u32, Tracked>,
    window: Window,
    ticks: u64,
    /// Time the sampler itself spent reading stacks this window.
    cost: Duration,
    /// Every stack so far, folded and named.
    folded: HashMap<String, u64>,
    names: Names,
    walker: Walker,
    /// Reports written so far (the numbered window files).
    windows: u32,
    /// A waiting thread's stack is read every this many ticks.
    wait_every: u32,
}

impl Sampler {
    fn new(hz: f64, report_every: Duration, out: std::path::PathBuf) -> Sampler {
        Sampler {
            period: Duration::from_secs_f64(1.0 / hz),
            report_every,
            out,
            threads: HashMap::new(),
            window: Window::new(),
            ticks: 0,
            cost: Duration::ZERO,
            folded: HashMap::new(),
            names: Names::default(),
            walker: Walker::default(),
            windows: 0,
            wait_every: WAIT_EVERY,
        }
    }

    fn run(mut self) {
        // SAFETY: plain query.
        let me = unsafe { GetCurrentThreadId() };
        eprintln!(
            "VIVIVI: sampling every thread at {:.0} Hz, a report every {:.0} s; folded stacks to {}",
            1.0 / self.period.as_secs_f64(),
            self.report_every.as_secs_f64(),
            self.out.display()
        );
        let (mut listed, mut reported) = (Instant::now() - Duration::from_secs(10), Instant::now());
        let mut next = Instant::now();
        loop {
            if listed.elapsed() >= Duration::from_secs(1) {
                self.list_threads(me);
                listed = Instant::now();
            }
            let began = Instant::now();
            self.tick();
            self.cost += began.elapsed();
            if reported.elapsed() >= self.report_every {
                self.report(reported.elapsed());
                reported = Instant::now();
            }
            next += self.period;
            let now = Instant::now();
            if next > now {
                std::thread::sleep(next - now);
            } else {
                // Behind (a long tick or report): start counting again.
                next = now;
            }
        }
    }

    /// `VIVIVI_SAMPLE_LONG`: stacks only of frames that run `over_us` or
    /// longer, from then until the frame ends, one file a frame.
    ///
    /// `VIVIVI_SAMPLE_LONG=0` (`over_us` 0): every frame whole. The ticks
    /// then run on without a look at the frame's age, so they fall anywhere
    /// in a frame. With an age to wait for they do not: the wait for it (4 ms
    /// steps), the tick that only takes the counts and the first sleep leave
    /// the start of every frame unread (5 to 9 ms at 500 Hz, run m2-smp-p,
    /// 10 Dec), so what a frame does first is missing from its file.
    fn run_long(mut self, clock: FrameClock, over_us: u64) {
        let whole = over_us == 0;
        let mut based = false;
        // SAFETY: plain query.
        let me = unsafe { GetCurrentThreadId() };
        eprintln!(
            "VIVIVI: sampling frames over {:.0} ms at {:.0} Hz; folded stacks beside {}",
            over_us as f64 / 1e3,
            1.0 / self.period.as_secs_f64(),
            self.out.display()
        );
        self.wait_every = 3;
        let mut listed = Instant::now() - Duration::from_secs(10);
        // The long frame being read: its number and its age when last seen.
        let mut event: Option<(u64, u64)> = None;
        loop {
            let at = clock();
            if let Some((frame, age)) = event
                && at.map(|a| a.0) != Some(frame)
            {
                self.long_done(frame, age);
                event = None;
            }
            match at {
                Some((frame, age)) if age >= over_us => {
                    if whole && listed.elapsed() >= Duration::from_secs(1) {
                        self.list_threads(me);
                        listed = Instant::now();
                    }
                    if event.is_none() && !(whole && based) {
                        based = true;
                        // Cycle counts from now, and every waiting thread read at the first tick.
                        for t in self.threads.values_mut() {
                            // SAFETY: a thread handle with query rights.
                            unsafe { QueryThreadCycleTime(t.handle, &mut t.cycles) };
                            (t.idle, t.ran, t.waited) = (self.wait_every - 1, 0, 0);
                        }
                        self.window.clear();
                        (self.ticks, self.cost) = (0, Duration::ZERO);
                    } else {
                        let began = Instant::now();
                        self.tick();
                        self.cost += began.elapsed();
                    }
                    event = Some((frame, age));
                    std::thread::sleep(self.period);
                }
                _ => {
                    if listed.elapsed() >= Duration::from_secs(1) {
                        self.list_threads(me);
                        listed = Instant::now();
                    }
                    std::thread::sleep(Duration::from_millis(4));
                }
            }
        }
    }

    /// Writes the stacks read during long frame `frame` (last seen `age_us` old).
    fn long_done(&mut self, frame: u64, age_us: u64) {
        let window = std::mem::take(&mut self.window);
        if self.ticks == 0 || window.is_empty() {
            return;
        }
        self.names.refresh();
        let mut body = String::new();
        for ((id, waiting, frames), n) in window {
            let name = self.threads.get(&id).map_or_else(|| format!("thread {id}"), |t| label(id, &t.name));
            let mut line = name.replace(';', ",");
            for &pc in frames.iter().rev() {
                line.push(';');
                line.push_str(&self.names.of(pc).replace(';', ","));
            }
            if waiting {
                line.push_str(";[waiting]");
            }
            body.push_str(&line);
            body.push_str(&format!(" {n}\n"));
        }
        let stem = self.out.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned());
        let path = self.out.with_file_name(format!("{stem}-long-f{frame}-{}ms.folded", age_us / 1000));
        match std::fs::write(&path, body) {
            Ok(()) => eprintln!(
                "VIVIVI: long frame {frame} ({} ms): {} ticks, the sampler took {:.0} ms; stacks in {}",
                age_us / 1000,
                self.ticks,
                self.cost.as_secs_f64() * 1e3,
                path.display()
            ),
            Err(e) => eprintln!("VIVIVI: long frame stacks not written to {}: {e}", path.display()),
        }
        (self.ticks, self.cost) = (0, Duration::ZERO);
    }

    /// Opens threads that started since the last look, closes those gone.
    fn list_threads(&mut self, me: u32) {
        // SAFETY: plain queries and a snapshot of this process's threads.
        let (process, snapshot) = unsafe { (GetCurrentProcessId(), CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)) };
        if snapshot == INVALID_HANDLE_VALUE {
            return;
        }
        let mut alive = Vec::new();
        // SAFETY: zeroed is a valid THREADENTRY32; its size is set before use.
        let mut entry: THREADENTRY32 = unsafe { std::mem::zeroed() };
        entry.dwSize = size_of::<THREADENTRY32>() as u32;
        // SAFETY: `snapshot` is open; `entry` is sized.
        let mut more = unsafe { Thread32First(snapshot, &mut entry) } != 0;
        while more {
            if entry.th32OwnerProcessID == process && entry.th32ThreadID != me {
                alive.push(entry.th32ThreadID);
            }
            // SAFETY: as above.
            more = unsafe { Thread32Next(snapshot, &mut entry) } != 0;
        }
        // SAFETY: we opened it.
        unsafe { CloseHandle(snapshot) };
        self.threads.retain(|id, t| {
            let keep = alive.contains(id);
            if !keep {
                // SAFETY: opened by us below.
                unsafe { CloseHandle(t.handle) };
            }
            keep
        });
        for id in alive {
            if let Some(t) = self.threads.get_mut(&id) {
                // Threads name themselves after they start.
                if t.name.is_empty() {
                    t.name = name_of(t.handle);
                }
                continue;
            }
            // SAFETY: opens a thread of our own process.
            let handle = unsafe {
                OpenThread(THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_QUERY_INFORMATION, 0, id)
            };
            if handle.is_null() {
                continue;
            }
            let mut cycles = 0;
            // SAFETY: a thread handle with query rights.
            unsafe { QueryThreadCycleTime(handle, &mut cycles) };
            self.threads.insert(
                id,
                Tracked {
                    handle,
                    name: name_of(handle),
                    cycles,
                    idle: 0,
                    ran: 0,
                    waited: 0,
                },
            );
        }
    }

    fn tick(&mut self) {
        self.ticks += 1;
        for (&id, t) in &mut self.threads {
            let mut cycles = 0;
            // SAFETY: a thread handle with query rights.
            if unsafe { QueryThreadCycleTime(t.handle, &mut cycles) } == 0 {
                continue;
            }
            // Reading a stack makes the thread run a little: suspending it
            // has it take a kernel call even out of a wait. So the count is
            // taken again after each read (below), and a thread counts as
            // running only past `BUSY_CYCLES` (some 50 µs of work).
            let ran = cycles.saturating_sub(t.cycles) > BUSY_CYCLES;
            t.cycles = cycles;
            let weight = if ran {
                t.idle = 0;
                t.ran += 1;
                1
            } else {
                t.idle += 1;
                if t.idle % self.wait_every != 0 {
                    continue;
                }
                t.waited += u64::from(self.wait_every);
                u64::from(self.wait_every)
            };
            let frames = self.walker.frames_of(t.handle);
            // SAFETY: as above. The read's own cycles are not the thread's work.
            unsafe { QueryThreadCycleTime(t.handle, &mut t.cycles) };
            if frames.is_empty() {
                continue;
            }
            *self.window.entry((id, !ran, frames)).or_default() += weight;
        }
    }

    fn report(&mut self, took: Duration) {
        self.names.refresh();
        let ticks = self.ticks.max(1) as f64;
        let mut threads: Vec<(u32, String, u64, u64)> = self
            .threads
            .iter_mut()
            .map(|(&id, t)| {
                let row = (id, label(id, &t.name), t.ran, t.waited);
                (t.ran, t.waited) = (0, 0);
                row
            })
            .collect();
        threads.sort_by_key(|t| std::cmp::Reverse(t.2));
        let mut text = format!(
            "VIVIVI: samples (window {}) over {:.1} s: {} ticks ({:.0} Hz), the sampler took {:.1}% of a core; threads by time on the processor:\n",
            self.windows + 1,
            took.as_secs_f64(),
            self.ticks,
            ticks / took.as_secs_f64(),
            self.cost.as_secs_f64() * 100.0 / took.as_secs_f64()
        );
        for (_, name, ran, _) in threads.iter().take(16).filter(|t| t.2 > 0) {
            text.push_str(&format!("  {:5.1}%  {name}\n", *ran as f64 * 100.0 / ticks));
        }
        let window = std::mem::take(&mut self.window);
        for (id, name, ran, waited) in threads.iter().take(TOP_THREADS).filter(|t| t.2 > 0) {
            let (mut own, mut within, mut waits) =
                (HashMap::<String, u64>::new(), HashMap::<String, u64>::new(), HashMap::<String, u64>::new());
            for ((thread, waiting, frames), &n) in &window {
                if thread != id {
                    continue;
                }
                if *waiting {
                    *waits.entry(self.names.wait_site(frames)).or_default() += n;
                    continue;
                }
                *own.entry(self.names.of(frames[0])).or_default() += n;
                // Each function once per stack, however often it recurses.
                let mut seen = Vec::with_capacity(frames.len());
                for &pc in frames {
                    let name = self.names.of(pc);
                    if !seen.contains(&name) {
                        seen.push(name);
                    }
                }
                for name in seen {
                    *within.entry(name).or_default() += n;
                }
            }
            let ran = (*ran).max(1) as f64;
            text.push_str(&format!(
                "  thread {name}: {:.1}% on the processor, {:.1}% waiting\n    on its own (of its processor time):\n",
                ran * 100.0 / ticks,
                *waited as f64 * 100.0 / ticks
            ));
            for (f, n) in top(own, TOP_FUNCTIONS) {
                text.push_str(&format!("      {:5.1}%  {f}\n", n as f64 * 100.0 / ran));
            }
            text.push_str("    with what it called:\n");
            for (f, n) in top(within, TOP_FUNCTIONS) {
                text.push_str(&format!("      {:5.1}%  {f}\n", n as f64 * 100.0 / ran));
            }
            if !waits.is_empty() {
                text.push_str("    waiting in (of all ticks):\n");
                for (f, n) in top(waits, TOP_WAITS) {
                    text.push_str(&format!("      {:5.1}%  {f}\n", n as f64 * 100.0 / ticks));
                }
            }
        }
        eprint!("{text}");
        // All stacks so far, outermost first, for flamegraph tools; this window's alone in a numbered file
        // beside it (`<out stem>-w<n>.folded`), so a stretch of the run can be read on its own.
        self.windows += 1;
        let mut this = String::new();
        for ((id, waiting, frames), n) in window {
            let name = self.threads.get(&id).map_or_else(|| format!("thread {id}"), |t| label(id, &t.name));
            let mut line = name.replace(';', ",");
            for (i, &pc) in frames.iter().enumerate().rev() {
                line.push(';');
                line.push_str(&self.names.of(pc).replace(';', ","));
                // `VIVIVI_SAMPLE_LINES=1`: the source line too (a caller's: its call, pc - 1).
                if lines_on() {
                    line.push_str(&self.names.line(if i == 0 { pc } else { pc - 1 }));
                }
            }
            if waiting {
                line.push_str(";[waiting]");
            }
            this.push_str(&format!("{line} {n}
"));
            *self.folded.entry(line).or_default() += n;
        }
        let mut body = String::new();
        for (line, n) in &self.folded {
            body.push_str(&format!("{line} {n}\n"));
        }
        if let Err(e) = std::fs::write(&self.out, body) {
            eprintln!("VIVIVI: folded stacks not written to {}: {e}", self.out.display());
        }
        let stem = self.out.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned());
        let _ = std::fs::write(self.out.with_file_name(format!("{stem}-w{:03}.folded", self.windows)), this);
        (self.ticks, self.cost) = (0, Duration::ZERO);
    }
}

fn label(id: u32, name: &str) -> String {
    if name.is_empty() { format!("tid {id}") } else { format!("{name} ({id})") }
}

fn top(map: HashMap<String, u64>, n: usize) -> Vec<(String, u64)> {
    let mut rows: Vec<_> = map.into_iter().collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    rows.truncate(n);
    rows
}

/// Function names by address, from dbghelp where it has a symbol that
/// covers the address, else from the module's unwind table.
#[derive(Default)]
struct Names {
    ready: bool,
    cache: HashMap<u64, String>,
    lines: HashMap<u64, String>,
}

/// `VIVIVI_SAMPLE_LINES=1`: frames in the folded stacks carry their source line.
fn lines_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VIVIVI_SAMPLE_LINES").is_ok_and(|v| v.trim() == "1"))
}

impl Names {
    /// Loads the modules that came since (the title's DLLs load late).
    fn refresh(&mut self) {
        // SAFETY: dbghelp is called from this thread only.
        unsafe {
            if !self.ready {
                SymSetOptions(SYMOPT_DEFERRED_LOADS | SYMOPT_UNDNAME | if lines_on() { SYMOPT_LOAD_LINES } else { 0 });
                // Our executable's folder (its PDB is copied beside it) and
                // the system's symbol path, if one is set.
                let mut path = std::env::current_exe()
                    .ok()
                    .and_then(|e| e.parent().map(|p| p.display().to_string()))
                    .unwrap_or_default();
                if let Ok(system) = std::env::var("_NT_SYMBOL_PATH") {
                    path = format!("{path};{system}");
                }
                let wide: Vec<u16> = path.encode_utf16().chain([0]).collect();
                self.ready = SymInitializeW(GetCurrentProcess(), wide.as_ptr(), 1) != 0;
            } else {
                SymRefreshModuleList(GetCurrentProcess());
            }
        }
    }

    /// ` @file:line` of `pc` (the innermost inlined code's line), or nothing.
    fn line(&mut self, pc: u64) -> String {
        if let Some(text) = self.lines.get(&pc) {
            return text.clone();
        }
        let mut text = String::new();
        if self.ready {
            // SAFETY: a sized line record; dbghelp fills it and keeps the name's memory.
            unsafe {
                let mut record: IMAGEHLP_LINEW64 = std::mem::zeroed();
                record.SizeOfStruct = size_of::<IMAGEHLP_LINEW64>() as u32;
                let mut displacement = 0u32;
                if SymGetLineFromAddrW64(GetCurrentProcess(), pc, &mut displacement, &mut record) != 0
                    && !record.FileName.is_null()
                {
                    let len = (0..).take_while(|&i| *record.FileName.add(i) != 0).count();
                    let file = String::from_utf16_lossy(std::slice::from_raw_parts(record.FileName, len));
                    let short = file.rsplit(['\\', '/']).next().unwrap_or(&file).to_owned();
                    text = format!(" @{short}:{}", record.LineNumber);
                }
            }
        }
        self.lines.insert(pc, text.clone());
        text
    }

    fn of(&mut self, pc: u64) -> String {
        if let Some(name) = self.cache.get(&pc) {
            return name.clone();
        }
        let name = self.lookup(pc);
        self.cache.insert(pc, name.clone());
        name
    }

    fn lookup(&self, pc: u64) -> String {
        let module = locate(pc as usize);
        let module = module.split('+').next().unwrap_or(&module).to_owned();
        if self.ready {
            const MAX: usize = 512;
            #[repr(C, align(8))]
            struct Buffer(SYMBOL_INFOW, [u16; MAX]);
            // SAFETY: zeroed is valid; sizes set as dbghelp asks.
            let mut buffer: Buffer = unsafe { std::mem::zeroed() };
            buffer.0.SizeOfStruct = size_of::<SYMBOL_INFOW>() as u32;
            buffer.0.MaxNameLen = MAX as u32;
            let mut displacement = 0u64;
            // SAFETY: the buffer holds MaxNameLen characters past the struct.
            let found = unsafe { SymFromAddrW(GetCurrentProcess(), pc, &mut displacement, &mut buffer.0) } != 0;
            // Only a symbol that covers the address: an export's name with a
            // displacement into whatever follows it says nothing.
            if found && buffer.0.Size > 0 && displacement < u64::from(buffer.0.Size) {
                let len = (buffer.0.NameLen as usize).min(MAX);
                // SAFETY: dbghelp wrote `len` characters from `Name`.
                let name = unsafe { std::slice::from_raw_parts(buffer.0.Name.as_ptr(), len) };
                let mut name = String::from_utf16_lossy(name);
                if name.len() > 140 {
                    let mut cut = 140;
                    while !name.is_char_boundary(cut) {
                        cut -= 1;
                    }
                    name.truncate(cut);
                    name.push('…');
                }
                return format!("{module}!{name}");
            }
        }
        let mut image = 0;
        // SAFETY: looks up the unwind entry covering `pc`, if any.
        let entry = unsafe { RtlLookupFunctionEntry(pc, &mut image, std::ptr::null_mut()) };
        if entry.is_null() || image == 0 {
            return locate(pc as usize);
        }
        // SAFETY: a function table entry of `image`; its first field is the
        // function's start, relative to the image.
        let begin = unsafe { (*entry).BeginAddress };
        format!("{module}!fn_{begin:x}")
    }

    /// Where a waiting stack waits: its first frame outside the system's
    /// waiting and locking code, with the system call it entered.
    fn wait_site(&mut self, frames: &[u64]) -> String {
        let system = |n: &str| {
            let lower = n.to_ascii_lowercase();
            ["ntdll.dll", "kernelbase.dll", "kernel32.dll", "win32u.dll"].iter().any(|m| lower.starts_with(m))
        };
        let leaf = self.of(frames[0]);
        for &pc in frames {
            let name = self.of(pc);
            if !system(&name) {
                return if system(&leaf) { format!("{name} (in {leaf})") } else { name };
            }
        }
        leaf
    }
}


/// Reads other threads' stacks. While a thread is suspended only its
/// context is read and the top of its stack copied, into a buffer made
/// beforehand: no call that could take a lock the suspended thread holds,
/// and no read outside its stack. The walk runs on the copy after the
/// thread is resumed, with the system's lookups, which see every unwind
/// table, those registered at run time included. (Walked while suspended,
/// `RtlLookupFunctionEntry` waited for the loader's table lock held by the
/// suspended thread, and the title hung; walked with a copy of the modules'
/// tables, code registered at run time was not found, the walk went on from
/// a wrong return address, and the unwinder faulted.)
struct Walker {
    stack: Vec<u8>,
}

/// Bytes of a stack copied from its top: deeper frames are not walked.
const STACK_COPY: usize = 128 << 10;

/// `THREAD_BASIC_INFORMATION` (ntddk), for the stack's bounds.
#[repr(C)]
struct BasicInfo {
    exit_status: i32,
    teb: *const usize,
    client_id: [usize; 2],
    affinity: usize,
    priority: i32,
    base_priority: i32,
}

/// `GetThreadContext` and `RtlVirtualUnwind` want a 16-byte aligned context.
#[repr(C, align(16))]
struct Aligned(windows_sys::Win32::System::Diagnostics::Debug::CONTEXT);

impl Default for Walker {
    fn default() -> Walker {
        Walker { stack: vec![0; STACK_COPY] }
    }
}

impl Walker {
    /// The thread's frames, innermost first.
    fn frames_of(&mut self, thread: HANDLE) -> Vec<u64> {
        use windows_sys::Wdk::System::Threading::{NtQueryInformationThread, ThreadBasicInformation};
        use windows_sys::Win32::System::Diagnostics::Debug::{
            CONTEXT_FULL_AMD64, GetThreadContext,
        };
        use windows_sys::Win32::System::Threading::{ResumeThread, SuspendThread};
        let mut frames = Vec::with_capacity(MAX_FRAMES);
        let mut info = BasicInfo {
            exit_status: 0,
            teb: std::ptr::null(),
            client_id: [0; 2],
            affinity: 0,
            priority: 0,
            base_priority: 0,
        };
        // SAFETY: writes `info`, whose layout and size are the system's.
        let status = unsafe {
            NtQueryInformationThread(
                thread,
                ThreadBasicInformation,
                (&raw mut info).cast(),
                size_of::<BasicInfo>() as u32,
                std::ptr::null_mut(),
            )
        };
        if status != 0 || info.teb.is_null() {
            return frames;
        }
        // SAFETY: the TEB of a live thread of this process: its NT_TIB holds
        // the stack base at +8 and the stack limit at +0x10.
        let (high, low) = unsafe { (info.teb.add(1).read() as u64, info.teb.add(2).read() as u64) };
        // SAFETY: zeroed is a valid CONTEXT.
        let mut context = Aligned(unsafe { std::mem::zeroed() });
        context.0.ContextFlags = CONTEXT_FULL_AMD64;
        let copy = self.stack.as_mut_ptr();
        // SAFETY: suspends, reads and resumes a thread that is not this one.
        // In between: its context, and a copy of its stack from the stack
        // pointer up (memory the thread has committed: it is below the
        // stack's base and at or above where the thread is now).
        let (rsp, len) = unsafe {
            if SuspendThread(thread) == u32::MAX {
                return frames;
            }
            let read = GetThreadContext(thread, &mut context.0) != 0;
            let rsp = context.0.Rsp;
            let len = if read && rsp >= low && rsp < high {
                let len = ((high - rsp) as usize).min(STACK_COPY);
                std::ptr::copy_nonoverlapping(rsp as *const u8, copy, len);
                len
            } else {
                0
            };
            ResumeThread(thread);
            if !read {
                return frames;
            }
            (rsp, len as u64)
        };
        let c = &context.0;
        frames.push(c.Rip);
        if len < 8 {
            return frames;
        }
        // The walk reads only the copy, by the stack's own addresses: a read
        // outside it ends the walk instead of faulting. (`RtlVirtualUnwind`
        // reads wherever a register points: after a wrong guess at a frame
        // it followed a garbage frame pointer and the title went down.)
        let stack = Copied { from: rsp, bytes: &self.stack[..len as usize] };
        let mut regs = [
            c.Rax, c.Rcx, c.Rdx, c.Rbx, c.Rsp, c.Rbp, c.Rsi, c.Rdi, c.R8, c.R9, c.R10, c.R11, c.R12, c.R13, c.R14, c.R15,
        ];
        let mut rip = c.Rip;
        let mut first = true;
        while frames.len() < MAX_FRAMES {
            let Some(next) = unwind_frame(&stack, &mut regs, rip, first) else {
                break;
            };
            first = false;
            if next == 0 {
                break;
            }
            rip = next;
            frames.push(rip);
        }
        frames
    }
}

/// A copy of the top of a thread's stack, read by the stack's addresses.
struct Copied<'a> {
    from: u64,
    bytes: &'a [u8],
}

impl Copied<'_> {
    fn read(&self, address: u64) -> Option<u64> {
        let at = usize::try_from(address.checked_sub(self.from)?).ok()?;
        let word = self.bytes.get(at..at.checked_add(8)?)?;
        Some(u64::from_le_bytes(word.try_into().ok()?))
    }
}

/// Register numbers as unwind codes name them.
const RSP: usize = 4;

/// Unwinds one frame from `rip` with the registers `regs` (in the unwind
/// codes' order): the caller's address, or `None` where the walk cannot go
/// on (a read outside the copy, unwind data it does not know). Decodes the
/// function's unwind codes itself, reading the stack only through `stack`;
/// the codes are read from the loaded image the system's lookup names. The
/// stack pointer and the registers saved on it are restored as the codes
/// say; floating-point registers are not followed.
fn unwind_frame(stack: &Copied, regs: &mut [u64; 16], rip: u64, first: bool) -> Option<u64> {
    use windows_sys::Win32::System::Diagnostics::Debug::RtlLookupFunctionEntry;
    let mut image = 0;
    // SAFETY: a lookup of the table entry covering `rip`, if any.
    let entry = unsafe { RtlLookupFunctionEntry(rip, &mut image, std::ptr::null_mut()) };
    if entry.is_null() {
        // A leaf function (no frame of its own: the return address is at the
        // stack pointer), or code no table covers, taken as one.
        let next = stack.read(regs[RSP])?;
        regs[RSP] += 8;
        return Some(next);
    }
    // SAFETY: the entry the lookup returned, in the loaded image.
    let (begin, mut unwind) = unsafe { ((*entry).BeginAddress, (*entry).Anonymous.UnwindInfoAddress) };
    let offset = (rip - image).checked_sub(u64::from(begin))?;
    let mut primary = true;
    // Chained unwind information (a function in several parts): at most a few.
    for _ in 0..8 {
        // SAFETY (the reads of the image below): the unwind information of a
        // loaded image, at the offsets its own header gives.
        let info = (image + u64::from(unwind)) as *const u8;
        let byte = |i: usize| unsafe { info.add(i).read() };
        let (version, flags) = (byte(0) & 7, byte(0) >> 3);
        if version == 0 || version > 2 {
            return None;
        }
        let (prolog, count) = (u64::from(byte(1)), usize::from(byte(2)));
        let (frame_register, frame_offset) = (usize::from(byte(3) & 0xf), u64::from(byte(3) >> 4) * 16);
        let slot = |i: usize| -> u16 { u16::from_le_bytes([byte(4 + 2 * i), byte(5 + 2 * i)]) };
        let mut i = 0;
        while i < count {
            let code = slot(i);
            let (at, op, op_info) = (u64::from(code & 0xff), (code >> 8) & 0xf, usize::from(code >> 12));
            // In a frame's own prolog, only the steps already done are undone.
            let done = !(primary && first && offset < prolog) || at <= offset;
            let (slots, step): (usize, Option<Step>) = match op {
                0 => (1, Some(Step::Pop(op_info))),
                1 if op_info == 0 => (2, Some(Step::Alloc(u64::from(slot(i + 1)) * 8))),
                1 => (3, Some(Step::Alloc(u64::from(slot(i + 1)) | u64::from(slot(i + 2)) << 16))),
                2 => (1, Some(Step::Alloc(op_info as u64 * 8 + 8))),
                3 => (1, Some(Step::Frame)),
                4 => (2, Some(Step::Save(op_info, u64::from(slot(i + 1)) * 8))),
                5 => (3, Some(Step::Save(op_info, u64::from(slot(i + 1)) | u64::from(slot(i + 2)) << 16))),
                6 => (if version >= 2 { 1 } else { 2 }, None),
                7 => (if version >= 2 { 2 } else { 3 }, None),
                8 => (2, None),
                9 => (3, None),
                10 => (1, Some(Step::Machine(op_info))),
                _ => return None,
            };
            if done && let Some(step) = step {
                match step {
                    Step::Pop(r) => {
                        regs[r] = stack.read(regs[RSP])?;
                        regs[RSP] += 8;
                    }
                    Step::Alloc(n) => regs[RSP] = regs[RSP].checked_add(n)?,
                    Step::Frame => regs[RSP] = regs[frame_register].checked_sub(frame_offset)?,
                    Step::Save(r, at) => regs[r] = stack.read(regs[RSP].checked_add(at)?)?,
                    Step::Machine(error_code) => {
                        // An interrupt or exception frame: the return
                        // address and stack pointer are in it.
                        let base = regs[RSP] + if error_code == 1 { 8 } else { 0 };
                        let next = stack.read(base)?;
                        regs[RSP] = stack.read(base + 24)?;
                        return Some(next);
                    }
                }
            }
            i += slots;
        }
        // Chained: the parent's entry follows the codes (padded to even).
        if flags & 0x4 == 0 {
            break;
        }
        let chained = 4 + 2 * count.next_multiple_of(2);
        unwind = u32::from_le_bytes([byte(chained + 8), byte(chained + 9), byte(chained + 10), byte(chained + 11)]);
        primary = false;
    }
    let next = stack.read(regs[RSP])?;
    regs[RSP] += 8;
    Some(next)
}

/// One step of undoing a prolog.
enum Step {
    Pop(usize),
    Alloc(u64),
    Frame,
    Save(usize, u64),
    Machine(usize),
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The walk with the sampler's own tables finds as many frames of a
    /// waiting thread as the system's lookups do, the same ones.
    #[test]
    fn our_unwinder_matches_the_systems() {
        use windows_sys::Win32::System::Threading::{
            OpenThread, THREAD_GET_CONTEXT, THREAD_QUERY_INFORMATION, THREAD_SUSPEND_RESUME,
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let (stop_tx, stop_rx) = std::sync::mpsc::channel::<()>();
        let parked = std::thread::spawn(move || {
            // SAFETY: plain query.
            tx.send(unsafe { GetCurrentThreadId() }).unwrap();
            stop_rx.recv().ok();
        });
        let id = rx.recv().unwrap();
        std::thread::sleep(Duration::from_millis(50));
        // SAFETY: a thread of this process.
        let thread =
            unsafe { OpenThread(THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_QUERY_INFORMATION, 0, id) };
        assert!(!thread.is_null());
        let ours = Walker::default().frames_of(thread);
        let (system, _) = crate::stacks::frames_of(thread);
        // SAFETY: opened above.
        unsafe { CloseHandle(thread) };
        stop_tx.send(()).unwrap();
        parked.join().unwrap();
        assert!(ours.len() >= 3, "{ours:x?}");
        assert_eq!(ours, system);
    }

    /// A function of ours is named from the PDB beside the executable, not
    /// by its module and address.
    #[test]
    fn our_functions_have_their_names() {
        let mut names = Names::default();
        names.refresh();
        let name = names.of(sample_on_switch as fn(&std::path::Path) as usize as u64);
        assert!(name.contains("sample_on_switch"), "{name}");
    }
}
