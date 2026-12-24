//! Host pipelines are made by workers, from the start on: every pipeline
//! the list of an earlier run names ([`listed`], `super::created`) and
//! every one the title creates is queued at once, and the title is kept at
//! its menu until the queue is empty ([`holding_input`]), with the count
//! across the top of the picture ([`progress`]). Translating a shader and
//! the host driver's compile take from milliseconds to seconds each, and
//! the title draws with any of its 84,000 pipelines with no word before:
//! made at the first draw, each held the title's thread for its making
//! (one run: 1,050 first uses in 19 minutes of driving, 809 made by
//! title threads).
//!
//! A draw or dispatch whose pipeline is still not made (a first run has no
//! list, and the title creates its second batch 23 s before its world)
//! asks for it ahead of the queue and waits ([`ready`]).
//!
//! A graphics pipeline made before any draw asked for it is released as
//! soon as it is made ([`Pending::make`]): what its making leaves is its
//! cached blob on disk (`super::blobs`), compiled if the host had none or
//! refused the one it had, and the first draw with it makes it again from
//! that blob, in milliseconds, on the thread that asks ([`claim`]). Kept
//! alive, each of the 95,000 held its own cache of the driver's code and
//! its SPIR-V in the host's memory for the whole run (11.7 GB resident in
//! one run, the size of the blobs on disk), for the few thousand a
//! session draws with.
//!
//! A compute pipeline is kept from its making on (the title creates each of
//! its few thousand before its world); with `VIVIVI_VRAM_LEAN=1` only one
//! dispatches of earlier runs asked for is, and the others, half of them on
//! an RX 7700 XT, are released as graphics ones are, for the driver's memory
//! each holds ([`keep_compute`], upstream larp-amd #711). They are the
//! slowest to make again from a blob, a thread that dispatches with one not
//! made makes it itself, and a dispatch waits for it, as one dropped
//! meanwhile loses what later passes and frames read ([`Pending::lasting`]).
//!
//! With `VIVIVI_PIPELINE_HOLD=drawn` ([`hold_drawn`]) the title is held only
//! for the pipelines draws and dispatches of earlier runs asked for (the
//! drawn list, `VIVIVI_KEEP_DRAWN`, and the dispatched list), queued ahead of
//! the rest ([`Queue`]'s first lane). The rest is made after the hold, beside
//! the title, by fewer workers at a lower priority ([`role`]).

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

use super::Shader;
use super::host::{GraphicsState, HostPipeline};

/// What a host pipeline is made from, and the host pipeline once made.
pub(crate) struct Pending {
    shaders: Vec<Arc<Shader>>,
    pub(crate) graphics: Option<Box<GraphicsState>>,
    queue_state: AtomicU8,
    made: OnceLock<Option<HostPipeline>>,
    /// What identifies it across runs (shader containers and state).
    key: String,
    /// The frame a draw or dispatch first asked for it in ([`first_ask`]).
    asked: AtomicU64,
    /// It was made with nothing asking for it and released
    /// ([`Pending::make`]): the title's creation of it queues it no more
    /// ([`queue`]), the first draw or dispatch with it does.
    warmed: AtomicBool,
    /// Draws and dispatches dropped while it was being made: how many, the
    /// first and the last frame ([`note_dropped`]).
    #[cfg(feature = "diagnostics")]
    dropped: Mutex<Option<(u64, u64, u64)>>,
    /// The quad mask variant of this one's pipeline ([`Pending::quad_of`]),
    /// made with its graphics state.
    base: Option<Arc<Pending>>,
    /// Queued in the first lane and not finished ([`FIRST_WAITING`]).
    first: AtomicBool,
    /// The worker making it at the lowest priority, its index + 1 (the
    /// rest after a `drawn` hold); 0 otherwise ([`raise_maker`]).
    maker: AtomicUsize,
    /// A quad mask variant left from the hold to the background
    /// ([`quad_later`]): a draw waits for it, never draws whole meanwhile.
    deferred: AtomicBool,
    /// In the queue's later lane and not finished ([`LATER_WAITING`]).
    later: AtomicBool,
    /// Queued by the background fill ([`start_fill`], [`fill_after`]) and not
    /// finished: made only for the driver's cache, then released; not counted
    /// in [`WAITING`].
    fill: AtomicBool,
    /// Made once by the fill: not queued by it again.
    filled: AtomicBool,
    /// Its place among the listed graphics pipelines in the title's order
    /// of creation ([`LISTED_ORDER`]), `usize::MAX` if none.
    listed_at: AtomicUsize,
    /// Part of the title's culling chain (`crate::cullfirst::of_container`).
    cull: bool,
    /// Draws the title's shadows (`crate::cullfirst::shadow_container`).
    shadow: bool,
}

// SAFETY: D3D12 objects are free-threaded; the graphics state (whose input
// elements point into its own names) is only read after creation.
unsafe impl Send for Pending {}
// SAFETY: as above.
unsafe impl Sync for Pending {}

impl Pending {
    /// What the host driver compiles for it, one key per shader ([`Queue::pop_work`]):
    /// the shared container (alive while a pipeline with it is queued or made),
    /// and the low bit for a quad mask variant's pixel stage, a program of its own
    /// (larpcity 1243a7b).
    fn stage_keys(&self) -> impl Iterator<Item = usize> + '_ {
        let quad = self.base.is_some();
        self.shaders.iter().map(move |s| Arc::as_ptr(s) as usize | usize::from(quad && s.stage == "pixel"))
    }

    pub(crate) fn new(shaders: Vec<Arc<Shader>>, graphics: Option<Box<GraphicsState>>) -> Pending {
        let key = key_of(shaders.iter().map(|s| (s.stage, s.hash.as_str())), graphics.as_deref());
        let cull = shaders.iter().any(|s| crate::cullfirst::of_container(s.stage, &s.container));
        let shadow = shaders.iter().any(|s| crate::cullfirst::shadow_container(&s.container));
        Pending {
            shaders,
            graphics,
            queue_state: AtomicU8::new(NOT_QUEUED),
            made: OnceLock::new(),
            key,
            asked: AtomicU64::new(u64::MAX),
            warmed: AtomicBool::new(false),
            #[cfg(feature = "diagnostics")]
            dropped: Mutex::new(None),
            base: None,
            first: AtomicBool::new(false),
            maker: AtomicUsize::new(0),
            deferred: AtomicBool::new(false),
            later: AtomicBool::new(false),
            fill: AtomicBool::new(false),
            filled: AtomicBool::new(false),
            listed_at: AtomicUsize::new(usize::MAX),
            cull,
            shadow,
        }
    }

    /// What the quad mask variant of `base`'s host pipeline is made from
    /// (`super::quad_pipeline`): the same shaders and graphics state, and a key
    /// of its own.
    pub(crate) fn quad_of(base: &Arc<Pending>) -> Pending {
        Pending {
            shaders: base.shaders.clone(),
            graphics: None,
            queue_state: AtomicU8::new(NOT_QUEUED),
            made: OnceLock::new(),
            key: quad_key(&base.key),
            asked: AtomicU64::new(u64::MAX),
            warmed: AtomicBool::new(false),
            #[cfg(feature = "diagnostics")]
            dropped: Mutex::new(None),
            base: Some(base.clone()),
            first: AtomicBool::new(false),
            maker: AtomicUsize::new(0),
            deferred: AtomicBool::new(false),
            later: AtomicBool::new(false),
            fill: AtomicBool::new(false),
            filled: AtomicBool::new(false),
            listed_at: AtomicUsize::new(usize::MAX),
            cull: base.cull,
            shadow: base.shadow,
        }
    }

    /// What identifies it across runs ([`key_of`]).
    pub(crate) fn key(&self) -> &str {
        &self.key
    }

    /// Makes the host pipeline, and keeps it if it is a compute pipeline,
    /// if a draw has asked for it or if it cannot be made (which is kept
    /// as the answer); a graphics pipeline nothing has asked for is
    /// released, its blob on disk, and stands as not queued again. That
    /// choice is made under the queue's lock, where a first ask queues it
    /// ([`start`]): an ask before the choice is seen by it, and one after
    /// finds the pipeline not queued.
    fn make(&self) {
        if self.made.get().is_some() {
            return;
        }
        if let Some(why) = left_out(&self.shaders) {
            tracing::info!(pipeline = %self.key, reason = why, "pipeline: left out");
            let _ = self.made.set(None);
            let (lock, done) = &DONE;
            let _held = lock.lock().unwrap_or_else(|e| e.into_inner());
            done.notify_all();
            return;
        }
        super::blobs::pipeline_key(&self.key);
        let host = || match &self.base {
            None => {
                super::blobs::entry_reset();
                HostPipeline::new(&self.shaders, self.graphics.as_deref(), false)
            }
            Some(base) => {
                super::blobs::entry_reset();
                let made = HostPipeline::new(&self.shaders, base.graphics.as_deref(), true);
                if let Some(p) = &made {
                    tracing::debug!(shaders = ?self.shaders, pixel_stage_added = p.quad_stage, "quad mask variant: made");
                    #[cfg(feature = "diagnostics")]
                    crate::draw::quad_variant_made(p.quad_stage);
                }
                made
            }
        };
        // A graphics pipeline nothing has asked for is made only for its
        // blob (released below), so not at all when its blob is there
        // already (`super::blobs::unless_on_disk`): at a start after the
        // first, the listed ones were all read and created from their blobs
        // and released again, 102,687 in 43 to 47 s of the menu's hold
        // (two runs: 17 GB of blobs read). A draw asking for it
        // since makes it now; one asking later finds it released.
        // One a draw of an earlier run asked for is made and kept, as if
        // asked for already ([`drawn_before`]).
        // Upstream d241fd1 also keeps every quad mask variant once made; not
        // here: our runs list 11,675 of them (upstream's a few hundred), about
        // 1.4 GB kept and all made at each start. Those draws asked for are
        // kept as any drawn pipeline is (`VIVIVI_KEEP_DRAWN`).
        let drawn = !self.computes() && drawn_before(&self.key);
        // A compute pipeline dispatches of earlier runs asked for is kept as
        // one drawn is; the rest are made only for their blobs and released
        // ([`keep_compute`]), made again when a dispatch asks.
        let kept_compute = self.computes() && keep_compute(&self.key);
        let warming = !drawn && !kept_compute && self.asked.load(Ordering::Relaxed) == u64::MAX;
        // One of the background fill is made from its entry all the same
        // ([`passes_over_for_blob`]), and released below as any not asked for.
        let fill = self.fill.load(Ordering::Relaxed);
        let (mut made, passed) = super::blobs::unless_on_disk(passes_over_for_blob(warming, fill), host);
        if passed {
            // Its entry is on disk: the next start leaves it to its first
            // draw (`super::index`). A compute pipeline released with
            // `VIVIVI_VRAM_LEAN` ([`keep_compute`]) is not noted: the index
            // holds graphics pipelines only, as before.
            if !self.computes() {
                super::index::note(&self.key);
            }
            let released = {
                let _queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
                let asked = self.asked.load(Ordering::Relaxed) != u64::MAX;
                if !asked {
                    self.warmed.store(true, Ordering::Relaxed);
                    self.queue_state.store(NOT_QUEUED, Ordering::Relaxed);
                }
                !asked
            };
            if released {
                let (lock, done) = &DONE;
                let _held = lock.lock().unwrap_or_else(|e| e.into_inner());
                done.notify_all();
                return;
            }
            made = host();
        }
        if made.is_some() && !self.computes() && super::blobs::entry_kept() {
            super::index::note(&self.key);
        }
        let compute = made.is_some() && kept_compute;
        if drawn && made.is_some() {
            KEPT_DRAWN.fetch_add(1, Ordering::Relaxed);
        }
        let keep = made.is_none() || compute || drawn || {
            let _queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
            let asked = self.asked.load(Ordering::Relaxed) != u64::MAX;
            if !asked {
                self.warmed.store(true, Ordering::Relaxed);
                self.queue_state.store(NOT_QUEUED, Ordering::Relaxed);
            }
            asked
        };
        if keep {
            let kept = if compute { &KEPT_COMPUTE } else { &KEPT_FOR_DRAWS };
            kept.fetch_add(u64::from(made.is_some()), Ordering::Relaxed);
            let _ = self.made.set(made);
        } else {
            RELEASED.fetch_add(1, Ordering::Relaxed);
            drop(made);
        }
        {
            let (lock, done) = &DONE;
            let _held = lock.lock().unwrap_or_else(|e| e.into_inner());
            done.notify_all();
        }
        #[cfg(feature = "diagnostics")]
        if let Some((count, first, last)) = self.dropped.lock().unwrap_or_else(|e| e.into_inner()).take() {
            tracing::debug!(
                count,
                first,
                last,
                shaders = %self.named(),
                "pipeline: made after draws or dispatches with it were dropped while it was being made"
            );
        }
    }

    /// Whether it is a compute pipeline.
    fn computes(&self) -> bool {
        matches!(self.shaders.as_slice(), [only] if only.stage == "compute")
    }

    /// Whether a `drawn` hold makes it before the title gets its input
    /// ([`hold_drawn`]): a graphics pipeline draws of earlier runs asked
    /// for, a compute pipeline dispatches of earlier runs asked for, and
    /// every compute pipeline while no dispatch is listed (a list of the
    /// builds before this). A dispatch with a compute pipeline not made
    /// waits for it whatever it costs (what it writes is read by later
    /// passes and frames, [`Pending::lasting`]); with the list those are
    /// the few the earlier runs did not dispatch.
    fn first_lane(&self) -> bool {
        if self.computes() {
            let dispatched = dispatched_list();
            dispatched.is_empty() || dispatched.contains(&self.key)
        } else {
            drawn_before(&self.key)
        }
    }

    /// Whether what a draw or dispatch with it would have written can be
    /// lost for good when it is dropped ([`wait_lasting`]): a dispatch's
    /// results are read by later passes and frames, the title's
    /// decoration bake draws its characters' skin once, while it loads,
    /// its culling chain feeds indirect draws (`crate::cullfirst::on`),
    /// and shadow draws feed cached cascades (`crate::cullfirst::shadow_wait`).
    fn lasting(&self) -> bool {
        self.computes()
            || self.shaders.iter().any(|s| crate::draw::BAKE_PIXEL_SHADERS.contains(&s.hash.as_str()))
            || (self.cull && crate::cullfirst::on())
            || (self.shadow && crate::cullfirst::shadow_wait())
    }

    /// Its shaders with the title's names for them, from their containers
    /// (diagnostics).
    #[cfg(feature = "diagnostics")]
    fn named(&self) -> String {
        let named: Vec<String> = self
            .shaders
            .iter()
            .map(|s| format!("{} {} {}", s.stage, s.hash, entry_name(&s.container).unwrap_or("?")))
            .collect();
        named.join(", ")
    }
}

/// What identifies a title pipeline across runs: its shaders, by stage and
/// container hash, and all its graphics state holds.
pub(crate) fn key_of<'a>(shaders: impl Iterator<Item = (&'a str, &'a str)>, graphics: Option<&GraphicsState>) -> String {
    let mut key = blake3::Hasher::new();
    for (stage, hash) in shaders {
        key.update(stage.as_bytes());
        key.update(hash.as_bytes());
    }
    key.update(graphics.map(|g| g.describe()).unwrap_or_default().as_bytes());
    key.finalize().to_hex()[..32].to_owned()
}

/// The title's name of a shader (`PS_<name>_<hash>_Wrapped`), as its
/// container holds it (diagnostics).
#[cfg(feature = "diagnostics")]
fn entry_name(container: &[u8]) -> Option<&str> {
    const END: &[u8] = b"_Wrapped";
    let end = container.windows(END.len()).position(|w| w == END)? + END.len();
    let start = container[..end]
        .iter()
        .rposition(|b| !(b.is_ascii_alphanumeric() || *b == b'_'))
        .map_or(0, |i| i + 1);
    std::str::from_utf8(&container[start..end]).ok()
}

/// A draw or dispatch with `p` was dropped while it was being made
/// (diagnostics): its first such drop is said at once, with the shaders'
/// names; how many there were, and in which frames, when it is made. (The
/// frame lines' counts of drops by reason cover one second in five.)
#[cfg(feature = "diagnostics")]
pub(crate) fn note_dropped(p: &Pending) {
    let frame = crate::frame::current();
    let mut dropped = p.dropped.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((count, _, last)) = dropped.as_mut() {
        *count += 1;
        *last = frame;
        return;
    }
    *dropped = Some((1, frame, frame));
    drop(dropped);
    tracing::debug!(
        frame,
        lasting = p.lasting(),
        shaders = %p.named(),
        "pipeline: a draw or dispatch dropped while it is being made (the first with this pipeline)"
    );
}

/// Why a pipeline has no host pipeline (diagnostics): its shaders that do
/// not translate, else "refused" or "being made"; `None` if it has one.
#[cfg(feature = "diagnostics")]
pub(crate) fn missing(p: &Pending) -> Option<String> {
    match p.made.get() {
        Some(Some(_)) => None,
        None => Some("being made".into()),
        Some(None) => {
            let failed: Vec<String> = p
                .shaders
                .iter()
                .filter(|s| matches!(s.translated.get(), Some(None)))
                .map(|s| format!("{} {}", s.stage, s.hash))
                .collect();
            Some(if failed.is_empty() {
                format!("refused {:?}", p.shaders)
            } else {
                failed.join(" + ")
            })
        }
    }
}

/// Graphics pipelines kept for the draws that asked for them, compute
/// pipelines (all kept), and the graphics pipelines released as soon as
/// made because nothing had asked ([`Pending::make`]).
static KEPT_FOR_DRAWS: AtomicU64 = AtomicU64::new(0);
static KEPT_COMPUTE: AtomicU64 = AtomicU64::new(0);
static RELEASED: AtomicU64 = AtomicU64::new(0);
/// Of [`KEPT_FOR_DRAWS`]: kept from their making on because a draw of an
/// earlier run asked for them ([`drawn_before`]).
static KEPT_DRAWN: AtomicU64 = AtomicU64::new(0);

/// `VIVIVI_KEEP_DRAWN` (default on; `0` or `off` turns it off): the graphics
/// pipelines draws ask for are listed on disk (`super::created::note_drawn`),
/// and at the next start each listed one is kept once made instead of being
/// released for its blob. Released, the first draw with it makes it again
/// from the blob on the title's thread, 1.6 to 2 ms each, some 1,450 of
/// them at a world's entry and at scene cuts (larp issue #51). Kept, each
/// holds its driver code in memory for the run. Not part of the shader
/// cache's key: the translation does not change.
fn keep_drawn() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("VIVIVI_KEEP_DRAWN").map_or(true, |v| v != "0" && !v.eq_ignore_ascii_case("off"));
        tracing::info!(on, "pipelines: the ones draws asked for in earlier runs kept once made (VIVIVI_KEEP_DRAWN)");
        on
    })
}

/// Whether a draw of an earlier run asked for the graphics pipeline with
/// `key` (the list `super::created::drawn` reads once, at the first ask).
fn drawn_before(key: &str) -> bool {
    drawn_list().contains(key)
}

