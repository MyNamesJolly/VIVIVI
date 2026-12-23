//! The title's `Sleep`, passed to the host with the call's place in the
//! title noted for the frame's waits (`vivivi_gpu::framewaits`): its
//! polls sleep where its render thread ends a frame and where one of its
//! pools has run out, and only the place tells those apart.
//!
//! `VIVIVI_WAIT_SPIN_US=<microseconds>` (off unless set; at most 200): the
//! title's `WaitForSingleObject` and non-alertable `WaitForSingleObjectEx`
//! poll the object with a zero timeout, about every microsecond, for up to
//! that long before the blocking wait. A hand-off that comes within the
//! window then costs no sleep and no wake-up in the kernel. Alertable waits
//! and zero timeouts go to the host as they are. Unset or 0 leaves both
//! imports bound to the host, today's path exactly. Ported from jaxe
//! (`crates/jaxe-hle/src/modules/waits.rs`, the same title build), with
//! counters added: a line every 5 s says, per kind of wait, how many waits
//! found the object signalled at once, how many ended inside the spin and
//! how many went on to block, and the processor time the spinning took.
//!
//! In this build (1.0.2.1) every wait of the title's job system comes here:
//! the job workers' idle wait and the task-graph join both call
//! `wait_infinite` (title+0x1784D0, `mov edx, -1; jmp [WaitForSingleObject]`),
//! and the slow path of the title's semaphores, which the recording workers
//! wait on inside the render phases, calls `WaitForSingleObject(semaphore,
//! INFINITE)` once per count (title+0x569F0).
#![allow(non_snake_case)]

use std::hint::spin_loop;
use std::sync::OnceLock;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{HANDLE, WAIT_TIMEOUT};
use windows_sys::Win32::System::Threading::{
    WaitForSingleObject as host_wait_for_single_object, WaitForSingleObjectEx as host_wait_for_single_object_ex,
};

use crate::{HleModule, hle_export, runtime};

/// `Sleep(ms)`: the return address is the place, and it is on the stack
/// only here, before any frame of ours.
#[unsafe(naked)]
extern "system" fn Sleep(_ms: u32) {
    core::arch::naked_asm!("mov rdx, [rsp]", "jmp {from}", from = sym sleep_from)
}

/// `Sleep(ms)` called from `caller`.
extern "system" fn sleep_from(ms: u32, caller: usize) {
    // An offset past the image's end is a caller above the title, and
    // reads as one.
    let place = runtime::main_image().and_then(|base| caller.checked_sub(base)).unwrap_or(0);
    // Adaptive backoff for tight `Sleep(0)` spin storms (p99 frames hit 14k-74k
    // back-to-back `Sleep(0)` syscalls, burning kernel time and starving lower-
    // priority threads because `Sleep(0)` refuses to yield to lower priorities).
    if ms == 0 {
        thread_local! {
            static SPIN: std::cell::Cell<(usize, u32, u64)> = const { std::cell::Cell::new((0, 0, 0)) };
        }
        static ORIGIN: OnceLock<Instant> = OnceLock::new();
        let now_us = ORIGIN.get_or_init(Instant::now).elapsed().as_micros() as u64;
        let (last_place, count, last_us) = SPIN.get();
        let streak = if last_place == place && now_us.saturating_sub(last_us) < 200 {
            count.saturating_add(1)
        } else {
            1
        };
        SPIN.set((place, streak, now_us));
        if streak >= 64 {
            // SAFETY: brief 1 ms sleep breaks multi-thousand-call spin storms.
            vivivi_gpu::framewaits::title_sleep(place, 0, || unsafe {
                windows_sys::Win32::System::Threading::Sleep(1);
            });
            return;
        }
        if streak >= 4 {
            for _ in 0..16 {
                spin_loop();
            }
            // SAFETY: `SwitchToThread` yields to ANY ready thread (including
            // lower-priority threads) without burning `Sleep(0)` priority-inversion spins.
            unsafe {
                windows_sys::Win32::System::Threading::SwitchToThread();
            }
            return;
        }
    }
    // SAFETY: plain wait, with high-resolution audio pacer for the title's
    // short mixer sleep sites so audio wakes on time instead of overshooting.
    vivivi_gpu::framewaits::title_sleep(place, ms, || {
        #[cfg(windows)]
        if place == 0x1e9_51bb {
            super::audio::scheduling::mixer_pacer();
        }
        #[cfg(windows)]
        if audio_pacer_wait(place, ms) {
            sleep_audio_pacer(ms);
            return;
        }
        unsafe { windows_sys::Win32::System::Threading::Sleep(ms) };
    });
}

