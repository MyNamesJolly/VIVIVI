//! Measurements of the title's indirect draws (`list::execute_indirect`, the way in of about half of our
//! time on the title's threads in frames of 10,000 draws and more: sampled run d2-smp-p, 10 Dec). Both
//! are off unless asked for, and then cost two clock reads a call.
//!
//! - `VIVIVI_DRAW_TIMES=1`: the time inside the call and the calls, summed over every thread, as two more
//!   columns of the frame file (`VIVIVI_FRAME_CSV`): `indirect_ms`, `indirect_n`. Calls on several
//!   threads at once each count their own time, so the sum can pass the frame's length.
//! - `VIVIVI_DRAW_SPIN_NS=<n>` (at most 100,000): each call first spins `n` nanoseconds on its thread.
//!   What a frame loses to it, against what was added (`n` x calls), says what a saving of the same
//!   size inside the call would give back. With `VIVIVI_DRAW_TIMES` the spin is inside the time.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

static NS: AtomicU64 = AtomicU64::new(0);
static CALLS: AtomicU64 = AtomicU64::new(0);

fn times() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VIVIVI_DRAW_TIMES").is_some_and(|v| v != "0"))
}

fn parse_spin(value: Option<&str>) -> u64 {
    value.and_then(|v| v.trim().parse::<u64>().ok()).map_or(0, |n| n.min(100_000))
}

fn spin_ns() -> u64 {
    static NS: OnceLock<u64> = OnceLock::new();
    *NS.get_or_init(|| {
        let n = parse_spin(std::env::var("VIVIVI_DRAW_SPIN_NS").ok().as_deref());
        if n != 0 {
            tracing::info!(ns = n, "indirect draws: each call spins first (VIVIVI_DRAW_SPIN_NS)");
        }
        n
    })
}

/// One call of `list::execute_indirect`, from its start until this goes.
pub(crate) struct Call(Option<Instant>);

pub(crate) fn call() -> Call {
    let (times, spin) = (times(), spin_ns());
    if !times && spin == 0 {
        return Call(None);
    }
    let at = Instant::now();
    while spin != 0 && (at.elapsed().as_nanos() as u64) < spin {
        std::hint::spin_loop();
    }
    Call(times.then_some(at))
}

impl Drop for Call {
    fn drop(&mut self) {
        if let Some(at) = self.0 {
            NS.fetch_add(at.elapsed().as_nanos() as u64, Relaxed);
            CALLS.fetch_add(1, Relaxed);
        }
    }
}

/// Calls of the audio modules, on the title's threads (`vivivi_hle`): the audio decoder's queue call and the
/// signal processor's submit call. Both do their work inside the call (the console's hardware did it aside).
/// With `VIVIVI_DRAW_TIMES` their time and calls are four more columns of the frame file: `apu_ms`, `apu_n`,
/// `dsp_ms`, `dsp_n`. `VIVIVI_AUDIO_SPIN_US=<n>` (at most 5,000): each call first spins `n` microseconds, to
/// find whether a frame waits for the thread that makes them.
#[derive(Clone, Copy)]
pub enum Audio {
    Decoder = 0,
    Processor = 1,
}

static AUDIO_NS: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
static AUDIO_CALLS: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];

fn audio_spin_ns() -> u64 {
    static NS: OnceLock<u64> = OnceLock::new();
    *NS.get_or_init(|| {
        let n = parse_spin(std::env::var("VIVIVI_AUDIO_SPIN_US").ok().as_deref()).min(5_000) * 1_000;
        if n != 0 {
            tracing::info!(us = n / 1_000, "audio calls: each spins first (VIVIVI_AUDIO_SPIN_US)");
        }
        n
    })
}

/// One call of an audio module, from its start until this goes.
pub struct AudioCall(Option<(Instant, usize)>);

pub fn audio(which: Audio) -> AudioCall {
    let (times, spin) = (times(), audio_spin_ns());
    if !times && spin == 0 {
        return AudioCall(None);
    }
    let at = Instant::now();
    while spin != 0 && (at.elapsed().as_nanos() as u64) < spin {
        std::hint::spin_loop();
    }
    AudioCall(times.then_some((at, which as usize)))
}

impl Drop for AudioCall {
    fn drop(&mut self) {
        if let Some((at, which)) = self.0 {
            AUDIO_NS[which].fetch_add(at.elapsed().as_nanos() as u64, Relaxed);
            AUDIO_CALLS[which].fetch_add(1, Relaxed);
        }
    }
}

/// Since the last frame, for the decoder and the processor: milliseconds inside the calls, and the calls.
pub(crate) fn audio_frame() -> [(f64, u64); 2] {
    static SEEN: [[AtomicU64; 2]; 2] = [[AtomicU64::new(0), AtomicU64::new(0)], [AtomicU64::new(0), AtomicU64::new(0)]];
    [0, 1].map(|i| {
        let (ns, calls) = (AUDIO_NS[i].load(Relaxed), AUDIO_CALLS[i].load(Relaxed));
        let (ns0, calls0) = (SEEN[i][0].swap(ns, Relaxed), SEEN[i][1].swap(calls, Relaxed));
        (ns.saturating_sub(ns0) as f64 / 1e6, calls.saturating_sub(calls0))
    })
}

/// For the frame file: whether its two columns are asked for.
pub(crate) fn columns() -> bool {
    times()
}

/// Since the last frame: milliseconds inside the calls, and the calls.
pub(crate) fn frame() -> (f64, u64) {
    static SEEN: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
    let (ns, calls) = (NS.load(Relaxed), CALLS.load(Relaxed));
    let (ns0, calls0) = (SEEN[0].swap(ns, Relaxed), SEEN[1].swap(calls, Relaxed));
    (ns.saturating_sub(ns0) as f64 / 1e6, calls.saturating_sub(calls0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spin_is_off_unless_a_number_is_given_and_is_bounded() {
        assert_eq!(parse_spin(None), 0);
        assert_eq!(parse_spin(Some("")), 0);
        assert_eq!(parse_spin(Some("x")), 0);
        assert_eq!(parse_spin(Some(" 500 ")), 500);
        assert_eq!(parse_spin(Some("9999999")), 100_000);
    }
}