/// The keys of the graphics pipelines draws of earlier runs asked for
/// (empty with `VIVIVI_KEEP_DRAWN` off), read once.
fn drawn_list() -> &'static HashSet<String> {
    static DRAWN: OnceLock<HashSet<String>> = OnceLock::new();
    DRAWN.get_or_init(|| {
        if !keep_drawn() {
            return HashSet::new();
        }
        let (drawn, session) = super::created::drawn();
        tracing::info!(
            count = drawn.len(),
            session,
            "pipelines: those draws of earlier runs asked for are kept once made"
        );
        drawn
    })
}

/// Whether a compute pipeline is kept from its making on: every one, as
/// before, unless `VIVIVI_VRAM_LEAN=1` (`crate::vramlean`); with it, one
/// dispatches of earlier runs asked for, every one while no dispatch is
/// listed, and every one with `VIVIVI_KEEP_COMPUTE=all` (upstream larp-amd
/// #711). On an RX 7700 XT the 2,682 compute pipelines a drive made held
/// 471 MB of the card's memory in the driver (`crate::vramtrace`); 1,341 of
/// them were ever dispatched. One released is made again from its blob when
/// a dispatch asks, and the dispatch waits for it ([`Pending::lasting`]); it
/// is listed for the next start then.
fn keep_compute(key: &str) -> bool {
    static ALL: OnceLock<bool> = OnceLock::new();
    if !crate::vramlean::on()
        || *ALL.get_or_init(|| std::env::var("VIVIVI_KEEP_COMPUTE").is_ok_and(|v| v.trim().eq_ignore_ascii_case("all")))
    {
        return true;
    }
    let dispatched = dispatched_list();
    dispatched.is_empty() || dispatched.contains(key)
}

/// The keys of the compute pipelines dispatches of earlier runs asked for
/// (empty with `VIVIVI_KEEP_DRAWN` off), read once.
fn dispatched_list() -> &'static HashSet<String> {
    static DISPATCHED: OnceLock<HashSet<String>> = OnceLock::new();
    DISPATCHED.get_or_init(|| if keep_drawn() { super::created::dispatched() } else { HashSet::new() })
}

/// `VIVIVI_PIPELINE_HOLD` (`all`, the default, or `drawn`): what the title is
/// held at its menu for ([`holding_input`]) and its render phases wait for
/// ([`wait_until_all_made`]).
///
/// - `all`: every queued pipeline, the whole listed set (102,515 in one
///   run): 27 to 74 s with every cache warm (graphics pipelines with a
///   blob on disk are passed over, [`Pending::make`]). With the driver's
///   own cache empty (a new driver, another exe name) the driver compiles
///   every compute pipeline and every graphics pipeline a draw asked for
///   before; after a change to the translation (no blob on disk) every
///   pipeline is made anew, 20 to 30 minutes.
/// - `drawn`: the pipelines of the first lane ([`Pending::first_lane`]):
///   the graphics pipelines of the drawn list (about 2,200, at most 6,000)
///   and the compute pipelines dispatches of earlier runs asked for (of
///   2,682; all of them while none is listed), and what the title asks for
///   meanwhile. The rest is made after the hold, beside the title,
///   by fewer workers at a lower priority ([`role`],
///   `VIVIVI_PIPELINE_BACKGROUND_THREADS`). A draw with one of them not made
///   yet asks for it ahead of the rest and waits for it as with `all`
///   ([`ready`]); with `VIVIVI_PIPELINE_WAIT_MS` it is dropped for a frame
///   instead, never a draw or dispatch whose loss would last
///   ([`Pending::lasting`]).
///
/// `drawn` stands as `all` when the drawn list has fewer than
/// [`DRAWN_HOLD_MIN`] entries (a first run, `VIVIVI_KEEP_DRAWN=0`): the world
/// would start with most of what it draws not made.
fn hold_drawn() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        if !parse_hold_drawn(std::env::var("VIVIVI_PIPELINE_HOLD").ok().as_deref()) {
            tracing::info!("pipelines: the title is held until every queued pipeline is made (VIVIVI_PIPELINE_HOLD=all)");
            return false;
        }
        let drawn = drawn_list().len();
        if drawn < DRAWN_HOLD_MIN {
            tracing::warn!(
                drawn,
                needed = DRAWN_HOLD_MIN,
                keep_drawn = keep_drawn(),
                "pipelines: VIVIVI_PIPELINE_HOLD=drawn, but the drawn list is too short; the title is held until every \
                 queued pipeline is made"
            );
            return false;
        }
        let dispatched = dispatched_list().len();
        tracing::info!(
            drawn,
            dispatched,
            every_compute_pipeline = dispatched == 0,
            background_workers = background_workers(),
            "pipelines: the title is held for the pipelines draws and dispatches of earlier runs asked for, the \
             rest is made after it in the background (VIVIVI_PIPELINE_HOLD=drawn)"
        );
        true
    })
}

/// Entries the drawn list needs for a `drawn` hold ([`hold_drawn`]).
const DRAWN_HOLD_MIN: usize = 200;

fn parse_hold_drawn(value: Option<&str>) -> bool {
    value.is_some_and(|v| v.trim().eq_ignore_ascii_case("drawn"))
}

/// `VIVIVI_PIPELINE_BACKGROUND_THREADS` (1 to 32, default 2): the workers
/// that make the rest after a `drawn` hold ([`role`]). Beside them one
/// worker makes only what the title waits for.
fn background_workers() -> usize {
    static COUNT: OnceLock<usize> = OnceLock::new();
    *COUNT.get_or_init(|| parse_background_workers(std::env::var("VIVIVI_PIPELINE_BACKGROUND_THREADS").ok().as_deref()))
}

fn parse_background_workers(value: Option<&str>) -> usize {
    value.and_then(|v| v.trim().parse::<usize>().ok()).map_or(BACKGROUND_WORKERS, |n| n.clamp(1, 32))
}

const BACKGROUND_WORKERS: usize = 2;

/// Each worker's own thread handle (`OpenThread`, as a number; 0: none),
/// by its index, never closed: a handle closed and its number taken again
/// would raise another thread ([`raise_maker`]).
static WORKER_THREADS: [AtomicUsize; 32] = [const { AtomicUsize::new(0) }; 32];

/// A title thread raised the worker ([`raise_maker`]): it sets its own
/// priority again before its next pipeline.
static WORKER_RAISED: [AtomicBool; 32] = [const { AtomicBool::new(false) }; 32];

/// Workers raised for a title thread that waited ([`raise_maker`]).
static RAISED: AtomicU64 = AtomicU64::new(0);

/// A draw or dispatch asks for `p`, not made yet: a worker that makes it at
/// the lowest priority (one of the rest after a `drawn` hold, taken before
/// anything asked) is raised to normal, the title thread's own, so the
/// wait is not left to the time the title's threads leave over. What is
/// asked for is never taken at the lowest priority ([`workers`]); this is
/// for what was taken before the ask. The worker may have gone on to its
/// next pipeline meanwhile, which then has the raise; it sets its own
/// priority again before the one after ([`WORKER_RAISED`]).
fn raise_maker(p: &Pending) {
    let maker = p.maker.load(Ordering::Relaxed);
    let Some(i) = maker.checked_sub(1) else { return };
    let Some(handle) = WORKER_THREADS.get(i).map(|h| h.load(Ordering::Relaxed)).filter(|&h| h != 0) else {
        return;
    };
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::Threading::{SetThreadPriority, THREAD_PRIORITY_NORMAL};
    // SAFETY: a worker's thread handle, open for the process's life; a
    // thread that has ended is not changed by it.
    let _ = unsafe { SetThreadPriority(HANDLE(handle as *mut _), THREAD_PRIORITY_NORMAL) };
    // Marked after the raise: a worker that looked at its mark just before
    // keeps the raise for one pipeline more, never for good.
    if let Some(raised) = WORKER_RAISED.get(i) {
        raised.store(true, Ordering::Relaxed);
    }
    if RAISED.fetch_add(1, Ordering::Relaxed) == 0 {
        tracing::debug!(
            worker = i,
            "pipelines: a draw or dispatch asked for one a background worker was making, the worker raised \
             (the first)"
        );
    }
}

/// What a pipeline worker makes ([`role`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Role {
    /// Anything queued.
    Any,
    /// What the title asks for, and the first lane: not the rest.
    Foreground,
    /// Nothing: the worker ends.
    Leave,
}

/// What worker `index` of `workers` makes: anything while the title is
/// held, and with an `all` hold. After a `drawn` hold (`after_drawn`) worker
/// 0 makes only what the title asks for and the first lane, so a draw that
/// waits finds a worker free; the next `background` make the rest too (at a
/// lower priority, `workers`); the others end. A single worker makes
/// anything.
fn role(index: usize, workers: usize, background: usize, after_drawn: bool) -> Role {
    if !after_drawn || workers < 2 {
        return Role::Any;
    }
    match index {
        0 => Role::Foreground,
        i if i <= background => Role::Any,
        _ => Role::Leave,
    }
}

/// Signalled whenever a worker has made a pipeline.
static DONE: (Mutex<()>, Condvar) = (Mutex::new(()), Condvar::new());

/// Waiting allowed per title frame, over all threads.
const WAIT_BUDGET: Duration = Duration::from_millis(500);

/// Pipelines queued and not made yet.
static WAITING: AtomicU64 = AtomicU64::new(0);

/// Pipelines queued and not made yet (for the frame line).
pub(crate) fn waiting() -> u64 {
    WAITING.load(Ordering::Relaxed)
}

/// The host pipeline if it is made (or is made within the frame's budget);
/// queues it on first use.
pub(crate) fn ready(p: &Arc<Pending>) -> Option<&HostPipeline> {
    let frame = crate::frame::current();
    if p.asked.load(Ordering::Relaxed) == u64::MAX
        && p.asked.compare_exchange(u64::MAX, frame, Ordering::Relaxed, Ordering::Relaxed).is_ok()
    {
        if let Some(base) = &p.base {
            // The next start makes the variant with its pipeline ([`listed`]).
            super::created::note_quad(&base.key);
        }
        // The next start keeps it once made ([`drawn_before`]); a `drawn`
        // hold makes it first ([`Pending::first_lane`]).
        if keep_drawn() {
            if p.computes() {
                super::created::note_dispatched(&p.key);
            } else {
                super::created::note_drawn(&p.key);
            }
        }
        if !p.computes() && p.base.is_none() {
            fill_after(p);
        }
    }
    if p.made.get().is_none() {
        start(p, REQUESTED);
        raise_maker(p);
        // A quad mask variant left from the hold to the background
        // ([`quad_later`]) is waited for until made, never drawn whole: no
        // wait that can end.
        let deferred = p.deferred.load(Ordering::Relaxed);
        if p.base.is_some() && !p.lasting() && !quad_variant_waits() && !deferred {
            // A quad mask variant not made yet: the draw takes its base
            // pipeline meanwhile (`draw::State::quad_pipeline`); no wait.
        } else if !p.lasting()
            && !deferred
            && let Some(budget) = pipeline_wait_budget()
        {
            wait_budgeted(p, frame, budget);
        } else if waits_for_all() || deferred {
            if deferred && !holding_input() {
                DEFERRED_WAITS[0].fetch_add(1, Ordering::Relaxed);
            }
            let began = Instant::now();
            wait_for(p, frame);
            if deferred && !holding_input() {
                DEFERRED_WAITS[1].fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
            }
        } else {
            wait(p, frame);
            if p.made.get().is_none() && p.lasting() && p.asked.load(Ordering::Relaxed) == frame {
                wait_lasting(p, frame);
            }
        }
    }
    p.made.get()?.as_ref()
}

/// Whether a draw waits for its quad mask variant (`Pending::quad_of`)
/// being made, `VIVIVI_QUAD_VARIANT_WAIT=1` (the earlier behaviour). By
/// default it does not (upstream d241fd1): a variant not made yet was made
/// on the thread that waits for it, the title's, a graphics compile of up
/// to 2.7 s with the whole frame held. Drawn with its base pipeline
/// meanwhile, the draw covers the pixels the mask would leave out, for the
/// frames until the workers have made the variant. A lasting variant (its
/// pixel program bakes into a target kept across frames) keeps the wait.
fn quad_variant_waits() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("VIVIVI_QUAD_VARIANT_WAIT").as_deref() == Ok("1");
        if on {
            tracing::info!("pipelines: draws wait for their quad mask variant being made (VIVIVI_QUAD_VARIANT_WAIT)");
        }
        on
    })
}

fn parse_wait_budget(raw: Option<&str>) -> Option<Duration> {
    let ms = raw?.trim().parse::<u64>().ok()?;
    (ms > 0).then(|| Duration::from_millis(ms))
}

/// Opt-in per-frame wait budget (`VIVIVI_PIPELINE_WAIT_MS=<ms>`) for
/// non-lasting graphics pipelines. Unset or 0 keeps the default wait path.
fn pipeline_wait_budget() -> Option<Duration> {
    static BUDGET: OnceLock<Option<Duration>> = OnceLock::new();
    *BUDGET.get_or_init(|| {
        let budget = parse_wait_budget(std::env::var("VIVIVI_PIPELINE_WAIT_MS").ok().as_deref());
        if let Some(d) = budget {
            tracing::info!(
                budget_ms = d.as_millis() as u64,
                "pipelines: graphics pipelines use opt-in per-frame wait budget (VIVIVI_PIPELINE_WAIT_MS)"
            );
        }
        budget
    })
}

/// Whether a draw or dispatch whose pipeline is being made waits for it,
/// however long that takes: nothing is dropped for a pipeline that is
/// being made. On where the title's watchdog can be fed
/// ([`feed_watchdog_at`]: this build of the title); otherwise the frame's
/// budget ([`wait`]) and the waits past it ([`wait_lasting`]).
///
/// Two cold runs dropped the first frames of work the title
/// sets up once and then carries from frame to frame (hair strands, the
/// sky's and the lights' caches), and stayed wrong minutes after every
/// pipeline was made (hair broken, the scene darker); a warm run,
/// same build, dropped almost nothing and was right. A warm run's late
/// pipeline is rare (18 first drops in all of it) and costs one load or
/// compile (a tenth of a second mostly; graphics ones are made on the
/// waiting thread), so it is waited for too.
fn waits_for_all() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = HEARTBEAT.load(Ordering::Relaxed) != 0;
        tracing::info!(
            on,
            "pipelines: draws and dispatches wait for every pipeline being made, however long (where the title's \
             watchdog is fed)"
        );
        on
    })
}

/// The title's watchdog heartbeat (0: not known for this build).
static HEARTBEAT: AtomicUsize = AtomicUsize::new(0);

/// The title's watchdog heartbeat is at `at` (`vivivi_loader::watchdog_heartbeat`).
pub(crate) fn feed_watchdog_at(at: usize) {
    HEARTBEAT.store(at, Ordering::Relaxed);
    feeder();
}

/// Whether the watchdog is fed for the whole run and not only while a title
/// thread waits for a pipeline: with GPU-based validation on
/// (`VIVIVI_D3D12_GBV` with the debug layer; `crate::host`). Validation
/// patches every shader, a pipeline's first use then takes a third of a
/// second to a second with no title thread in [`wait_for`], and the
/// world's first frame outlasts the watchdog's 30 seconds (one run
/// was ended by the watchdog). A frame's time under validation
/// says nothing the watchdog should judge.
fn feeds_always() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var_os("VIVIVI_D3D12_DEBUG").is_some()
            && std::env::var_os("VIVIVI_D3D12_GBV").is_some()
    })
}

/// Title threads waiting in [`wait_for`] now.
static IN_WAIT: AtomicU64 = AtomicU64::new(0);

/// A stretch of time in which title threads waited for pipelines
/// ([`wait_for`]), from the first wait to the last one's end with less
/// than a second between waits.
struct Episode {
    began: Instant,
    frame: u64,
    /// Library loads and compiles so far when it began, and those made by
    /// title threads ([`MADE_HERE`]).
    made: u64,
    here: u64,
    waits: u64,
    longest: Duration,
    /// When the last wait ended (`None` while one is under way).
    ended: Option<Instant>,
    /// When it was last said while under way ([`tell_episode`]).
    told: Option<Instant>,
}

static EPISODE: Mutex<Option<Episode>> = Mutex::new(None);

/// Library loads and compiles so far.
fn made_so_far() -> u64 {
    super::blobs::MADE.load(Ordering::Relaxed) + super::blobs::LOADED.load(Ordering::Relaxed)
}

/// Episodes under a second, and their milliseconds (said in the
/// "host pipelines: all made" line).
static SHORT: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// Waits for `p` until it is made: on this thread if no worker has taken
/// it, else until the worker is done. The watchdog is fed meanwhile
/// ([`feeder`]).
///
/// A compute pipeline is made here too, not put at the front of the queue
/// for a worker: in one cold run a thread that waited hid the title's next
/// dispatch, so one pipeline was made at a time (240 compute
/// pipelines, one or two in flight, 7 of the 8 workers idle). With every
/// pipeline queued at creation ([`created`]) the workers are all busy, and
/// a pipeline put at the front waited for one of them to come free; made
/// here, the title's next need is a compiler of its own beside the
/// workers. (The budgeted waits leave compute to the workers: a compile
/// can take many seconds, and those waits can end.)
fn wait_for(p: &Arc<Pending>, frame: u64) {
    let _zone = vivivi_tracy::zone!("pipeline: wait until made");
    feeder();
    if IN_WAIT.fetch_add(1, Ordering::Relaxed) == 0 {
        let mut episode = EPISODE.lock().unwrap_or_else(|e| e.into_inner());
        match episode.as_mut() {
            Some(e) => e.ended = None,
            None => {
                *episode = Some(Episode {
                    began: Instant::now(),
                    frame,
                    made: made_so_far(),
                    here: MADE_HERE.load(Ordering::Relaxed),
                    waits: 0,
                    longest: Duration::ZERO,
                    ended: None,
                    told: None,
                })
            }
        }
    }
    let started = Instant::now();
    let here = claim(p);
    if here {
        let _noted = crate::stall::doing(crate::stall::Doing::PipelineMake, frame);
        make_here(p);
    } else {
        let _noted = crate::stall::doing(crate::stall::Doing::PipelineWait, frame);
        let (lock, done) = &DONE;
        let mut held = lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut said = Duration::from_secs(60);
        while p.made.get().is_none() {
            held = done.wait_timeout(held, Duration::from_secs(1)).unwrap_or_else(|e| e.into_inner()).0;
            if started.elapsed() >= said {
                said *= 2;
                tracing::warn!(
                    s = started.elapsed().as_secs(),
                    being_made = waiting(),
                    shaders = ?p.shaders,
                    "pipeline: a draw or dispatch is still waiting for it"
                );
            }
        }
    }
    let waited = started.elapsed();
    if long_in_play(waited, holding_input()) {
        // Said for the first 16 and then at each power of two: which pipeline
        // a frame of the world stood for, and whether this thread made it.
        static SAID: AtomicU64 = AtomicU64::new(0);
        let nth = SAID.fetch_add(1, Ordering::Relaxed) + 1;
        if nth <= 16 || nth.is_power_of_two() {
            tracing::info!(
                ms = waited.as_millis() as u64,
                made_by_this_thread = here,
                compute = p.computes(),
                lasting = p.lasting(),
                variant = p.base.is_some(),
                deferred = p.deferred.load(Ordering::Relaxed),
                shaders = ?p.shaders,
                nth,
                "pipeline: a draw or dispatch waited for its pipeline in play"
            );
        }
    }
    let mut episode = EPISODE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(e) = episode.as_mut() {
        e.waits += 1;
        e.longest = e.longest.max(waited);
        if IN_WAIT.fetch_sub(1, Ordering::Relaxed) == 1 {
            e.ended = Some(Instant::now());
        }
    } else {
        IN_WAIT.fetch_sub(1, Ordering::Relaxed);
    }
}

