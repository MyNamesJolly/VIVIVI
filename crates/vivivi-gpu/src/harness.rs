//! Timing harness of the build copy (not part of vivivi): `VIVIVI_FRAME_CSV=<file>`
//! writes one line per title present: seconds since the file was opened, the
//! time since the last present in ms, the draws run on the host since, the
//! frame's number and the dispatches since. The first three columns are those
//! of the other tree's frame file, so the same scripts read both.

use std::io::Write as _;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

struct Csv {
    out: std::io::BufWriter<std::fs::File>,
    start: Instant,
    last: Option<(Instant, u64, u64)>,
}

/// The world has been drawn: a present after 500 draws or more since the one
/// before. The input script stops pressing then (`gameinput/script.rs`).
static WORLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static DRAWN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// When the frame being built began (microseconds since the first present)
/// and its number, for [`frame_age`].
static FRAME_AT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static FRAME_NUMBER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn clock_us() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_micros() as u64
}

/// The number of the frame the title is building and the microseconds since
/// the present before it; nothing until the world has been drawn. For the
/// sampler's long-frame capture (`VIVIVI_SAMPLE_LONG`).
pub fn frame_age() -> Option<(u64, u64)> {
    use std::sync::atomic::Ordering::Relaxed;
    if !world_seen() {
        return None;
    }
    let (number, at) = (FRAME_NUMBER.load(Relaxed), FRAME_AT.load(Relaxed));
    Some((number, clock_us().saturating_sub(at)))
}

pub fn world_seen() -> bool {
    WORLD.load(std::sync::atomic::Ordering::Relaxed)
}

pub(crate) fn frame(number: u64, drawn: u64, dispatched: u64) {
    crate::slowframes::frame(number);
    FRAME_AT.store(clock_us(), std::sync::atomic::Ordering::Relaxed);
    FRAME_NUMBER.store(number + 1, std::sync::atomic::Ordering::Relaxed);
    if drawn.saturating_sub(DRAWN.swap(drawn, std::sync::atomic::Ordering::Relaxed)) >= 500 && number > 1 {
        WORLD.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    static CSV: OnceLock<Option<Mutex<Csv>>> = OnceLock::new();
    let Some(csv) = CSV
        .get_or_init(|| {
            let path = std::env::var_os("VIVIVI_FRAME_CSV")?;
            let mut out = std::io::BufWriter::new(std::fs::File::create(path).ok()?);
            let more = if crate::drawmeas::columns() { ",indirect_ms,indirect_n,apu_ms,apu_n,dsp_ms,dsp_n" } else { "" };
            let _ = writeln!(out, "seconds,frame_ms,draws,frame,dispatches{more}");
            Some(Mutex::new(Csv { out, start: Instant::now(), last: None }))
        })
        .as_ref()
    else {
        return;
    };
    let now = Instant::now();
    let mut c = csv.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, d, p)) = c.last {
        let seconds = now.duration_since(c.start).as_secs_f64();
        let ms = now.duration_since(at).as_secs_f64() * 1000.0;
        let more = if crate::drawmeas::columns() {
            let (ms, calls) = crate::drawmeas::frame();
            let [(apu, apu_n), (dsp, dsp_n)] = crate::drawmeas::audio_frame();
            format!(",{ms:.3},{calls},{apu:.3},{apu_n},{dsp:.3},{dsp_n}")
        } else {
            String::new()
        };
        let _ = writeln!(
            c.out,
            "{seconds:.3},{ms:.3},{},{number},{}{more}",
            drawn.saturating_sub(d),
            dispatched.saturating_sub(p)
        );
        let _ = c.out.flush();
    }
    c.last = Some((now, drawn, dispatched));
}
