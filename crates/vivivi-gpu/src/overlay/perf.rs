//! The performance panel, VIVIVI, in the output's top left corner
//! ([`super::show_in_corner`]). Compact since 7 Dec, by the user's choice:
//! the title's frame rate and frame time over the last second (with the
//! rate frame generation presents at, while it runs, in brackets after the
//! title's), a graph of the last frames' times, the slowest hundredth and
//! thousandth of the last minute's frames, how busy the card is, the
//! process's share of the processors, the PC's memory in use of the memory
//! installed (the game's part marked) and the card's memory in use of the
//! card's size, each with a bar, whether the host ray-traces for the title,
//! the host's draws a frame, the host pipelines made (and being made) and
//! the input the title is driven by. Toggled with F9 (`vivivi_hle`'s
//! gameinput); shown from the start unless `VIVIVI_PERF_OVERLAY=0` (lead, 7
//! Dec: on by default, by the user's choice; the run harness passes 0). The
//! settings menu, in the middle, shows beside it.
//!
//! Hidden, a present reads one atomic here. Shown, each of the title's
//! frames at the host's present notes its time ([`frame`]), and four times a
//! second the panel is made anew from counts kept elsewhere: atomics, the
//! frame line's per-second figures ([`second`]) and the system's memory
//! queries; no lock of the submission path is taken.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// Toggles of the panel so far, odd while it shows; [`UNREAD`] until the
/// environment was read.
static TOGGLES: AtomicU32 = AtomicU32::new(UNREAD);
const UNREAD: u32 = u32::MAX;