/// A wait for a pipeline long enough to be seen as a hitch.
const LONG_WAIT: Duration = Duration::from_millis(250);

/// Whether a wait of `waited` is said in the log ([`wait_for`]): a long one
/// once the title has its input (while it is held at its menu every draw
/// waits for the pipelines being made, and the count across the top says so).
fn long_in_play(waited: Duration, holding: bool) -> bool {
    !holding && waited >= LONG_WAIT
}

/// Ends the episode if no wait is under way and the last ended a second
/// ago or more: said in a line if it took a second or more.
fn end_episode() {
    let mut episode = EPISODE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(e) = episode.as_ref() else { return };
    let Some(ended) = e.ended else { return };
    if IN_WAIT.load(Ordering::Relaxed) != 0 || ended.elapsed() < Duration::from_secs(1) {
        return;
    }
    let took = ended.duration_since(e.began);
    if took >= Duration::from_secs(1) {
        tracing::debug!(
            frames_begun_meanwhile = crate::frame::current().saturating_sub(e.frame),
            first_frame = e.frame,
            s = format_args!("{:.1}", took.as_secs_f64()),
            pipelines_made_meanwhile = made_so_far().saturating_sub(e.made),
            made_by_title_threads = MADE_HERE.load(Ordering::Relaxed).saturating_sub(e.here),
            waits = e.waits,
            longest_s = format_args!("{:.1}", e.longest.as_secs_f64()),
            still_being_made = waiting(),
            "pipelines: title threads waited for pipelines being made"
        );
    } else {
        SHORT[0].fetch_add(1, Ordering::Relaxed);
        SHORT[1].fetch_add(took.as_millis() as u64, Ordering::Relaxed);
    }
    *episode = None;
}

/// Says an episode under way every 30 s (its end is said by
/// [`end_episode`]; in one run it never ended, and no single wait reached
/// the minute that [`wait_for`] warns at): how long so far, the pipelines
/// made meanwhile (by anyone: loaded or compiled), and who is making what.
fn tell_episode() {
    const EVERY: Duration = Duration::from_secs(30);
    let mut episode = EPISODE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(e) = episode.as_mut() else { return };
    if e.told.unwrap_or(e.began).elapsed() < EVERY {
        return;
    }
    e.told = Some(Instant::now());
    let workers = WORKERS.load(Ordering::Relaxed);
    let busy = BUSY.load(Ordering::Relaxed);
    tracing::debug!(
        s = e.began.elapsed().as_secs(),
        first_frame = e.frame,
        frames_begun_meanwhile = crate::frame::current().saturating_sub(e.frame),
        pipelines_made_meanwhile = made_so_far().saturating_sub(e.made),
        made_by_title_threads = MADE_HERE.load(Ordering::Relaxed).saturating_sub(e.here),
        waits_ended = e.waits,
        title_threads_waiting = IN_WAIT.load(Ordering::Relaxed),
        title_threads_making = HERE_NOW.load(Ordering::Relaxed),
        workers_making = busy,
        workers_idle = workers.saturating_sub(busy),
        being_made = waiting(),
        "pipelines: title threads are waiting for pipelines being made (every 30 s while it lasts)"
    );
}

/// Starts, once, the thread that feeds the title's watchdog twice a second
/// while pipelines are queued or being made ([`WAITING`]) or a title thread
/// waits for one, or all the time ([`feeds_always`]) (its heartbeat changes,
/// as when the title advances: the watchdog ends the title after 30 seconds
/// without a change), and ends the wait episodes ([`end_episode`]).
///
/// While the queue is not empty, and not only while a title thread waits
/// in here: at its start the title maps its memory pool for some hundred
/// frames' worth of time without ending a frame, in no call of ours, and
/// that stretch grows with what the workers compile beside it (2.3 s with
/// every pipeline loaded from its blob in one run; with the blobs refused
/// and compiled anew, 88 s in another, and three more were ended by
/// the watchdog 30 s into it with no wait of ours under way).
fn feeder() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        let spawned = std::thread::Builder::new().name("vivivi-watchdog-feed".into()).spawn(|| {
            let mut fed = false;
            loop {
                std::thread::sleep(Duration::from_millis(500));
                let at = HEARTBEAT.load(Ordering::Relaxed);
                if at != 0
                    && (queue_feeds()
                        || IN_WAIT.load(Ordering::Relaxed) != 0
                        || AT_PHASES.load(Ordering::Relaxed)
                        || feeds_always())
                {
                    // SAFETY: the heartbeat of this build of the title
                    // (`vivivi_loader::watchdog_heartbeat`), an aligned
                    // 8-byte value in its mapped data; the title only
                    // stores times there and compares them.
                    unsafe { (*(at as *const AtomicU64)).fetch_add(1, Ordering::Relaxed) };
                    FEEDS.fetch_add(1, Ordering::Relaxed);
                    if !fed {
                        fed = true;
                        if feeds_always() {
                            tracing::info!("title's watchdog: fed for the whole run (GPU-based validation is on)");
                        } else {
                            tracing::info!("title's watchdog: fed while pipelines are being made");
                        }
                    }
                }
                end_episode();
                tell_episode();
            }
        });
        if let Err(e) = spawned {
            tracing::warn!(error = %e, "title's watchdog: no thread to feed it");
        }
    });
}

/// Times the watchdog was fed ([`feeder`]).
static FEEDS: AtomicU64 = AtomicU64::new(0);

/// Whether the queue feeds the watchdog ([`feeder`]): while anything is
/// queued or being made; after a `drawn` hold ([`hold_drawn`]) while the
/// first lane has any, not for the rest: that is made beside a world that
/// advances, for minutes in which a title that stalls would not be ended
/// by its watchdog (a title thread that waits for one of the rest feeds it,
/// [`IN_WAIT`]).
fn queue_feeds() -> bool {
    if DRAWN_RELEASED.load(Ordering::Relaxed) {
        FIRST_WAITING.load(Ordering::Relaxed) != 0
    } else {
        WAITING.load(Ordering::Relaxed) != 0
    }
}

/// The waits past the frame's budget ([`wait_lasting`]) go only to work
/// the title asks for once (as first made they did not):
///
/// - Only in the frame a pipeline is first asked for. A program the title
///   runs every frame asks again in the next one and loses one frame's
///   output; one it runs once has no next frame. At world entry in one cold run
///   753 pipelines' lasting work and 562 others
///   were dropped in one frame; "made after drops" showed most of them
///   running every frame (CS_ComputeImposterTransform: 16,294 dispatches
///   dropped over 54 frames), and 15 of the 17 waits were lost, at
///   4 s a frame, until the 60 s the run had were gone.
/// - The pipeline waited for goes to the front of the queue: it waited
///   behind the 1,145 asked for before it, which a 4 s wait cannot outlast.
/// - In place of 60 s per run: waits bank a quarter of the time that
///   passes, up to this, so later once-work (a character baked as it
///   streams in) still finds some, and frames are held for no more than a
///   quarter of any long stretch.
const LASTING_BANK: Duration = Duration::from_secs(8);

/// Puts `p`, asked for and not taken by a worker yet, at the front of the queue.
fn bump(p: &Arc<Pending>) {
    let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    if p.queue_state.load(Ordering::Relaxed) == REQUESTED {
        // The entry further back is passed over once a worker has taken it.
        queue.requested.push_front(p.clone());
    }
}

/// A draw or dispatch keeps what it would write when its pipeline is still
/// being made:
///
/// - A graphics pipeline no worker has taken yet is made by the title's
///   thread that waits for it, within the frame's wait ([`wait`]), not
///   behind the queued ones. In one run the workers were
///   at the compute programs a change had made new (1,757 queued), and the
///   decoration bake's first draw (`PS_BakeDecorations`) waited
///   its 500 ms for one of them to come free and was dropped: its pipeline
///   was made 0.8 s after its first bind, the driver's part in 11 ms.
///   Graphics pipelines took a driver at most 2.1 s in those runs
///   (90% under 0.45 s); compute pipelines up to 14 s (90% under 2.6 s),
///   and are left to the workers.
/// - A draw or dispatch whose loss lasts ([`Pending::lasting`]) waits on
///   past the frame's wait ([`wait_lasting`]).
///
/// Takes `p` from the queue for the calling thread to make, if it is queued
/// and no worker has taken it ([`Queue::pop`] passes it over then); whether
/// it did.
fn claim(p: &Pending) -> bool {
    let _queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    let state = p.queue_state.load(Ordering::Relaxed);
    if state != QUEUED && state != REQUESTED {
        return false;
    }
    p.queue_state.store(MAKING, Ordering::Relaxed);
    true
}

/// Makes `p` on this thread ([`claim`]ed): counted as a worker counts it,
/// and the last one made says the queue ran out as a worker would (in one run
/// title threads made the last ones of world entry, and the "all
/// made" line after it never came).
fn make_here(p: &Pending) {
    HERE_NOW.fetch_add(1, Ordering::Relaxed);
    p.make();
    HERE_NOW.fetch_sub(1, Ordering::Relaxed);
    MADE_HERE.fetch_add(1, Ordering::Relaxed);
    finished(p);
}

/// Pipelines made by the title's threads that waited for them ([`claim`]).
static MADE_HERE: AtomicU64 = AtomicU64::new(0);
/// Title threads making a pipeline now ([`make_here`]), workers making one
/// now, and workers started ([`workers`]).
static HERE_NOW: AtomicU64 = AtomicU64::new(0);
static BUSY: AtomicU64 = AtomicU64::new(0);
static WORKERS: AtomicU64 = AtomicU64::new(0);

/// Pipelines being made now, by workers and by title threads.
pub(crate) fn making_now() -> u64 {
    BUSY.load(Ordering::Relaxed) + HERE_NOW.load(Ordering::Relaxed)
}

/// What all of a frame's waits past its budget may take ([`wait_lasting`]).
const LASTING_FRAME: Duration = Duration::from_secs(4);

/// Waits on for `p` after the frame's budget ([`wait`]) when what its draw
/// or dispatch writes would be lost for good: up to [`LASTING_FRAME`] for
/// all of a frame's such waits together, and what is banked
/// ([`LASTING_BANK`]), so no frame is held anywhere near the title's watchdog (about 30 s
/// without its main thread advancing, `vivivi-loader` `hooks`). A compute
/// pipeline is waited for, not made here: one can take a driver many
/// seconds, and a wait can end.
fn wait_lasting(p: &Arc<Pending>, frame: u64) {
    let _zone = vivivi_tracy::zone!("pipeline: wait past the frame's budget");
    /// The frame `frame_spent` is of; what was taken of it; what is
    /// banked ([`LASTING_BANK`]) and when that was last counted.
    struct Spent {
        frame: u64,
        frame_spent: Duration,
        bank: Option<(Duration, Instant)>,
    }
    static SPENT: Mutex<Spent> = Mutex::new(Spent {
        frame: u64::MAX,
        frame_spent: Duration::ZERO,
        bank: None,
    });
    let left = {
        let mut spent = SPENT.lock().unwrap_or_else(|e| e.into_inner());
        if spent.frame != frame {
            (spent.frame, spent.frame_spent) = (frame, Duration::ZERO);
        }
        let now = Instant::now();
        let (banked, at) = spent.bank.unwrap_or((LASTING_BANK, now));
        let room = (banked + now.duration_since(at) / 4).min(LASTING_BANK);
        spent.bank = Some((room, now));
        let left = LASTING_FRAME.saturating_sub(spent.frame_spent).min(room);
        spent.frame_spent += left;
        if let Some((banked, _)) = spent.bank.as_mut() {
            *banked = banked.saturating_sub(left);
        }
        left
    };
    if left.is_zero() {
        return;
    }
    let started = Instant::now();
    if !p.computes() && claim(p) {
        make_here(p);
    } else {
        bump(p);
        until_made(p, left);
    }
    let waited = started.elapsed().min(left);
    {
        let mut spent = SPENT.lock().unwrap_or_else(|e| e.into_inner());
        if spent.frame == frame {
            spent.frame_spent = spent.frame_spent.saturating_sub(left - waited);
        }
        if let Some((banked, _)) = spent.bank.as_mut() {
            *banked = (*banked + (left - waited)).min(LASTING_BANK);
        }
    }
    let kept = p.made.get().is_some();
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        tracing::debug!(
            frame,
            ms = waited.as_millis() as u64,
            kept,
            "pipeline: a draw or dispatch whose loss would last waited for it past the frame's budget (the first)"
        );
    });
    KEPT[usize::from(!kept)].fetch_add(1, Ordering::Relaxed);
    KEPT_MS.fetch_add(waited.as_millis() as u64, Ordering::Relaxed);
}

/// Waits past the frames' budgets ([`wait_lasting`]) that ended with the
/// pipeline made, and those that did not; and their milliseconds.
static KEPT: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
static KEPT_MS: AtomicU64 = AtomicU64::new(0);

/// Waits until `p` is made or `left` has passed.
fn until_made(p: &Pending, left: Duration) {
    let started = Instant::now();
    let (lock, done) = &DONE;
    let mut held = lock.lock().unwrap_or_else(|e| e.into_inner());
    while p.made.get().is_none() {
        let rest = left.saturating_sub(started.elapsed());
        if rest.is_zero() {
            break;
        }
        held = done.wait_timeout(held, rest).unwrap_or_else(|e| e.into_inner()).0;
    }
}

/// The key of the quad mask variant of the pipeline with `key`.
fn quad_key(key: &str) -> String {
    blake3::hash(format!("{key} quad mask").as_bytes()).to_hex()[..32].to_owned()
}

/// Title pipelines by key: the title's creation of one the list named
/// gets the one queued or made already, and so does a second creation of
/// the same.
static SHARED: Mutex<Option<HashMap<String, Arc<Pending>>>> = Mutex::new(None);

/// The one pipeline with `p`'s key.
pub(crate) fn shared(p: Pending) -> Arc<Pending> {
    let mut shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    shared.get_or_insert_with(HashMap::new).entry(p.key.clone()).or_insert_with(|| Arc::new(p)).clone()
}

/// Hands `p` to the workers unless it is queued or made, or one of its
/// shaders is skipped (`VIVIVI_SKIP_PIPELINES`).
fn queue(p: &Arc<Pending>) {
    // One made and released already has its blob: its first draw makes it.
    if p.warmed.load(Ordering::Relaxed) {
        return;
    }
    // [`compute_later`]: a compute pipeline no earlier run dispatched with goes to the later
    // lane while the title is held (whether the list or the title's own creation queues it
    // first), and stays there: a dispatch asks for it.
    if compute_later()
        && quad_later()
        && holding_input()
        && p.computes()
        && p.queue_state.load(Ordering::Relaxed) == NOT_QUEUED
        && !dispatched_list().is_empty()
        && !dispatched_list().contains(&p.key)
        && !p.deferred.swap(true, Ordering::Relaxed)
    {
        COMPUTE_DEFERRED.lock().unwrap_or_else(|e| e.into_inner()).push(p.clone());
        COMPUTE_AFTER_THE_HOLD.fetch_add(1, Ordering::Relaxed);
        return;
    }
    if p.deferred.load(Ordering::Relaxed) && p.base.is_none() {
        return;
    }
    let skip = super::skipped_shader(&p.shaders).is_some() && !(p.cull && crate::cullfirst::on());
    if !skip && !p.shaders.is_empty() {
        start(p, QUEUED);
    }
}

/// At the title's creation of a pipeline: the one with its key, queued for
/// the workers. The first creation starts the listed ones ([`listed`]).
pub(crate) fn created(p: Pending) -> Arc<Pending> {
    static LISTED: std::sync::Once = std::sync::Once::new();
    LISTED.call_once(listed);
    CREATED[usize::from(p.computes())].fetch_add(1, Ordering::Relaxed);
    LAST_CREATION_MS.store(held_ms(), Ordering::Relaxed);
    if let Some(ended) = HOLD_ENDED_AT.get() {
        let nth = CREATED_AFTER_HOLD.fetch_add(1, Ordering::Relaxed) + 1;
        if nth <= 8 || nth.is_power_of_two() {
            tracing::info!(
                nth,
                ms_after_the_hold = ended.elapsed().as_millis() as u64,
                compute = p.computes(),
                key = %p.key,
                "pipelines: the title created a pipeline after the hold ended (made beside it)"
            );
        }
    }
    let p = shared(p);
    queue(&p);
    translate_created(&p);
    p
}

/// `VIVIVI_TRANSLATE_CREATED` (on by default, `=0` off): while the title is held,
/// the programs of the pipelines it creates are also put in a lane of their
/// own for the translation threads beside the workers ([`translators`]),
/// which take them from its back while the workers make the pipelines from
/// the front; only on a start with nothing listed. Without a list of earlier runs (an empty cache: a first start)
/// nothing is listed and those threads never start, so only the workers (at
/// most 8 on AMD) translated what the title creates, on a 12-thread PC. The
/// driver's compiles stay with the workers; a worker that comes to a program
/// being translated waits for it (`OnceLock`), never translates it twice.
/// Empty-cache cold starts (9 Dec, two pairs): world 399 -> 385 s and
/// 405 -> 393 s, the hold 317 -> 304 s and 321 -> 311 s.
fn translate_created_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("VIVIVI_TRANSLATE_CREATED").map_or(true, |v| v.trim() != "0"))
}

/// Whether the list of earlier runs is read and empty (1), read and not empty (2), or not
/// read yet (0) ([`translate_created`]).
static LIST_STATE: AtomicU8 = AtomicU8::new(0);

/// Programs the translation threads made from the created lane ([`translate_created_on`]).
static CREATED_TRANSLATED: AtomicU64 = AtomicU64::new(0);

/// [`translate_created_on`]: `p`'s programs not translated yet, each once, in
/// the created lane while the title is held.
fn translate_created(p: &Arc<Pending>) {
    // Only on a start with nothing listed (the listed lane serves the others), and not for a
    // pipeline the workers pass over (made from its blob, skipped, left out or left to later).
    if !translate_created_on()
        || LIST_STATE.load(Ordering::Relaxed) != 1
        || !holding_input()
        || p.warmed.load(Ordering::Relaxed)
        || p.deferred.load(Ordering::Relaxed)
        || !translated_first(&p.shaders)
        || !workers()
    {
        return;
    }
    let mut added = false;
    {
        let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
        for s in &p.shaders {
            if s.translated.get().is_none() && queue.created_seen.insert(Arc::as_ptr(s) as usize) {
                queue.created.push_back(s.clone());
                added = true;
            }
        }
    }
    if added {
        TRANSLATE_AVAILABLE.notify_one();
        translators();
    }
}