/// Only these two return addresses call the title's Sleep import thunk from
/// audio pacing code. Keep render polling, Sleep(0), and long waits native.
#[cfg(any(windows, test))]
fn audio_pacer_wait(place: usize, ms: u32) -> bool {
    matches!(place, 0x1e9_51bb | 0x43a_e2ad) && (1..=10).contains(&ms)
}

#[cfg(windows)]
struct PacerTimer(HANDLE);

#[cfg(windows)]
impl PacerTimer {
    fn open() -> Option<Self> {
        use windows_sys::Win32::System::Threading::{
            CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateWaitableTimerExW,
        };
        let enabled = std::env::var("VIVIVI_AUDIO_PACER_HIRES")
            .ok()
            .is_none_or(|s| s.trim() != "0");
        if !enabled {
            return None;
        }
        // SYNCHRONIZE | TIMER_MODIFY_STATE. The unnamed timer auto-resets.
        let timer = unsafe {
            CreateWaitableTimerExW(
                std::ptr::null(),
                std::ptr::null(),
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                0x0010_0002,
            )
        };
        (!timer.is_null()).then_some(Self(timer))
    }

    fn wait(&self, ms: u32) -> bool {
        use windows_sys::Win32::System::Threading::{INFINITE, SetWaitableTimer};
        let due = -i64::from(ms) * 10_000;
        // SAFETY: the calling thread owns this handle. Negative due times
        // are relative, in 100 ns units. The wait never polls or spins.
        unsafe {
            SetWaitableTimer(self.0, &due, 0, None, std::ptr::null(), 0) != 0
                && host_wait_for_single_object(self.0, INFINITE) == 0
        }
    }
}

#[cfg(windows)]
impl Drop for PacerTimer {
    fn drop(&mut self) {
        // SAFETY: owns a non-null handle returned by CreateWaitableTimerExW.
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0) };
    }
}

#[cfg(windows)]
thread_local! {
    static PACER_TIMER: Option<PacerTimer> = PacerTimer::open();
}

#[cfg(windows)]
fn sleep_audio_pacer(ms: u32) {
    use super::audio::telemetry;
    let start = Instant::now();
    let precise = PACER_TIMER
        .try_with(|timer| timer.as_ref().is_some_and(|timer| timer.wait(ms)))
        .unwrap_or(false);
    if precise {
        telemetry::PACER_HIGH_RES.hit();
    } else {
        // SAFETY: plain wait if the high-resolution timer is unsupported,
        // disabled, or could not be armed.
        unsafe { windows_sys::Win32::System::Threading::Sleep(ms) };
        telemetry::PACER_HOST_SLEEP.hit();
    }
    let overshoot = start
        .elapsed()
        .saturating_sub(Duration::from_millis(u64::from(ms)))
        .as_micros() as u64;
    if overshoot >= 1_000 {
        telemetry::PACER_OVERSHOOT.record(overshoot);
    }
}

/// The longest spin `VIVIVI_WAIT_SPIN_US` takes; a longer value is cut to
/// it. Past this a spin costs more processor time than the wake-up it
/// saves.
const MAX_WAIT_SPIN_US: u32 = 200;

/// How often a wait in its spin polls the object.
const WAIT_POLL_INTERVAL: Duration = Duration::from_micros(1);

/// How often the counters are printed.
const REPORT_EVERY: Duration = Duration::from_secs(5);

/// `VIVIVI_WAIT_SPIN_US` as a number of microseconds: unset, malformed or 0
/// is off (0), and more than [`MAX_WAIT_SPIN_US`] is cut to it.
fn parse_wait_spin_us(raw: Option<&str>) -> u32 {
    raw.and_then(|value| value.trim().parse::<u32>().ok()).unwrap_or(0).min(MAX_WAIT_SPIN_US)
}

