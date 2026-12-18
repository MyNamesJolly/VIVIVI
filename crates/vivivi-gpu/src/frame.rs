//! Frame pacing: the title sets a frame interval and waits for each frame
//! to begin. Ours is a clock started by the first interval set, ticking
//! once per interval; the token is the frame number. Each event kind
//! (origin, vblank, flip) happens once per tick, so two waits for the same
//! kind never end on the same tick: the title polls the origin
//! with "token on time-out" (starting its next frame at once) and is paced
//! by a blocking wait for the flip before each present.
//!
//! shortcut: event offsets are ignored (every event is at the tick); tie
//! the clock to presentation if a title paces by them.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::object::{HRESULT, S_FALSE, S_OK, This};

/// What a wait returns when its time is up first.
const TIMEOUT: HRESULT = S_FALSE;
/// The frame-origin event: the one that starts frames and makes tokens.
const ORIGIN: u32 = 0;
/// Make the frame's token even if the wait times out (the title starts the
/// frame early).
const TOKEN_ON_TIMEOUT: u32 = 2;
const SIXTIETH: Duration = Duration::from_micros(16_667);

struct Clock {
    start: Instant,
    interval: Duration,
    /// The tick number at `start` (ticks go on across interval changes).
    first: u64,
}

static CLOCK: Mutex<Option<Clock>> = Mutex::new(None);
static FRAME: AtomicU64 = AtomicU64::new(0);
/// When the last frame began, for even pacing ([`even_pacing`]).
static LAST_BEGIN: Mutex<Option<Instant>> = Mutex::new(None);

/// `VIVIVI_EVEN_PACING=1`: frames begin at least one interval apart, never
/// sooner to catch up (see [`wait`]). Off unless set. (Zelbrad/VIda-LARP 6426a77.)
fn even_pacing() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("VIVIVI_EVEN_PACING").is_ok_and(|v| v.trim() == "1");
        if on {
            tracing::info!("frame pacing: even (a frame begins at least one interval after the last, never sooner to catch up)");
        }
        on
    })
}

/// Blocking waits whose ends are averaged for the smoothed pace ([`smooth_floor`]): an even
/// count, so a short-long alternation averages to the pace the frames really hold.
const SMOOTH_FRAMES: usize = 8;

/// One event kind's blocking waits: when the last one ended, and the last few end-to-end
/// times in milliseconds.
struct Smooth {
    last_end: Option<Instant>,
    recent: [f32; SMOOTH_FRAMES],
    n: usize,
    said: bool,
    /// The end-to-end time the last wait was held to, in milliseconds (0: it was not held).
    held_to: f32,
    /// Waits in a row that ended where they were held to: nothing else took the time.
    held_alone: u32,
}

static SMOOTH: [Mutex<Smooth>; 3] =
    [const { Mutex::new(Smooth { last_end: None, recent: [0.0; SMOOTH_FRAMES], n: 0, said: false, held_to: 0.0, held_alone: 0 }) }; 3];

/// `VIVIVI_PACE_SMOOTH`: while the frames do not hold the title's interval, a blocking frame
/// wait ends no sooner than this part of the last [`SMOOTH_FRAMES`] waits' mean end-to-end time
/// after the last one ended. Without it a frame that follows a late one begins at once: on a
/// card-bound scene below the cap the presents alternate short and long (boat at a 60 cap:
/// 23 and 40 ms in turn around a 31 ms mean, 82 % of frames more than 4 ms off the one before).
/// The part is below 1 so the pace follows the frames down as soon as they can go faster.
/// On by default (boat cap 60 frame-to-frame change 9 ms -> 0.3 ms at 0.97, lows held or better on
/// boat cap 30/60 and porch, pc1-/pc2- runs 9 Dec). The default stays 0.97 (the user, 10 Dec):
/// the pace comes down a part a frame of the mean of [`SMOOTH_FRAMES`] waits, so after a slow stretch
/// the frames stay long for a while though the card is free (porch after the world entry, 40 ms
/// frames to 28: about 6 s at 0.97, 3 s at 0.94, 1.5 s at 0.90, pace*-p runs), while a lower part
/// lets a card-bound scene's frames alternate again (boat, median frame-to-frame change 0.3 ms at
/// 0.97, 1.7 at 0.94, 3.7 at 0.90, 7.5 at 0.80); [`pace_drop`] is for the first without the second.
/// `1` or unset is 0.97; a number from 0.80 to 1.00 is taken as the part; `0`: off, as before.
fn smooth_part() -> Option<f32> {
    static PART: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    *PART.get_or_init(|| {
        let v = std::env::var("VIVIVI_PACE_SMOOTH").unwrap_or_default();
        let part = match v.trim() {
            "0" | "off" | "false" => return None,
            "" | "1" | "on" | "true" => 0.97,
            other => other.parse::<f32>().ok().filter(|p| (0.80..=1.00).contains(p))?,
        };
        tracing::info!(part, "frame pacing: smoothed below the title's interval (VIVIVI_PACE_SMOOTH)");
        Some(part)
    })
}