/// Queues every pipeline the list of earlier runs names
/// (`super::created`), on a thread of its own, and starts the progress
/// ([`progress`]). The title creates its first pipelines in its first
/// seconds, before its menu; from then the workers have the whole set, the
/// second batch included, which the title itself creates only when its
/// world loads.
///
/// With each listed pipeline the quad mask variant ([`Pending::quad_of`])
/// if it draws to a target set a variant was drawn with. The title sets a
/// quad sample mask for the fading draws of its G-buffer draw lists, LOD
/// cross-fades and entity alpha, and one title pipeline serves its masked
/// and unmasked draws:
/// which pipelines fade is said only at the draw, but a creation
/// says what it draws to. In one run 382 of the 451 pipelines with a
/// variant drew to the two six-target sets, which 6,924 of the listed
/// creations do.
fn listed() {
    // What the hold is for, settled before anything is queued: a creation
    // queues in the first lane or behind it by it ([`start`]).
    hold_drawn();
    let _ = HELD_FROM.set(Instant::now());
    HOLD.store(true, Ordering::Relaxed);
    let spawned = std::thread::Builder::new().name("vivivi-pipelines-listed".into()).spawn(|| {
        let began = Instant::now();
        let mut list = super::created::list();
        let bytes = super::created::container_bytes();
        let mut stored = super::created::ListedShaders::new(&bytes);
        // [`compute_largest_first`]: compute pipelines first, of each kind the largest first.
        // The title's order of creation, kept through the sort for the
        // background fill ([`LISTED_ORDER`]).
        let mut places: Vec<usize> = (0..list.len()).collect();
        if compute_largest_first() {
            let mut keyed: Vec<_> = std::mem::take(&mut list)
                .into_iter()
                .zip(std::mem::take(&mut places))
                .map(|(listed, at)| {
                    let size: usize = listed
                        .shaders
                        .iter()
                        .filter_map(|(stage, hash)| stored.resolve(stage, hash))
                        .map(|s| s.container.len())
                        .sum();
                    ((listed.graphics().is_some(), std::cmp::Reverse(size)), listed, at)
                })
                .collect();
            keyed.sort_by(|a, b| a.0.cmp(&b.0));
            (list, places) = keyed.into_iter().map(|(_, listed, at)| (listed, at)).unzip();
        }
        // [`compute_later`]: the compute pipelines no earlier run dispatched with, made after the hold.
        let dispatched = dispatched_list();
        let later_compute = |listed: &super::created::Listed| {
            compute_later() && quad_later() && !dispatched.is_empty() && listed.graphics().is_none()
                && !dispatched.contains(&listed.key())
        };
        LIST_STATE.store(if list.is_empty() { 1 } else { 2 }, Ordering::Relaxed);
        let with_variant = super::created::quads();
        let target_sets: HashSet<String> = list
            .iter()
            .filter(|listed| with_variant.contains(&listed.key()))
            .filter_map(|listed| Some(listed.graphics()?.target_set()))
            .collect();
        let index = indexed_this_run(&list, &mut stored);
        // Translations first ([`super::translate`]): with every listed
        // pipeline queued, all their programs now; else those of the queued
        // ones, as found. With their quad mask variants' as found.
        let first = super::translate::first_on();
        let mut translations: Vec<(Arc<Shader>, bool)> = Vec::new();
        let mut to_translate: HashSet<(*const Shader, bool)> = HashSet::new();
        let mut translate = |s: &Arc<Shader>, quad: bool, jobs: &mut Vec<(Arc<Shader>, bool)>| {
            if first && to_translate.insert((Arc::as_ptr(s), quad)) {
                jobs.push((s.clone(), quad));
            }
        };
        if first && index.is_none() {
            let mut upfront = Vec::new();
            for listed in list.iter().filter(|l| !later_compute(l)) {
                let shaders: Option<Vec<Arc<Shader>>> =
                    listed.shaders.iter().map(|(stage, hash)| stored.resolve(stage, hash)).collect();
                if let Some(shaders) = shaders
                    && translated_first(&shaders)
                {
                    shaders.iter().for_each(|s| translate(s, false, &mut upfront));
                }
            }
            queue_translations(upfront);
        }
        let mut prefetch: Vec<(Arc<Shader>, bool)> = Vec::new();
        let mut fetched: HashSet<(*const Shader, bool)> = HashSet::new();
        let mut later = |s: &Arc<Shader>, quad: bool| {
            if fetched.insert((Arc::as_ptr(s), quad)) {
                prefetch.push((s.clone(), quad));
            }
        };
        let [mut queued, mut variants, mut without_shader, mut left, mut left_variants] = [0u64; 5];
        let mut deferred: Vec<Arc<Pending>> = Vec::new();
        let mut order: Vec<(usize, Arc<Pending>)> = Vec::new();
        for (listed, &at) in list.iter().zip(&places) {
            let shaders: Option<Vec<Arc<Shader>>> = listed
                .shaders
                .iter()
                .map(|(stage, hash)| stored.resolve(stage, hash))
                .collect();
            let Some(shaders) = shaders else {
                without_shader += 1;
                continue;
            };
            let graphics = listed.graphics();
            let p = shared(Pending::new(shaders, graphics));
            // Only pre-build quad mask variants for pipelines that actually used a quad
            // mask in earlier runs (`quad-pipelines.txt`) or were drawn before. Speculatively
            // generating variants for all ~13k pipelines sharing those 8 target sets wastes
            // ~150s of background CPU compiling never-drawn pixel shaders during live play;
            // any newly seen quad-masked draw falls back cleanly to its base pipeline while
            // compiling asynchronously and records itself in `quad-pipelines.txt`.
            let variant = p.graphics.is_some()
                && (with_variant.contains(&p.key) || drawn_before(&p.key));
            if fill_on() && p.graphics.is_some() {
                order.push((at, p.clone()));
            }
            if index.is_some_and(|keys| left_to_first_draw(&p, keys)) {
                left += 1;
                p.shaders.iter().for_each(|s| later(s, false));
            } else {
                queue(&p);
                queued += 1;
                // (one left to the later lane, [`compute_later`], is translated there)
                if translated_first(&p.shaders) && !p.deferred.load(Ordering::Relaxed) {
                    p.shaders.iter().for_each(|s| translate(s, false, &mut translations));
                }
            }
            if variant {
                let v = shared(Pending::quad_of(&p));
                if index.is_some_and(|keys| left_to_first_draw(&v, keys)) {
                    left_variants += 1;
                    v.shaders.iter().for_each(|s| later(s, false));
                    if with_variant.contains(&p.key) {
                        v.shaders.iter().filter(|s| s.stage == "pixel").for_each(|s| later(s, true));
                    }
                } else if quad_later() && !with_variant.contains(&p.key) && !drawn_before(&v.key) {
                    // Never drawn with a quad mask: leave to first quad-masked draw (falls back
                    // to base pipeline without stalling) instead of burning CPU in the background.
                } else {
                    queue(&v);
                    if translated_first(&v.shaders) {
                        v.shaders.iter().for_each(|s| translate(s, false, &mut translations));
                        v.shaders.iter().filter(|s| s.stage == "pixel").for_each(|s| translate(s, true, &mut translations));
                    }
                }
                variants += 1;
            }
        }
        queue_translations(translations);
        // Those of pipelines drawn before first.
        deferred.sort_by_key(|v| v.base.as_ref().is_none_or(|b| !drawn_before(&b.key)));
        let variants_after_the_hold = deferred.len();
        if quad_later() {
            *LATER.lock().unwrap_or_else(|e| e.into_inner()) = Some(deferred);
        }
        tracing::info!(
            listed = list.len(),
            queued,
            quad_mask_variants = variants,
            variants_after_the_hold,
            compute_after_the_hold = COMPUTE_AFTER_THE_HOLD.load(Ordering::Relaxed),
            their_target_sets = target_sets.len(),
            without_a_stored_shader = without_shader,
            left_to_their_first_draw = left,
            variants_left_to_their_first_draw = left_variants,
            ms = began.elapsed().as_millis() as u64,
            "pipelines: those of the title's creations in earlier runs are queued (those the made index holds are \
             left to their first draw, made from their entry then; VIVIVI_PIPELINE_INDEX)"
        );
        super::index::prefetch_later(prefetch);
        order.sort_by_key(|(at, _)| *at);
        let order: Vec<Arc<Pending>> = order.into_iter().map(|(_, p)| p).collect();
        for (i, p) in order.iter().enumerate() {
            p.listed_at.store(i, Ordering::Relaxed);
        }
        *LISTED_ORDER.lock().unwrap_or_else(|e| e.into_inner()) = order;
        LISTED_QUEUED.store(true, Ordering::Relaxed);
    });
    if let Err(e) = spawned {
        tracing::warn!(error = %e, "pipelines: no thread to queue the listed ones");
        LISTED_QUEUED.store(true, Ordering::Relaxed);
    }
    progress();
}

/// Whether the programs of a listed pipeline with `shaders` are translated
/// first ([`listed`]): not those of one skipped or left out, never made.
fn translated_first(shaders: &[Arc<Shader>]) -> bool {
    let cull = crate::cullfirst::on()
        && shaders.iter().any(|s| crate::cullfirst::of_container(s.stage, &s.container));
    !shaders.is_empty()
        && (super::skipped_shader(shaders).is_none() || cull)
        && left_out(shaders).is_none()
}

/// Translations in the queue's lane and not made yet, and when the first
/// were queued.
static TRANSLATE_LEFT: AtomicU64 = AtomicU64::new(0);
static TRANSLATE_BEGAN: OnceLock<Instant> = OnceLock::new();
static TRANSLATED_FIRST: AtomicU64 = AtomicU64::new(0);

/// Puts `jobs` in the queue's translation lane, the longest first
/// (`super::translate::order`).
fn queue_translations(mut jobs: Vec<(Arc<Shader>, bool)>) {
    if jobs.is_empty() || !workers() {
        return;
    }
    super::translate::order(&mut jobs);
    let n = jobs.len() as u64;
    let _ = TRANSLATE_BEGAN.set(Instant::now());
    {
        let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
        TRANSLATE_LEFT.fetch_add(n, Ordering::Relaxed);
        queue.translate.extend(jobs);
        AVAILABLE.notify_all();
        TRANSLATE_AVAILABLE.notify_all();
    }
    tracing::info!(translations = n, "pipelines: the listed pipelines' programs are queued for translation, the longest first");
    translators();
}

/// Signalled when translations are queued ([`queue_translations`]) and when
/// the listed ones are all queued, for the [`translators`].
static TRANSLATE_AVAILABLE: Condvar = Condvar::new();

/// `VIVIVI_TRANSLATE_EXTRA_THREADS` (0 to 24): threads beside the workers
/// that only translate, from the queue's translation lane, while it has
/// any; by default the logical processors left beside the workers and one
/// for the title (on a 12-thread AMD host: 12 - 8 - 1 = 3). The driver's
/// compiles stay with the workers (at most 8 on AMD, `worker_count`): only
/// the translations, our own code, go wider.
fn translator_count(workers: usize) -> usize {
    let logical = std::thread::available_parallelism().map_or(4, |n| n.get());
    parse_translators(std::env::var("VIVIVI_TRANSLATE_EXTRA_THREADS").ok().as_deref(), logical, workers)
}

fn parse_translators(value: Option<&str>, logical: usize, workers: usize) -> usize {
    match value.map(str::trim).filter(|v| !v.is_empty()) {
        Some(v) => v.parse::<usize>().map_or(logical.saturating_sub(workers + 1), |n| n.min(24)),
        None => logical.saturating_sub(workers + 1),
    }
    .min(24)
}

/// Starts the translation-only threads ([`translator_count`]) once. Each
/// takes translations from the lane below normal priority (the workers'), and
/// ends once the lane is empty with the listed pipelines all queued
/// ([`LISTED_QUEUED`]).
fn translators() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        let count = translator_count(WORKERS.load(Ordering::Relaxed) as usize);
        tracing::info!(
            threads = count,
            "pipelines: threads beside the workers translate the listed pipelines' programs \
             (VIVIVI_TRANSLATE_EXTRA_THREADS)"
        );
        for i in 0..count {
            let spawned = std::thread::Builder::new().name(format!("vivivi-translate-{i}")).spawn(|| {
                // SAFETY: a plain call on our own thread.
                unsafe {
                    use windows::Win32::System::Threading::{
                        GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL,
                    };
                    let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
                }
                loop {
                    let job = {
                        let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
                        loop {
                            if let Some(job) = queue.translate.pop_front() {
                                break Some(job);
                            }
                            // The created lane from its back, the workers' pipelines being
                            // made from the front ([`translate_created_on`]).
                            if let Some(s) = queue.created.pop_back() {
                                drop(queue);
                                let began = Instant::now();
                                let _ = s.translated();
                                let ns = u64::try_from(began.elapsed().as_nanos()).unwrap_or(u64::MAX);
                                WORKER_NS[1].fetch_add(ns, Ordering::Relaxed);
                                CREATED_TRANSLATED.fetch_add(1, Ordering::Relaxed);
                                queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
                                continue;
                            }
                            if LISTED_QUEUED.load(Ordering::Relaxed)
                                && !(translate_created_on() && holding_input())
                            {
                                break None;
                            }
                            queue = TRANSLATE_AVAILABLE
                                .wait_timeout(queue, Duration::from_secs(1))
                                .unwrap_or_else(|e| e.into_inner())
                                .0;
                        }
                    };
                    let Some((s, quad)) = job else {
                        crate::heap::translations_ended("a translation thread ends");
                        return;
                    };
                    translate_here(&s, quad);
                }
            });
            if let Err(e) = spawned {
                tracing::warn!(error = %e, "pipelines: a translation thread not started");
            }
        }
    });
}

/// Makes a translation of the queue's lane ([`queue_translations`]).
fn translate_here(s: &Shader, quad: bool) {
    let began = Instant::now();
    if quad {
        let _ = s.quad_translated();
    } else {
        let _ = s.translated();
    }
    let ns = |d: Duration| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX);
    WORKER_NS[1].fetch_add(ns(began.elapsed()), Ordering::Relaxed);
    TRANSLATED_FIRST.fetch_add(1, Ordering::Relaxed);
    if TRANSLATE_LEFT.fetch_sub(1, Ordering::Relaxed) == 1 {
        let (hits, misses) = crate::shader_cache::counts();
        tracing::info!(
            translations = TRANSLATED_FIRST.load(Ordering::Relaxed),
            ms = TRANSLATE_BEGAN.get().map_or(0, |t| t.elapsed().as_millis() as u64),
            held_ms = held_ms(),
            cache_hits = hits,
            translated = misses,
            "pipelines: the translations queued first are made (VIVIVI_TRANSLATE_FIRST)"
        );
        crate::heap::translations_ended("the translations queued first");
        AVAILABLE.notify_all();
    }
}

/// The made index's keys (`super::index`), if this run leaves the listed
/// pipelines it holds to their first draw: not if the shader cache misses
/// more than [`SAMPLE_MISSES`] of the first [`SAMPLE`] programs of those
/// pipelines (its folder emptied: those translations would then be made at
/// the first draws, on the title's threads), and they are made at the menu,
/// as before. The sample's translations are needed in any case.
fn indexed_this_run(
    list: &[super::created::Listed],
    stored: &mut super::created::ListedShaders<'_>,
) -> Option<&'static HashSet<[u8; 16]>> {
    let keys = super::index::known()?;
    let (_, misses) = crate::shader_cache::counts();
    let mut sampled: HashSet<String> = HashSet::new();
    let missed = || crate::shader_cache::counts().1.saturating_sub(misses);
    'sample: for listed in list {
        if sampled.len() >= SAMPLE {
            break;
        }
        if !super::index::holds(keys, &listed.key()) {
            continue;
        }
        for (stage, hash) in &listed.shaders {
            if sampled.insert(hash.clone())
                && let Some(s) = stored.resolve(stage, hash)
            {
                let _ = s.translated();
                // Settled once past the misses allowed: the rest are left to the workers.
                if missed() > SAMPLE_MISSES {
                    break 'sample;
                }
            }
        }
    }
    let missed = missed();
    if missed > SAMPLE_MISSES {
        tracing::warn!(
            sampled = sampled.len(),
            missed,
            "pipelines: the made index is not used this run, the shader cache misses the translations of its \
             pipelines; every listed pipeline is made at the menu (VIVIVI_PIPELINE_INDEX)"
        );
        return None;
    }
    Some(keys)
}

const SAMPLE: usize = 64;
const SAMPLE_MISSES: u64 = 8;

/// Whether the listed `p` is left to its first draw ([`listed`]): a graphics
/// pipeline the made index holds (its entry is on disk), not of the drawn list
/// (made and kept at the menu), not skipped, and not queued, made or asked
/// for meanwhile; it then stands as one made at the menu for its entry and
/// released ([`Pending::warmed`]): the title's creation of it does not queue
/// it, its first draw does and makes it from its entry.
fn left_to_first_draw(p: &Arc<Pending>, keys: &HashSet<[u8; 16]>) -> bool {
    if p.computes()
        || p.shaders.is_empty()
        || drawn_before(&p.key)
        || super::skipped_shader(&p.shaders).is_some()
        || !super::index::holds(keys, &p.key)
    {
        return false;
    }
    // Under the queue's lock, as [`Pending::make`] releases one.
    let _queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    if p.queue_state.load(Ordering::Relaxed) != NOT_QUEUED
        || p.made.get().is_some()
        || p.asked.load(Ordering::Relaxed) != u64::MAX
    {
        return false;
    }
    p.warmed.store(true, Ordering::Relaxed);
    true
}

/// `VIVIVI_QUAD_LATER` (default on; `0` or `off`): the hold makes only the
/// quad mask variants draws of earlier runs asked for (`super::created::quads`,
/// a few hundred, and those drawn); the others the listed pipelines could
/// have (13,718 in one run, each a translation of its pixel program and a
/// compile on a start that translates) are made after the hold, in the
/// background ([`start_later`]). A draw whose variant is one of those and is
/// not made yet waits for it ([`ready`]), as for a pipeline being made: it is
/// never drawn whole meanwhile. Off, every variant is made at the menu, as
/// before.
fn quad_later() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = !std::env::var("VIVIVI_QUAD_LATER")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"));
        tracing::info!(
            on,
            workers = quad_later_threads(),
            "pipelines: quad mask variants never drawn are made after the hold, in the background; a draw waits for \
             one not made yet (VIVIVI_QUAD_LATER, VIVIVI_QUAD_LATER_THREADS)"
        );
        on
    })
}

/// `VIVIVI_QUAD_LATER_THREADS` (1 to 32, default 4): the workers (the first
/// ones) that make the later lane, below normal priority as at the hold; the
/// others, and the title's threads, are left the rest of the processors.
fn quad_later_threads() -> usize {
    static COUNT: OnceLock<usize> = OnceLock::new();
    *COUNT.get_or_init(|| parse_later_threads(std::env::var("VIVIVI_QUAD_LATER_THREADS").ok().as_deref()))
}