/// The spin, read once (the module list reads it before the title's
/// imports are bound, and it does not change after).
fn wait_spin_us() -> u32 {
    static SPIN_US: OnceLock<u32> = OnceLock::new();
    *SPIN_US.get_or_init(|| {
        let raw = std::env::var("VIVIVI_WAIT_SPIN_US").ok();
        let requested = raw.as_deref().and_then(|value| value.trim().parse::<u32>().ok());
        let spin_us = parse_wait_spin_us(raw.as_deref());
        match requested {
            Some(requested) if requested > MAX_WAIT_SPIN_US => {
                tracing::warn!("VIVIVI_WAIT_SPIN_US={requested} is more than {MAX_WAIT_SPIN_US}: {MAX_WAIT_SPIN_US} us taken")
            }
            None if raw.as_deref().is_some_and(|v| !v.trim().is_empty()) => {
                tracing::warn!("VIVIVI_WAIT_SPIN_US is not a number of microseconds: the title's waits do not spin")
            }
            _ => {}
        }
        if spin_us != 0 {
            tracing::info!(
                "wait spin (VIVIVI_WAIT_SPIN_US={spin_us}): the title's WaitForSingleObject and non-alertable \
                 WaitForSingleObjectEx poll for up to {spin_us} us before they block; a line every 5 s"
            );
        }
        spin_us
    })
}

/// The kinds of wait the counters are kept by, by the place in the title
/// the import is called for (see [`name_places`]); the last is any other.
const KINDS: usize = 4;

/// One kind's counts since the start, each kind on its own cache line (the
/// waits of many threads add to them).
#[repr(align(64))]
struct Counts {
    /// Waits whose first poll found the object signalled: they would not
    /// have blocked anyway.
    at_once: AtomicU64,
    /// Waits that ended inside the spin, after one poll or more found the
    /// object not signalled: each is a sleep and a wake-up saved.
    caught: AtomicU64,
    /// Waits the spin did not end, which went on to the blocking wait.
    blocked: AtomicU64,
    /// Nanoseconds spent spinning in the caught waits, and in the blocked
    /// ones before they blocked.
    caught_ns: AtomicU64,
    blocked_ns: AtomicU64,
}

impl Counts {
    const fn new() -> Counts {
        Counts {
            at_once: AtomicU64::new(0),
            caught: AtomicU64::new(0),
            blocked: AtomicU64::new(0),
            caught_ns: AtomicU64::new(0),
            blocked_ns: AtomicU64::new(0),
        }
    }

    fn read(&self) -> [u64; 5] {
        [&self.at_once, &self.caught, &self.blocked, &self.caught_ns, &self.blocked_ns].map(|c| c.load(Relaxed))
    }
}

static COUNTS: [Counts; KINDS] = [const { Counts::new() }; KINDS];

/// The places in the title (offsets of the return address the import sees)
/// of the named kinds, with their names, for the build that runs.
static PLACES: OnceLock<[(usize, &'static str); KINDS - 1]> = OnceLock::new();

/// Names the title's waits by where they are called from, for the counters,
/// if the build is one the table has them for (`vivivi_game::hooks`
/// `wait_returns`); otherwise every wait counts as "other". Call before the
/// title runs; does nothing while the spin is off.
pub fn name_places(blake3_hex: &str) {
    if wait_spin_us() == 0 {
        return;
    }
    let Some(places) = vivivi_game::hooks::hooks(blake3_hex).map(|h| h.wait_returns) else {
        tracing::info!("wait spin: no named places for this build: every wait counts as 'other'");
        return;
    };
    let mut named = [(usize::MAX, ""); KINDS - 1];
    for (slot, &(at, name)) in named.iter_mut().zip(places) {
        *slot = (at, name);
    }
    let _ = PLACES.set(named);
}

thread_local! {
    /// The place in the title a wait made from our code stands for (0:
    /// none), set by [`wait_for_title`].
    static STANDS_FOR: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Runs `wait`, a title wait our code makes in place of the title's call
/// whose return address is `caller` (a hook in place of that call), with
/// the counters naming it by `caller` and not by our code's address.
pub fn wait_for_title<R>(caller: usize, wait: impl FnOnce() -> R) -> R {
    let before = STANDS_FOR.replace(caller);
    let result = wait();
    STANDS_FOR.set(before);
    result
}

/// The kind of a wait whose return address is `caller`.
fn kind_of(caller: usize) -> usize {
    let Some(places) = PLACES.get() else { return KINDS - 1 };
    let caller = match STANDS_FOR.get() {
        0 => caller,
        stands_for => stands_for,
    };
    let place = runtime::main_image().and_then(|base| caller.checked_sub(base)).unwrap_or(usize::MAX);
    places.iter().position(|&(at, _)| at == place).unwrap_or(KINDS - 1)
}

/// Starts the line every [`REPORT_EVERY`], once, at the first wait that
/// spins (so commands that never run the title start no thread).
fn report_once() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        let spawned = std::thread::Builder::new().name("vivivi-wait-spin".into()).spawn(|| {
            let mut before = [[0u64; 5]; KINDS];
            loop {
                std::thread::sleep(REPORT_EVERY);
                let now: [[u64; 5]; KINDS] = std::array::from_fn(|k| COUNTS[k].read());
                let d: [[u64; 5]; KINDS] =
                    std::array::from_fn(|k| std::array::from_fn(|i| now[k][i].wrapping_sub(before[k][i])));
                before = now;
                let mut line = String::new();
                for (k, &[at_once, caught, blocked, caught_ns, blocked_ns]) in d.iter().enumerate() {
                    let name = match PLACES.get() {
                        _ if k == KINDS - 1 => "other",
                        Some(places) if !places[k].1.is_empty() => places[k].1,
                        _ => continue,
                    };
                    line.push_str(&format!(
                        "; {name}: {} (at once {at_once}, ended in the spin {caught}, blocked {blocked}; spun {:.1} ms in those \
                         ended, {:.1} ms before blocking)",
                        at_once + caught + blocked,
                        caught_ns as f64 / 1e6,
                        blocked_ns as f64 / 1e6,
                    ));
                }
                let spun: u64 = d.iter().map(|c| c[3] + c[4]).sum();
                tracing::info!(
                    "wait spin: last {} s, processor time spinning {:.1} ms{line}",
                    REPORT_EVERY.as_secs(),
                    spun as f64 / 1e6
                );
            }
        });
        if let Err(e) = spawned {
            tracing::warn!("wait spin: the counters' thread did not start ({e}): no lines");
        }
    });
}

