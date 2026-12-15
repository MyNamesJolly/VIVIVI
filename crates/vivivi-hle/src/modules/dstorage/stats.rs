//! Diagnostics builds: what the storage requests are and where their time
//! goes, printed with the GPU side's report every five seconds
//! (`vivivi_gpu::on_report`). Requests by kind (zlib, BCPack by BC format,
//! both, plain) with their destination bytes, destination sizes, the
//! sources (file or memory), each request's time by phase (exclusive:
//! the phase a stretch is in when it ends is charged it alone), the waits
//! (in the queue before a worker takes the request; from the title's
//! Submit to the status entry it polls), the queue's depth, the staging
//! refusals and the decoded-result store's counts. A release build keeps
//! the same calls, which do nothing.

/// Where a worker's time goes while it runs a request.
#[derive(Clone, Copy)]
pub(super) enum Phase {
    /// Reading the source file (or a memory source into a buffer).
    Read,
    Inflate,
    /// BCPack.
    Unpack,
    /// Writing the destination: everything in `into_destination` outside
    /// the decode it runs (page arrays, views, a buffer's copy).
    Write,
    /// Looking up and reading the decoded-result store, and copying a
    /// decoded result for it.
    Store,
}

/// How a request was served.
#[derive(Clone, Copy)]
pub(super) enum Served {
    /// No decoding: read (or copied) into the destination.
    Plain,
    /// Inflated and/or unpacked.
    Decoded,
    /// Its decoded bytes came from the store.
    Stored,
    Failed,
}

#[cfg(feature = "diagnostics")]
pub(super) use on::*;

#[cfg(not(feature = "diagnostics"))]
pub(super) use off::*;