fn parse_later_threads(value: Option<&str>) -> usize {
    value.and_then(|v| v.trim().parse::<usize>().ok()).map_or(1, |n| n.clamp(1, 32))
}

/// The variants [`listed`] left to the background, those of pipelines drawn
/// before first; queued at the hold's end ([`start_later`]).
static LATER: Mutex<Option<Vec<Arc<Pending>>>> = Mutex::new(None);
/// Of the later lane: queued and not made; when it was queued; how many.
static LATER_WAITING: AtomicU64 = AtomicU64::new(0);
static LATER_BEGAN: OnceLock<Instant> = OnceLock::new();
static LATER_QUEUED: AtomicU64 = AtomicU64::new(0);
/// Draws in play that waited for a variant of the later lane: how many, and
/// their microseconds ([`ready`]).
static DEFERRED_WAITS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
/// The host file waits for the later lane ([`confirm_host_after_later`]).
static CONFIRM_AFTER_LATER: AtomicBool = AtomicBool::new(false);

/// At the hold's end: queues the variants [`listed`] left to the background
/// (but those asked for, queued or made meanwhile) in the later lane.
fn start_later() {
    let Some(mut list) = LATER.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    list.append(&mut COMPUTE_DEFERRED.lock().unwrap_or_else(|e| e.into_inner()));
    let mut queued = 0u64;
    {
        let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
        for v in list {
            if v.queue_state.load(Ordering::Relaxed) != NOT_QUEUED
                || v.made.get().is_some()
                || v.asked.load(Ordering::Relaxed) != u64::MAX
            {
                continue;
            }
            v.queue_state.store(QUEUED, Ordering::Relaxed);
            v.later.store(true, Ordering::Relaxed);
            queue.later.push_back(v);
            queued += 1;
        }
        let _ = LATER_BEGAN.set(Instant::now());
        LATER_QUEUED.store(queued, Ordering::Relaxed);
        LATER_WAITING.fetch_add(queued, Ordering::Relaxed);
        AVAILABLE.notify_all();
    }
    tracing::info!(
        queued,
        workers = quad_later_threads(),
        "pipelines: the quad mask variants left from the hold are made in the background (VIVIVI_QUAD_LATER)"
    );
    if queued == 0 {
        later_done();
    }
}

/// The later lane is made: said, with the waits in play for it.
fn later_done() {
    tracing::info!(
        made = LATER_QUEUED.load(Ordering::Relaxed),
        s = format_args!("{:.1}", LATER_BEGAN.get().map_or(0.0, |t| t.elapsed().as_secs_f64())),
        draws_waited_in_play = DEFERRED_WAITS[0].load(Ordering::Relaxed),
        waited_ms = DEFERRED_WAITS[1].load(Ordering::Relaxed) / 1000,
        "pipelines: the quad mask variants left from the hold are made, in the background since the hold's end \
         (VIVIVI_QUAD_LATER)"
    );
    crate::heap::translations_ended("the later lane");
    AVAILABLE.notify_all();
    if CONFIRM_AFTER_LATER.swap(false, Ordering::Relaxed) {
        super::blobs::confirm_host();
    }
}

/// Every queued pipeline is made: the host is noted (`super::blobs::confirm_host`)
/// now, or once the later lane is made too.
fn confirm_host_after_later() {
    let pending = LATER.lock().unwrap_or_else(|e| e.into_inner()).is_some();
    if pending || LATER_WAITING.load(Ordering::Relaxed) != 0 {
        CONFIRM_AFTER_LATER.store(true, Ordering::Relaxed);
        // The lane may have ended meanwhile.
        if !pending && LATER_WAITING.load(Ordering::Relaxed) == 0 && CONFIRM_AFTER_LATER.swap(false, Ordering::Relaxed) {
            super::blobs::confirm_host();
        }
    } else {
        super::blobs::confirm_host();
    }
}

/// Whether [`listed`] has queued all it had.
static LISTED_QUEUED: AtomicBool = AtomicBool::new(false);

/// Whether the title is kept at its menu ([`holding_input`]).
static HOLD: AtomicBool = AtomicBool::new(false);

/// When the hold began (the title's first creation of a pipeline).
static HELD_FROM: OnceLock<Instant> = OnceLock::new();

/// Milliseconds since the hold began.
fn held_ms() -> u64 {
    HELD_FROM.get().map_or(0, |at| at.elapsed().as_millis() as u64)
}

/// A `drawn` hold is over ([`hold_drawn`]): the workers take their roles
/// after it ([`role`]).
static DRAWN_RELEASED: AtomicBool = AtomicBool::new(false);

/// Whether the title gets no input yet: from its first creation of a
/// pipeline until the workers' queue has been empty for [`HOLD_EMPTY`]
/// with the listed pipelines queued. The title's menu shows and its world
/// does not start; the menu's own first batch is created within 4 s of
/// the first creation (58,003 graphics pipelines), far
/// faster than the workers make it, so a queue that long empty has no
/// more coming before a button is pressed. Held once: the pipelines the title creates
/// later (the second batch of a first run, with no list; tens in play)
/// are made beside the title. With a `drawn` hold ([`hold_drawn`]) the
/// first lane's queue is the one that has to stand empty.
pub fn holding_input() -> bool {
    HOLD.load(Ordering::Relaxed)
}

const HOLD_EMPTY: Duration = Duration::from_secs(3);

/// The hold's end by [`hold_end_quiet`]: the queue empty with the listed
/// pipelines queued, no creation of the title's for [`HOLD_QUIET`], and the
/// hold at least [`HOLD_AT_LEAST`] long (the menu's first batch is created
/// within 4 s of the first creation). The 3 s of [`HOLD_EMPTY`] were spent
/// idle at the end of every hold: the list names what the title creates at
/// its menu, and those creations are found queued or made already.
const HOLD_QUIET: Duration = Duration::from_millis(500);
const HOLD_AT_LEAST: Duration = Duration::from_millis(4500);

/// `VIVIVI_PIPELINE_HOLD_END`: `quiet` (the default) ends the hold as
/// [`HOLD_QUIET`] says; `empty3` keeps the earlier rule, the queue empty for
/// [`HOLD_EMPTY`].
fn hold_end_quiet() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let quiet = parse_hold_end(std::env::var("VIVIVI_PIPELINE_HOLD_END").ok().as_deref());
        tracing::info!(
            rule = if quiet { "quiet" } else { "empty3" },
            "pipelines: the hold ends when the queue is empty and the title has created nothing for 0.5 s, after at \
             least 4.5 s (quiet), or when the queue has been empty for 3 s (empty3) (VIVIVI_PIPELINE_HOLD_END)"
        );
        quiet
    })
}

fn parse_hold_end(value: Option<&str>) -> bool {
    !value.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "empty3" | "old" | "0"))
}

/// Whether the hold may end now, the queue empty for `empty_for`, the hold
/// `held` long and the title's last creation `since_creation` ago. A title
/// that went on creating (each found made or queued) still has the hold end
/// once the queue has been empty for [`HOLD_EMPTY`], as before.
fn hold_may_end(quiet: bool, empty_for: Duration, held: Duration, since_creation: Duration) -> bool {
    if quiet {
        held >= HOLD_AT_LEAST && (since_creation >= HOLD_QUIET || empty_for >= HOLD_EMPTY)
    } else {
        empty_for >= HOLD_EMPTY
    }
}

/// When the title last created a pipeline, in ms of the hold ([`held_ms`]).
static LAST_CREATION_MS: AtomicU64 = AtomicU64::new(0);
/// When the hold ended, and the title's creations since.
static HOLD_ENDED_AT: OnceLock<Instant> = OnceLock::new();
static CREATED_AFTER_HOLD: AtomicU64 = AtomicU64::new(0);

/// Whether the title stands in [`wait_until_all_made`] (its watchdog is
/// fed meanwhile, [`feeder`]).
static AT_PHASES: AtomicBool = AtomicBool::new(false);

/// Returns when no pipeline is queued or being made: called on the
/// title's thread where the title itself waits for all its pipeline jobs,
/// at the end of the routine that builds its render phases
/// (`frame_render_phases_create`).
/// That routine's constructors create the
/// title's second batch, some 23,500 pipelines, after the start is
/// pressed, and then wait with no limit for the console's compiles; here
/// a creation returns at once, so that wait is over at once and the world
/// started 23 s later with the batch still being made. In a run whose
/// list named the batch ([`listed`]) the queue is empty by then, and this
/// returns at once; in a first run the title stands on its loading screen
/// until the batch is made, the count at the top ([`progress`]).
///
/// With a `drawn` hold ([`hold_drawn`]) only the first lane is waited for
/// ([`FIRST_WAITING`]); the rest goes on being made beside the world.
pub fn wait_until_all_made() {
    let began = Instant::now();
    let drawn = hold_drawn();
    let counted = if drawn { &FIRST_WAITING } else { &WAITING };
    let waiting = counted.load(Ordering::Relaxed);
    feeder();
    AT_PHASES.store(true, Ordering::Relaxed);
    while counted.load(Ordering::Relaxed) > 0 {
        std::thread::sleep(Duration::from_millis(50));
    }
    AT_PHASES.store(false, Ordering::Relaxed);
    if drawn {
        tracing::info!(
            queued_at_its_start = waiting,
            ms = began.elapsed().as_millis() as u64,
            still_made_in_the_background = WAITING.load(Ordering::Relaxed),
            "pipelines: the title's render phases are built, it was held until those drawn and dispatched before \
             were made (VIVIVI_PIPELINE_HOLD=drawn)"
        );
        return;
    }
    tracing::info!(
        queued_at_its_start = waiting,
        ms = began.elapsed().as_millis() as u64,
        "pipelines: the title's render phases are built, it was held until every queued pipeline was made"
    );
}

/// Pipelines made of those ever queued (by workers and by title threads).
static FINISHED: AtomicU64 = AtomicU64::new(0);

/// The listed graphics pipelines (no quad mask variants) in the title's
/// order of creation ([`listed`]), for the background fill.
static LISTED_ORDER: Mutex<Vec<Arc<Pending>>> = Mutex::new(Vec::new());

/// How far after a drawn pipeline, in the title's order of creation, the
/// background fill reaches (larpcity/larp #5242: the title creates a
/// place's pipelines side by side; in two runs there 96-98% of the pipelines
/// compiled at their first draw in play were within 36 after one drawn
/// before, some 10,000 of the 83,500 listed).
const FILL_AFTER: usize = 36;
/// A fill make this long was the driver compiling, not its cache answering.
const FILL_SLOW: Duration = Duration::from_millis(20);

/// Of the fill: queued and not made; made; of those, the ones that took
/// [`FILL_SLOW`] or longer; the makes' microseconds; when it began.
static FILL_WAITING: AtomicU64 = AtomicU64::new(0);
static FILL_MADE: AtomicU64 = AtomicU64::new(0);
static FILL_SLOW_MADE: AtomicU64 = AtomicU64::new(0);
static FILL_US: AtomicU64 = AtomicU64::new(0);
static FILL_SINCE: OnceLock<Instant> = OnceLock::new();

/// `VIVIVI_PIPELINE_FILL` (default off; `1` or `on`), on native Windows
/// with an AMD GPU ([`fills_on`]): the background fill ([`start_fill`]).
/// Off here by default: with the driver's cache warm it changed neither
/// the frame rate nor the lows (batch-fx, batch-max); it guards only
/// against a lost driver cache and places not seen before.
fn fill_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let asked = std::env::var("VIVIVI_PIPELINE_FILL")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true"));
        asked && fills_on(amd_host(), crate::host::on_wine())
    })
}

/// Whether the background fill runs: native Windows on AMD, where a
/// pipeline's stored entry is a key to the driver's own cache, not its
/// code. Not under Wine (vkd3d-proton keeps its own caches), nor on other
/// vendors.
fn fills_on(amd: bool, wine: bool) -> bool {
    amd && !wine
}

/// Whether a pipeline made only for its entry (`warming`) is passed over
/// when its entry is on disk. Not one of the fill: its entry on disk is no
/// sign the driver has its code (AMD keeps that in its own cache, which
/// stops storing at 3 GiB and is emptied by a driver update), so it is
/// created from the entry. With the driver's cache warm that is under a
/// millisecond; else the driver compiles it, which is what the fill is for.
fn passes_over_for_blob(warming: bool, fill: bool) -> bool {
    warming && !fill
}

/// The places in `drawn` (the title's order) the fill makes: those within
/// [`FILL_AFTER`] after a drawn one, not drawn; the nearest to a drawn one
/// on either side first (those just before a drawn one are 2-3 times
/// likelier to be drawn, larpcity/larp #5242). Not ported from there: the
/// ones whose graphics state no drawn one has going last (the states are
/// not shared by address here).
fn fill_order(drawn: &[bool]) -> Vec<usize> {
    let mut next = vec![usize::MAX; drawn.len()];
    let mut ahead = None;
    for i in (0..drawn.len()).rev() {
        if drawn[i] {
            ahead = Some(i);
        } else if let Some(a) = ahead {
            next[i] = a - i;
        }
    }
    let mut last = None;
    let mut keyed: Vec<(usize, usize, usize)> = Vec::new();
    for (i, &d) in drawn.iter().enumerate() {
        if d {
            last = Some(i);
        } else if let Some(l) = last
            && i - l <= FILL_AFTER
        {
            let gap = i - l;
            keyed.push((gap.min(next[i]), gap, i));
        }
    }
    keyed.sort_unstable();
    keyed.into_iter().map(|(.., i)| i).collect()
}

/// At the hold's end, on AMD ([`fill_on`]): a listed graphics pipeline no
/// earlier run drew is not made at the menu when its entry is on disk
/// (`super::blobs::unless_on_disk`, `super::index`), and is made from the
/// entry at its first draw in play; if the driver's cache has lost its code
/// the driver compiles it then (0.1-2.5 s there), the draw waiting or
/// dropped. Queues those created just after a drawn one ([`fill_order`])
/// for the later lane's workers to make in the background, once, from their
/// entries, and release: the driver's cache holds their code before their
/// first draw. The hold and the render phases do not wait for them.
/// Ported from larpcity/larp #5242 (open there on 9 Dec 2026).
fn start_fill() {
    if !fill_on() || !workers() {
        return;
    }
    let order = LISTED_ORDER.lock().unwrap_or_else(|e| e.into_inner());
    let drawn: Vec<bool> =
        order.iter().map(|p| p.asked.load(Ordering::Relaxed) != u64::MAX || drawn_before(&p.key)).collect();
    let _ = FILL_SINCE.set(Instant::now());
    let queued = {
        let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
        let queued = fill_order(&drawn).into_iter().filter(|&i| queue.push_fill(&order[i], false)).count();
        AVAILABLE.notify_all();
        queued
    };
    tracing::info!(
        queued,
        listed = order.len(),
        drawn_before = drawn.iter().filter(|&&d| d).count(),
        after = FILL_AFTER,
        "pipelines (AMD): those created just after drawn ones are made in the background for the driver's cache \
         (VIVIVI_PIPELINE_FILL)"
    );
}

/// A graphics pipeline's first draw, after the hold: the ones created
/// after it go to the front of the fill, nearest first.
fn fill_after(p: &Pending) {
    if FILL_SINCE.get().is_none() {
        return;
    }
    let at = p.listed_at.load(Ordering::Relaxed);
    if at == usize::MAX {
        return;
    }
    let order = LISTED_ORDER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(next) = order.get(at + 1..) else {
        return;
    };
    let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    let mut pushed = false;
    for q in next.iter().take(FILL_AFTER).rev() {
        pushed |= queue.push_fill(q, true);
    }
    if pushed {
        AVAILABLE.notify_all();
    }
}

/// A worker made one of the fill in `took`.
fn fill_timed(took: Duration) {
    FILL_US.fetch_add(took.as_micros() as u64, Ordering::Relaxed);
    if took >= FILL_SLOW {
        FILL_SLOW_MADE.fetch_add(1, Ordering::Relaxed);
    }
}

/// The fill's lane ran empty: says how many were made, how many of them
/// the driver compiled ([`FILL_SLOW`]), and in how long. The first time at
/// info, later ones (each first draw in play refills it, [`fill_after`]) at
/// debug.
fn fill_drained() {
    static SAID: AtomicBool = AtomicBool::new(false);
    let first = !SAID.swap(true, Ordering::Relaxed);
    let made = FILL_MADE.load(Ordering::Relaxed);
    let compiled = FILL_SLOW_MADE.load(Ordering::Relaxed);
    let make_ms = FILL_US.load(Ordering::Relaxed) / 1000;
    let s = FILL_SINCE.get().map_or(0.0, |t| t.elapsed().as_secs_f64());
    if first {
        tracing::info!(
            made,
            compiled_20ms_or_more = compiled,
            make_ms,
            s = format_args!("{s:.1}"),
            "pipelines (AMD): the background fill made its last queued one (later first draws queue more)"
        );
    } else {
        tracing::debug!(
            made,
            compiled_20ms_or_more = compiled,
            make_ms,
            s = format_args!("{s:.1}"),
            "pipelines (AMD): the background fill is empty again"
        );
    }
}

/// Of [`WAITING`]: those queued in the first lane ([`Queue::push`]) and not
/// made yet; and of [`FINISHED`], those of the first lane.
static FIRST_WAITING: AtomicU64 = AtomicU64::new(0);
static FIRST_FINISHED: AtomicU64 = AtomicU64::new(0);

/// `p` left the queue made.
fn finished(p: &Pending) {
    // One of the background fill was never counted either ([`start_fill`]);
    // one a draw asked for meanwhile was put among the asked uncounted.
    if p.fill.swap(false, Ordering::Relaxed) {
        p.filled.store(true, Ordering::Relaxed);
        FILL_MADE.fetch_add(1, Ordering::Relaxed);
        if FILL_WAITING.fetch_sub(1, Ordering::Relaxed) == 1 {
            fill_drained();
        }
        return;
    }
    // One of the later lane was never counted in [`WAITING`] or the progress.
    if p.later.swap(false, Ordering::Relaxed) {
        if LATER_WAITING.fetch_sub(1, Ordering::Relaxed) == 1 {
            later_done();
        }
        return;
    }
    FINISHED.fetch_add(1, Ordering::Relaxed);
    if p.first.swap(false, Ordering::Relaxed) {
        FIRST_FINISHED.fetch_add(1, Ordering::Relaxed);
        FIRST_WAITING.fetch_sub(1, Ordering::Relaxed);
    }
    if WAITING.fetch_sub(1, Ordering::Relaxed) == 1 {
        say_drained();
    }
}