/// Polls the object for up to `spin_us` before the blocking wait. A
/// zero-timeout poll takes the object when it is signalled (an auto-reset
/// event is reset, a semaphore's count taken, a mutex owned), as the
/// blocking wait would, so any result but `WAIT_TIMEOUT` is the caller's and
/// is returned at once. A finite timeout is given whole to the blocking wait
/// after the spin, as jaxe does: such a wait may end up to `spin_us` later.
#[inline]
fn wait_with_spin(timeout_ms: u32, spin_us: u32, counts: &Counts, mut wait: impl FnMut(u32) -> u32) -> u32 {
    if timeout_ms == 0 || spin_us == 0 {
        return wait(timeout_ms);
    }
    let result = wait(0);
    if result != WAIT_TIMEOUT {
        counts.at_once.fetch_add(1, Relaxed);
        return result;
    }
    report_once();
    let start = Instant::now();
    let deadline = start + Duration::from_micros(u64::from(spin_us));
    loop {
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        let next_poll = (now + WAIT_POLL_INTERVAL).min(deadline);
        while Instant::now() < next_poll {
            spin_loop();
        }
        let result = wait(0);
        if result != WAIT_TIMEOUT {
            counts.caught.fetch_add(1, Relaxed);
            counts.caught_ns.fetch_add(start.elapsed().as_nanos() as u64, Relaxed);
            return result;
        }
    }
    counts.blocked.fetch_add(1, Relaxed);
    counts.blocked_ns.fetch_add(start.elapsed().as_nanos() as u64, Relaxed);
    wait(timeout_ms)
}

/// `WaitForSingleObject(handle, ms)`: the return address names the wait,
/// and it is on the stack only here, before any frame of ours.
#[unsafe(naked)]
extern "system" fn WaitForSingleObject(_handle: HANDLE, _timeout_ms: u32) -> u32 {
    core::arch::naked_asm!("mov r8, [rsp]", "jmp {from}", from = sym wait_from)
}

/// `WaitForSingleObject(handle, ms)` called from `caller`, with the spin.
extern "system" fn wait_from(handle: HANDLE, timeout_ms: u32, caller: usize) -> u32 {
    wait_with_spin(timeout_ms, wait_spin_us(), &COUNTS[kind_of(caller)], |timeout| {
        // SAFETY: the title's handle and timeout, passed on.
        unsafe { host_wait_for_single_object(handle, timeout) }
    })
}