/// [`TOGGLES`], read from the environment the first time.
fn toggles() -> u32 {
    let t = TOGGLES.load(Ordering::Acquire);
    if t != UNREAD {
        return t;
    }
    let on = std::env::var("VIVIVI_PERF_OVERLAY")
        .map_or(true, |v| !matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"));
    let _ = TOGGLES.compare_exchange(UNREAD, u32::from(on), Ordering::AcqRel, Ordering::Acquire);
    TOGGLES.load(Ordering::Acquire)
}

/// Shows the panel if it is hidden, hides it if it shows.
pub fn toggle() {
    toggles();
    // Under the sampler's lock, so that a panel being made as it is hidden
    // is not shown after.
    let _sampler = sampler::lock();
    if TOGGLES.fetch_add(1, Ordering::AcqRel).wrapping_add(1) % 2 == 0 {
        super::hide_corner();
    }
}

/// The input the title is driven by, for the panel's INPUT row, as
/// `vivivi_hle`'s gameinput last told it ([`set_input`]): 0 not told.
static INPUT: AtomicU32 = AtomicU32::new(0);
/// [`set_input`]: a pad.
pub const INPUT_PAD: u32 = 1;
/// [`set_input`]: the mouse and keyboard.
pub const INPUT_MOUSE_KEYBOARD: u32 = 2;
/// [`set_input`]: a script of pad presses (`VIVIVI_INPUT_SCRIPT`).
pub const INPUT_SCRIPT: u32 = 3;

/// The input the title is driven by now (one of the `INPUT_` values).
pub fn set_input(input: u32) {
    INPUT.store(input, Ordering::Relaxed);
}

/// Swap chain presents so far, on either path (the title's frames, and
/// frame generation's own with them).
static PRESENTS: AtomicU64 = AtomicU64::new(0);

/// A swap chain present was made.
pub(crate) fn presented() {
    PRESENTS.fetch_add(1, Ordering::Relaxed);
}

/// The frame line's figures of its last second, as f32 bits (NaN before
/// the first): the card's busy share in percent, and the megabytes of title
/// memory a frame copied.
static BUSY: AtomicU32 = AtomicU32::new(u32::MAX);
static COPIED: AtomicU32 = AtomicU32::new(u32::MAX);

/// The frame line's figures of the second just counted (`host`'s meter).
pub(crate) fn second(busy_percent: f64, copied_mb: f64) {
    BUSY.store((busy_percent as f32).to_bits(), Ordering::Relaxed);
    COPIED.store((copied_mb as f32).to_bits(), Ordering::Relaxed);
}

pub(crate) use sampler::frame;

mod sampler {
    use std::collections::VecDeque;
    use std::sync::{Mutex, MutexGuard, OnceLock};
    use std::time::{Duration, Instant};

    use super::super::{Band, Panel, Row, Span, Tone};
    use super::{BUSY, INPUT, Ordering, PRESENTS, TOGGLES, toggles};

    /// The panel's width in characters, enough for "resolution" and a
    /// render and output size of 4K. The graph has a bar for each three
    /// pixels of it before scaling ([`GRAPH`] frames).
    const COLUMNS: u16 = 36;
    const GRAPH: usize = COLUMNS as usize * 4;
    /// How often the panel is made anew.
    const REFRESH: Duration = Duration::from_millis(250);
    /// The frames the rate and the time are of: the last second's.
    const RATE_OVER_MS: f32 = 1000.0;
    /// The frames the lows and the longest frame are of: the last minute's.
    const LOWS_OVER_MS: f32 = 60_000.0;
    /// The lows have a figure from this many frames on.
    const LOWS_LEAST: usize = 100;
    /// The samples of the presents' count the presented rate is over (the
    /// last second's, at [`REFRESH`]).
    const PRESENT_SAMPLES: usize = 5;
    /// How long after its count last moved ray tracing or the layer's
    /// upscaler counts as running.
    const LIVE: Duration = Duration::from_secs(1);

    /// A count kept elsewhere that grows while something runs, and when
    /// the panel last saw it move.
    struct Seen {
        count: u64,
        moved: Option<Instant>,
    }

    impl Seen {
        /// From the count as it stands: what moved before the panel showed
        /// does not count.
        fn new(count: u64) -> Self {
            Seen { count, moved: None }
        }

        /// Whether the count moved in the last [`LIVE`].
        fn live(&mut self, count: u64, now: Instant) -> bool {
            if count != self.count {
                (self.count, self.moved) = (count, Some(now));
            }
            self.moved.is_some_and(|at| now.duration_since(at) < LIVE)
        }
    }

    /// What the panel is made from, kept while it shows.
    pub(super) struct Sampler {
        /// The [`TOGGLES`] it was started at: shown again, it starts anew.
        toggles: u32,
        last: Instant,
        /// The last frames' times, milliseconds, oldest first.
        times: VecDeque<f32>,
        /// The times of the last [`LOWS_OVER_MS`] of frames, oldest first,
        /// and their sum.
        minute: VecDeque<f32>,
        minute_ms: f32,
        refreshed: Option<Instant>,
        /// The presents' count at the last refreshes, oldest first.
        presents: VecDeque<(Instant, u64)>,
        /// The title's frames seen while it shows.
        frames: u64,
        /// At the last refreshes, oldest first: the time, the frames
        /// seen, the host's draws so far (`crate::draw::drawn`) and the
        /// process's processor time so far (100 ns units).
        samples: VecDeque<(Instant, u64, u64, Option<u64>)>,
        /// The host's builds of the title's ray-tracing structures.
        rt: Seen,
    }

    static SAMPLER: Mutex<Option<Sampler>> = Mutex::new(None);

    pub(super) fn lock() -> MutexGuard<'static, Option<Sampler>> {
        SAMPLER.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// One of the title's frames reached the host's present (on either
    /// path).
    pub(crate) fn frame() {
        if toggles() % 2 == 0 {
            return;
        }
        let mut held = lock();
        let t = TOGGLES.load(Ordering::Acquire);
        if t % 2 == 0 {
            return;
        }
        let now = Instant::now();
        if held.as_ref().is_none_or(|s| s.toggles != t) {
            *held = Some(Sampler {
                toggles: t,
                last: now,
                times: VecDeque::with_capacity(GRAPH + 1),
                minute: VecDeque::new(),
                minute_ms: 0.0,
                refreshed: None,
                presents: VecDeque::with_capacity(PRESENT_SAMPLES + 1),
                frames: 0,
                samples: VecDeque::with_capacity(PRESENT_SAMPLES + 1),
                rt: Seen::new(crate::rt::activity().0),
            });
        }
        let s = held.as_mut().expect("made above");
        s.frames += 1;
        if s.refreshed.is_some() {
            let ms = now.duration_since(s.last).as_secs_f32() * 1000.0;
            s.times.push_back(ms);
            if s.times.len() > GRAPH {
                s.times.pop_front();
            }
            s.minute.push_back(ms);
            s.minute_ms += ms;
            while s.minute.len() > 1 && s.minute_ms - s.minute[0] >= LOWS_OVER_MS {
                s.minute_ms -= s.minute.pop_front().unwrap_or(0.0);
            }
        }
        s.last = now;
        if s.refreshed.is_some_and(|at| now.duration_since(at) < REFRESH) {
            return;
        }
        s.refreshed = Some(now);
        s.presents.push_back((now, PRESENTS.load(Ordering::Relaxed)));
        if s.presents.len() > PRESENT_SAMPLES {
            s.presents.pop_front();
        }
        s.samples.push_back((now, s.frames, crate::draw::drawn(), processor_time()));
        if s.samples.len() > PRESENT_SAMPLES {
            s.samples.pop_front();
        }
        let panel = s.panel(now);
        super::super::show_in_corner(panel);
    }

    fn span(column: u16, text: impl Into<String>, tone: Tone) -> Span {
        Span {
            column,
            text: text.into(),
            tone,
        }
    }

    /// A span that ends at the panel's right edge.
    fn right(text: impl Into<String>, tone: Tone) -> Span {
        let text = text.into();
        span(COLUMNS.saturating_sub(vivivi_core::i18n::display_width(&text) as u16), text, tone)
    }

    /// `text` cut to `width` columns.
    fn fit(text: &str, width: usize) -> String {
        let mut used = 0;
        text.chars()
            .take_while(|&c| {
                used += vivivi_core::i18n::char_width(c);
                used <= width
            })
            .collect()
    }

    /// A row of a name at the left and a value at the right, the name cut
    /// where it would run into the value.
    fn pair(name: &str, name_tone: Tone, value: impl Into<String>, tone: Tone) -> Row {
        let value = value.into();
        let room = usize::from(COLUMNS).saturating_sub(vivivi_core::i18n::display_width(&value) + 1);
        Row {
            band: Band::Plain,
            spans: vec![span(0, fit(name, room), name_tone), right(value, tone)],
        }
    }

    /// A row of a label at the left and its value at the right.
    fn line(label: &str, value: impl Into<String>, tone: Tone) -> Row {
        pair(label, Tone::Dim, value, tone)
    }

    /// The PC's memory: the share in use (percent, as the system gives it),
    /// the bytes in use, and the memory installed (the system can use a
    /// little less of it).
    fn ram() -> Option<(u32, u64, u64)> {
        use windows_sys::Win32::System::SystemInformation::{
            GetPhysicallyInstalledSystemMemory, GlobalMemoryStatusEx, MEMORYSTATUSEX,
        };
        // SAFETY: plain data the call fills in.
        let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        // SAFETY: a sized structure.
        if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 {
            return None;
        }
        static INSTALLED: OnceLock<u64> = OnceLock::new();
        let installed = *INSTALLED.get_or_init(|| {
            let mut kb = 0u64;
            // SAFETY: a valid out pointer.
            if unsafe { GetPhysicallyInstalledSystemMemory(&mut kb) } != 0 { kb << 10 } else { 0 }
        });
        let installed = if installed > 0 { installed } else { m.ullTotalPhys };
        Some((m.dwMemoryLoad, m.ullTotalPhys.saturating_sub(m.ullAvailPhys), installed))
    }

    /// The process's processor time so far, user and kernel, in 100 ns
    /// units (all its threads).
    fn processor_time() -> Option<u64> {
        use windows_sys::Win32::Foundation::FILETIME;
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
        let ticks = |t: FILETIME| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
        let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
        // SAFETY: our own process and four valid out pointers.
        let ok = unsafe { GetProcessTimes(GetCurrentProcess(), &mut created, &mut exited, &mut kernel, &mut user) } != 0;
        ok.then(|| ticks(kernel) + ticks(user))
    }

    /// The colour of a frame's bar in the graph, by its time against the
    /// median of the graph's frames: green, then yellow from a quarter
    /// longer, orange from half again as long, red from twice as long.
    fn bar_tone(ms: f32, median: f32) -> Tone {
        match ms {
            _ if median <= 0.0 => Tone::Rgb(BAR_GOOD),
            _ if ms >= 2.0 * median => Tone::Rgb(BAR_BAD),
            _ if ms >= 1.5 * median => Tone::Rgb(BAR_SLOW),
            _ if ms >= 1.25 * median => Tone::Rgb(BAR_UNEVEN),
            _ => Tone::Rgb(BAR_GOOD),
        }
    }
    const BAR_GOOD: [u8; 3] = [112, 214, 120];
    const BAR_UNEVEN: [u8; 3] = [236, 210, 92];
    const BAR_SLOW: [u8; 3] = [242, 152, 66];
    const BAR_BAD: [u8; 3] = [234, 82, 70];

    /// The panel's title, the user's name for it (7 Dec).
    const TITLE: &str = "VIVIVI";

    /// A frame time as the rate it makes and itself, in the columns every
    /// such row shares: "<rate> fps  <time> ms", the time with a decimal
    /// under 100 ms.
    fn rate_and_time(ms: f32) -> String {
        let time = if ms < 99.95 { format!("{ms:.1}") } else { format!("{ms:.0}") };
        format!("{:>3.0} fps {time:>6} ms", 1000.0 / ms.max(0.001))
    }

    fn gb(bytes: u64) -> f64 {
        bytes as f64 / f64::from(1u32 << 30)
    }

    /// The rate frame generation presents at, in the head; and ray tracing
    /// while it runs.
    const GENERATED: [u8; 3] = [132, 204, 148];

    /// The memory bars: the game's part of the PC's memory in use, the rest
    /// of it in use, and the card's memory in use.
    const RAM_GAME: [u8; 3] = [86, 156, 255];
    const RAM_OTHER: [u8; 3] = [128, 134, 148];
    const VRAM_USED: [u8; 3] = [184, 124, 255];
    /// A memory bar's thickness before scaling.
    const METER_THICK: u8 = 5;

    /// A bar across the panel: `parts` (bytes and colour) one after the
    /// other from the left, on a scale whose whole width is `whole` bytes.
    fn meter(parts: &[(u64, [u8; 3])], whole: u64) -> Row {
        let whole = whole.max(1);
        let share = |bytes: u64| (u128::from(bytes.min(whole)) * u128::from(u16::MAX) / u128::from(whole)) as u16;
        Row {
            band: Band::Meter { parts: parts.iter().map(|&(bytes, c)| (share(bytes), c)).collect(), mark: None, thick: METER_THICK },
            spans: Vec::new(),
        }
    }

    impl Sampler {
        fn panel(&mut self, now: Instant) -> Panel {
            // The title's frames: the last second's rate, large, and its
            // frame time; after the rate, in brackets, what the swap chain
            // was given while frame generation runs.
            let each = crate::dlssfg::generated_each();
            // Intel's swap chain (`crate::xefg`) shows this many pictures for each the layer presents.
            let xess = crate::xefg::status().map(|(_, shown_each)| shown_each);
            let shown = match (self.presents.front(), self.presents.back()) {
                (Some(&(t0, c0)), Some(&(t1, c1))) if (each > 0 || xess.is_some()) && t1 > t0 => {
                    let rate = (c1 - c0) as f64 / t1.duration_since(t0).as_secs_f64();
                    // Under AMD's swap chain only the title's own pictures
                    // are presented by the layer; the swap chain shows the
                    // generated ones besides (`crate::fsrfg::proxy`).
                    let amd = crate::fsrfg::proxy() && crate::dlssfg::running() == Some(crate::dlssfg::Generator::Fsr);
                    Some(match xess {
                        Some(shown_each) => rate * f64::from(shown_each),
                        None if amd => rate * f64::from(each + 1),
                        None => rate,
                    })
                }
                _ => None,
            };
            let (mut n, mut sum) = (0u32, 0.0f32);
            for &ms in self.times.iter().rev() {
                if sum >= RATE_OVER_MS {
                    break;
                }
                (n, sum) = (n + 1, sum + ms);
            }
            let longest = self.times.iter().copied().fold(0.0f32, f32::max);
            let mut head = Vec::new();
            if n > 0 {
                let rate = format!("{:.0}", n as f32 * 1000.0 / sum);
                let mut after = rate.chars().count() as u16 * 2 + 1;
                head.push(span(0, rate, Tone::Heading));
                if let Some(shown) = shown {
                    let shown = format!("({shown:.0})");
                    let width = shown.chars().count() as u16;
                    head.push(span(after, shown, Tone::Rgb(GENERATED)));
                    after += width + 1;
                }
                head.push(span(after, "fps", Tone::Dim));
                head.push(right(format!("{:.1} ms", sum / n as f32), Tone::Value));
            } else {
                head.push(span(0, "-", Tone::Dim));
                head.push(span(3, "fps", Tone::Dim));
            }
            let mut rows = vec![
                Row { band: Band::Title, spans: vec![span(0, TITLE, Tone::Heading)] },
                Row { band: Band::Head, spans: head },
            ];
            // The frames' times, a bar each, the top of the graph the
            // longest (at least 33.3 ms, a frame at 30 fps), coloured by
            // their time against the median ([`bar_tone`]).
            let mut sorted: Vec<f32> = self.times.iter().copied().collect();
            sorted.sort_by(f32::total_cmp);
            let median = sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
            let top = longest.max(1000.0 / 30.0);
            let bars = self
                .times
                .iter()
                .map(|&ms| ((ms / top * 255.0).clamp(0.0, 255.0) as u8, bar_tone(ms, median)))
                .collect();
            rows.push(Row {
                band: Band::Bars(bars),
                spans: Vec::new(),
            });
            // The last minute's frames: the slowest hundredth and the
            // slowest thousandth of them, each as the mean of those
            // frames' times (at least one frame).
            let mut slowest: Vec<f32> = self.minute.iter().copied().collect();
            slowest.sort_by(|a, b| b.total_cmp(a));
            let low = |share: f32| {
                let k = ((slowest.len() as f32 * share).ceil() as usize).max(1);
                slowest[..k].iter().sum::<f32>() / k as f32
            };
            for (key, share) in [("perf.1pct_low", 0.01), ("perf.01pct_low", 0.001)] {
                if slowest.len() >= LOWS_LEAST {
                    rows.push(line(vivivi_core::i18n::text(key), rate_and_time(low(share)), Tone::Value));
                } else {
                    rows.push(line(vivivi_core::i18n::text(key), "-", Tone::Dim));
                }
            }
            // How busy the card was in the frame line's last second.
            let busy = f32::from_bits(BUSY.load(Ordering::Relaxed));
            if busy.is_nan() {
                rows.push(line("GPU", "-", Tone::Dim));
            } else {
                rows.push(line("GPU", format!("{busy:.0}%"), Tone::Value));
            }
            // The process's processor time over the samples' span, as a
            // share of all logical processors (as Task Manager counts).
            let span_of = |a: &(Instant, u64, u64, Option<u64>), b: &(Instant, u64, u64, Option<u64>)| {
                b.0.duration_since(a.0).as_secs_f64()
            };
            let (first, last) = (self.samples.front(), self.samples.back());
            let cpu = match (first, last) {
                (Some(a @ &(_, _, _, Some(t0))), Some(b @ &(_, _, _, Some(t1)))) if span_of(a, b) > 0.0 => {
                    let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
                    Some((t1.saturating_sub(t0)) as f64 / 1e7 / span_of(a, b) / cores * 100.0)
                }
                _ => None,
            };
            match cpu {
                Some(pct) => rows.push(line("CPU", format!("{pct:.0}%"), Tone::Value)),
                None => rows.push(line("CPU", "-", Tone::Dim)),
            }
            // The PC's memory in use of the memory installed, the game's
            // part (the process's private memory in the PC's physical
            // memory, `crate::host::private_resident`) named in its bar's
            // colour and first in the bar, the rest of the PC's after it.
            let game = crate::host::private_resident();
            match ram() {
                Some((_, used, installed)) => {
                    let game = game.min(used);
                    rows.push(Row {
                        band: Band::Plain,
                        spans: vec![
                            span(0, "RAM", Tone::Dim),
                            span(5, format!("game {:.1}", gb(game)), Tone::Rgb(RAM_GAME)),
                            right(format!("{:.1} / {:.0} GB", gb(used), gb(installed)), Tone::Value),
                        ],
                    });
                    rows.push(meter(&[(game, RAM_GAME), (used - game, RAM_OTHER)], installed));
                }
                None => rows.push(line("RAM", format!("game {:.1} GB", gb(game)), Tone::Value)),
            }
            // The card's own memory in use of the card's size, in the
            // system's warning tone past the budget the system gives the
            // process.
            let host = crate::host::host();
            match host.and_then(|h| h.video_memory_groups()) {
                Some(g) => {
                    let (budget, used) = (g[0][0], g[0][1]);
                    let card = host.and_then(|h| h.adapter_memory()).filter(|&b| b > 0).unwrap_or(budget).max(used);
                    let tone = if used > budget { Tone::Fixed } else { Tone::Value };
                    rows.push(line("VRAM", format!("{:.1} / {:.0} GB", gb(used), gb(card)), tone));
                    rows.push(meter(&[(used, VRAM_USED)], card));
                }
                None => rows.push(line("VRAM", "-", Tone::Dim)),
            }
            // Ray tracing: on while the host builds the title's structures
            // (the title builds its top level every frame while it traces),
            // idle while host ray tracing is set up but built nothing in the
            // last second, off without it; "-" before it is set up or
            // refused (a moment after the start).
            let (builds, host_rt) = crate::rt::activity();
            let (rt, rt_tone) = match (self.rt.live(builds, now), host_rt) {
                (true, _) => ("menu.choice.on", Tone::Rgb(GENERATED)),
                (false, true) => ("perf.rt_idle", Tone::Dim),
                (false, false) => ("menu.choice.off", Tone::Dim),
            };
            if crate::rt::decided() {
                rows.push(line("RT", vivivi_core::i18n::text(rt), rt_tone));
            } else {
                rows.push(line("RT", "-", Tone::Dim));
            }
            // The host's draws a frame over the samples' span.
            let draws = match (first, last) {
                (Some(&(_, f0, d0, _)), Some(&(_, f1, d1, _))) if f1 > f0 => Some(d1.saturating_sub(d0) / (f1 - f0)),
                _ => None,
            };
            match draws {
                Some(d) => rows.push(line("DRAWS", format!("{d} / frame"), Tone::Value)),
                None => rows.push(line("DRAWS", "-", Tone::Dim)),
            }
            // Host pipelines made and loaded so far; while any is being
            // made, those being made and queued (the queue's count holds
            // both), in the warning tone.
            let [made, loaded, _making, waiting] = crate::pipeline::host_counts();
            if waiting > 0 {
                rows.push(line(
                    "PIPELINES",
                    format!("{}  ({waiting} compiling)", made + loaded),
                    Tone::Fixed,
                ));
            } else {
                rows.push(line("PIPELINES", format!("{}", made + loaded), Tone::Value));
            }
            let input = match INPUT.load(Ordering::Relaxed) {
                super::INPUT_PAD => Some("pad"),
                super::INPUT_MOUSE_KEYBOARD => Some("mouse & keyboard"),
                super::INPUT_SCRIPT => Some("script"),
                _ => None,
            };
            match input {
                Some(i) => rows.push(line("INPUT", i, Tone::Value)),
                None => rows.push(line("INPUT", "-", Tone::Dim)),
            }
            Panel { columns: COLUMNS, rows }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::fit;

        #[test]
        fn fit_counts_wide_characters_twice() {
            assert_eq!(fit("resolution", 3), "res");
            assert_eq!(fit("分辨率", 3), "分");
            assert_eq!(fit("RT", 10), "RT");
        }
    }
}