/// Starts the thread that shows the queue's progress across the top of
/// the picture while pipelines are being made, a bar and "made / of" for
/// the batch since the queue was last empty (while the title is held, and
/// later for a batch of [`SHOWN_FROM`] or more), and that ends the hold.
///
/// With a `drawn` hold ([`hold_drawn`]) the count and the hold are those of
/// the first lane ([`FIRST_WAITING`]); what is made after it in the
/// background is not shown, and said in a line when it is all made.
fn progress() {
    /// A batch smaller than this after the hold is not shown: a handful
    /// made in play would flash the bar.
    const SHOWN_FROM: u64 = 10;
    let drawn = hold_drawn();
    let (counted, done) = if drawn { (&FIRST_WAITING, &FIRST_FINISHED) } else { (&WAITING, &FINISHED) };
    let spawned = std::thread::Builder::new().name("vivivi-pipelines-progress".into()).spawn(move || {
        // What was finished when the batch began, and since when the queue is empty.
        let mut batch_from = done.load(Ordering::Relaxed);
        let mut empty_since: Option<Instant> = None;
        let mut shown: Option<(u64, u64)> = None;
        // After a `drawn` hold: when it ended, and all that was finished then.
        let mut background: Option<(Instant, u64)> = None;
        loop {
            std::thread::sleep(Duration::from_millis(250));
            if let Some((since, from)) = background
                && WAITING.load(Ordering::Relaxed) == 0
            {
                background = None;
                confirm_host_after_later();
                tracing::info!(
                    made = FINISHED.load(Ordering::Relaxed).saturating_sub(from),
                    s = since.elapsed().as_secs(),
                    workers_raised_for_waits = RAISED.load(Ordering::Relaxed),
                    "pipelines: the rest is made, in the background since the title got its input \
                     (VIVIVI_PIPELINE_HOLD=drawn)"
                );
            }
            let waiting = counted.load(Ordering::Relaxed);
            let made = done.load(Ordering::Relaxed).saturating_sub(batch_from);
            let of = made + waiting;
            let hold = HOLD.load(Ordering::Relaxed);
            if waiting == 0 {
                let since = *empty_since.get_or_insert_with(Instant::now);
                let held = held_ms();
                let since_creation = Duration::from_millis(held.saturating_sub(LAST_CREATION_MS.load(Ordering::Relaxed)));
                if hold
                    && LISTED_QUEUED.load(Ordering::Relaxed)
                    && hold_may_end(hold_end_quiet(), since.elapsed(), Duration::from_millis(held), since_creation)
                {
                    let _ = HOLD_ENDED_AT.set(Instant::now());
                    HOLD.store(false, Ordering::Relaxed);
                    super::index::start_prefetch();
                    start_later();
                    start_fill();
                    if drawn {
                        {
                            // Under the queue's lock, then every worker
                            // looks at its role again ([`next`]).
                            let _queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
                            DRAWN_RELEASED.store(true, Ordering::Relaxed);
                            AVAILABLE.notify_all();
                        }
                        background = Some((Instant::now(), FINISHED.load(Ordering::Relaxed)));
                        tracing::info!(
                            made,
                            held_ms = held_ms(),
                            last_creation_ms = LAST_CREATION_MS.load(Ordering::Relaxed),
                            empty_ms = since.elapsed().as_millis() as u64,
                            made_in_the_background = WAITING.load(Ordering::Relaxed),
                            background_workers = background_workers(),
                            "pipelines: those drawn and dispatched before are made, the title gets its input \
                             (VIVIVI_PIPELINE_HOLD=drawn)"
                        );
                    } else {
                        confirm_host_after_later();
                        tracing::info!(
                            made,
                            held_ms = held_ms(),
                            last_creation_ms = LAST_CREATION_MS.load(Ordering::Relaxed),
                            empty_ms = since.elapsed().as_millis() as u64,
                            "pipelines: every queued one is made, the title gets its input"
                        );
                    }
                }
                if !HOLD.load(Ordering::Relaxed) {
                    batch_from = done.load(Ordering::Relaxed);
                    if shown.take().is_some() {
                        crate::overlay::hide_top();
                    }
                    continue;
                }
            } else {
                empty_since = None;
            }
            if (hold || of >= SHOWN_FROM) && shown != Some((made, of)) {
                shown = Some((made, of));
                crate::overlay::show_at_top(progress_panel(made, of));
            }
        }
    });
    if let Err(e) = spawned {
        tracing::warn!(error = %e, "pipelines: no thread for their progress, the title is not held at its menu");
        HOLD.store(false, Ordering::Relaxed);
    }
}

/// The progress panel: the count, a bar under it, and what to do meanwhile.
fn progress_panel(made: u64, of: u64) -> crate::overlay::Panel {
    use crate::overlay::{Band, Panel, Row, Span, Tone};
    const COLUMNS: u16 = 50;
    // Mostly taken from the cache (a start after the first, or an update that kept the shaders): said so, so a
    // load is not taken for a compile (from MrEikka/jaxe v2026.12.06.14).
    let (loaded, made_blobs) = (
        super::blobs::LOADED.load(std::sync::atomic::Ordering::Relaxed),
        super::blobs::MADE.load(std::sync::atomic::Ordering::Relaxed),
    );
    let from_cache = loaded > 0 && loaded * 2 >= made_blobs.max(1);
    let title = if from_cache { "Loading pipelines from the cache" } else { vivivi_core::i18n::text("overlay.compiling_pipelines") };
    let hint: &str = if from_cache {
        "From the cache: quick, nothing is compiled."
    } else {
        "Compiled once; after an update 15+ minutes."
    };
    let count = format!("{made} / {of}");
    let count_w = vivivi_core::i18n::display_width(&count) as u16;
    let filled = if of == 0 { u16::MAX } else { (made * u64::from(u16::MAX) / of) as u16 };
    Panel {
        columns: COLUMNS,
        rows: vec![
            Row {
                band: Band::Plain,
                spans: vec![
                    Span { column: 0, text: title.into(), tone: Tone::Text },
                    Span { column: COLUMNS.saturating_sub(count_w), text: count, tone: Tone::Value },
                ],
            },
            Row { band: Band::Meter { parts: vec![(filled, [120, 170, 255])], mark: None, thick: 4 }, spans: Vec::new() },
            Row { band: Band::Plain, spans: vec![Span { column: 0, text: hint.into(), tone: Tone::Dim }] },
        ],
    }
}

/// Title pipelines created (with shaders): graphics and mesh, compute.
static CREATED: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// Waits for `p` while frame `frame` has budget left ([`WAIT_BUDGET`]).
///
/// The frame's budget is one for all threads together: a thread that
/// waits takes what is left of it and gives back what it did not use.
/// Counted only when a wait had ended, the budget was one per thread: each
/// of the title's five recording threads began its first wait of a frame
/// with nothing counted yet and waited the whole half second, 2.5 s of
/// waiting in every frame in which pipelines were being made (several runs:
/// "2504 ms waiting for pipelines" in each such frame).
fn run_with_frame_budget(
    spent_lock: &Mutex<(u64, Duration)>,
    budget: Duration,
    frame: u64,
    f: impl FnOnce(Duration),
) {
    let left = {
        let mut spent = spent_lock.lock().unwrap_or_else(|e| e.into_inner());
        if spent.0 != frame {
            *spent = (frame, Duration::ZERO);
        }
        let left = budget.saturating_sub(spent.1);
        spent.1 += left;
        left
    };
    if left.is_zero() {
        return;
    }
    let started = Instant::now();
    f(left);
    let waited = started.elapsed().min(left);
    {
        let mut spent = spent_lock.lock().unwrap_or_else(|e| e.into_inner());
        // A frame that began meanwhile has its own budget.
        if spent.0 == frame {
            spent.1 = spent.1.saturating_sub(left - waited);
        }
    }
    #[cfg(feature = "diagnostics")]
    crate::copystat::add(
        crate::copystat::C::PipelineWaitUs,
        started.elapsed().as_micros() as u64,
    );
}

fn wait(p: &Pending, frame: u64) {
    let _zone = vivivi_tracy::zone!("pipeline: wait in the frame's budget");
    // The frame the budget belongs to, and what was waited of it (or is
    // taken by a thread waiting now).
    static SPENT: Mutex<(u64, Duration)> = Mutex::new((u64::MAX, Duration::ZERO));
    run_with_frame_budget(&SPENT, WAIT_BUDGET, frame, |left| {
        // (A graphics pipeline takes a driver well under the budget mostly;
        // one made here can take longer, and the frame's budget is spent then.)
        if !p.computes() && claim(p) {
            make_here(p);
        } else {
            until_made(p, left);
        }
    });
}

/// Waits up to `budget` per title frame (shared across all threads) for a
/// worker to finish `p`, never calling `make_here()` on the title thread.
fn wait_budgeted(p: &Pending, frame: u64, budget: Duration) {
    let _zone = vivivi_tracy::zone!("pipeline: budgeted worker wait");
    static SPENT: Mutex<(u64, Duration)> = Mutex::new((u64::MAX, Duration::ZERO));
    run_with_frame_budget(&SPENT, budget, frame, |left| {
        until_made(p, left);
    });
}

/// Where a pipeline stands with the makers.
const NOT_QUEUED: u8 = 0;
/// Listed, or created by the title, and asked for by nothing yet.
const QUEUED: u8 = 1;
/// A draw or dispatch asks for it now ([`ready`]): ahead of the queued.
const REQUESTED: u8 = 2;
const MAKING: u8 = 3;

/// `VIVIVI_COMPUTE_LATER=1` (RicerBoy/DropItLikeItsHot #261; off by default):
/// the listed compute pipelines no earlier run dispatched with
/// ([`dispatched_list`]) are not made, nor their programs translated, before
/// the title's world: they wait in the later lane ([`start_later`], made by
/// [`quad_later_threads`] workers after the hold), and a dispatch that needs
/// one asks for it ahead of the queue ([`ready`]) and waits for it (ours: the
/// later lane's [`quad_later_threads`] workers, not upstream's quarter of them).
/// Without a
/// dispatched list (a first start) every one is held for, as before. Upstream
/// (NVIDIA, salted cold starts): menu hold 13:27 -> 8:11 and 12:34 -> 8:36,
/// compute made before the hold's end about 2,665 -> 1,422; its maintainer's
/// caution: a compute pipeline first dispatched early in play is then made
/// live (a hitch).
/// The compute pipelines [`compute_later`] left to the later lane, for [`start_later`].
static COMPUTE_DEFERRED: Mutex<Vec<Arc<Pending>>> = Mutex::new(Vec::new());
static COMPUTE_AFTER_THE_HOLD: AtomicU64 = AtomicU64::new(0);

fn compute_later() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("VIVIVI_COMPUTE_LATER").is_ok_and(|v| v.trim() == "1"))
}

/// `VIVIVI_COMPUTE_FIRST=1` (DILIH #261; off by default): the listed
/// pipelines are queued compute first, and of each kind the largest
/// programs first, so no long compile starts last (upstream: program size
/// ranks driver compile time, Spearman 0.90 over 150 compute programs).
fn compute_largest_first() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("VIVIVI_COMPUTE_FIRST").is_ok_and(|v| v.trim() == "1"))
}

/// `VIVIVI_FIRST_COMPILES_APART` (larpcity 1243a7b, #4434; on by default, `=0` off):
/// the rest's lane is taken passing over, within [`GRAPHICS_SCAN`] of its
/// front, a pipeline one of whose shaders another worker is making its first
/// pipeline with (and so its driver compile, and its translation when the
/// translations lane did not make it first). The driver compiles a shader at
/// the first pipeline it comes with and reuses it for every later one; taken
/// in order, several workers start pipelines of one material at once and the
/// driver compiles the shader once each (upstream, NVIDIA with an empty
/// driver cache, 12 workers, the world's 22,882 pipelines: 5,943 such starts,
/// 8,354 s of CPU; with this 7 and 7,164 s, wall 1,056 -> 1,019 s). Only the
/// order changes, never what is made. Ours, empty-cache cold starts (9 Dec):
/// such starts 11,645 -> 24 a run, the render phases' wait after the hold
/// 49 -> 39 s. Off: the order as before, the starts counted all the same
/// ([`DUPLICATE_STARTS`]).
fn first_compiles_apart() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("VIVIVI_FIRST_COMPILES_APART").map_or(true, |v| v.trim() != "0"))
}

/// How far into the rest's lane [`Queue::pop`] looks for a pipeline none of
/// whose shaders another worker is making first (upstream: a material's
/// variants run to more than 64; a model of the queue left 441 such starts
/// at 64, 4 at 256).
const GRAPHICS_SCAN: usize = 256;

/// Pipelines a worker started while one of their shaders was another
/// worker's first pipeline with it (`[0]`), and those
/// [`first_compiles_apart`] passed over to another (`[1]`).
static DUPLICATE_STARTS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// The workers' queue: what a draw or dispatch asks for, then the first
/// lane (a `drawn` hold's, [`hold_drawn`]; empty with an `all` hold), then
/// the rest in the order queued.
struct Queue {
    first: VecDeque<Arc<Pending>>,
    queued: VecDeque<Arc<Pending>>,
    requested: VecDeque<Arc<Pending>>,
    /// Programs to translate (and whether their quad mask variant's), the
    /// longest first, ahead of the rest (`super::translate`): not counted
    /// in [`WAITING`].
    translate: VecDeque<(Arc<Shader>, bool)>,
    /// Quad mask variants left from the hold to the background
    /// ([`quad_later`]), after the rest, for the first workers only: not
    /// counted in [`WAITING`] ([`LATER_WAITING`]).
    later: VecDeque<Arc<Pending>>,
    /// The background fill ([`start_fill`]): after every other lane, for
    /// the later lane's workers, at the lowest priority.
    fill: VecDeque<Arc<Pending>>,
    /// Every shader a popped pipeline had ([`Pending::stage_keys`]): the
    /// first pipeline with one has the driver compile it.
    started: BTreeSet<usize>,
    /// Of those, the ones whose first pipeline is still being made, and by
    /// which worker: until that worker takes work again ([`Queue::done`]).
    compiling: Vec<(usize, usize)>,
    /// [`first_compiles_apart`] as a test sets it; `None` reads the switch.
    apart: Option<bool>,
    /// Programs of the title's creations for the translation threads
    /// ([`translate_created_on`]), and every one ever put there.
    created: VecDeque<Arc<Shader>>,
    created_seen: BTreeSet<usize>,
}

/// Priority tier for a queued pipeline build (`Queue::pop_work`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WorkTier {
    /// Requested or preloaded during hold (`THREAD_PRIORITY_BELOW_NORMAL`).
    Normal,
    /// Rest of the queue after a `drawn` hold (`THREAD_PRIORITY_LOWEST`).
    Rest,
    /// Newly created game pipelines (`later`): runs at `THREAD_PRIORITY_LOWEST`
    /// so it stays below the title's `BELOW_NORMAL` streaming loader and frame
    /// threads yet still compiles ahead of upcoming draws instead of stalling
    /// at `IDLE`.
    Later,
    /// Speculative background index warming (`fill`): runs at
    /// `THREAD_PRIORITY_IDLE` so it never steals CPU from the title's
    /// `BELOW_NORMAL` streaming loader thread on saturated hosts.
    Background,
}

/// What a worker takes from the [`Queue`].
enum Work {
    /// A pipeline to make, and its worker priority tier.
    Make(Arc<Pending>, WorkTier),
    /// A program to translate (its quad mask variant with `true`).
    Translate(Arc<Shader>, bool),
}

/// The first entry of `lane` that still stands at `state`, taken off it.
fn take_at(lane: &mut VecDeque<Arc<Pending>>, state: u8) -> Option<Arc<Pending>> {
    std::iter::from_fn(|| lane.pop_front()).find(|p| p.queue_state.load(Ordering::Relaxed) == state)
}

impl Queue {
    const fn new() -> Self {
        Self {
            first: VecDeque::new(),
            queued: VecDeque::new(),
            requested: VecDeque::new(),
            translate: VecDeque::new(),
            later: VecDeque::new(),
            fill: VecDeque::new(),
            started: BTreeSet::new(),
            compiling: Vec::new(),
            apart: None,
            created: VecDeque::new(),
            created_seen: BTreeSet::new(),
        }
    }

    /// Worker `worker` made what it took last (or leaves).
    fn done(&mut self, worker: usize) {
        self.compiling.retain(|&(w, _)| w != worker);
    }

    /// Whether another worker than `worker` makes the first pipeline with one
    /// of `p`'s shaders now.
    fn compiled_elsewhere(&self, p: &Pending, worker: usize) -> bool {
        p.stage_keys().any(|k| self.compiling.iter().any(|&(w, c)| c == k && w != worker))
    }

    /// The first entry of the rest's lane none of whose shaders another
    /// worker is making its first pipeline with, within [`GRAPHICS_SCAN`] of
    /// the front; else the front one ([`first_compiles_apart`]).
    fn take_rest_apart(&mut self, worker: usize) -> Option<Arc<Pending>> {
        // A queued entry can have been asked for since, and claimed.
        while self.queued.front().is_some_and(|p| p.queue_state.load(Ordering::Relaxed) != QUEUED) {
            self.queued.pop_front();
        }
        let at = if self.compiling.iter().all(|&(w, _)| w == worker) {
            0
        } else {
            self.queued
                .iter()
                .take(GRAPHICS_SCAN)
                .position(|p| p.queue_state.load(Ordering::Relaxed) == QUEUED && !self.compiled_elsewhere(p, worker))
                .unwrap_or(0)
        };
        if at != 0 {
            DUPLICATE_STARTS[1].fetch_add(1, Ordering::Relaxed);
        }
        self.queued.remove(at)
    }

    /// `p` is taken by `worker`: its shaders new to the queue are compiled
    /// first by it ([`Queue::compiling`]); counted if another makes one first now.
    fn started_by(&mut self, p: &Pending, worker: usize) {
        if self.compiled_elsewhere(p, worker) {
            DUPLICATE_STARTS[0].fetch_add(1, Ordering::Relaxed);
        }
        for key in p.stage_keys() {
            if self.started.insert(key) {
                self.compiling.push((worker, key));
            }
        }
    }

    /// Queues a pipeline (in the first lane if `first`, and counted in it
    /// then: [`Pending::first`]), or puts a queued one among those asked
    /// for. Returns whether it is new to the queue, or `None` if nothing
    /// changed.
    fn push(&mut self, p: &Arc<Pending>, priority: u8, first: bool) -> Option<bool> {
        let prev = p.queue_state.load(Ordering::Relaxed);
        if prev >= priority {
            return None;
        }
        p.queue_state.store(priority, Ordering::Relaxed);
        if priority == REQUESTED {
            self.requested.push_back(p.clone());
        } else if first {
            p.first.store(true, Ordering::Relaxed);
            self.first.push_back(p.clone());
        } else {
            self.queued.push_back(p.clone());
        }
        Some(prev == NOT_QUEUED)
    }

    /// Puts `p` in the fill lane, at the front for one nearer a draw;
    /// whether it was put there (a graphics pipeline, not a quad mask
    /// variant, not queued, made, asked for, nor made by the fill before).
    fn push_fill(&mut self, p: &Arc<Pending>, front: bool) -> bool {
        if p.queue_state.load(Ordering::Relaxed) != NOT_QUEUED
            || p.made.get().is_some()
            || p.computes()
            || p.base.is_some()
            || p.asked.load(Ordering::Relaxed) != u64::MAX
            || p.filled.load(Ordering::Relaxed)
        {
            return false;
        }
        p.fill.store(true, Ordering::Relaxed);
        p.queue_state.store(QUEUED, Ordering::Relaxed);
        if front {
            self.fill.push_front(p.clone());
        } else {
            self.fill.push_back(p.clone());
        }
        FILL_WAITING.fetch_add(1, Ordering::Relaxed);
        true
    }