#[cfg(not(feature = "diagnostics"))]
mod off {
    //! A release build keeps only the waits, and those only with `VIVIVI_DSTORAGE_TIMES=1` (a
    //! measurement, 12 December; off unless set): the user's drives show roads that stay
    //! blurry at speed, cars that vanish and the picture standing still for half a second
    //! while the game's ticks and our frames go on, all of which a title does when its reads
    //! come back late. Each report: requests run, the most waiting at a submission, and the
    //! waits from the title's Submit to a worker taking the request and to the status entry
    //! the title polls (median, 90th and 99th part, longest).
    //!
    //! 14 December (the user's city drive: reads waited up to a second to START): also where
    //! the workers' time goes, so a drive tells a starved pool from a slow one. Per report:
    //! the workers busy on average by the clock (from taking a request to its end) and by
    //! their own processor time (QueryThreadCycleTime; the difference is time the system
    //! gave other threads), each phase's share (exclusive: a phase inside another is charged
    //! alone), what the mip handles' landing and the rest took, how requests were served
    //! (plain, decoded, from the store) with their bytes, the staging refusals (a start held
    //! back while running reads hold the title's 32 MiB of staging), and the workers' waits
    //! for the scheduler's lock.
    use super::{Phase, Served};
    use std::cell::Cell;
    use std::ffi::c_void;
    use std::sync::Mutex;
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    use std::time::Instant;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn QueryThreadCycleTime(thread: *mut c_void, cycles: *mut u64) -> i32;
        fn GetCurrentThread() -> *mut c_void;
    }

    /// This thread's cycles on the processor so far.
    fn cycles() -> u64 {
        let mut c = 0u64;
        // SAFETY: the pseudo handle of this thread; writes one u64.
        unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut c) };
        c
    }

    const PHASES: usize = 5;
    const PHASE_NAMES: [&str; PHASES] = ["read", "inflate", "BCPack", "write", "store"];
    /// Exclusive ns by phase.
    static PHASE_NS: [AtomicU64; PHASES] = [const { AtomicU64::new(0) }; PHASES];
    /// Busy ns by the clock, busy cycles, staging refusals, lock waits' ns, lock waits over 1 ms,
    /// plain / decoded / stored / failed requests, source bytes, destination bytes,
    /// decoded requests' source bytes, stored requests' destination bytes.
    static MORE: [AtomicU64; 13] = [const { AtomicU64::new(0) }; 13];
    thread_local! {
        /// Time charged to phases nested in the one running (`timed`).
        static CHILD: Cell<u64> = const { Cell::new(0) };
        /// When this worker took its request, and its cycles then.
        static TOOK: Cell<Option<(Instant, u64)>> = const { Cell::new(None) };
    }
    /// The last report's time and the time-stamp counter then (cycles a ns).
    static LAST: Mutex<Option<(Instant, u64)>> = Mutex::new(None);

    /// When a request or status entry was submitted (kept with the measurement on).
    #[derive(Clone, Copy)]
    pub(crate) struct Stamp(Option<Instant>);

    impl Stamp {
        pub(crate) fn now() -> Stamp {
            Stamp(on().then(Instant::now))
        }
    }

    pub(crate) fn on() -> bool {
        static ON: OnceLock<bool> = OnceLock::new();
        *ON.get_or_init(|| {
            let on = std::env::var("VIVIVI_DSTORAGE_TIMES").is_ok_and(|v| v.trim() == "1");
            if on {
                tracing::info!("dstorage: the reads' waits are reported (VIVIVI_DSTORAGE_TIMES)");
            }
            on
        })
    }

    static QUEUE_US: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static STATUS_US: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    /// Requests run, failed; the most waiting at a submission.
    static COUNTS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

    fn push(list: &Mutex<Vec<u32>>, from: Instant) {
        let us = from.elapsed().as_micros().min(u128::from(u32::MAX)) as u32;
        list.lock().unwrap_or_else(|e| e.into_inner()).push(us);
    }

    pub(crate) fn timed<T>(phase: Phase, f: impl FnOnce() -> T) -> T {
        if !on() {
            return f();
        }
        let outer = CHILD.with(|c| c.replace(0));
        let at = Instant::now();
        let r = f();
        let ns = at.elapsed().as_nanos() as u64;
        let inner = CHILD.with(|c| c.get());
        PHASE_NS[phase as usize].fetch_add(ns.saturating_sub(inner), Relaxed);
        CHILD.with(|c| c.set(outer + ns));
        r
    }
    pub(crate) fn started(queued: Stamp) {
        if let Some(at) = queued.0 {
            push(&QUEUE_US, at);
            TOOK.with(|t| t.set(Some((Instant::now(), cycles()))));
        }
    }
    pub(crate) fn finished(request: &super::super::Request, served: Served) {
        if on() {
            COUNTS[0].fetch_add(1, Relaxed);
            if let Some((at, c)) = TOOK.with(|t| t.take()) {
                MORE[0].fetch_add(at.elapsed().as_nanos() as u64, Relaxed);
                MORE[1].fetch_add(cycles().saturating_sub(c), Relaxed);
            }
            let (src, dst) = (u64::from(request.source_size), u64::from(request.destination_size));
            MORE[9].fetch_add(src, Relaxed);
            MORE[10].fetch_add(dst, Relaxed);
            match served {
                Served::Plain => {
                    MORE[5].fetch_add(1, Relaxed);
                }
                Served::Decoded => {
                    MORE[6].fetch_add(1, Relaxed);
                    MORE[11].fetch_add(src, Relaxed);
                }
                Served::Stored => {
                    MORE[7].fetch_add(1, Relaxed);
                    MORE[12].fetch_add(dst, Relaxed);
                }
                Served::Failed => {
                    COUNTS[1].fetch_add(1, Relaxed);
                    MORE[8].fetch_add(1, Relaxed);
                }
            }
        }
    }
    /// A worker's wait for the scheduler's lock, from `lock_asked`.
    pub(crate) fn lock_asked() -> Option<Instant> {
        on().then(Instant::now)
    }
    pub(crate) fn lock_got(asked: Option<Instant>) {
        if let Some(at) = asked {
            let ns = at.elapsed().as_nanos() as u64;
            MORE[3].fetch_add(ns, Relaxed);
            if ns >= 1_000_000 {
                MORE[4].fetch_add(1, Relaxed);
            }
        }
    }
    pub(crate) fn status_written(submitted: Stamp) {
        if let Some(at) = submitted.0 {
            push(&STATUS_US, at);
        }
    }
    pub(crate) fn depth(waiting: usize) {
        if on() {
            COUNTS[2].fetch_max(waiting as u64, Relaxed);
        }
    }
    pub(crate) fn refused() {
        if on() {
            MORE[2].fetch_add(1, Relaxed);
        }
    }

    fn spread(list: &Mutex<Vec<u32>>) -> String {
        let mut v = std::mem::take(&mut *list.lock().unwrap_or_else(|e| e.into_inner()));
        if v.is_empty() {
            return "none".into();
        }
        v.sort_unstable();
        let at = |p: f64| v[((v.len() - 1) as f64 * p) as usize] as f64 / 1e3;
        format!("{} waits, median {:.1} ms, 90% {:.1}, 99% {:.1}, longest {:.1}", v.len(), at(0.5), at(0.9), at(0.99), at(1.0))
    }

    /// With each report of the GPU side (`vivivi_gpu::on_timed_report`).
    pub(crate) fn report() {
        workers_report();
        let c: [u64; 3] = std::array::from_fn(|i| COUNTS[i].swap(0, Relaxed));
        tracing::info!(
            "dstorage reads (VIVIVI_DSTORAGE_TIMES), in the window: {} run ({} failed), most waiting at a submission {}; \
             from the title's Submit to a worker taking the request: {}; to the status entry it polls: {}",
            c[0],
            c[1],
            c[2],
            spread(&QUEUE_US),
            spread(&STATUS_US),
        );
    }

    /// The workers' line (see the module's notes).
    fn workers_report() {
        if !on() {
            return;
        }
        // SAFETY: reads the time-stamp counter only.
        let tsc = unsafe { core::arch::x86_64::_rdtsc() };
        let now = Instant::now();
        let last = LAST.lock().unwrap_or_else(|e| e.into_inner()).replace((now, tsc));
        let m: [u64; 13] = std::array::from_fn(|i| MORE[i].swap(0, Relaxed));
        let p: [u64; PHASES] = std::array::from_fn(|i| PHASE_NS[i].swap(0, Relaxed));
        let Some((then, tsc_then)) = last else {
            return;
        };
        let window_ns = now.duration_since(then).as_nanos().max(1) as f64;
        let cycles_a_ns = tsc.saturating_sub(tsc_then) as f64 / window_ns;
        let busy_cpu_ns = if cycles_a_ns > 0.0 { m[1] as f64 / cycles_a_ns } else { 0.0 };
        let phases_ns: u64 = p.iter().sum();
        let share = |ns: u64| 100.0 * ns as f64 / (m[0].max(1) as f64);
        let mut phases = String::new();
        for (name, ns) in PHASE_NAMES.iter().zip(p) {
            phases.push_str(&format!("{name} {:.0}%, ", share(ns)));
        }
        let mb = |b: u64| b as f64 / (1u64 << 20) as f64;
        tracing::info!(
            "dstorage workers (VIVIVI_DSTORAGE_TIMES), in the window: busy {:.2} workers by the clock, {:.2} on the processor; \
             of their busy time: {}landing and the rest {:.0}%; served plain {}, decoded {} ({:.0} MB source), from the store {} \
             ({:.0} MB), failed {}; {:.0} MB source, {:.0} MB written; staging refusals {}; the scheduler's lock waited {:.1} ms \
             ({} waits of 1 ms or more)",
            m[0] as f64 / window_ns,
            busy_cpu_ns / window_ns,
            phases,
            share(m[0].saturating_sub(phases_ns)),
            m[5],
            m[6],
            mb(m[11]),
            m[7],
            mb(m[12]),
            m[8],
            mb(m[9]),
            mb(m[10]),
            m[2],
            m[3] as f64 / 1e6,
            m[4],
        );
    }
}

