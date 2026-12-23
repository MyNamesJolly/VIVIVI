//! The order of the title's render-side water disturbers against their
//! per-frame rotation, build 1.0.2.1 only: `VIVIVI_WATER_DISTURBER_ORDER`
//! (on by default, `=0` kill-switch, `=probe` to measure without modifying).
//!
//! Orders the render-side water pass (`0xA8DE37` inside `0xA8DDE0`) against
//! the per-frame manager A/B rotation (`0x395990`, managers `0xA4DC080` and
//! `0xA6FC7E0`) and holds unlocked count reads (`0x62B420`) to the locked read
//! within the same water pass so pool/fountain foam and ripples stay steady.

use std::cell::Cell;
use std::marker::PhantomData;
use std::ops::DerefMut;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed, Release};
use std::sync::atomic::{AtomicU8, AtomicU32, AtomicU64, AtomicUsize};
use std::sync::{Mutex, MutexGuard, TryLockError};

const RETAIL_BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";
const SWITCH: &str = "VIVIVI_WATER_DISTURBER_ORDER";
const WORDS: [&str; 9] = ["1", "on", "true", "yes", "0", "off", "false", "no", "probe"];

const MANAGERS: [usize; 2] = [0xa4dc080, 0xa6fc7e0];
const LOCK: usize = 0x40;
const SELECTOR: usize = 0x9d310;
const BANKS: [usize; 2] = [0x2d2f0, 0x65300];
const RECORD: usize = 0xb0;
const SET_CAP: usize = 128;
const GUEST_ID: usize = 0x1454;
const STALL_SWAPS: u64 = 2;
const LOG_EVERY_SWAPS: u64 = 150;

const _: () = {
    let mut i = 0;
    while i < MANAGERS.len() {
        assert!((MANAGERS[i] + LOCK).is_multiple_of(8));
        assert!((MANAGERS[i] + SELECTOR).is_multiple_of(4));
        assert!((MANAGERS[i] + BANKS[0] + 4).is_multiple_of(4));
        assert!((MANAGERS[i] + BANKS[1] + 4).is_multiple_of(4));
        i += 1;
    }
    assert!(GUEST_ID.is_multiple_of(4));
};

const PASS_FN: usize = 0x2623bd0;
const SUBMIT_FN: usize = 0x8e0b50;
const APPEND_FN: usize = 0xed0890;
const ROTATE_FN: usize = 0x395990;
const SWAP_FN: usize = 0x8de430;
const LOCK_FN: usize = 0x4b40;
const UNLOCK_FN: usize = 0x4d9dab0;
const WATER_PASS_OUTER_FN: usize = 0xa8dde0;
const WATER_PASS_DISPLACED: [u8; 5] = [0x53, 0x48, 0x83, 0xec, 0x20];
const COUNT_FN: usize = 0x62b420;
const COUNT_PROLOGUE: [u8; 9] = [0x56, 0x53, 0x48, 0x83, 0xec, 0x28, 0x48, 0x89, 0xce];

#[derive(Clone, Copy, Debug)]
struct Site {
    at: usize,
    bytes: [u8; 5],
    to: usize,
}

impl Site {
    const fn decoded(&self) -> usize {
        let b = self.bytes;
        let rel = i32::from_le_bytes([b[1], b[2], b[3], b[4]]);
        (self.at as i64 + 5 + rel as i64) as usize
    }
}

const fn call(at: usize, bytes: [u8; 5], to: usize) -> Site {
    Site { at, bytes, to }
}

const PASS_SITE: Site = call(0xa8de37, [0xe8, 0x94, 0x5d, 0xb9, 0x01], PASS_FN);
const SUBMIT_SITES: [Site; 3] = [
    call(0xaa453b, [0xe8, 0x10, 0xc6, 0xe3, 0xff], SUBMIT_FN),
    call(0xaa49ed, [0xe8, 0x5e, 0xc1, 0xe3, 0xff], SUBMIT_FN),
    call(0xaa4b0a, [0xe8, 0x41, 0xc0, 0xe3, 0xff], SUBMIT_FN),
];
const SWAP_SITE: Site = call(0x8de424, [0xe8, 0x07, 0x00, 0x00, 0x00], SWAP_FN);
const ROUTE_TAIL: Site = call(0xed06aa, [0xe9, 0xe1, 0x01, 0x00, 0x00], APPEND_FN);
const ROTATE_TAIL: Site = call(0x395984, [0xe9, 0x07, 0x00, 0x00, 0x00], ROTATE_FN);
const COUNT_LOCKED_SITE: Site = call(0x62aef0, [0xe8, 0x2b, 0x05, 0x00, 0x00], COUNT_FN);
const COUNT_UNLOCKED_SITES: [Site; 7] = [
    call(0x62ad32, [0xe8, 0xe9, 0x06, 0x00, 0x00], COUNT_FN),
    call(0x88cf4a, [0xe8, 0xd1, 0xe4, 0xd9, 0xff], COUNT_FN),
    call(0x1534db0, [0xe8, 0x6b, 0x66, 0x0f, 0xff], COUNT_FN),
    call(0xaa3aaa, [0xe8, 0x71, 0x79, 0xb8, 0xff], COUNT_FN),
    call(0x1fe3b4e, [0xe8, 0xcd, 0x78, 0x64, 0xfe], COUNT_FN),
    call(0xd30f0e, [0xe8, 0x0d, 0xa5, 0x8f, 0xff], COUNT_FN),
    call(0xd30fcf, [0xe8, 0x4c, 0xa4, 0x8f, 0xff], COUNT_FN),
];

fn sites() -> impl Iterator<Item = Site> {
    [PASS_SITE, SWAP_SITE, ROUTE_TAIL, ROTATE_TAIL, COUNT_LOCKED_SITE]
        .into_iter()
        .chain(SUBMIT_SITES)
        .chain(COUNT_UNLOCKED_SITES)
}

const LOCK_TLS_LOAD_AT: usize = 0x4b52;
const LOCK_TLS_LOAD_RAW: [u8; 9] = [0x65, 0x48, 0x8b, 0x04, 0x25, 0x58, 0x00, 0x00, 0x00];
const LOCK_TLS_LOAD_NOP4: [u8; 4] = [0x0f, 0x1f, 0x40, 0x00];