    /// The next to make, and whether it is of the rest (not asked for, not
    /// of the first lane); of the rest only if `rest`.
    fn pop(&mut self, rest: bool) -> Option<(Arc<Pending>, bool)> {
        self.pop_by(usize::MAX, rest)
    }

    /// [`Queue::pop`] for worker `worker` ([`first_compiles_apart`]).
    fn pop_by(&mut self, worker: usize, rest: bool) -> Option<(Arc<Pending>, bool)> {
        // A requested entry can have been claimed by a title thread ([`claim`]);
        // a queued one can have been asked for since, and claimed.
        let apart = worker != usize::MAX && self.apart.unwrap_or_else(first_compiles_apart);
        let (p, of_rest) = match take_at(&mut self.requested, REQUESTED).or_else(|| take_at(&mut self.first, QUEUED)) {
            Some(p) => (p, false),
            None if rest && apart => (self.take_rest_apart(worker)?, true),
            None if rest => (take_at(&mut self.queued, QUEUED)?, true),
            None => return None,
        };
        if worker != usize::MAX {
            self.started_by(&p, worker);
        }
        p.queue_state.store(MAKING, Ordering::Relaxed);
        Some((p, of_rest))
    }

    /// The next work: what is asked for and the first lane, then (only if
    /// `rest`) the translations, then the rest, then (only if `later` too)
    /// the later lane, taken as not of the rest (made below normal
    /// priority, not the lowest).
    /// `worker`: the worker's index ([`Queue::done`] for what it took before).
    fn pop_work(&mut self, worker: usize, rest: bool, later: bool) -> Option<Work> {
        self.done(worker);
        if let Some((p, of_rest)) = self.pop_by(worker, false) {
            return Some(Work::Make(p, if of_rest { WorkTier::Rest } else { WorkTier::Normal }));
        }
        if !rest {
            return None;
        }
        if let Some((s, quad)) = self.translate.pop_front() {
            return Some(Work::Translate(s, quad));
        }
        if let Some((p, of_rest)) = self.pop_by(worker, true) {
            return Some(Work::Make(p, if of_rest { WorkTier::Rest } else { WorkTier::Normal }));
        }
        if !later {
            return None;
        }
        if let Some(p) = take_at(&mut self.later, QUEUED) {
            self.started_by(&p, worker);
            p.queue_state.store(MAKING, Ordering::Relaxed);
            return Some(Work::Make(p, WorkTier::Later));
        }
        // The background fill last, at idle priority beside the world
        // (a draw that waits for one raises its maker).
        let p = take_at(&mut self.fill, QUEUED)?;
        self.started_by(&p, worker);
        p.queue_state.store(MAKING, Ordering::Relaxed);
        Some(Work::Make(p, WorkTier::Background))
    }
}

static QUEUE: Mutex<Queue> = Mutex::new(Queue::new());
static AVAILABLE: Condvar = Condvar::new();

/// Queues `p`, or puts it ahead of the queued for a draw that asks. Queue
/// changes and worker claims happen under the same lock.
fn start(p: &Arc<Pending>, priority: u8) {
    // An ask looks under the lock ([`Queue::push`]): a worker may be about
    // to release the pipeline it is making ([`Pending::make`]).
    if priority != REQUESTED && p.queue_state.load(Ordering::Relaxed) >= priority {
        return;
    }
    if !workers() {
        if p.queue_state.swap(MAKING, Ordering::Relaxed) == NOT_QUEUED {
            p.make();
        }
        return;
    }
    let first = priority == QUEUED && hold_drawn() && p.first_lane();
    let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(new) = queue.push(p, priority, first) {
        if new {
            PEAK.fetch_max(WAITING.fetch_add(1, Ordering::Relaxed) + 1, Ordering::Relaxed);
            if p.first.load(Ordering::Relaxed) {
                FIRST_WAITING.fetch_add(1, Ordering::Relaxed);
            }
        }
        // After a `drawn` hold not every worker makes everything ([`role`]):
        // one woken that may not take this would leave it waiting.
        if DRAWN_RELEASED.load(Ordering::Relaxed) {
            AVAILABLE.notify_all();
        } else {
            AVAILABLE.notify_one();
        }
    }
}

/// The next work of worker `index` of `workers` ([`role`]); `None` when the
/// worker is to end.
fn next(index: usize, workers: usize) -> Option<Work> {
    let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    loop {
        let role = role(index, workers, background_workers(), DRAWN_RELEASED.load(Ordering::Relaxed));
        if role == Role::Leave {
            queue.done(index);
            return None;
        }
        if let Some(job) = queue.pop_work(index, role == Role::Any, role == Role::Any && index < quad_later_threads()) {
            return Some(job);
        }
        // (nothing to do: the end of a burst asks this thread's mimalloc pages back)
        drop(queue);
        crate::heap::collect_if_asked();
        queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(job) = queue.pop_work(index, role == Role::Any, role == Role::Any && index < quad_later_threads()) {
            return Some(job);
        }
        queue = AVAILABLE.wait(queue).unwrap_or_else(|e| e.into_inner());
    }
}

/// How many workers make pipelines: three quarters of the logical
/// processors, 2 to 24. A worker is busy for the whole of a compile (the
/// driver's compiler runs on the calling thread), and the whole set is
/// made while the title stands at its menu ([`holding_input`]), where it
/// has little to do itself. On a 32-thread PC (16 cores) the
/// driver's compiles run side by side, at a cost each: the 176 compute
/// pipelines over 0.2 s that one run made one or two at a time took 344 s
/// there, 427 s with eight in flight (1.24 times as long each)
/// and 710 s with 24 (an offline warm of that time on an empty cache, our
/// translation on the same threads, 2.06 times): 8 / 1.24 = 6.5 and
/// 24 / 2.06 = 11.7 compiles' worth at once. Offline, 32 threads made the
/// 83,579 listed pipelines anew in 253 s.
fn worker_count() -> usize {
    let logical = std::thread::available_parallelism().map_or(4, |n| n.get());
    let env_val = std::env::var("VIVIVI_PRELOAD_THREADS")
        .or_else(|_| std::env::var("VIVIVI_PRELOAD_CPU"))
        .ok();
    let workers = match env_val.as_deref().map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("low") => (logical / 4).max(1),
        Some("medium" | "med") => (logical / 2).max(2),
        Some("high") => (logical * 3 / 4).clamp(2, 24),
        Some("max" | "full") => logical.clamp(2, 32),
        Some(n) => n.parse::<usize>().ok().map(|v| v.clamp(1, 32)).unwrap_or((logical * 3 / 4).clamp(2, 24)),
        None => (logical * 3 / 4).clamp(2, 24),
    };
    // On AMD the default is at most 8: the driver's compiler (amdxc64) crashes under parallel
    // load (gamingwithhomie/larp #208, v1.1.12-amd); VIVIVI_PRELOAD_THREADS still wins.
    let workers = if env_val.is_none() && vivivi_shader::emit::host_is_amd_now() { workers.min(8) } else { workers };
    tracing::info!(workers, "host pipeline workers: started");
    workers
}

/// Starts the workers ([`worker_count`]) on first use.
fn workers() -> bool {
    static RUNNING: OnceLock<bool> = OnceLock::new();
    *RUNNING.get_or_init(|| {
        let mut running = false;
        let workers = worker_count();
        for i in 0..workers {
            let spawned = std::thread::Builder::new()
                .name(format!("vivivi-pipelines-{i}"))
                .spawn(move || {
                    use windows::Win32::System::Threading::{
                        GetCurrentThread, GetCurrentThreadId, OpenThread, SetThreadPriority,
                        THREAD_PRIORITY_BELOW_NORMAL, THREAD_PRIORITY_IDLE, THREAD_PRIORITY_LOWEST,
                        THREAD_SET_LIMITED_INFORMATION,
                    };
                    // Below the title's own threads (loading, recording).
                    // SAFETY: a plain call on our own thread.
                    unsafe {
                        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
                    }
                    // A handle a title thread that waits can raise this one
                    // by ([`raise_maker`]); kept open for the process's life.
                    if let Some(slot) = WORKER_THREADS.get(i) {
                        // SAFETY: this thread's own id.
                        let own = unsafe { OpenThread(THREAD_SET_LIMITED_INFORMATION, false, GetCurrentThreadId()) };
                        if let Ok(h) = own {
                            slot.store(h.0 as usize, Ordering::Relaxed);
                        }
                    }
                    // Current priority level set on this worker; `None` once a
                    // title thread raised it ([`WORKER_RAISED`]).
                    let mut cur_prio = Some(THREAD_PRIORITY_BELOW_NORMAL);
                    loop {
                        let asked = Instant::now();
                        let (p, tier) = match next(i, workers) {
                            Some(Work::Make(p, tier)) => (p, tier),
                            Some(Work::Translate(s, quad)) => {
                                translate_here(&s, quad);
                                continue;
                            }
                            None => {
                                WORKERS.fetch_sub(1, Ordering::Relaxed);
                                tracing::debug!(worker = i, "host pipeline workers: one ends after the drawn hold");
                                return;
                            }
                        };
                        let priority = match tier {
                            WorkTier::Background | WorkTier::Later => THREAD_PRIORITY_IDLE,
                            WorkTier::Rest if DRAWN_RELEASED.load(Ordering::Relaxed) => THREAD_PRIORITY_LOWEST,
                            _ => THREAD_PRIORITY_BELOW_NORMAL,
                        };
                        let low = priority != THREAD_PRIORITY_BELOW_NORMAL;
                        if WORKER_RAISED.get(i).is_some_and(|r| r.swap(false, Ordering::Relaxed)) {
                            cur_prio = None;
                        }
                        if cur_prio != Some(priority) {
                            cur_prio = Some(priority);
                            // SAFETY: as above.
                            unsafe {
                                let _ = SetThreadPriority(GetCurrentThread(), priority);
                            }
                        }
                        if low {
                            p.maker.store(i + 1, Ordering::Relaxed);
                        }
                        let began = Instant::now();
                        let of_fill = p.fill.load(Ordering::Relaxed);
                        BUSY.fetch_add(1, Ordering::Relaxed);
                        p.make();
                        BUSY.fetch_sub(1, Ordering::Relaxed);
                        p.maker.store(0, Ordering::Relaxed);
                        if of_fill {
                            fill_timed(began.elapsed());
                        }
                        let ns = |d: Duration| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX);
                        WORKER_NS[0].fetch_add(ns(began - asked), Ordering::Relaxed);
                        WORKER_NS[1].fetch_add(ns(began.elapsed()), Ordering::Relaxed);
                        finished(&p);
                    }
                });
            if let Err(e) = spawned {
                tracing::warn!(error = %e, "host pipeline workers: one not started");
            } else {
                WORKERS.fetch_add(1, Ordering::Relaxed);
                running = true;
            }
        }
        running
    })
}

/// The workers' time since the start, in ns: waiting for a pipeline to
/// make, and making them (of which the translations' and the host's are
/// `TRANSLATION_NS` and the blobs' counts). Read by [`say_drained`].
static WORKER_NS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// The most pipelines waiting at once since the workers last ran out.
static PEAK: AtomicU64 = AtomicU64::new(0);

/// The workers ran out of work: the "host pipelines: all made" line, after
/// a batch of 10 or more.
fn say_drained() {
    use super::blobs::{LOADED, MADE};
    if PEAK.swap(0, Ordering::Relaxed) >= 10 {
        tracing::debug!(
            made = MADE.load(Ordering::Relaxed),
            loaded = LOADED.load(Ordering::Relaxed),
            made_by_title_threads = MADE_HERE.load(Ordering::Relaxed),
            kept_for_draws = KEPT_FOR_DRAWS.load(Ordering::Relaxed),
            kept_drawn_before = KEPT_DRAWN.load(Ordering::Relaxed),
            kept_compute = KEPT_COMPUTE.load(Ordering::Relaxed),
            released_unasked = RELEASED.load(Ordering::Relaxed),
            not_made_blob_on_disk = super::blobs::PASSED_OVER.load(Ordering::Relaxed),
            lasting_waits_kept = KEPT[0].load(Ordering::Relaxed),
            lasting_waits_lost = KEPT[1].load(Ordering::Relaxed),
            lasting_wait_ms = KEPT_MS.load(Ordering::Relaxed),
            created_graphics = CREATED[0].load(Ordering::Relaxed),
            created_compute = CREATED[1].load(Ordering::Relaxed),
            created_after_hold = CREATED_AFTER_HOLD.load(Ordering::Relaxed),
            short_wait_episodes = SHORT[0].load(Ordering::Relaxed),
            short_wait_episode_ms = SHORT[1].load(Ordering::Relaxed),
            watchdog_feeds = FEEDS.load(Ordering::Relaxed),
            resident_gb = format_args!("{:.1}", crate::host::private_resident() as f64 / 1e9),
            workers_waiting_s = WORKER_NS[0].load(Ordering::Relaxed) / 1_000_000_000,
            workers_making_s = WORKER_NS[1].load(Ordering::Relaxed) / 1_000_000_000,
            translating_s = super::TRANSLATION_NS[0].load(Ordering::Relaxed) / 1_000_000_000,
            waiting_for_translations_s =
                super::TRANSLATION_NS[1].load(Ordering::Relaxed) / 1_000_000_000,
            "host pipelines: all made"
        );
        crate::heap::translations_ended("the workers ran out");
        AVAILABLE.notify_all();
        tracing::info!(
            created_translated = CREATED_TRANSLATED.load(Ordering::Relaxed),
            duplicate_starts = DUPLICATE_STARTS[0].load(Ordering::Relaxed),
            passed_over = DUPLICATE_STARTS[1].load(Ordering::Relaxed),
            apart = first_compiles_apart(),
            "host pipelines: pipelines started while another worker made the first with one of their \
             shaders (VIVIVI_FIRST_COMPILES_APART)"
        );
    }
}

/// Breakable-glass alpha prepass pixel shader that crashes AMD's `amdxc64`
/// shader compiler on RX 9060 XT / 9070 XT (RDNA 3/4). Skipped automatically
/// on AMD GPUs unless `VIVIVI_AMD_GLASS_PREPASS=1`.
const AMD_GLASS_PREPASS: &str = "cad3ecfdcdcf2a7d";

/// Shader hashes whose pipelines are skipped via `VIVIVI_LEAVE_OUT=<hash>[,...]`.
fn leave_out() -> &'static [String] {
    static HASHES: OnceLock<Vec<String>> = OnceLock::new();
    HASHES.get_or_init(|| {
        std::env::var("VIVIVI_LEAVE_OUT")
            .unwrap_or_default()
            .split(',')
            .map(|h| h.trim().to_ascii_lowercase())
            .filter(|h| h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit()))
            .collect()
    })
}

/// Whether an AMD card's PCI device id is RDNA 3 or newer (RX 7000 `0x74xx`,
/// RX 9000 `0x75xx`), excluding RDNA 2 (`0x73xx`, e.g. RX 6800 XT `0x73bf`).
fn amd_rdna3_or_newer(device_id: u32) -> bool {
    device_id >= 0x7400
}

fn amd_glass_skip_host() -> bool {
    static SKIP: OnceLock<bool> = OnceLock::new();
    *SKIP.get_or_init(|| {
        if let Some(v) = std::env::var_os("VIVIVI_AMD_GLASS_PREPASS") {
            let s = v.to_string_lossy();
            return matches!(s.trim(), "0" | "off" | "false");
        }
        match crate::host::host().and_then(|h| h.adapter_ids()) {
            Some((0x1002, device)) => amd_rdna3_or_newer(device),
            None => amd_host(),
            _ => false,
        }
    })
}

fn amd_glass_left_out(shaders: &[Arc<Shader>]) -> bool {
    amd_glass_skip_host() && shaders.iter().any(|s| s.hash.eq_ignore_ascii_case(AMD_GLASS_PREPASS))
}

/// The host's GPU is AMD's (`crate::host::Host::is_amd`).
fn amd_host() -> bool {
    static AMD: OnceLock<bool> = OnceLock::new();
    *AMD.get_or_init(|| crate::host::host().is_some_and(|h| h.is_amd()))
}

/// Mesh program at whose `DispatchMesh` AMD's RX 9000 driver loses the device
/// (page fault, 0x887A0006): every GPU crash record with breadcrumbs from an
/// RX 9000 card that stopped at one of two programs stopped at this one or at
/// [`AMD_MESH_ASKED`] (larp-amd #65 on an RX 9060 XT, play logs 18 and 20 at the
/// gun shop; wizardslop #10, the zoom-in at the bachelor party). Left out by
/// default on an RX 9000 card ([`amd_leave_out`]).
const AMD_MESH_RX9000: &str = "06a8af4c912176a2";

/// The other mesh program such records stopped at (larp-amd #68 on an RX 9070 XT,
/// play log 17). Fewer reports: left out only when `VIVIVI_AMD_LEAVE_OUT` names it.
const AMD_MESH_ASKED: &str = "4cc64e0e379e2541";

/// Whether an AMD card's PCI device id is an RX 9000 card (RDNA 4: Navi 48
/// 0x7550, Navi 44 0x7590), by the id and not by its driver.
fn amd_rx9000(device_id: u32) -> bool {
    device_id & 0xff00 == 0x7500
}

/// The programs `VIVIVI_AMD_LEAVE_OUT` leaves out on an AMD card: unset or
/// `default`, [`AMD_MESH_RX9000`] on an RX 9000 card and none on others; `off`
/// (or `0`, `none`), none; else a list of `default`, `on` (or `1`: that
/// program on any AMD card, an RX 7000 too) and 16-digit hashes, as
/// `default,4cc64e0e379e2541`. A list without `default` replaces it.
fn amd_leave_out_list(value: Option<&str>, rx9000: bool) -> Vec<String> {
    let value = value.map(str::trim).filter(|v| !v.is_empty()).unwrap_or("default");
    if matches!(value.to_ascii_lowercase().as_str(), "off" | "0" | "none") {
        return Vec::new();
    }
    let mut list = Vec::new();
    for token in value.split(',').map(|t| t.trim().to_ascii_lowercase()) {
        let add = match token.as_str() {
            "default" if rx9000 => AMD_MESH_RX9000.to_owned(),
            "default" => continue,
            "on" | "1" => AMD_MESH_RX9000.to_owned(),
            h if h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit()) => token,
            _ => continue,
        };
        if !list.contains(&add) {
            list.push(add);
        }
    }
    list
}

/// [`amd_leave_out_list`] for this host: none on a card that is not AMD's.
fn amd_leave_out() -> &'static [String] {
    static HASHES: OnceLock<Vec<String>> = OnceLock::new();
    HASHES.get_or_init(|| {
        let ids = crate::host::host().and_then(|h| h.adapter_ids());
        match ids {
            Some((0x1002, device)) => {
                amd_leave_out_list(std::env::var("VIVIVI_AMD_LEAVE_OUT").ok().as_deref(), amd_rx9000(device))
            }
            _ => Vec::new(),
        }
    })
}