/// `WaitForSingleObjectEx(handle, ms, alertable)`, as above.
#[unsafe(naked)]
extern "system" fn WaitForSingleObjectEx(_handle: HANDLE, _timeout_ms: u32, _alertable: i32) -> u32 {
    core::arch::naked_asm!("mov r9, [rsp]", "jmp {from}", from = sym wait_ex_from)
}

/// `WaitForSingleObjectEx` called from `caller`: an alertable wait goes to
/// the host as it is, so that APCs are delivered as the title expects.
extern "system" fn wait_ex_from(handle: HANDLE, timeout_ms: u32, alertable: i32, caller: usize) -> u32 {
    if alertable != 0 {
        // SAFETY: the title's handle, timeout and flag, passed on.
        return unsafe { host_wait_for_single_object_ex(handle, timeout_ms, alertable) };
    }
    wait_with_spin(timeout_ms, wait_spin_us(), &COUNTS[kind_of(caller)], |timeout| {
        // SAFETY: as above.
        unsafe { host_wait_for_single_object_ex(handle, timeout, 0) }
    })
}

pub(crate) fn module() -> HleModule {
    let mut exports = vec![hle_export!(Sleep)];
    // The waits are ours only with the spin on: off, the title's imports
    // stay bound to the host and no wait passes through here.
    if wait_spin_us() != 0 {
        exports.push(hle_export!(WaitForSingleObject));
        exports.push(hle_export!(WaitForSingleObjectEx));
    }
    HleModule {
        name: "waits",
        dlls: &["kernel32.dll", "kernelbase.dll", "api-ms-win-core-synch-*"],
        exports,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
    use windows_sys::Win32::System::Threading::{CreateEventW, SetEvent};

    #[test]
    fn only_short_audio_pacer_calls_use_the_precise_wait() {
        for place in [0x1e9_51bb, 0x43a_e2ad] {
            assert!(audio_pacer_wait(place, 1));
            assert!(audio_pacer_wait(place, 10));
            assert!(!audio_pacer_wait(place, 0));
            assert!(!audio_pacer_wait(place, 11));
            assert!(!audio_pacer_wait(place, u32::MAX));
            assert!(!audio_pacer_wait(place + 1, 1));
        }
        assert!(!audio_pacer_wait(0x43c_4140, 4));
    }

    #[test]
    fn the_spin_is_off_unless_set_and_bounded() {
        assert_eq!(parse_wait_spin_us(None), 0);
        assert_eq!(parse_wait_spin_us(Some("0")), 0);
        assert_eq!(parse_wait_spin_us(Some(" 50 ")), 50);
        assert_eq!(parse_wait_spin_us(Some("200")), 200);
        assert_eq!(parse_wait_spin_us(Some("201")), MAX_WAIT_SPIN_US);
        assert_eq!(parse_wait_spin_us(Some("bad")), 0);
    }

    #[test]
    fn a_signalled_object_is_taken_by_the_first_poll() {
        let counts = Counts::new();
        let mut calls = Vec::new();
        let result = wait_with_spin(100, 50, &counts, |timeout| {
            calls.push(timeout);
            WAIT_OBJECT_0
        });
        assert_eq!(result, WAIT_OBJECT_0);
        assert_eq!(calls, [0]);
        assert_eq!(counts.read()[..3], [1, 0, 0]);
    }

    #[test]
    fn a_wait_the_spin_does_not_end_blocks_with_its_timeout() {
        let counts = Counts::new();
        let mut calls = Vec::new();
        let result = wait_with_spin(17, 5, &counts, |timeout| {
            calls.push(timeout);
            WAIT_TIMEOUT
        });
        assert_eq!(result, WAIT_TIMEOUT);
        assert_eq!(calls.first(), Some(&0));
        assert_eq!(calls.last(), Some(&17));
        assert_eq!(counts.read()[..3], [0, 0, 1]);
    }

    #[test]
    fn an_auto_reset_event_is_taken_once() {
        // SAFETY: a local auto-reset event, made and closed here.
        unsafe {
            let event = CreateEventW(std::ptr::null(), 0, 1, std::ptr::null());
            assert!(!event.is_null());
            let counts = Counts::new();
            assert_eq!(wait_with_spin(100, 50, &counts, |t| host_wait_for_single_object(event, t)), WAIT_OBJECT_0);
            assert_eq!(host_wait_for_single_object(event, 0), WAIT_TIMEOUT);
            let _ = SetEvent(event);
            let _ = CloseHandle(event);
        }
    }
}