/// `VIVIVI_PACE_DROP=1` (off by default): while the smoothed pace alone sets the frames' length
/// ([`DROP_AFTER`] waits in a row ended where [`smooth_floor`] held them, so neither the card
/// nor the title needed the time), the part falls by [`DROP_STEP`] a wait down to 0.80, and is
/// the set part again from the first wait that ends later than it was held to. The part alone
/// brings the pace down a few percent of a frame a frame: porch after the world entry holds
/// 40 ms frames for seconds with the card idle (about 6 s at 0.97, pace97-p, 10 Dec). A
/// card-bound scene's frames end later than they are held to (by the rest of the mean), and
/// alternating frames are held alone every other wait at most, so neither is touched.
fn pace_drop() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let on = matches!(std::env::var("VIVIVI_PACE_DROP").as_deref().map(str::trim), Ok("1" | "on" | "true"));
        if on {
            tracing::info!("frame pacing: the smoothed pace falls faster while it alone holds the frames (VIVIVI_PACE_DROP)");
        }
        on
    })
}

/// Waits held alone before the part falls, and by how much a wait ([`pace_drop`]).
const DROP_AFTER: u32 = 3;
const DROP_STEP: f32 = 0.03;
/// A wait ended where it was held to when it ended no later than this after it, in
/// milliseconds (a sleep runs a few hundred microseconds over).
const HELD_SLACK_MS: f32 = 0.5;

fn smooth(kind: u32) -> std::sync::MutexGuard<'static, Smooth> {
    SMOOTH[(kind as usize).min(SMOOTH.len() - 1)].lock().unwrap_or_else(|e| e.into_inner())
}

/// How long a blocking wait for `kind` has to last from `now` for its end to keep the smoothed
/// pace; zero while the frames hold the title's `interval` (the clock's ticks pace them then).
fn smooth_floor(kind: u32, now: Instant, interval: Duration) -> Duration {
    let Some(part) = smooth_part() else { return Duration::ZERO };
    let mut s = smooth(kind);
    let (Some(last), true) = (s.last_end, s.n >= SMOOTH_FRAMES) else { return Duration::ZERO };
    let part = if pace_drop() && s.held_alone >= DROP_AFTER {
        (part - DROP_STEP * (s.held_alone - DROP_AFTER + 1) as f32).max(0.80)
    } else {
        part
    };
    let target = s.recent.iter().sum::<f32>() / SMOOTH_FRAMES as f32 * part;
    s.held_to = 0.0;
    if target <= interval.as_secs_f32() * 1000.0 * 1.02 {
        return Duration::ZERO;
    }
    s.held_to = target.min(100.0);
    if !s.said {
        s.said = true;
        tracing::info!(kind, target_ms = target, "frame pacing: smoothing a wait's ends (said once a kind)");
    }
    (last + Duration::from_secs_f32(target.min(100.0) / 1000.0)).saturating_duration_since(now)
}