fn tls_load_matches(got: &[u8], redirected: bool) -> bool {
    if redirected {
        got.len() == LOCK_TLS_LOAD_RAW.len() && got[0] == 0xe8 && got[5..9] == LOCK_TLS_LOAD_NOP4
    } else {
        got == LOCK_TLS_LOAD_RAW
    }
}

const VERIFY: [(usize, &[u8], &str); 16] = [
    (0x395980, &[0x48, 0x8b, 0x49, 0x38], "the rotation thunk's manager A"),
    (
        ROTATE_FN,
        &[0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x48, 0x89, 0xce, 0x48, 0x83, 0xc1, 0x40],
        "the rotation's lock of A",
    ),
    (0x3959b2, &[0x48, 0x8d, 0xbe, 0x60, 0x07, 0x22, 0x00], "the rotation's B = A + 0x220760"),
    (0x3959e0, &[0x8b, 0x81, 0x10, 0xd3, 0x09, 0x00], "the selector flip"),
    (0x395a15, &[0x48, 0x69, 0xc0, 0x10, 0x80, 0x03, 0x00], "the bank stride"),
    (
        0x395a1c,
        &[0x48, 0xc7, 0x84, 0x06, 0xf0, 0xd2, 0x02, 0x00, 0x00, 0x04, 0x00, 0x00],
        "the new write bank's reset",
    ),
    (
        0x395a30,
        &[0x89, 0xc8, 0xc1, 0xe9, 0x1f, 0x01, 0xc1, 0x83, 0xe1, 0xfe, 0x29, 0xc8, 0xc3],
        "the bank of a selector",
    ),
    (0xed08fb, &[0x48, 0x8d, 0x71, 0x40], "the append's lock at +0x40"),
    (0xed0921, &[0x42, 0x8b, 0x84, 0x37, 0xf4, 0xd2, 0x02, 0x00], "the append's count at +4"),
    (
        0xed0a40,
        &[0x8b, 0x48, 0x04, 0x8d, 0x51, 0x01, 0x48, 0x69, 0xc9, 0xe0, 0x00, 0x00, 0x00, 0x89, 0x50, 0x04],
        "the append's count increment",
    ),
    (LOCK_FN, &[0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53], "the lock routine"),
    (
        0x4b5b,
        &[0x48, 0x89, 0xce, 0x48, 0x8b, 0x00, 0x8b, 0xb8, 0x54, 0x14, 0x00, 0x00],
        "the lock's owner id at TLS +0x1454",
    ),
    (
        0x4b70,
        &[0x48, 0x89, 0xd8, 0x48, 0xc1, 0xe8, 0x20, 0x39, 0xc7],
        "the lock owner in the high half",
    ),
    (UNLOCK_FN, &[0x48, 0x8b, 0x01, 0xff, 0x49, 0x10, 0x75, 0x2a], "the unlock routine"),
    (COUNT_FN, &COUNT_PROLOGUE, "the count routine"),
    (WATER_PASS_OUTER_FN, &WATER_PASS_DISPLACED, "the water pass's caller"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Mode {
    Off = 0,
    On = 1,
    Probe = 2,
}

fn mode_of(word: Option<&str>) -> Mode {
    let Some(word) = word.map(str::trim) else {
        return Mode::On;
    };
    if word.eq_ignore_ascii_case("probe") {
        Mode::Probe
    } else if ["0", "off", "false", "no"].iter().any(|off| word.eq_ignore_ascii_case(off)) {
        Mode::Off
    } else {
        Mode::On
    }
}

fn asked_mode() -> Mode {
    let Some(value) = std::env::var_os(SWITCH) else {
        return Mode::On;
    };
    let word = value.to_str().map(str::trim);
    if !word.is_some_and(|w| w.is_empty() || WORDS.iter().any(|valid| w.eq_ignore_ascii_case(valid))) {
        tracing::warn!("water order: unrecognized value for {SWITCH}; defaulting to on");
    }
    mode_of(word)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    Now,
    Defer,
    Native(Why),
    Stalled { flush_waiting: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Why {
    Unsynced,
    Overflow,
    Extra,
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rotated {
    Idle,
    Replay,
    ReplayStale,
    FlushForeign,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OverflowWrite {
    generation: u64,
    flush_waiting: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Waiting {
    pass: u64,
    began: u64,
}

#[derive(Debug)]
struct Ledger {
    rotations: u64,
    rotated_at: u64,
    owner: u64,
    waiting: Option<Waiting>,
    selectors: [u32; 2],
}

impl Ledger {
    const fn new() -> Self {
        Self { rotations: 0, rotated_at: 0, owner: 0, waiting: None, selectors: [0; 2] }
    }

    fn overflow_write(&mut self, pass: u64, swaps: u64) -> OverflowWrite {
        if self.rotations == 0 {
            return OverflowWrite { generation: 0, flush_waiting: false };
        }
        if swaps >= self.rotated_at.saturating_add(STALL_SWAPS) {
            self.owner = 0;
            return OverflowWrite {
                generation: self.rotations,
                flush_waiting: self.waiting.take().is_some(),
            };
        }
        if self.owner == 0 {
            self.owner = pass;
        }
        OverflowWrite { generation: self.rotations, flush_waiting: false }
    }

    fn pass_end(&mut self, pass: u64, began: u64, swaps: u64, overflow_gen: Option<u64>) -> End {
        if self.rotations == 0 {
            return End::Native(Why::Unsynced);
        }
        if swaps >= self.rotated_at.saturating_add(STALL_SWAPS) {
            self.owner = 0;
            return End::Stalled { flush_waiting: self.waiting.take().is_some() };
        }
        if let Some(written) = overflow_gen {
            if written == self.rotations && self.owner == 0 {
                self.owner = pass;
            }
            return End::Native(Why::Overflow);
        }
        let early = self.rotated_at < began;
        if !early && (self.owner == 0 || self.owner == pass) {
            self.owner = pass;
            return End::Now;
        }
        if self.waiting.is_none() {
            self.waiting = Some(Waiting { pass, began });
            return End::Defer;
        }
        End::Native(Why::Extra)
    }

    fn rotated(&mut self, swaps: u64, selectors: [u32; 2]) -> Rotated {
        let first = self.rotations == 0;
        let flipped = selectors[0] == self.selectors[0] ^ 1 && selectors[1] == self.selectors[1] ^ 1;
        self.rotations = self.rotations.saturating_add(1);
        self.rotated_at = swaps;
        self.selectors = selectors;
        self.owner = 0;
        let Some(waiting) = self.waiting.take() else {
            return Rotated::Idle;
        };
        if !first && !flipped {
            return Rotated::FlushForeign;
        }
        self.owner = waiting.pass;
        if swaps > waiting.began.saturating_add(1) { Rotated::ReplayStale } else { Rotated::Replay }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ProbeOpen {
    generation: u64,
    early: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ProbeLedger {
    rotations: u64,
    rotated_at: u64,
    passes_here: u64,
    passes: u64,
    records: u64,
    late: u64,
    early: u64,
    split: u64,
    closed: u64,
    anomalous: u64,
}

impl ProbeLedger {
    const fn new() -> Self {
        Self {
            rotations: 0,
            rotated_at: 0,
            passes_here: 0,
            passes: 0,
            records: 0,
            late: 0,
            early: 0,
            split: 0,
            closed: 0,
            anomalous: 0,
        }
    }

    fn pass_begin(&mut self, began: u64) -> ProbeOpen {
        if self.rotations == 0 {
            return ProbeOpen::default();
        }
        self.passes_here = self.passes_here.saturating_add(1);
        ProbeOpen { generation: self.rotations, early: self.rotated_at < began }
    }

    fn pass_end(&mut self, opened: ProbeOpen, records: u64) {
        self.passes = self.passes.saturating_add(1);
        self.records = self.records.saturating_add(records);
        if opened.generation == 0 {
            return;
        }
        if opened.generation != self.rotations {
            self.split = self.split.saturating_add(1);
        } else if opened.early {
            self.early = self.early.saturating_add(1);
        } else {
            self.late = self.late.saturating_add(1);
        }
    }

    fn rotated(&mut self, swaps: u64) {
        if self.rotations != 0 && swaps == self.rotated_at.saturating_add(1) {
            self.closed = self.closed.saturating_add(1);
            if self.passes_here != 1 {
                self.anomalous = self.anomalous.saturating_add(1);
            }
        }
        self.rotations = self.rotations.saturating_add(1);
        self.rotated_at = swaps;
        self.passes_here = 0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Manager {
    A = 0,
    B = 1,
}

impl Manager {
    const BOTH: [Manager; 2] = [Manager::A, Manager::B];

    fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ReaderCache {
    active: bool,
    staged: [Option<i32>; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Read {
    value: i32,
    hit: bool,
    tear: bool,
}

impl ReaderCache {
    const IDLE: Self = Self { active: false, staged: [None; 2] };
    const ENTERED: Self = Self { active: true, staged: [None; 2] };

    fn record(&mut self, manager: Manager, count: i32) {
        if self.active {
            self.staged[manager.index()] = Some(count);
        }
    }

    fn resolve(&self, manager: Manager, live: i32, substitute: bool) -> Read {
        match self.staged[manager.index()] {
            Some(staged) if self.active => Read {
                value: if substitute { staged } else { live },
                hit: true,
                tear: live != staged,
            },
            _ => Read { value: live, hit: false, tear: false },
        }
    }
}

#[derive(Clone, Copy, Debug)]
#[repr(usize)]
enum Count {
    Sets,
    Records,
    Rejected,
    Now,
    Deferred,
    Replayed,
    Recovered,
    Unsynced,
    Stalled,
    Overflow,
    Extra,
    AfterOff,
    Stale,
    Foreign,
    Dropped,
    ReaderHits,
    ReaderTears,
    ProbeSkipped,
    Len,
}

#[repr(align(64))]
struct Slot(AtomicU64);

static COUNTS: [Slot; Count::Len as usize] = [const { Slot(AtomicU64::new(0)) }; Count::Len as usize];

fn bump(c: Count) {
    bump_by(c, 1);
}

fn bump_by(c: Count, n: u64) {
    COUNTS[c as usize].0.fetch_add(n, Relaxed);
}

fn counted(c: Count) -> u64 {
    COUNTS[c as usize].0.load(Relaxed)
}

static BASE: AtomicUsize = AtomicUsize::new(0);
static MODE: AtomicU8 = AtomicU8::new(Mode::Off as u8);
static WATER_PASS_ORIG: AtomicUsize = AtomicUsize::new(0);
static PASSES: AtomicU64 = AtomicU64::new(0);
static SWAPS: AtomicU64 = AtomicU64::new(0);
static PROBE: Mutex<ProbeLedger> = Mutex::new(ProbeLedger::new());

#[derive(Clone, Copy)]
#[repr(C, align(16))]
struct Record([u8; RECORD]);

struct Entry {
    manager: Manager,
    record: Record,
}

const _: () = assert!(std::mem::align_of::<Record>() == 16);
const _: () = assert!(std::mem::offset_of!(Entry, record).is_multiple_of(16));

struct Set {
    pass: u64,
    began: u64,
    overflow: bool,
    written_gen: Option<u64>,
    entries: Vec<Entry>,
}

impl Set {
    fn new() -> Box<Self> {
        Box::new(Self {
            pass: 0,
            began: 0,
            overflow: false,
            written_gen: None,
            entries: Vec::with_capacity(SET_CAP),
        })
    }

    fn reset(&mut self, pass: u64, began: u64) {
        self.pass = pass;
        self.began = began;
        self.overflow = false;
        self.written_gen = None;
        self.entries.clear();
    }
}

thread_local! {
    static STAGE: Cell<Option<Box<Set>>> = const { Cell::new(None) };
    static OPEN: Cell<bool> = const { Cell::new(false) };
    static INPUT: Cell<usize> = const { Cell::new(0) };
    static PROBE_RECORDS: Cell<u64> = const { Cell::new(0) };
    static READER_CACHE: Cell<ReaderCache> = const { Cell::new(ReaderCache::IDLE) };
}

struct State {
    ledger: Ledger,
    spare: Option<Box<Set>>,
}

trait HasWaiting {
    fn has_waiting(&self) -> bool;
}

impl HasWaiting for State {
    fn has_waiting(&self) -> bool {
        self.ledger.waiting.is_some()
    }
}

const BIT_ACTIVE: u8 = 1 << 0;
const BIT_WAITING: u8 = 1 << 1;
const BIT_DROP_COUNTED: u8 = 1 << 2;

trait GateStatus {
    fn load_acq(&self) -> u8;
    fn fetch_update_acqrel(&self, f: impl FnMut(u8) -> Option<u8>) -> Result<u8, u8>;
}

impl GateStatus for AtomicU8 {
    fn load_acq(&self) -> u8 {
        self.load(Acquire)
    }

    fn fetch_update_acqrel(&self, f: impl FnMut(u8) -> Option<u8>) -> Result<u8, u8> {
        self.fetch_update(AcqRel, Acquire, f)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LockFail {
    WouldBlock,
    Poisoned,
}

trait GateMutex<T> {
    type Guard<'a>: DerefMut<Target = T>
    where
        Self: 'a,
        T: 'a;

    fn try_acquire(&self) -> Result<Self::Guard<'_>, LockFail>;
}

impl<T> GateMutex<T> for Mutex<T> {
    type Guard<'a>
        = MutexGuard<'a, T>
    where
        T: 'a;

    fn try_acquire(&self) -> Result<Self::Guard<'_>, LockFail> {
        self.try_lock().map_err(|e| match e {
            TryLockError::WouldBlock => LockFail::WouldBlock,
            TryLockError::Poisoned(_) => LockFail::Poisoned,
        })
    }
}

trait GateSink {
    fn on_latch_off(&self, why: &str);
    fn on_dropped(&self);
}

struct ProdSink;

impl GateSink for ProdSink {
    fn on_latch_off(&self, why: &str) {
        tracing::warn!(
            "water order: {why}; off for the rest of this run, every water disturber takes the title's own path"
        );
    }

    fn on_dropped(&self) {
        bump(Count::Dropped);
        tracing::warn!("water order: one held set of water disturbers was dropped when the switch went off");
    }
}

struct SharedGate<T: HasWaiting, W: GateStatus, M: GateMutex<T>, S: GateSink> {
    state: M,
    status: W,
    sink: S,
    _marker: PhantomData<fn() -> T>,
}

impl SharedGate<State, AtomicU8, Mutex<State>, ProdSink> {
    const fn new_prod() -> Self {
        Self {
            state: Mutex::new(State { ledger: Ledger::new(), spare: None }),
            status: AtomicU8::new(0),
            sink: ProdSink,
            _marker: PhantomData,
        }
    }

    fn try_return_spare(&self, spare: Box<Set>) {
        if let Ok(mut guard) = self.state.try_acquire()
            && guard.spare.is_none()
        {
            guard.spare = Some(spare);
        }
    }
}

impl<T: HasWaiting, W: GateStatus, M: GateMutex<T>, S: GateSink> SharedGate<T, W, M, S> {
    fn is_active(&self) -> bool {
        (self.status.load_acq() & BIT_ACTIVE) != 0
    }

    fn activate(&self) {
        let _ = self.status.fetch_update_acqrel(|cur| Some(cur | BIT_ACTIVE));
    }

    fn enter(&self, owns_locks: bool) -> Option<SharedGuard<'_, T, W, M, S>> {
        if !owns_locks {
            self.latch_off("the title's manager locks are not held as verified");
            return None;
        }
        match self.state.try_acquire() {
            Ok(guard) => Some(SharedGuard { gate: self, guard, _not_send: PhantomData }),
            Err(LockFail::WouldBlock) => {
                self.latch_off("its shared state was entered twice");
                None
            }
            Err(LockFail::Poisoned) => {
                self.latch_off("its shared state was poisoned by a panicked hook");
                None
            }
        }
    }

    fn latch_off(&self, why: &str) {
        let mut latched_now = false;
        let mut counted_now = false;
        let _ = self.status.fetch_update_acqrel(|cur| {
            latched_now = (cur & BIT_ACTIVE) != 0;
            let mut next = cur & !BIT_ACTIVE;
            counted_now = (next & BIT_WAITING) != 0 && (next & BIT_DROP_COUNTED) == 0;
            if counted_now {
                next |= BIT_DROP_COUNTED;
            }
            Some(next)
        });
        if latched_now {
            self.sink.on_latch_off(why);
        }
        if counted_now {
            self.sink.on_dropped();
        }
    }
}

struct SharedGuard<'a, T: HasWaiting, W: GateStatus, M: GateMutex<T>, S: GateSink> {
    gate: &'a SharedGate<T, W, M, S>,
    guard: M::Guard<'a>,
    _not_send: PhantomData<*const ()>,
}

impl<T: HasWaiting, W: GateStatus, M: GateMutex<T>, S: GateSink> SharedGuard<'_, T, W, M, S> {
    fn state(&mut self) -> &mut T {
        &mut self.guard
    }
}

impl<T: HasWaiting, W: GateStatus, M: GateMutex<T>, S: GateSink> Drop for SharedGuard<'_, T, W, M, S> {
    fn drop(&mut self) {
        let waiting = self.guard.has_waiting();
        let mut counted_now = false;
        let _ = self.gate.status.fetch_update_acqrel(|cur| {
            let mut next = if waiting { cur | BIT_WAITING } else { cur & !BIT_WAITING };
            counted_now = waiting && (next & BIT_ACTIVE) == 0 && (next & BIT_DROP_COUNTED) == 0;
            if counted_now {
                next |= BIT_DROP_COUNTED;
            }
            Some(next)
        });
        if counted_now {
            self.gate.sink.on_dropped();
        }
    }
}

static SHARED: SharedGate<State, AtomicU8, Mutex<State>, ProdSink> = SharedGate::new_prod();
type Shared = SharedGuard<'static, State, AtomicU8, Mutex<State>, ProdSink>;

fn enter_shared(id: u32) -> Option<Shared> {
    SHARED.enter(owns(Manager::A, id) && owns(Manager::B, id))
}

fn latch_off(why: &str) {
    SHARED.latch_off(why);
}

fn guarded<R>(f: impl FnOnce() -> R) -> Option<R> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => Some(r),
        Err(_) => {
            latch_off("a hook panicked");
            None
        }
    }
}

type Title1 = unsafe extern "system" fn(usize) -> usize;
type Title2 = unsafe extern "system" fn(usize, usize) -> usize;
type Title4 = unsafe extern "system" fn(usize, usize, usize, usize) -> usize;
type CountFn = unsafe extern "system" fn(usize) -> i32;

fn base() -> usize {
    BASE.load(Acquire)
}

fn manager(m: Manager) -> usize {
    base() + MANAGERS[m.index()]
}

fn manager_at(addr: usize) -> Option<Manager> {
    Manager::BOTH.into_iter().find(|&m| manager(m) == addr)
}

fn lock_of(m: Manager) -> usize {
    manager(m) + LOCK
}

fn call4(rva: usize, a: usize, b: usize, c: usize, d: usize) -> usize {
    unsafe { std::mem::transmute::<usize, Title4>(base() + rva)(a, b, c, d) }
}

fn call1(rva: usize, a: usize) -> usize {
    unsafe { std::mem::transmute::<usize, Title1>(base() + rva)(a) }
}

fn append(m: usize, record: usize) -> usize {
    unsafe { std::mem::transmute::<usize, Title2>(base() + APPEND_FN)(m, record) }
}

fn count_of(m: usize) -> i32 {
    unsafe { std::mem::transmute::<usize, CountFn>(base() + COUNT_FN)(m) }
}

fn load_u32(addr: usize) -> u32 {
    unsafe { AtomicU32::from_ptr(addr as *mut u32) }.load(Relaxed)
}

fn load_u64(addr: usize) -> u64 {
    unsafe { AtomicU64::from_ptr(addr as *mut u64) }.load(Relaxed)
}

fn selector(m: Manager) -> u32 {
    load_u32(manager(m) + SELECTOR)
}

fn write_count(m: Manager) -> u32 {
    load_u32(manager(m) + BANKS[(selector(m) & 1) as usize] + 4)
}

#[cfg(target_arch = "x86_64")]
fn title_tls_block() -> Option<usize> {
    let idx = vivivi_loader::title_tls_index()? as usize;
    let table: *const usize;
    // SAFETY: Windows x86_64 TEB stores the TLS pointer array at `gs:[0x58]`.
    unsafe {
        core::arch::asm!("mov {}, gs:[0x58]", out(reg) table, options(nostack, readonly, preserves_flags));
        if table.is_null() {
            return None;
        }
        let block = table.add(idx).read();
        (block != 0).then_some(block)
    }
}

#[cfg(not(target_arch = "x86_64"))]
fn title_tls_block() -> Option<usize> {
    None
}

fn guest_id() -> u32 {
    title_tls_block().map_or(0, |block| load_u32(block + GUEST_ID))
}

fn owns(m: Manager, id: u32) -> bool {
    id != 0 && id != u32::MAX && (load_u64(lock_of(m)) >> 32) as u32 == id
}

struct TitleLocks(());

impl TitleLocks {
    fn take() -> Self {
        call1(LOCK_FN, lock_of(Manager::A));
        call1(LOCK_FN, lock_of(Manager::B));
        Self(())
    }
}

impl Drop for TitleLocks {
    fn drop(&mut self) {
        call1(UNLOCK_FN, lock_of(Manager::B));
        call1(UNLOCK_FN, lock_of(Manager::A));
    }
}

fn append_checked(m: Manager, record: usize) {
    let before = write_count(m);
    append(manager(m), record);
    if write_count(m) == before {
        bump(Count::Rejected);
    }
}

fn commit_one(m: Manager, record: usize) {
    append_checked(m, record);
    bump(Count::Records);
}

fn commit(set: &Set) {
    for entry in &set.entries {
        append_checked(entry.manager, entry.record.0.as_ptr() as usize);
    }
    bump_by(Count::Records, set.entries.len() as u64);
}

fn flush_waiting_set(mut waiting: Box<Set>) {
    commit(&waiting);
    waiting.entries.clear();
    SHARED.try_return_spare(waiting);
}

fn emptied(mut set: Box<Set>) -> Box<Set> {
    set.entries.clear();
    set.overflow = false;
    set.written_gen = None;
    set
}

struct OpenPass {
    mode: Mode,
    opened: ProbeOpen,
}

impl Drop for OpenPass {
    fn drop(&mut self) {
        OPEN.set(false);
    }
}

fn open_pass() -> Option<OpenPass> {
    if !SHARED.is_active() || OPEN.get() {
        return None;
    }
    let mode = mode();
    let pass = PASSES.fetch_add(1, Relaxed) + 1;
    let began = SWAPS.load(Relaxed);
    let opened = match mode {
        Mode::On => {
            let mut set = STAGE.try_with(Cell::take).ok()?.unwrap_or_else(Set::new);
            set.reset(pass, began);
            STAGE.try_with(|s| s.set(Some(set))).ok()?;
            ProbeOpen::default()
        }
        Mode::Probe => {
            PROBE_RECORDS.set(0);
            try_probe()?.pass_begin(began)
        }
        Mode::Off => return None,
    };
    OPEN.set(true);
    Some(OpenPass { mode, opened })
}

fn close_pass(open: OpenPass) {
    let (mode, opened) = (open.mode, open.opened);
    drop(open);
    match mode {
        Mode::On => {
            let Ok(Some(set)) = STAGE.try_with(Cell::take) else {
                return;
            };
            let keep = if set.entries.is_empty() && !set.overflow { Some(set) } else { end(set) };
            let _ = STAGE.try_with(|s| s.set(keep));
        }
        Mode::Probe => {
            if SHARED.is_active()
                && let Some(mut p) = try_probe()
            {
                p.pass_end(opened, PROBE_RECORDS.get());
            }
        }
        Mode::Off => {}
    }
}

fn mode() -> Mode {
    match MODE.load(Relaxed) {
        1 => Mode::On,
        2 => Mode::Probe,
        _ => Mode::Off,
    }
}

fn try_lock_probe(mutex: &Mutex<ProbeLedger>) -> Option<MutexGuard<'_, ProbeLedger>> {
    match mutex.try_lock() {
        Ok(guard) => Some(guard),
        Err(TryLockError::Poisoned(e)) => Some(e.into_inner()),
        Err(TryLockError::WouldBlock) => None,
    }
}

fn try_probe() -> Option<MutexGuard<'static, ProbeLedger>> {
    match try_lock_probe(&PROBE) {
        Some(guard) => Some(guard),
        None => {
            bump(Count::ProbeSkipped);
            None
        }
    }
}

fn end(set: Box<Set>) -> Option<Box<Set>> {
    let _locks = TitleLocks::take();
    let swaps = SWAPS.load(Relaxed);
    bump(Count::Sets);
    if set.overflow {
        bump(Count::Overflow);
    }
    let Some(mut shared) = enter_shared(guest_id()) else {
        commit(&set);
        return Some(emptied(set));
    };
    let end = if SHARED.is_active() {
        shared.state().ledger.pass_end(set.pass, set.began, swaps, set.written_gen)
    } else {
        End::Native(Why::Off)
    };
    let (to_flush, to_commit, keep) = match end {
        End::Defer => {
            bump(Count::Deferred);
            (None, None, shared.state().spare.replace(set).map(emptied))
        }
        End::Stalled { flush_waiting } => {
            let waiting = flush_waiting.then(|| shared.state().spare.take()).flatten();
            (waiting, Some(set), None)
        }
        End::Now | End::Native(_) => (None, Some(set), None),
    };
    drop(shared);
    if let Some(waiting) = to_flush {
        flush_waiting_set(waiting);
        bump(Count::Recovered);
    }
    if let Some(set) = to_commit {
        commit(&set);
        match end {
            End::Stalled { .. } => bump(Count::Stalled),
            End::Now => bump(Count::Now),
            End::Native(Why::Unsynced) => bump(Count::Unsynced),
            End::Native(Why::Extra) => bump(Count::Extra),
            End::Native(Why::Off) => bump(Count::AfterOff),
            End::Native(Why::Overflow) | End::Defer => {}
        }
        Some(emptied(set))
    } else {
        keep
    }
}

struct OverflowInput {
    manager: Manager,
    record: usize,
    swaps: u64,
}

fn flush_overflow<C>(
    ctx: &mut C,
    set: &mut Set,
    input: OverflowInput,
    enter_ledger: impl FnOnce(&mut C, u64, u64) -> OverflowWrite,
    flush_waiting: impl FnOnce(&mut C),
    flush_prefix: impl FnOnce(&mut C, &Set),
    flush_one: impl FnOnce(&mut C, Manager, usize),
) {
    let step = enter_ledger(ctx, set.pass, input.swaps);
    if step.flush_waiting {
        flush_waiting(ctx);
    }
    if !set.entries.is_empty() {
        flush_prefix(ctx, set);
        set.entries.clear();
    }
    flush_one(ctx, input.manager, input.record);
    set.overflow = true;
    set.written_gen = Some(step.generation);
}

fn keep(set: &mut Set, manager: Manager, record: usize) -> bool {
    if !set.overflow && set.entries.len() < SET_CAP {
        let bytes = unsafe { (record as *const [u8; RECORD]).read_unaligned() };
        set.entries.push(Entry { manager, record: Record(bytes) });
        return true;
    }
    let _locks = TitleLocks::take();
    let swaps = SWAPS.load(Relaxed);
    let Some(mut shared) = enter_shared(guest_id()) else {
        if !set.entries.is_empty() {
            commit(set);
            set.entries.clear();
        }
        set.overflow = true;
        return false;
    };
    if !SHARED.is_active() {
        drop(shared);
        if !set.entries.is_empty() {
            commit(set);
            set.entries.clear();
        }
        set.overflow = true;
        return false;
    }
    let mut waiting: Option<Box<Set>> = None;
    flush_overflow(
        &mut waiting,
        set,
        OverflowInput { manager, record, swaps },
        |w, pass, sw| {
            let step = shared.state().ledger.overflow_write(pass, sw);
            if step.flush_waiting {
                *w = shared.state().spare.take();
            }
            drop(shared);
            step
        },
        |w| {
            if let Some(waiting) = w.take() {
                flush_waiting_set(waiting);
            }
            bump(Count::Recovered);
        },
        |_, prefix| commit(prefix),
        |_, m, r| commit_one(m, r),
    );
    true
}

fn stage(m: usize, record: usize) -> bool {
    if record == 0 || !OPEN.get() || INPUT.get() != record || !SHARED.is_active() {
        return false;
    }
    let Some(manager) = manager_at(m) else {
        return false;
    };
    match mode() {
        Mode::Probe => {
            PROBE_RECORDS.set(PROBE_RECORDS.get().saturating_add(1));
            false
        }
        Mode::On => {
            let Ok(Some(mut set)) = STAGE.try_with(Cell::take) else {
                return false;
            };
            let kept = keep(&mut set, manager, record);
            let _ = STAGE.try_with(|s| s.set(Some(set)));
            kept
        }
        Mode::Off => false,
    }
}

fn rotated(m: usize) {
    if !SHARED.is_active() || manager_at(m) != Some(Manager::A) {
        return;
    }
    let swaps = SWAPS.load(Relaxed);
    match mode() {
        Mode::Probe => {
            if let Some(mut p) = try_probe() {
                p.rotated(swaps);
            }
        }
        Mode::On => {
            let selectors = [selector(Manager::A), selector(Manager::B)];
            let Some(mut shared) = enter_shared(guest_id()) else {
                return;
            };
            let action = shared.state().ledger.rotated(swaps, selectors);
            let waiting = (action != Rotated::Idle).then(|| shared.state().spare.take()).flatten();
            drop(shared);
            if let Some(waiting) = waiting {
                flush_waiting_set(waiting);
            }
            match action {
                Rotated::Idle => {}
                Rotated::Replay => bump(Count::Replayed),
                Rotated::ReplayStale => {
                    bump(Count::Replayed);
                    bump(Count::Stale);
                }
                Rotated::FlushForeign => {
                    bump(Count::Recovered);
                    bump(Count::Foreign);
                }
            }
        }
        Mode::Off => {}
    }
}

struct ReaderScope(ReaderCache);

impl ReaderScope {
    fn enter() -> Self {
        Self(READER_CACHE.replace(ReaderCache::ENTERED))
    }
}

impl Drop for ReaderScope {
    fn drop(&mut self) {
        READER_CACHE.set(self.0);
    }
}

struct InputScope(usize);

impl InputScope {
    fn enter(record: usize) -> Self {
        Self(INPUT.replace(record))
    }
}

impl Drop for InputScope {
    fn drop(&mut self) {
        INPUT.set(self.0);
    }
}

extern "system" fn pass(a: usize, b: usize, c: usize, d: usize) -> usize {
    let open = guarded(open_pass).flatten();
    let r = call4(PASS_FN, a, b, c, d);
    if let Some(open) = open {
        guarded(move || close_pass(open));
    }
    r
}

extern "system" fn submit(record: usize, b: usize, c: usize, d: usize) -> usize {
    let _input = InputScope::enter(record);
    call4(SUBMIT_FN, record, b, c, d)
}

extern "system" fn route(m: usize, record: usize) -> usize {
    if guarded(|| stage(m, record)).unwrap_or(false) {
        return 0;
    }
    append(m, record)
}

extern "system" fn rotate(a: usize, b: usize, c: usize, d: usize) -> usize {
    let r = call4(ROTATE_FN, a, b, c, d);
    guarded(|| rotated(a));
    r
}

extern "system" fn swap(a: usize, b: usize, c: usize, d: usize) -> usize {
    let r = call4(SWAP_FN, a, b, c, d);
    let n = SWAPS.fetch_add(1, Relaxed) + 1;
    if n.is_multiple_of(LOG_EVERY_SWAPS) {
        guarded(log_counts);
    }
    r
}

extern "system" fn water_pass_outer(a: usize) -> usize {
    let scope = SHARED.is_active().then(ReaderScope::enter);
    let r = unsafe { std::mem::transmute::<usize, Title1>(WATER_PASS_ORIG.load(Acquire))(a) };
    drop(scope);
    r
}

extern "system" fn count_locked(m: usize) -> i32 {
    let count = count_of(m);
    if SHARED.is_active()
        && let Some(manager) = manager_at(m)
    {
        let mut cache = READER_CACHE.get();
        cache.record(manager, count);
        READER_CACHE.set(cache);
    }
    count
}

extern "system" fn count_unlocked(m: usize) -> i32 {
    let live = count_of(m);
    guarded(|| resolve_count(m, live)).unwrap_or(live)
}

fn resolve_count(m: usize, live: i32) -> i32 {
    if !SHARED.is_active() {
        return live;
    }
    let Some(manager) = manager_at(m) else {
        return live;
    };
    let read = READER_CACHE.get().resolve(manager, live, mode() == Mode::On);
    if read.hit {
        bump(Count::ReaderHits);
    }
    if read.tear {
        bump(Count::ReaderTears);
    }
    read.value
}

static LOGGED: AtomicU64 = AtomicU64::new(u64::MAX);

fn log_counts() {
    let probed = if mode() == Mode::Probe {
        let Some(p) = try_probe() else {
            return;
        };
        Some(*p)
    } else {
        None
    };
    let sum = COUNTS
        .iter()
        .map(|c| c.0.load(Relaxed))
        .chain(probed.iter().flat_map(|p| [p.passes, p.records, p.closed]))
        .fold(0u64, u64::wrapping_add);
    if LOGGED.swap(sum, Relaxed) == sum {
        return;
    }
    let state = if SHARED.is_active() { "on" } else { "off for this run" };
    let (hits, tears) = (counted(Count::ReaderHits), counted(Count::ReaderTears));
    if let Some(p) = probed {
        tracing::info!(
            "water order (probe, {state}): {} passes ({} records, {} skipped): late={} early={} split={} closed={} anomalous={} reader_hits={hits} tears={tears}",
            p.passes,
            p.records,
            counted(Count::ProbeSkipped),
            p.late,
            p.early,
            p.split,
            p.closed,
            p.anomalous,
        );
        return;
    }
    let sets = counted(Count::Sets);
    let records = counted(Count::Records);
    let rejected = counted(Count::Rejected);
    let deferred = counted(Count::Deferred);
    let replayed = counted(Count::Replayed);
    if (sets | records | rejected | deferred | replayed | hits | tears) == 0 {
        return;
    }
    tracing::info!(
        "water order ({state}): sets={sets} records={records} rejected={rejected} now={} deferred={deferred} replayed={replayed} stale={} unsynced={} stalled={} overflow={} extra={} after_off={} recovered={} foreign={} dropped={} reader_hits={hits} tears={tears}",
        counted(Count::Now),
        counted(Count::Stale),
        counted(Count::Unsynced),
        counted(Count::Stalled),
        counted(Count::Overflow),
        counted(Count::Extra),
        counted(Count::AfterOff),
        counted(Count::Recovered),
        counted(Count::Foreign),
        counted(Count::Dropped),
    );
}

unsafe fn image_bytes<'a>(base: usize, size: usize, at: usize, len: usize) -> Option<&'a [u8]> {
    let end = at.checked_add(len)?;
    (end <= size).then(|| unsafe { std::slice::from_raw_parts((base + at) as *const u8, len) })
}

unsafe fn checks(base: usize, size: usize) -> Result<(), String> {
    let tls_redirected = vivivi_loader::title_tls_index().is_some_and(|i| i != 0);
    checks_with(size, tls_redirected, |at, len| unsafe { image_bytes(base, size, at, len) })
}

fn checks_with<'a>(
    size: usize,
    tls_redirected: bool,
    mut bytes: impl FnMut(usize, usize) -> Option<&'a [u8]>,
) -> Result<(), String> {
    for (at, want, what) in VERIFY {
        if bytes(at, want.len()) != Some(want) {
            return Err(format!("{what} at title+{at:#x} is not as verified"));
        }
    }
    if !bytes(LOCK_TLS_LOAD_AT, LOCK_TLS_LOAD_RAW.len())
        .is_some_and(|got| tls_load_matches(got, tls_redirected))
    {
        return Err(format!("the lock's TLS load at title+{LOCK_TLS_LOAD_AT:#x} is not as verified"));
    }
    for site in sites() {
        if bytes(site.at, 5) != Some(&site.bytes[..]) || site.decoded() != site.to || site.to >= size {
            return Err(format!("the branch at title+{:#x} is not the one to title+{:#x}", site.at, site.to));
        }
    }
    for m in MANAGERS {
        for (field, len) in [(LOCK, 8), (SELECTOR, 4), (BANKS[0], 8), (BANKS[1], 8)] {
            if m.checked_add(field).and_then(|f| f.checked_add(len)).is_none_or(|end| end > size) {
                return Err(format!("the manager at title+{m:#x} lies past the image"));
            }
        }
    }
    Ok(())
}

unsafe fn take_over(base: usize, site: Site, hook: usize) -> Result<(), vivivi_loader::DetourError> {
    unsafe {
        if site.bytes[0] == 0xe9 {
            // Tail jump: `vivivi_loader::replace` verifies `site.bytes`, emits
            // a 5-byte `0xE9` rel32 jmp (using a near relay if out of reach).
            vivivi_loader::replace(base + site.at, &site.bytes, hook)
        } else {
            vivivi_loader::call_site(base + site.at, &site.bytes, hook)
        }
    }
}

unsafe fn place(base: usize) -> Result<(), vivivi_loader::DetourError> {
    unsafe {
        vivivi_loader::detour(
            base + WATER_PASS_OUTER_FN,
            &WATER_PASS_DISPLACED,
            &[],
            water_pass_outer as *const () as usize,
            &WATER_PASS_ORIG,
        )?;
        take_over(base, COUNT_LOCKED_SITE, count_locked as *const () as usize)?;
        for site in COUNT_UNLOCKED_SITES {
            take_over(base, site, count_unlocked as *const () as usize)?;
        }
        take_over(base, PASS_SITE, pass as *const () as usize)?;
        for site in SUBMIT_SITES {
            take_over(base, site, submit as *const () as usize)?;
        }
        take_over(base, SWAP_SITE, swap as *const () as usize)?;
        take_over(base, ROUTE_TAIL, route as *const () as usize)?;
        take_over(base, ROTATE_TAIL, rotate as *const () as usize)
    }
}

/// Hooks the water disturbers' writers and readers unless disabled via
/// `VIVIVI_WATER_DISTURBER_ORDER=0` (supports `1`/default or `probe`).
///
/// # Safety
/// `base` is the mapped title image of `size` bytes; no title thread runs yet.
pub unsafe fn install(blake3_hex: &str, base: usize, size: usize) {
    let mode = asked_mode();
    if mode == Mode::Off {
        tracing::info!("water order: off ({SWITCH}=0 kill-switch), nothing placed");
        return;
    }
    if !blake3_hex.eq_ignore_ascii_case(RETAIL_BUILD) {
        tracing::info!("water order: not for this game build (1.0.2.1 only), {SWITCH} ignored");
        return;
    }
    if let Err(why) = unsafe { checks(base, size) } {
        tracing::warn!("water order: left out, nothing placed: {why}");
        return;
    }
    MODE.store(mode as u8, Relaxed);
    BASE.store(base, Release);
    match unsafe { place(base) } {
        Ok(()) => {
            SHARED.activate();
            match mode {
                Mode::Probe => tracing::info!(
                    "water order: probe for build 1.0.2.1 ({SWITCH}=probe)"
                ),
                _ => tracing::info!(
                    "water order: on for build 1.0.2.1 (default; {SWITCH}=0 disables)"
                ),
            }
        }
        Err(e) => tracing::warn!(
            "water order: a hook could not be placed ({e}); passing straight through"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_parsing() {
        assert_eq!(mode_of(None), Mode::On);
        assert_eq!(mode_of(Some("0")), Mode::Off);
        assert_eq!(mode_of(Some("off")), Mode::Off);
        assert_eq!(mode_of(Some("probe")), Mode::Probe);
        assert_eq!(mode_of(Some("1")), Mode::On);
    }

    #[test]
    fn hooked_branches_decode_correctly() {
        for site in [PASS_SITE, SWAP_SITE, COUNT_LOCKED_SITE].into_iter().chain(SUBMIT_SITES).chain(COUNT_UNLOCKED_SITES) {
            assert_eq!(site.bytes[0], 0xe8);
            assert_eq!(site.decoded(), site.to);
        }
        for site in [ROUTE_TAIL, ROTATE_TAIL] {
            assert_eq!(site.bytes[0], 0xe9);
            assert_eq!(site.decoded(), site.to);
        }
        assert_eq!(sites().count(), 15);
    }

    #[test]
    fn every_early_late_history_gives_one_set_per_generation() {
        const FRAMES: u32 = 12;
        for history in 0u32..(1 << FRAMES) {
            let mut l = Ledger::new();
            let mut sel = 0u32;
            let mut gens: Vec<Vec<u64>> = vec![Vec::new()];
            let mut waiting: Option<u64> = None;
            for f in 0..u64::from(FRAMES) {
                let swaps = f + 1;
                let pass = f + 1;
                let early = history & (1 << f) != 0;
                let run_pass = |l: &mut Ledger, gens: &mut Vec<Vec<u64>>, waiting: &mut Option<u64>| {
                    match l.pass_end(pass, swaps, swaps, None) {
                        End::Defer => *waiting = Some(pass),
                        End::Now | End::Native(Why::Unsynced) => gens.last_mut().unwrap().push(pass),
                        other => panic!("unexpected {other:?}"),
                    }
                };
                if early {
                    run_pass(&mut l, &mut gens, &mut waiting);
                }
                sel ^= 1;
                gens.push(Vec::new());
                match l.rotated(swaps, [sel, sel]) {
                    Rotated::Replay => gens.last_mut().unwrap().push(waiting.take().unwrap()),
                    Rotated::Idle => {}
                    other => panic!("unexpected {other:?}"),
                }
                if !early {
                    run_pass(&mut l, &mut gens, &mut waiting);
                }
            }
            let closed = &gens[2..gens.len() - 1];
            let mut last = 0;
            for g in closed {
                assert_eq!(g.len(), 1);
                assert!(g[0] > last);
                last = g[0];
            }
        }
    }

    #[test]
    fn reader_cache_holds_locked_count() {
        let mut c = ReaderCache::ENTERED;
        c.record(Manager::A, 5);
        assert_eq!(c.resolve(Manager::A, 3, true), Read { value: 5, hit: true, tear: true });
        assert_eq!(c.resolve(Manager::A, 3, false), Read { value: 3, hit: true, tear: true });
        assert_eq!(c.resolve(Manager::B, 7, true), Read { value: 7, hit: false, tear: false });
    }
}