/// Why [`amd_leave_out`] leaves `hash` out, for the log.
fn amd_leave_out_why(hash: &str) -> &'static str {
    match hash {
        AMD_MESH_RX9000 => {
            "AMD RX 9000: the driver loses the device at this mesh program's dispatch (VIVIVI_AMD_LEAVE_OUT=off draws it)"
        }
        AMD_MESH_ASKED => "AMD: named in VIVIVI_AMD_LEAVE_OUT (mesh program of a second crash record)",
        _ => "AMD: named in VIVIVI_AMD_LEAVE_OUT",
    }
}

/// Says once, at the first pipeline the host makes (at the start), which
/// programs' pipelines this run leaves out and why.
fn say_left_out() {
    static SAID: std::sync::Once = std::sync::Once::new();
    SAID.call_once(|| {
        let mut out: Vec<String> = Vec::new();
        for h in leave_out() {
            out.push(format!("{h} (named in VIVIVI_LEAVE_OUT)"));
        }
        for h in amd_leave_out() {
            if !leave_out().contains(h) {
                out.push(format!("{h} ({})", amd_leave_out_why(h)));
            }
        }
        if amd_glass_skip_host() {
            out.push(format!(
                "{AMD_GLASS_PREPASS} (AMD RDNA 3/4 amdxc64 breakable-glass prepass crash workaround, VIVIVI_AMD_GLASS_PREPASS=1 keeps it)"
            ));
        }
        if out.is_empty() {
            tracing::info!("pipelines left out: none");
        } else {
            tracing::info!(
                count = out.len(),
                "pipelines left out (their draws and dispatches are skipped): {}",
                out.join("; ")
            );
        }
    });
}

fn left_out(shaders: &[Arc<Shader>]) -> Option<&'static str> {
    say_left_out();
    if !leave_out().is_empty() && shaders.iter().any(|s| leave_out().contains(&s.hash)) {
        return Some("named in VIVIVI_LEAVE_OUT");
    }
    if let Some(s) = shaders.iter().find(|s| amd_leave_out().iter().any(|h| s.hash.eq_ignore_ascii_case(h))) {
        return Some(amd_leave_out_why(&s.hash.to_ascii_lowercase()));
    }
    if amd_glass_left_out(shaders) {
        return Some("AMD amdxc64 breakable-glass prepass crash workaround (VIVIVI_AMD_GLASS_PREPASS=1 keeps it)");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_runs_only_on_native_amd() {
        assert!(fills_on(true, false));
        assert!(!fills_on(true, true));
        assert!(!fills_on(false, false));
    }

    #[test]
    fn fill_entries_are_created_from_their_entry_not_passed_over() {
        assert!(!passes_over_for_blob(true, true));
        assert!(passes_over_for_blob(true, false));
        assert!(!passes_over_for_blob(false, false));
        assert!(!passes_over_for_blob(false, true));
    }

    #[test]
    fn fill_counts_nearness_both_ways() {
        let mut drawn = vec![false; 60];
        drawn[10] = true;
        drawn[40] = true;
        let order = fill_order(&drawn);
        // 39 is 29 after 10 but 1 before 40: after 11 and 41 (1 after), ahead of 12 (2 after 10).
        assert_eq!(order[..4], [11, 41, 39, 12]);
    }

    #[test]
    fn fill_takes_the_ones_created_just_after_a_drawn_one_nearest_first() {
        let mut drawn = vec![false; 200];
        drawn[10] = true;
        drawn[100] = true;
        let order = fill_order(&drawn);
        // Nothing before the first drawn one; none past FILL_AFTER after one.
        assert_eq!(order.len(), 2 * FILL_AFTER);
        assert_eq!(order[..2], [11, 101]);
        assert!(order.iter().all(|&i| (11..=10 + FILL_AFTER).contains(&i) || (101..=100 + FILL_AFTER).contains(&i)));
        assert!(fill_order(&[false; 50]).is_empty());
    }

    #[test]
    fn parse_wait_budget_handles_opt_in_values() {
        assert_eq!(parse_wait_budget(None), None);
        assert_eq!(parse_wait_budget(Some("")), None);
        assert_eq!(parse_wait_budget(Some("0")), None);
        assert_eq!(parse_wait_budget(Some(" 0 ")), None);
        assert_eq!(parse_wait_budget(Some("-5")), None);
        assert_eq!(parse_wait_budget(Some("invalid")), None);
        assert_eq!(parse_wait_budget(Some("8")), Some(Duration::from_millis(8)));
        assert_eq!(parse_wait_budget(Some(" 12 ")), Some(Duration::from_millis(12)));
    }

    #[test]
    fn rx9000_by_device_id() {
        assert!(amd_rx9000(0x7550)); // RX 9070 XT, 9070 (Navi 48)
        assert!(amd_rx9000(0x7590)); // RX 9060 XT (Navi 44)
        assert!(!amd_rx9000(0x744c)); // RX 7900 XTX (Navi 31)
        assert!(!amd_rx9000(0x747e)); // RX 7800 XT (Navi 32)
        assert!(!amd_rx9000(0x73df)); // RX 6700 XT (Navi 22)
        assert!(!amd_rx9000(0x73bf)); // RX 6800 XT (Navi 21)
    }

    #[test]
    fn amd_leave_out_defaults_and_switch() {
        let rx9000 = |v: Option<&str>| amd_leave_out_list(v, true);
        let other = |v: Option<&str>| amd_leave_out_list(v, false);
        // Unset or default: the RX 9000 program on an RX 9000 card, none elsewhere.
        assert_eq!(rx9000(None), vec![AMD_MESH_RX9000]);
        assert_eq!(rx9000(Some("")), vec![AMD_MESH_RX9000]);
        assert_eq!(rx9000(Some("default")), vec![AMD_MESH_RX9000]);
        assert!(other(None).is_empty());
        assert!(other(Some("default")).is_empty());
        // off draws it.
        assert!(rx9000(Some("off")).is_empty());
        assert!(rx9000(Some(" 0 ")).is_empty());
        assert!(rx9000(Some("None")).is_empty());
        // on: the program on any AMD card (an RX 7000 tester).
        assert_eq!(other(Some("on")), vec![AMD_MESH_RX9000]);
        assert_eq!(other(Some("1")), vec![AMD_MESH_RX9000]);
        // The second program only when named, added to the default or alone.
        assert_eq!(rx9000(Some("default,4cc64e0e379e2541")), vec![AMD_MESH_RX9000, AMD_MESH_ASKED]);
        assert_eq!(other(Some("default,4CC64E0E379E2541")), vec![AMD_MESH_ASKED]);
        assert_eq!(rx9000(Some("4cc64e0e379e2541")), vec![AMD_MESH_ASKED]);
        assert_eq!(other(Some("on,4cc64e0e379e2541")), vec![AMD_MESH_RX9000, AMD_MESH_ASKED]);
        // Duplicates once; words and short hashes not understood are passed over.
        assert_eq!(rx9000(Some("default,on,06a8af4c912176a2,xyz,1234")), vec![AMD_MESH_RX9000]);
    }

    #[test]
    fn a_wait_is_said_only_when_long_and_in_play() {
        assert!(long_in_play(LONG_WAIT, false));
        assert!(long_in_play(Duration::from_secs(5), false));
        assert!(!long_in_play(LONG_WAIT - Duration::from_millis(1), false));
        assert!(!long_in_play(Duration::from_secs(5), true));
    }

    fn of(shaders: &[&Arc<Shader>]) -> Arc<Pending> {
        Arc::new(Pending::new(shaders.iter().map(|s| (*s).clone()).collect(), None))
    }

    fn shader_named(stage: &'static str, name: &str) -> Arc<Shader> {
        Arc::new(Shader {
            stage,
            hash: name.to_owned(),
            full_hash: [0u8; 32],
            container: Vec::new(),
            translated: OnceLock::new(),
            quad: OnceLock::new(),
        })
    }

    /// What worker `worker` takes, by its shaders' names.
    fn took(queue: &mut Queue, worker: usize) -> String {
        match queue.pop_work(worker, true, false) {
            Some(Work::Make(p, _)) => p.shaders.iter().map(|s| s.hash.as_str()).collect::<Vec<_>>().join("+"),
            _ => "none".into(),
        }
    }

    /// larpcity 1243a7b's test, on this queue's lanes.
    #[test]
    fn rest_lane_passes_over_a_shader_another_worker_compiles_first() {
        let [m1, m2, m3, m4] = ["m1", "m2", "m3", "m4"].map(|n| shader_named("mesh", n));
        let [pa, pb, pc, pd, pe, pf, pg] = ["pa", "pb", "pc", "pd", "pe", "pf", "pg"].map(|n| shader_named("pixel", n));
        for apart in [false, true] {
            let mut queue = Queue::new();
            queue.apart = Some(apart);
            let [a1, a2, b1, c1] = [of(&[&m1, &pa]), of(&[&m1, &pb]), of(&[&m2, &pc]), of(&[&m3, &pd])];
            for p in [&a1, &a2, &b1, &c1] {
                queue.push(p, QUEUED, false);
            }
            assert_eq!(took(&mut queue, 0), "m1+pa");
            if !apart {
                // In order: a duplicate start, counted.
                let before = DUPLICATE_STARTS[0].load(Ordering::Relaxed);
                assert_eq!(took(&mut queue, 1), "m1+pb");
                assert!(DUPLICATE_STARTS[0].load(Ordering::Relaxed) > before);
                continue;
            }
            // m1 is being compiled by worker 0: a2 waits, not compiled twice.
            assert_eq!(took(&mut queue, 1), "m2+pc");
            // One asked for by a draw goes first all the same.
            let asked = of(&[&m1, &pe]);
            queue.push(&asked, REQUESTED, false);
            assert_eq!(took(&mut queue, 2), "m1+pe");
            // Worker 0 made a1: m1 is compiled, a2 is next again, in order.
            assert_eq!(took(&mut queue, 0), "m1+pb");
            assert_eq!(took(&mut queue, 1), "m3+pd");
            // With none to pass to, the front one is made anyway.
            let [e1, e2] = [of(&[&m4, &pf]), of(&[&m4, &pg])];
            queue.push(&e1, QUEUED, false);
            queue.push(&e2, QUEUED, false);
            assert_eq!(took(&mut queue, 0), "m4+pf");
            assert_eq!(took(&mut queue, 1), "m4+pg");
            assert_eq!(took(&mut queue, 2), "none");
            // A quad mask variant shares its base's mesh program, not its pixel one.
            let quad = Pending::quad_of(&a1);
            let [base, variant] = [a1.stage_keys().collect::<Vec<_>>(), quad.stage_keys().collect::<Vec<_>>()];
            assert_eq!(base[0], variant[0]);
            assert_ne!(base[1], variant[1]);
        }
    }

    fn pending(stage: &'static str, name: &str) -> Arc<Pending> {
        let shader = Arc::new(Shader {
            stage,
            hash: name.to_owned(),
            full_hash: [0u8; 32],
            container: Vec::new(),
            translated: OnceLock::new(),
            quad: OnceLock::new(),
        });
        Arc::new(Pending::new(vec![shader], None))
    }

    fn drained(queue: &mut Queue, rest: bool) -> Vec<(String, bool)> {
        std::iter::from_fn(|| queue.pop(rest)).map(|(p, of_rest)| (p.shaders[0].hash.clone(), of_rest)).collect()
    }

    fn named(list: &[(&str, bool)]) -> Vec<(String, bool)> {
        list.iter().map(|&(name, of_rest)| (name.to_owned(), of_rest)).collect()
    }

    #[test]
    fn hold_end_rules() {
        assert!(parse_hold_end(None));
        assert!(parse_hold_end(Some("quiet")));
        assert!(!parse_hold_end(Some(" EMPTY3 ")));
        assert!(!parse_hold_end(Some("old")));
        let ms = Duration::from_millis;
        // Quiet: at least 4.5 s held and 0.5 s without a creation; empty 3 s also ends it.
        assert!(hold_may_end(true, ms(0), ms(4500), ms(500)));
        assert!(!hold_may_end(true, ms(0), ms(4499), ms(5000)));
        assert!(!hold_may_end(true, ms(2999), ms(9000), ms(100)));
        assert!(hold_may_end(true, ms(3000), ms(9000), ms(100)));
        // The earlier rule: the queue empty for 3 s, whatever else.
        assert!(!hold_may_end(false, ms(2999), ms(60_000), ms(60_000)));
        assert!(hold_may_end(false, ms(3000), ms(0), ms(0)));
    }

    #[test]
    fn hold_switch_parses() {
        assert!(!parse_hold_drawn(None));
        assert!(!parse_hold_drawn(Some("all")));
        assert!(!parse_hold_drawn(Some("")));
        assert!(!parse_hold_drawn(Some("1")));
        assert!(parse_hold_drawn(Some("drawn")));
        assert!(parse_hold_drawn(Some(" Drawn ")));
    }

    #[test]
    fn background_workers_parse_within_1_to_32() {
        assert_eq!(parse_background_workers(None), BACKGROUND_WORKERS);
        assert_eq!(parse_background_workers(Some("x")), BACKGROUND_WORKERS);
        assert_eq!(parse_background_workers(Some(" 4 ")), 4);
        assert_eq!(parse_background_workers(Some("0")), 1);
        assert_eq!(parse_background_workers(Some("99")), 32);
    }

    #[test]
    fn workers_take_their_roles_only_after_a_drawn_hold() {
        // During any hold, and with an `all` hold, every worker makes anything.
        for i in 0..12 {
            assert_eq!(role(i, 12, 2, false), Role::Any);
        }
        // After a `drawn` hold: one for what the title waits for, two for
        // the rest as well, the others end.
        assert_eq!(role(0, 12, 2, true), Role::Foreground);
        assert_eq!(role(1, 12, 2, true), Role::Any);
        assert_eq!(role(2, 12, 2, true), Role::Any);
        assert_eq!(role(3, 12, 2, true), Role::Leave);
        assert_eq!(role(11, 12, 2, true), Role::Leave);
        // A single worker makes anything; more asked than there are, all stay.
        assert_eq!(role(0, 1, 2, true), Role::Any);
        assert_eq!(role(1, 2, 5, true), Role::Any);
    }

    #[test]
    fn the_later_lane_comes_last_and_only_to_the_first_workers() {
        let mut queue = Queue::new();
        let [r, l, gone] = [pending("vertex", "r"), pending("vertex", "l"), pending("vertex", "gone")];
        queue.push(&r, QUEUED, false);
        for p in [&gone, &l] {
            p.queue_state.store(QUEUED, Ordering::Relaxed);
            queue.later.push_back(p.clone());
        }
        // Claimed by a title thread meanwhile: passed over.
        gone.queue_state.store(MAKING, Ordering::Relaxed);
        let name = |w: Option<Work>| match w {
            Some(Work::Make(p, tier)) => format!("make {} {tier:?}", p.shaders[0].hash),
            Some(Work::Translate(s, _)) => format!("translate {}", s.hash),
            None => "none".to_owned(),
        };
        assert_eq!(name(queue.pop_work(0, true, true)), "make r Rest");
        assert_eq!(name(queue.pop_work(0, true, false)), "none");
        assert_eq!(name(queue.pop_work(0, true, true)), "make l Later");
        assert_eq!(name(queue.pop_work(0, true, true)), "none");
        assert_eq!(parse_later_threads(None), 1);
        assert_eq!(parse_later_threads(Some("0")), 1);
        assert_eq!(parse_later_threads(Some(" 6 ")), 6);
    }

    #[test]
    fn translation_threads_take_the_processors_left() {
        // 12 logical, 8 workers: 3 beside them and the title's one.
        assert_eq!(parse_translators(None, 12, 8), 3);
        assert_eq!(parse_translators(None, 8, 8), 0);
        assert_eq!(parse_translators(Some(" 0 "), 32, 8), 0);
        assert_eq!(parse_translators(Some("5"), 12, 8), 5);
        assert_eq!(parse_translators(Some("99"), 12, 8), 24);
        assert_eq!(parse_translators(Some("x"), 32, 8), 23);
    }

    #[test]
    fn translations_come_after_the_asked_and_the_first_lane_before_the_rest() {
        let mut queue = Queue::new();
        let [r, f, a] = [pending("vertex", "r"), pending("vertex", "f"), pending("vertex", "a")];
        queue.push(&r, QUEUED, false);
        queue.push(&f, QUEUED, true);
        queue.translate.push_back((pending("pixel", "t").shaders[0].clone(), true));
        queue.push(&a, REQUESTED, false);
        let name = |w: Option<Work>| match w {
            Some(Work::Make(p, tier)) => format!("make {} {tier:?}", p.shaders[0].hash),
            Some(Work::Translate(s, quad)) => format!("translate {} {quad}", s.hash),
            None => "none".to_owned(),
        };
        assert_eq!(name(queue.pop_work(0, true, false)), "make a Normal");
        assert_eq!(name(queue.pop_work(0, true, false)), "make f Normal");
        // A worker for the foreground takes no translation.
        assert_eq!(name(queue.pop_work(0, false, false)), "none");
        assert_eq!(name(queue.pop_work(0, true, false)), "translate t true");
        assert_eq!(name(queue.pop_work(0, true, false)), "make r Rest");
        assert_eq!(name(queue.pop_work(0, true, false)), "none");
    }

    #[test]
    fn queue_makes_asked_then_first_lane_then_the_rest() {
        let mut queue = Queue::new();
        let [r1, f1, r2, f2] =
            [pending("vertex", "r1"), pending("compute", "f1"), pending("vertex", "r2"), pending("vertex", "f2")];
        assert_eq!(queue.push(&r1, QUEUED, false), Some(true));
        assert_eq!(queue.push(&f1, QUEUED, true), Some(true));
        assert_eq!(queue.push(&r2, QUEUED, false), Some(true));
        assert_eq!(queue.push(&f2, QUEUED, true), Some(true));
        assert!(f1.first.load(Ordering::Relaxed) && f2.first.load(Ordering::Relaxed));
        assert!(!r1.first.load(Ordering::Relaxed) && !r2.first.load(Ordering::Relaxed));
        // Queued again changes nothing; asked for, it goes ahead of all.
        assert_eq!(queue.push(&r1, QUEUED, false), None);
        assert_eq!(queue.push(&r2, REQUESTED, false), Some(false));
        // A worker for the foreground takes no part of the rest.
        assert_eq!(drained(&mut queue, false), named(&[("r2", false), ("f1", false), ("f2", false)]));
        assert_eq!(drained(&mut queue, true), named(&[("r1", true)]));
        assert_eq!(r1.queue_state.load(Ordering::Relaxed), MAKING);
    }

    #[test]
    fn queue_without_a_first_lane_keeps_the_order_queued() {
        let mut queue = Queue::new();
        let [a, b, c] = [pending("vertex", "a"), pending("compute", "b"), pending("vertex", "c")];
        for p in [&a, &b, &c] {
            assert_eq!(queue.push(p, QUEUED, false), Some(true));
        }
        assert_eq!(queue.push(&c, REQUESTED, false), Some(false));
        // A title thread claimed `a` meanwhile: passed over.
        a.queue_state.store(MAKING, Ordering::Relaxed);
        assert_eq!(drained(&mut queue, true), named(&[("c", false), ("b", true)]));
    }
}