/// A blocking wait for `kind` ended at `now`.
fn smooth_ended(kind: u32, now: Instant) {
    if smooth_part().is_none() {
        return;
    }
    let mut s = smooth(kind);
    if let Some(last) = s.last_end {
        let ms = now.saturating_duration_since(last).as_secs_f32() * 1000.0;
        s.held_alone = if s.held_to > 0.0 && ms <= s.held_to + HELD_SLACK_MS { s.held_alone + 1 } else { 0 };
        s.held_to = 0.0;
        if ms > 500.0 {
            // A load or a pause: the pace starts over.
            s.n = 0;
        } else {
            // One long frame moves the mean by at most a sixteenth.
            let mean = if s.n >= SMOOTH_FRAMES { s.recent.iter().sum::<f32>() / SMOOTH_FRAMES as f32 } else { ms };
            let at = s.n % SMOOTH_FRAMES;
            s.recent[at] = ms.min(mean * 1.5);
            s.n += 1;
        }
    }
    s.last_end = Some(now);
}

fn clock() -> std::sync::MutexGuard<'static, Option<Clock>> {
    CLOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// Device method: a frame every `length` microseconds. The period is how
/// many intervals a frame may take to reach the display (pipeline depth),
/// not part of the rate.
pub(crate) extern "system" fn set_interval(
    _: This,
    _output: This,
    length: u32,
    _period: u32,
    _flags: u32,
) -> HRESULT {
    let interval = match length {
        0 => SIXTIETH,
        us => Duration::from_micros(u64::from(us)),
    };
    tracing::info!(?interval, "frame interval: asked by the title");
    // A new interval starts from now, after the last tick handed out.
    let first = LAST
        .iter()
        .map(|t| t.load(Ordering::Relaxed))
        .max()
        .unwrap_or(0);
    *clock() = Some(Clock {
        start: Instant::now(),
        interval,
        first,
    });
    S_OK
}

/// The clock's interval now (a sixtieth before the title set one).
fn clock_interval() -> Duration {
    clock().as_ref().map_or(SIXTIETH, |c| c.interval)
}

/// Device method: events are scheduled at every tick.
pub(crate) extern "system" fn schedule(
    _: This,
    _kind: u32,
    _offset: u32,
    _list: *const u8,
    _flags: u32,
) -> HRESULT {
    S_OK
}

/// Frames begun so far (frame waits that ended).
pub fn current() -> u64 {
    FRAME.load(Ordering::Relaxed)
}

/// Per event kind (origin, vblank, flip and later kinds): the last tick a
/// wait for it ended on.
static LAST: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

fn last(kind: u32) -> &'static AtomicU64 {
    &LAST[(kind as usize).min(LAST.len() - 1)]
}

/// The next tick after now and after the last one a wait for `kind` ended
/// on (an event happens once per tick: a wait woken a little early must not
/// let the next one end on the same tick), and how long until it.
fn next_tick(kind: u32) -> (u64, Duration) {
    let mut clock = clock();
    let c = clock.get_or_insert_with(|| Clock {
        start: Instant::now(),
        interval: SIXTIETH,
        first: 0,
    });
    let elapsed = c.start.elapsed().as_nanos();
    let interval = c.interval.as_nanos().max(1);
    let tick =
        (c.first + (elapsed / interval + 1) as u64).max(last(kind).load(Ordering::Relaxed) + 1);
    let at = u128::from(tick - c.first) * interval;
    (
        tick,
        Duration::from_nanos(at.saturating_sub(elapsed) as u64),
    )
}