#[cfg(feature = "diagnostics")]
mod on {
    use std::cell::Cell;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    use std::time::Instant;

    use super::super::{BCPACK, MEMORY_SOURCE, Request, ZLIB, store};
    use super::{Phase, Served};

    /// When a request or status entry was submitted.
    #[derive(Clone, Copy)]
    pub(crate) struct Stamp(Instant);

    impl Stamp {
        pub(crate) fn now() -> Stamp {
            Stamp(Instant::now())
        }
    }

    const PHASES: usize = 5;
    /// Plain, decoded, stored (failed requests are counted, not timed).
    const SERVED: usize = 3;
    /// Kinds: plain, zlib, BCPack by BC format (2 + format), zlib then
    /// BCPack (18 + format).
    const KINDS: usize = 34;
    /// Destination sizes: up to 4 KiB, 16, 64, 256 KiB, 1, 4, 16 MiB, more.
    const SIZES: usize = 8;

    static REQUESTS: [AtomicU64; KINDS] = [const { AtomicU64::new(0) }; KINDS];
    static BYTES: [AtomicU64; KINDS] = [const { AtomicU64::new(0) }; KINDS];
    static BY_SIZE: [AtomicU64; SIZES] = [const { AtomicU64::new(0) }; SIZES];
    /// File and memory sources.
    static SOURCES: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
    static FAILED: AtomicU64 = AtomicU64::new(0);
    static SERVED_N: [AtomicU64; SERVED] = [const { AtomicU64::new(0) }; SERVED];
    static SERVED_BYTES: [AtomicU64; SERVED] = [const { AtomicU64::new(0) }; SERVED];
    static PHASE_NS: [[AtomicU64; PHASES]; SERVED] =
        [const { [const { AtomicU64::new(0) }; PHASES] }; SERVED];
    static REFUSED: AtomicU64 = AtomicU64::new(0);
    static DEPTH: AtomicU64 = AtomicU64::new(0);
    /// Microseconds: each request's wait in the queue, each status entry's
    /// from its Submit.
    static QUEUE_US: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static STATUS_US: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static SINCE: Mutex<Option<Instant>> = Mutex::new(None);

    thread_local! {
        /// The phase this worker is in and since when, and the nanoseconds
        /// charged to each phase of its request so far.
        static NOW: Cell<(Option<Phase>, Option<Instant>)> = const { Cell::new((None, None)) };
        static SPENT: Cell<[u64; PHASES]> = const { Cell::new([0; PHASES]) };
    }

    /// Charges the stretch since the last boundary to the phase it was in;
    /// `next` is the phase from now.
    fn boundary(next: Option<Phase>) -> Option<Phase> {
        let now = Instant::now();
        let (phase, since) = NOW.get();
        if let (Some(phase), Some(since)) = (phase, since) {
            let mut spent = SPENT.get();
            spent[phase as usize] += now.duration_since(since).as_nanos() as u64;
            SPENT.set(spent);
        }
        NOW.set((next, Some(now)));
        phase
    }

    /// Runs `f` in `phase`; a phase inside it takes its own stretch.
    pub(crate) fn timed<T>(phase: Phase, f: impl FnOnce() -> T) -> T {
        let outer = boundary(Some(phase));
        let result = f();
        boundary(outer);
        result
    }

    /// A worker takes a request submitted at `queued`.
    pub(crate) fn started(queued: Stamp) {
        push(&QUEUE_US, queued.0.elapsed().as_micros());
        SINCE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Instant::now);
    }

    fn push(list: &Mutex<Vec<u32>>, us: u128) {
        list.lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(us.min(u128::from(u32::MAX)) as u32);
    }

    /// A worker has run `request`.
    pub(crate) fn finished(request: &Request, served: Served) {
        boundary(None);
        let spent = SPENT.replace([0; PHASES]);
        let options = request.options;
        let bc = ((options & BCPACK) >> 1) as usize;
        let kind = match (options & ZLIB != 0, bc) {
            (false, 0) => 0,
            (true, 0) => 1,
            (false, bc) => 2 + bc,
            (true, bc) => 18 + bc,
        };
        let bytes = u64::from(request.destination_size);
        REQUESTS[kind].fetch_add(1, Relaxed);
        BYTES[kind].fetch_add(bytes, Relaxed);
        let size = (bytes.saturating_sub(1).max(1).ilog2().saturating_sub(10) as usize / 2).min(SIZES - 1);
        BY_SIZE[size].fetch_add(1, Relaxed);
        SOURCES[usize::from(options & MEMORY_SOURCE != 0)].fetch_add(1, Relaxed);
        let served = match served {
            Served::Plain => 0,
            Served::Decoded => 1,
            Served::Stored => 2,
            Served::Failed => {
                FAILED.fetch_add(1, Relaxed);
                return;
            }
        };
        SERVED_N[served].fetch_add(1, Relaxed);
        SERVED_BYTES[served].fetch_add(bytes, Relaxed);
        for (sum, ns) in PHASE_NS[served].iter().zip(spent) {
            sum.fetch_add(ns, Relaxed);
        }
    }

    pub(crate) fn status_written(submitted: Stamp) {
        push(&STATUS_US, submitted.0.elapsed().as_micros());
    }

    /// Requests waiting for a worker after a submission.
    pub(crate) fn depth(waiting: usize) {
        DEPTH.fetch_max(waiting as u64, Relaxed);
    }

    /// A start waited for staging space.
    /// The release build's lock-wait measure; the diagnostics build counts other things.
    pub(crate) fn lock_asked() -> Option<std::time::Instant> {
        None
    }
    pub(crate) fn lock_got(_: Option<std::time::Instant>) {}
    pub(crate) fn refused() {
        REFUSED.fetch_add(1, Relaxed);
    }

    fn take(a: &AtomicU64) -> u64 {
        a.swap(0, Relaxed)
    }

    fn mb(bytes: u64) -> f64 {
        bytes as f64 / 1e6
    }

    /// Median, 99th percentile and worst, in ms, and how many.
    fn spread(list: &Mutex<Vec<u32>>) -> String {
        let mut us = std::mem::take(&mut *list.lock().unwrap_or_else(|e| e.into_inner()));
        if us.is_empty() {
            return "none".into();
        }
        us.sort_unstable();
        let at = |q: f64| f64::from(us[((us.len() - 1) as f64 * q) as usize]) / 1e3;
        format!(
            "median {:.2} ms, 99% {:.1}, worst {:.1} ({})",
            at(0.5),
            at(0.99),
            at(1.0),
            us.len()
        )
    }

    /// The lines, every five seconds while requests run. An interval
    /// starts at the first request after an idle one, else at the last
    /// report.
    pub(crate) fn report() {
        let mut interval = SINCE.lock().unwrap_or_else(|e| e.into_inner());
        let Some(since) = interval.take() else {
            return;
        };
        let requests: [u64; KINDS] = std::array::from_fn(|k| take(&REQUESTS[k]));
        if requests.iter().sum::<u64>() > 0 {
            *interval = Some(Instant::now());
        }
        drop(interval);
        let seconds = since.elapsed().as_secs_f64();
        let bytes: [u64; KINDS] = std::array::from_fn(|k| take(&BYTES[k]));
        let name = |k: usize| match k {
            0 => "plain".to_string(),
            1 => "zlib".to_string(),
            2..18 => format!("BC{}", k - 2),
            _ => format!("zlib+BC{}", k - 18),
        };
        let kinds: Vec<String> = (0..KINDS)
            .filter(|&k| requests[k] > 0)
            .map(|k| format!("{} {} ({:.1} MB)", name(k), requests[k], mb(bytes[k])))
            .collect();
        let sources = SOURCES.each_ref().map(take);
        tracing::debug!(
            "dstorage requests, last {seconds:.1} s: {} ({:.1} MB of destination; file sources {}, memory {}), \
             failed {}; by kind: {}",
            requests.iter().sum::<u64>(),
            mb(bytes.iter().sum()),
            sources[0],
            sources[1],
            take(&FAILED),
            kinds.join(", ")
        );
        let sizes = BY_SIZE.each_ref().map(take);
        tracing::debug!(
            "dstorage destination sizes: to 4 KiB {}, 4-16 KiB {}, 16-64 KiB {}, 64-256 KiB {}, 256 KiB-1 MiB {}, \
             1-4 MiB {}, 4-16 MiB {}, over 16 MiB {}",
            sizes[0], sizes[1], sizes[2], sizes[3], sizes[4], sizes[5], sizes[6], sizes[7]
        );
        let mut busy = 0;
        let served: Vec<String> = ["plain", "decoded", "from the store"]
            .iter()
            .enumerate()
            .map(|(s, what)| {
                let n = take(&SERVED_N[s]);
                let b = take(&SERVED_BYTES[s]);
                let ns = PHASE_NS[s].each_ref().map(take);
                busy += ns.iter().sum::<u64>();
                let per = |p: usize| ns[p] as f64 / 1e6 / n.max(1) as f64;
                format!(
                    "{what} {n} ({:.1} MB): read {:.2}, inflate {:.2}, unpack {:.2}, write {:.2}, store {:.2} \
                     ({:.1} s in all)",
                    mb(b),
                    per(0),
                    per(1),
                    per(2),
                    per(3),
                    per(4),
                    ns.iter().sum::<u64>() as f64 / 1e9
                )
            })
            .collect();
        tracing::debug!(
            "dstorage time per request, ms by phase (workers busy on average {:.2}): {}",
            busy as f64 / 1e9 / seconds,
            served.join("; ")
        );
        let (waiting, running) = super::super::depth_now();
        tracing::debug!(
            "dstorage waits: in the queue {}; Submit to status entry {}; queue now {waiting} waiting, {running} \
             running, most waiting after a Submit {}; staging refusals {}",
            spread(&QUEUE_US),
            spread(&STATUS_US),
            take(&DEPTH),
            take(&REFUSED)
        );
        store::report();
    }
}