/// Device method: blocks until the next tick (or the time-out); an origin
/// wait then hands out the new frame's token. Other events keep the token
/// the title passes. Ticks are absolute (start plus whole intervals), so
/// lateness never accumulates.
pub(crate) extern "system" fn wait(
    _: This,
    kind: u32,
    timeout_ms: u32,
    _list: *const u8,
    flags: u32,
    token: *mut u64,
) -> HRESULT {
    vivivi_tracy::title_thread_name("title: waits for frame events");
    let _zones = crate::submitzones::enter(crate::submitzones::Place::FrameWait);
    let origin = kind == ORIGIN;
    let (mut tick, mut wait) = next_tick(kind);
    let limit = Duration::from_millis(u64::from(timeout_ms));
    // A poll: its time is up before the clock's next tick can come.
    let _timed = crate::framewaits::call(if limit < clock_interval() {
        crate::framewaits::Call::EventPoll
    } else {
        crate::framewaits::Call::EventWait
    });
    // A blocking wait for an event that has happened since the last wait
    // for it ended (a frame took longer than a tick) ends at once, on the
    // tick that passed: sleeping on to the next one cost 17 ms of every
    // 730 ms frame (one run: "2.0 frame waits sleeping 16.8 ms"). Polls (a
    // time-out shorter than a tick) answer as before.
    let even = origin && even_pacing() && limit >= clock_interval();
    if even {
        // Even pacing (`VIVIVI_EVEN_PACING=1`): a frame begins one interval after the last one
        // began, or at once if it is late, but never sooner. On the grid a late frame is
        // followed by one begun at once to catch up (presents 14 ms apart after 45 ms ones at a
        // 33 ms cap), which frame generation shows as a judder.
        let begun = *LAST_BEGIN.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        wait = begun.map_or(Duration::ZERO, |b| (b + clock_interval()).saturating_duration_since(now));
    } else if limit >= wait
        && tick > last(kind).load(Ordering::Relaxed) + 1
    {
        tick -= 1;
        wait = Duration::ZERO;
    }
    // The smoothed pace (`VIVIVI_PACE_SMOOTH`): a blocking wait ends no sooner than it.
    let blocking = limit >= clock_interval();
    if blocking {
        wait = wait.max(smooth_floor(kind, Instant::now(), clock_interval()));
    }
    crate::framewaits::slept(wait.min(limit).as_micros() as u64);
    let hr = if wait > limit {
        std::thread::sleep(limit);
        TIMEOUT
    } else {
        std::thread::sleep(wait);
        last(kind).fetch_max(tick, Ordering::Relaxed);
        if blocking {
            smooth_ended(kind, Instant::now());
        }
        if even {
            // The begin kept on the even schedule when on time (the sleep's few hundred
            // microseconds over do not add up), moved to now when late.
            let now = Instant::now();
            let mut begun = LAST_BEGIN.lock().unwrap_or_else(|e| e.into_inner());
            let target = begun.map_or(now, |b| b + clock_interval());
            *begun = Some(if now.saturating_duration_since(target) < Duration::from_millis(2) { target } else { now });
        }
        S_OK
    };
    #[cfg(feature = "diagnostics")]
    {
        use crate::copystat::{C, add};
        add(C::PaceWaits, 1);
        add(C::PaceUs, wait.min(limit).as_micros() as u64);
    }
    // A frame begun on a time-out takes no tick: its flip still does.
    if origin && (hr == S_OK || flags & TOKEN_ON_TIMEOUT != 0) {
        // Tokens count frames (consecutive), not ticks.
        let frame = FRAME.fetch_add(1, Ordering::Relaxed) + 1;
        // The title's frame as it begins one: the origin event's new token.
        vivivi_tracy::frame_mark_named!("title frame (origin event)");
        crate::host::tick();
        crate::stall::start();
        crate::reflex::submit_begin();
        if !token.is_null() {
            // SAFETY: checked non-null; the title passes its token.
            unsafe { token.write(frame) };
        }
    }
    #[cfg(feature = "diagnostics")]
    tracing::trace!(
        kind,
        timeout_ms,
        flags,
        hr,
        tick,
        wait_us = wait.as_micros() as u64,
        frame = current(),
        "frame wait: returned"
    );
    hr
}

/// Device method: no statistics are kept, so none are returned.
pub(crate) extern "system" fn statistics(
    _: This,
    _token: u64,
    _kinds: u32,
    count: *mut u32,
    _out: *mut u8,
) -> HRESULT {
    if !count.is_null() {
        // SAFETY: checked non-null.
        unsafe { count.write(0) };
    }
    S_OK
}
