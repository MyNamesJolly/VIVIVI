//! The console's audio decoder (`xapu.dll`): Opus packets in, float PCM out,
//! and its sample-rate converter (Opus decoded then converted, or float PCM
//! converted), driven by a pitch that ramps toward a target.
//!
//! A title connects once for one kind of processing, gets a block of memory
//! for its packets and output, and then queues per-stream commands
//! (activate, process, reset, deactivate) and dequeues one result per
//! command. We decode each command when it is queued, so its result is ready
//! at once; the order of results is the order of commands.
#![allow(non_snake_case)]
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::alloc::Layout;
use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::thread::JoinHandle;

use vivivi_opus::OpusDecoder;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::Threading::{CreateEventW, SetEvent};

use super::xasync::E_INVALIDARG;
use super::xgameruntime::{HRESULT, S_OK};
use crate::{HleModule, hle_export};

const E_NOTIMPL: HRESULT = 0x8000_4001_u32 as i32;
const E_OUTOFMEMORY: HRESULT = 0x8007_000E_u32 as i32;
const QUEUE_FULL: HRESULT = 0x8AC8_1000_u32 as i32;
/// No result yet, which titles poll for.
pub(crate) const PENDING_RESULTS: HRESULT = 0x8AC8_1001_u32 as i32;
const INVALID_COMMAND: HRESULT = 0x8AC8_1002_u32 as i32;
const INVALID_STREAM: HRESULT = 0x8AC8_1003_u32 as i32;
const ALREADY_ACTIVE: HRESULT = 0x8AC8_1005_u32 as i32;
const BAD_PACKET: HRESULT = 0x8AC8_1008_u32 as i32;

/// Processing kinds (`XApuProcessType`).
const DECODE_OPUS: u32 = 1;
const DECODE_CONVERT_OPUS: u32 = 2;
const CONVERT_PCM: u32 = 3;

const ACTIVATE: u32 = 1;
const DEACTIVATE: u32 = 2;
const PROCESS: u32 = 3;
const NOTIFY: u32 = 4;
const RESET: u32 = 5;

/// Command options: signal the connection's event when the result is ready;
/// give out converted frames without waiting for a whole output; (with a
/// reset) reset the decoder only.
const SIGNAL: u32 = 1;
const FLUSH: u32 = 2;
const RESET_DECODER: u32 = 4;
/// Connect options.
const DEINTERLEAVED_INPUT: u32 = 2;
const DEINTERLEAVED_OUTPUT: u32 = 4;
const RESULT_EVENT: u32 = 8;

/// The longest Opus packet duration at 48 kHz (120 ms).
const MAX_FRAMES: usize = 5760;

#[repr(C)]
pub struct ConnectInput {
    process: u32,
    streams: u32,
    commands_per_stream: u32,
    memory: u32,
    frames_per_output: u32,
    options: u32,
}

#[repr(C)]
pub struct ConnectOutput {
    memory: *mut c_void,
    result_event: HANDLE,
}

/// What every command starts with, and what its result echoes.
#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct CommandId {
    kind: u32,
    stream: u32,
    sequence: u32,
    options: u32,
    context: u64,
}

#[repr(C, packed)]
struct Activate {
    id: CommandId,
    channels: u32,
    init_length: u32,
    init: *const c_void,
    start_pitch: f32,
    processing_length: u32,
    processing: *mut c_void,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct Process {
    id: CommandId,
    pitch_ramp: f32,
    target_pitch: f32,
    first_frame: u32,
    frame_count: u32,
    input_length: u32,
    input: *const u8,
    output_length: u32,
    output: *mut u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct ApuResult {
    id: CommandId,
    state: u32,
    state_data: u64,
    usec: u64,
    error: HRESULT,
    frames: u32,
    output_length: u32,
    output: *mut u8,
    pitch: f32,
    input_length: u32,
    input: *const u8,
}

// SAFETY: the raw pointers are title addresses carried through, never
// dereferenced after the result is made.
unsafe impl Send for ApuResult {}

/// Number of async Opus worker threads per connection (`VIVIVI_APU_WORKERS`,
/// default 2; `0` decodes synchronously on the calling thread).
fn apu_workers() -> usize {
    static WORKERS: OnceLock<usize> = OnceLock::new();
    *WORKERS.get_or_init(|| {
        std::env::var("VIVIVI_APU_WORKERS")
            .ok()
            .and_then(|v| v.trim().parse::<usize>().ok())
            .map_or(2, |n| n.min(8))
    })
}

#[derive(Clone, Copy)]
enum WorkKind {
    Activate { channels: u32, start_pitch: f32 },
    Deactivate,
    Reset { decoder_only: bool },
    Notify,
    Process(Process),
}

struct WorkItem {
    handle_id: usize,
    id: CommandId,
    kind: WorkKind,
}

// SAFETY: `Process` raw pointers reference `Connection::memory`, which stays
// allocated until `XApuDisconnect` closes all channels and joins every worker.
unsafe impl Send for WorkItem {}

/// State shared between `Connection` and its shard worker threads.
struct Shared {
    event: HANDLE,
    options: u32,
    per_stream: u32,
    /// `XApuProcessType`, and the frames of each converted output.
    process: u32,
    chunk: usize,
    stream_count: usize,
    /// Lock-free per-stream in-flight command counts and total enqueued
    /// counter so `XApuEnqueueCommand` never contends on `queue` with worker
    /// threads publishing decoded batches.
    queued: Box<[AtomicU32]>,
    commands: AtomicU32,
    /// Lock-free mirror of `queue.results.len()` and `queue.dequeued` so
    /// empty `XApuDequeueResult` / `XApuGetResultCount` polls never contend
    /// on `queue` with worker threads.
    ready_count: AtomicU32,
    dequeued_total: AtomicU32,
    queue: Mutex<QueueState>,
}

// SAFETY: `event` is a Win32 event HANDLE, safe to pass to `SetEvent` from
// worker threads; `CloseHandle` runs only in `XApuDisconnect` after all workers
// have been joined.
unsafe impl Send for Shared {}
unsafe impl Sync for Shared {}

struct QueueState {
    results: VecDeque<ApuResult>,
    dequeued: u32,
}

/// Zero-allocation reusable queue for one APU worker shard. Tracks whether the
/// worker is actually sleeping so `push` avoids redundant `WakeConditionVariable`
/// syscalls while the worker is already awake decoding a batch.
struct WorkerQueue {
    /// `(items, closed, sleeping)`
    inner: Mutex<(VecDeque<WorkItem>, bool, bool)>,
    wake: Condvar,
}

impl WorkerQueue {
    fn new() -> Self {
        Self {
            inner: Mutex::new((VecDeque::with_capacity(256), false, false)),
            wake: Condvar::new(),
        }
    }

    fn push(&self, item: WorkItem) {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let should_wake = std::mem::replace(&mut guard.2, false);
        guard.0.push_back(item);
        drop(guard);
        if should_wake {
            self.wake.notify_one();
        }
    }

    fn close(&self) {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard.1 = true;
        drop(guard);
        self.wake.notify_all();
    }

    fn drain_into(&self, batch: &mut Vec<WorkItem>) -> bool {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        while guard.0.is_empty() && !guard.1 {
            guard.2 = true;
            guard = self.wake.wait(guard).unwrap_or_else(|e| e.into_inner());
            guard.2 = false;
        }
        batch.extend(guard.0.drain(..));
        !batch.is_empty() || !guard.1
    }
}

/// Per-worker reusable scratch buffer and pooled `OpusDecoder` instances
/// (avoids ~25+ heap allocations / ~250-360 KB `memset(0)` on every stream
/// `ACTIVATE`/`DEACTIVATE`, and eliminates 46 KB per-stream `pcm` buffers).
struct WorkerScratch {
    pcm: Vec<f32>,
    mono_pool: Vec<OpusDecoder>,
    stereo_pool: Vec<OpusDecoder>,
}

impl WorkerScratch {
    fn new() -> Self {
        Self {
            pcm: vec![0f32; MAX_FRAMES * 2],
            mono_pool: Vec::new(),
            stereo_pool: Vec::new(),
        }
    }

    fn take_decoder(&mut self, channels: usize) -> Option<OpusDecoder> {
        let pool = match channels {
            1 => &mut self.mono_pool,
            2 => &mut self.stereo_pool,
            _ => return None,
        };
        if let Some(d) = pool.pop() {
            return Some(d);
        }
        OpusDecoder::new(48_000, channels).ok()
    }

    fn put_decoder(&mut self, mut d: OpusDecoder) {
        let _ = d.reset_state();
        let pool = match d.channels() {
            1 => &mut self.mono_pool,
            2 => &mut self.stereo_pool,
            _ => return,
        };
        if pool.len() < 128 {
            pool.push(d);
        }
    }
}

pub struct Connection {
    memory: *mut u8,
    layout: Layout,
    shared: Arc<Shared>,
    /// Present in synchronous mode (`workers == 0`); empty when sharded workers
    /// own the streams.
    sync_state: Mutex<(Vec<Option<Stream>>, WorkerScratch)>,
    /// Per-worker queues (stream `s` routes to `queues[s % queues.len()]`),
    /// preserving strict per-stream FIFO order while parallelizing across streams.
    queues: Vec<Arc<WorkerQueue>>,
    workers: Vec<JoinHandle<()>>,
}

fn lock_queue(shared: &Shared) -> std::sync::MutexGuard<'_, QueueState> {
    shared.queue.lock().unwrap_or_else(|e| e.into_inner())
}

fn execute_work_inner(
    shared: &Shared,
    scratch: &mut WorkerScratch,
    slot: &mut Option<Stream>,
    item: WorkItem,
) -> (ApuResult, bool) {
    let stream = item.id.stream as usize;
    let handle = item.handle_id as *const Connection;
    let mut result = ApuResult {
        id: item.id,
        state: 0,
        state_data: 0,
        usec: 0,
        error: S_OK,
        frames: 0,
        output_length: 0,
        output: std::ptr::null_mut(),
        pitch: 1.0,
        input_length: 0,
        input: std::ptr::null(),
    };
    match item.kind {
        WorkKind::Activate { channels, start_pitch } => {
            tracing::debug!(stream, channels, process = shared.process, "audio stream activated");
            result.error = if slot.is_some() {
                ALREADY_ACTIVE
            } else {
                match Stream::new(shared.process, channels, start_pitch, scratch) {
                    Some(s) => {
                        *slot = Some(s);
                        capture(handle, stream, ACTIVATE, &[shared.process, channels], &[]);
                        S_OK
                    }
                    None => {
                        tracing::warn!(stream, channels, process = shared.process, "audio decoder: a stream of these channels is not taken");
                        E_INVALIDARG
                    }
                }
            };
        }
        WorkKind::Deactivate => {
            if let Some(old) = slot.take()
                && let Some(decoder) = old.decoder
            {
                scratch.put_decoder(decoder);
            }
            capture(handle, stream, DEACTIVATE, &[], &[]);
            #[cfg(feature = "diagnostics")]
            opus_log(handle, stream, None);
        }
        WorkKind::Reset { decoder_only } => {
            if let Some(s) = slot {
                s.reset(decoder_only);
                capture(handle, stream, RESET, &[u32::from(decoder_only)], &[]);
            }
        }
        WorkKind::Notify => {}
        WorkKind::Process(command) => {
            if matches!(slot, Some(Stream { decoder: Some(_), .. })) && !command.input.is_null() {
                let (first, count, length) = (command.first_frame, command.frame_count, command.input_length);
                // SAFETY: the title's packet in its connection memory, as the decoding below reads it.
                let packet = unsafe { std::slice::from_raw_parts(command.input, length as usize) };
                capture(handle, stream, PROCESS, &[first, count], packet);
            }
            match slot {
                Some(Stream { decoder: Some(d), converter: None }) => {
                    process(d, &mut scratch.pcm, shared.options, &command, &mut result);
                }
                Some(s) => s.convert(shared, &mut scratch.pcm, &command, &mut result),
                None => result.error = INVALID_STREAM,
            }
            #[cfg(feature = "diagnostics")]
            opus_log(handle, stream, Some(result.frames));
        }
    }
    report(&item.id, shared.process, &result);
    (result, item.id.options & SIGNAL != 0)
}

fn execute_work(shared: &Shared, scratch: &mut WorkerScratch, slot: &mut Option<Stream>, item: WorkItem) {
    let (result, signal) = execute_work_inner(shared, scratch, slot, item);
    {
        let mut q = lock_queue(shared);
        q.results.push_back(result);
        shared.ready_count.fetch_add(1, Ordering::Release);
    }
    if signal && !shared.event.is_null() {
        // SAFETY: our event; kept alive until all workers are joined in `XApuDisconnect`.
        unsafe { SetEvent(shared.event) };
    }
}

pub extern "system" fn XApuConnect(
    input: *const ConnectInput,
    output: *mut ConnectOutput,
    handle: *mut *mut Connection,
) -> HRESULT {
    if input.is_null() || output.is_null() || handle.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: checked non-null.
    let input = unsafe { &*input };
    if !(1..=500).contains(&input.streams)
        || !(1..=16).contains(&input.commands_per_stream)
        || input.memory == 0
    {
        return E_INVALIDARG;
    }
    // Converted outputs come in one of these sizes; decoding alone has none.
    match (input.process, input.frames_per_output) {
        (DECODE_OPUS, 0) => {}
        (DECODE_CONVERT_OPUS | CONVERT_PCM, 256 | 480 | 512 | 960 | 1024) => {}
        (DECODE_OPUS | DECODE_CONVERT_OPUS | CONVERT_PCM, _) => return E_INVALIDARG,
        (process, _) => {
            tracing::warn!(process, "audio decoder: unknown processing kind");
            return E_NOTIMPL;
        }
    }
    let Ok(layout) = Layout::from_size_align(input.memory as usize, 16) else {
        return E_INVALIDARG;
    };
    // SAFETY: non-zero size.
    let memory = unsafe { std::alloc::alloc_zeroed(layout) };
    if memory.is_null() {
        return E_OUTOFMEMORY;
    }
    let event = if input.options & RESULT_EVENT != 0 {
        // SAFETY: plain auto-reset event, no name.
        let event = unsafe { CreateEventW(std::ptr::null(), 0, 0, std::ptr::null()) };
        if event.is_null() {
            // SAFETY: allocated above with `layout`.
            unsafe { std::alloc::dealloc(memory, layout) };
            return E_OUTOFMEMORY;
        }
        event
    } else {
        std::ptr::null_mut()
    };
    let streams = input.streams as usize;
    let worker_count = apu_workers().min(streams);
    tracing::info!(
        streams,
        memory = input.memory,
        options = input.options,
        workers = worker_count,
        "audio decoder connected"
    );
    let shared = Arc::new(Shared {
        event,
        options: input.options,
        per_stream: input.commands_per_stream,
        process: input.process,
        chunk: input.frames_per_output as usize,
        stream_count: streams,
        queued: (0..streams).map(|_| AtomicU32::new(0)).collect::<Vec<_>>().into_boxed_slice(),
        commands: AtomicU32::new(0),
        ready_count: AtomicU32::new(0),
        dequeued_total: AtomicU32::new(0),
        queue: Mutex::new(QueueState {
            results: VecDeque::new(),
            dequeued: 0,
        }),
    });
    let mut queues = Vec::with_capacity(worker_count);
    let mut workers = Vec::with_capacity(worker_count);
    let mut spawned_ok = worker_count > 0;
    for w in 0..worker_count {
        let queue = Arc::new(WorkerQueue::new());
        let queue_w = Arc::clone(&queue);
        let shared_w = Arc::clone(&shared);
        let shard_len = (streams + worker_count - 1 - w) / worker_count;
        match std::thread::Builder::new()
            .name(format!("vivivi-apu-{w}"))
            .spawn(move || {
                // Register Opus workers in MMCSS "Pro Audio" (falling back to
                // ABOVE_NORMAL if MMCSS is unavailable/disabled) so decode
                // bursts never stall behind subrender / pipeline compiler threads,
                // and flush denormals to zero.
                #[cfg(windows)]
                let _audio_class = {
                    super::audio::scheduling::flush_denormals_ftz_daz();
                    super::audio::scheduling::register_worker_pro_audio(
                        "Opus",
                        windows_sys::Win32::System::Threading::THREAD_PRIORITY_ABOVE_NORMAL,
                    )
                };
                vivivi_gpu::phasetimes::thread_role("audio (opus worker)");
                let mut local_streams: Vec<Option<Stream>> = (0..shard_len).map(|_| None).collect();
                let mut scratch = WorkerScratch::new();
                let mut batch = Vec::with_capacity(64);
                let mut done = Vec::with_capacity(64);
                while queue_w.drain_into(&mut batch) {
                    let _measured = vivivi_gpu::drawmeas::audio(vivivi_gpu::drawmeas::Audio::Decoder);
                    let mut need_signal = false;
                    for item in batch.drain(..) {
                        let idx = item.id.stream as usize / worker_count;
                        let (res, sig) = execute_work_inner(&shared_w, &mut scratch, &mut local_streams[idx], item);
                        done.push(res);
                        need_signal |= sig;
                    }
                    if !done.is_empty() {
                        let count = done.len() as u32;
                        {
                            let mut q = lock_queue(&shared_w);
                            q.results.extend(done.drain(..));
                            shared_w.ready_count.fetch_add(count, Ordering::Release);
                        }
                        if need_signal && !shared_w.event.is_null() {
                            // SAFETY: our event; kept alive until all workers are joined in `XApuDisconnect`.
                            unsafe { SetEvent(shared_w.event) };
                        }
                    }
                }
            }) {
            Ok(handle) => {
                queues.push(queue);
                workers.push(handle);
            }
            Err(e) => {
                tracing::warn!(worker = w, error = %e, "audio decoder: worker spawn failed, falling back to sync");
                spawned_ok = false;
                break;
            }
        }
    }
    if !spawned_ok {
        for q in queues.drain(..) {
            q.close();
        }
        for h in workers.drain(..) {
            let _ = h.join();
        }
    }
    let sync_streams = if queues.is_empty() {
        (0..streams).map(|_| None).collect()
    } else {
        Vec::new()
    };
    let connection = Box::new(Connection {
        memory,
        layout,
        shared,
        sync_state: Mutex::new((sync_streams, WorkerScratch::new())),
        queues,
        workers,
    });
    // SAFETY: checked non-null.
    unsafe {
        output.write(ConnectOutput {
            memory: memory.cast(),
            result_event: event,
        });
        handle.write(Box::into_raw(connection));
    }
    S_OK
}

pub extern "system" fn XApuDisconnect(handle: *mut Connection) -> HRESULT {
    if handle.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: made by `XApuConnect`; disconnected once.
    let mut connection = unsafe { Box::from_raw(handle) };
    // Close worker queues and join every worker before freeing `memory` or
    // closing `event`, guaranteeing no worker touches connection memory after
    // deallocation.
    for q in connection.queues.drain(..) {
        q.close();
    }
    for worker in connection.workers.drain(..) {
        let _ = worker.join();
    }
    if !connection.shared.event.is_null() {
        // SAFETY: our event.
        unsafe { CloseHandle(connection.shared.event) };
    }
    // SAFETY: allocated in `XApuConnect` with this layout.
    unsafe { std::alloc::dealloc(connection.memory, connection.layout) };
    S_OK
}

pub extern "system" fn XApuEnqueueCommand(
    handle: *mut Connection,
    command: *const CommandId,
    total: *mut u32,
) -> HRESULT {
    if handle.is_null() || command.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: a connection from `XApuConnect`; every command starts with an id.
    let (connection, id) = unsafe { (&*handle, command.read_unaligned()) };
    let stream = id.stream as usize;
    if stream >= connection.shared.stream_count {
        return INVALID_STREAM;
    }
    let kind = match id.kind {
        ACTIVATE => {
            // SAFETY: an activate command is this struct.
            let activate = unsafe { command.cast::<Activate>().read_unaligned() };
            WorkKind::Activate { channels: activate.channels, start_pitch: activate.start_pitch }
        }
        DEACTIVATE => WorkKind::Deactivate,
        RESET => WorkKind::Reset { decoder_only: id.options & RESET_DECODER != 0 },
        NOTIFY => WorkKind::Notify,
        PROCESS => {
            // SAFETY: a process command is this struct.
            WorkKind::Process(unsafe { command.cast::<Process>().read_unaligned() })
        }
        _ => return INVALID_COMMAND,
    };
    let q_slot = &connection.shared.queued[stream];
    loop {
        let cur = q_slot.load(Ordering::Acquire);
        if cur >= connection.shared.per_stream {
            return QUEUE_FULL;
        }
        if q_slot.compare_exchange_weak(cur, cur + 1, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
            break;
        }
    }
    let commands_now = connection.shared.commands.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
    let item = WorkItem { handle_id: handle as usize, id, kind };
    if connection.queues.is_empty() {
        let _measured = vivivi_gpu::drawmeas::audio(vivivi_gpu::drawmeas::Audio::Decoder);
        let mut sync = connection.sync_state.lock().unwrap_or_else(|e| e.into_inner());
        let (streams, scratch) = &mut *sync;
        execute_work(&connection.shared, scratch, &mut streams[stream], item);
    } else {
        let shard = stream % connection.queues.len();
        connection.queues[shard].push(item);
    }
    if !total.is_null() {
        // SAFETY: optional out parameter.
        unsafe { total.write(commands_now) };
    }
    S_OK
}

/// Test capture, off unless `VIVIVI_APU_DUMP` names a file: the commands that touch an Opus decoder, in
/// order, so a tool can decode the same packets again in the same decoder states. A record: kind (u32),
/// connection (u64), stream (u32), count of values (u32), the values (u32 each), length of bytes (u32), bytes.
fn capture(connection: *const Connection, stream: usize, kind: u32, values: &[u32], bytes: &[u8]) {
    use std::io::Write;
    static FILE: std::sync::OnceLock<Option<Mutex<std::io::BufWriter<std::fs::File>>>> = std::sync::OnceLock::new();
    let Some(file) = FILE.get_or_init(|| {
        let path = std::env::var_os("VIVIVI_APU_DUMP")?;
        Some(Mutex::new(std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(path).ok()?)))
    }) else {
        return;
    };
    let mut record = Vec::with_capacity(24 + 4 * values.len() + bytes.len());
    record.extend_from_slice(&kind.to_le_bytes());
    record.extend_from_slice(&(connection as u64).to_le_bytes());
    record.extend_from_slice(&(stream as u32).to_le_bytes());
    record.extend_from_slice(&(values.len() as u32).to_le_bytes());
    for v in values {
        record.extend_from_slice(&v.to_le_bytes());
    }
    record.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    record.extend_from_slice(bytes);
    let mut file = file.lock().unwrap_or_else(|e| e.into_inner());
    let _ = file.write_all(&record);
}

/// The first commands of each outcome are logged (CodeFloe #243: music silent while voices and
/// effects play, with nothing in the log): the first packet decoded, and the first 16 refused
/// with what they were.
fn report(id: &CommandId, process: u32, result: &ApuResult) {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    static DECODED: AtomicBool = AtomicBool::new(false);
    static REFUSED: AtomicU32 = AtomicU32::new(0);
    let (kind, stream, error) = (id.kind, id.stream, result.error);
    let (frames, bytes, input) = (result.frames, result.input_length, result.input);
    if error == S_OK {
        if kind == PROCESS
            && frames > 0
            && !DECODED.load(Ordering::Relaxed)
            && !DECODED.swap(true, Ordering::Relaxed)
        {
            tracing::info!(process, frames, bytes, "audio decoder: first packet decoded");
        }
        return;
    }
    if REFUSED.fetch_add(1, Ordering::Relaxed) >= 16 {
        return;
    }
    let head: Vec<u8> = if input.is_null() || bytes == 0 {
        Vec::new()
    } else {
        // SAFETY: the title's input in its connection memory, as decoded above.
        unsafe { std::slice::from_raw_parts(input, (bytes as usize).min(8)) }.to_vec()
    };
    tracing::warn!(
        kind,
        stream,
        process,
        error = format_args!("{error:#x}"),
        bytes,
        head = format_args!("{head:02x?}"),
        "audio decoder: command refused (the first 16 are logged)"
    );
}

/// An active stream: its Opus decoder (decoding kinds) and its converter
/// (converting kinds).
struct Stream {
    decoder: Option<OpusDecoder>,
    converter: Option<Converter>,
}

impl Stream {
    fn new(process: u32, channels: u32, start_pitch: f32, scratch: &mut WorkerScratch) -> Option<Stream> {
        if !(1..=2).contains(&channels) {
            return None;
        }
        let channels = channels as usize;
        let decoder = match process {
            CONVERT_PCM => None,
            _ => Some(scratch.take_decoder(channels)?),
        };
        let converter = (process != DECODE_OPUS).then(|| Converter::new(channels, start_pitch));
        Some(Stream { decoder, converter })
    }

    /// Back to as activated: the decoder and the converter, or with
    /// `XApuCommandOptions::Decoder` the decoder only.
    fn reset(&mut self, decoder_only: bool) {
        if let Some(d) = &mut self.decoder {
            let _ = d.reset_state();
        }
        if let Some(c) = &mut self.converter
            && !decoder_only
        {
            c.reset();
        }
    }

    /// One command of a converting kind: its frames (an Opus packet decoded,
    /// from `first_frame` on and at most `frame_count`, or the title's float
    /// PCM) go into the converter, and a whole output of converted frames
    /// comes out once there is one (all there is, with `Flush`).
    fn convert(&mut self, shared: &Shared, pcm: &mut [f32], command: &Process, result: &mut ApuResult) {
        let Some(converter) = &mut self.converter else {
            result.error = INVALID_STREAM;
            return;
        };
        let channels = converter.channels;
        let (input, input_length) = (command.input, command.input_length);
        let (output, output_length) = (command.output, command.output_length);
        (result.input, result.input_length, result.output) = (input, input_length, output);
        if input.is_null() || output.is_null() {
            result.error = E_INVALIDARG;
            return;
        }
        // SAFETY: the title's input in its connection memory.
        let bytes = unsafe { std::slice::from_raw_parts(input, input_length as usize) };
        let unconverted_before = converter.pending_frames();
        let target = if command.target_pitch.is_finite() {
            command.target_pitch.clamp(*PITCHES.start(), *PITCHES.end())
        } else {
            converter.pitch
        };
        let chunk = shared.chunk;
        let deinterleaved = shared.options & DEINTERLEAVED_OUTPUT != 0 && channels == 2;
        let flush = command.id.options & FLUSH != 0;
        let room = output_length as usize / 4;
        let added_frames = match &mut self.decoder {
            Some(decoder) => {
                let Ok(decoded) = decoder.decode(bytes, MAX_FRAMES, pcm) else {
                    result.error = BAD_PACKET;
                    return;
                };
                let first = (command.first_frame as usize).min(decoded);
                let count = (decoded - first).min(command.frame_count as usize);
                if unconverted_before == 0
                    && converter.output_len() == 0
                    && converter.pitch == 1.0
                    && target == 1.0
                    && converter.pos == 0.0
                    && count > 1
                {
                    let used_here = count - 1;
                    let direct_src = &pcm[first * channels..(first + used_here) * channels];
                    let carry_src = &pcm[(first + used_here) * channels..(first + count) * channels];
                    converter.input.clear();
                    converter.head = 0;
                    converter.input.extend_from_slice(carry_src);
                    let mut give = if used_here >= chunk { chunk } else if flush { used_here } else { 0 };
                    give = give.min(if deinterleaved { room.saturating_sub(chunk).min(chunk) } else { room / channels });
                    let total_samples = give * channels;
                    if give > 0 {
                        // SAFETY: caller's output holds `output_length` bytes, clamped by `give`.
                        unsafe {
                            write_output_samples(&direct_src[..total_samples], output, chunk, give, deinterleaved);
                        }
                    }
                    if total_samples < direct_src.len() {
                        converter.output.extend_from_slice(&direct_src[total_samples..]);
                    }
                    let left = converter.output_len() / channels;
                    result.frames = give as u32;
                    result.output_length = match (give, deinterleaved) {
                        (0, _) => 0,
                        (_, true) => ((chunk + give) * 4) as u32,
                        _ => (give * channels * 4) as u32,
                    };
                    result.pitch = converter.pitch;
                    result.state = (u32::from(give > 0) * OUTPUT_READY)
                        | if left >= chunk { MORE_OUTPUT_AVAILABLE } else { NEED_MORE_INPUT };
                    let kept = converter.pending_frames() as u64;
                    result.state_data = (left as u64).min(0xffff) | (used_here as u64).min(0xffff) << 16 | kept.min(0xffff) << 48;
                    return;
                }
                converter.input.extend_from_slice(&pcm[first * channels..(first + count) * channels]);
                count
            }
            None => {
                let chunks = bytes.as_chunks::<4>().0;
                let count = chunks.len() / channels;
                converter.input.reserve(count * channels);
                if shared.options & DEINTERLEAVED_INPUT != 0 && channels == 2 {
                    for i in 0..count {
                        converter.input.push(f32::from_le_bytes(chunks[i]));
                        converter.input.push(f32::from_le_bytes(chunks[count + i]));
                    }
                } else {
                    for b in &chunks[..count * channels] {
                        converter.input.push(f32::from_le_bytes(*b));
                    }
                }
                count
            }
        };
        let used = converter.run(command.target_pitch, command.pitch_ramp);
        let used_here = used.min(unconverted_before + added_frames);

        let ready = converter.output_len() / channels;
        let mut give = if ready >= chunk { chunk } else if flush { ready } else { 0 };
        // Room: a deinterleaved output has its second channel at `chunk`.
        give = give.min(if deinterleaved { room.saturating_sub(chunk).min(chunk) } else { room / channels });
        let total_samples = give * channels;
        if give > 0 {
            let src = &converter.output_slice()[..total_samples];
            // SAFETY: caller's output holds `output_length` bytes, clamped by `give`.
            unsafe {
                write_output_samples(src, output, chunk, give, deinterleaved);
            }
            converter.consume_output(total_samples);
        }
        let left = converter.output_len() / channels;
        result.frames = give as u32;
        result.output_length = match (give, deinterleaved) {
            (0, _) => 0,
            (_, true) => ((chunk + give) * 4) as u32,
            _ => (give * channels * 4) as u32,
        };
        result.pitch = converter.pitch;
        result.state = (u32::from(give > 0) * OUTPUT_READY)
            | if left >= chunk { MORE_OUTPUT_AVAILABLE } else { NEED_MORE_INPUT };
        // As u16s: converted frames kept, input frames converted by this
        // command, an internal value, input frames kept unconverted.
        let kept = converter.pending_frames() as u64;
        result.state_data = (left as u64).min(0xffff) | (used_here as u64).min(0xffff) << 16 | kept.min(0xffff) << 48;
    }
}

/// `XApuStateOptions`.
const OUTPUT_READY: u32 = 1;
const NEED_MORE_INPUT: u32 = 2;
const MORE_OUTPUT_AVAILABLE: u32 = 4;

/// The pitches the converter takes (1/8 to 8/1).
const PITCHES: std::ops::RangeInclusive<f32> = 0.125..=8.0;

/// A stream's sample-rate converter: `pitch` input frames per output frame,
/// read between neighbouring input frames (linear), the pitch moving toward
/// each command's target by its ramp rate per output frame.
struct Converter {
    channels: usize,
    start_pitch: f32,
    pitch: f32,
    /// Input frames not used up yet (interleaved, unread slice starts at `head`),
    /// and where in the unread slice the next output frame is read.
    input: Vec<f32>,
    head: usize,
    pos: f64,
    /// Converted frames not given out yet (interleaved, unread slice starts at `out_head`).
    output: Vec<f32>,
    out_head: usize,
}

impl Converter {
    fn new(channels: usize, start_pitch: f32) -> Converter {
        let start_pitch = if start_pitch.is_finite() { start_pitch.clamp(*PITCHES.start(), *PITCHES.end()) } else { 1.0 };
        Converter { channels, start_pitch, pitch: start_pitch, input: Vec::new(), head: 0, pos: 0.0, output: Vec::new(), out_head: 0 }
    }

    fn reset(&mut self) {
        self.pitch = self.start_pitch;
        self.input.clear();
        self.head = 0;
        self.pos = 0.0;
        self.output.clear();
        self.out_head = 0;
    }

    #[inline]
    fn pending_frames(&self) -> usize {
        (self.input.len() - self.head) / self.channels
    }

    #[inline]
    fn output_slice(&self) -> &[f32] {
        &self.output[self.out_head..]
    }

    #[inline]
    fn output_len(&self) -> usize {
        self.output.len() - self.out_head
    }

    #[inline]
    fn consume_output(&mut self, samples: usize) {
        self.out_head += samples;
        if self.out_head == self.output.len() {
            self.output.clear();
            self.out_head = 0;
        } else if self.out_head > 4096 {
            self.output.drain(..self.out_head);
            self.out_head = 0;
        }
    }

    /// Converts as far as the input reaches (an output frame needs the
    /// input frame after its position); the input frames used up.
    // shortcut: linear interpolation, not the hardware's filter.
    fn run(&mut self, target: f32, ramp: f32) -> usize {
        let channels = self.channels;
        let slice = &self.input[self.head..];
        let frames = slice.len() / channels;
        let target = if target.is_finite() { target.clamp(*PITCHES.start(), *PITCHES.end()) } else { self.pitch };
        if self.pitch == 1.0 && target == 1.0 && self.pos == 0.0 {
            if frames <= 1 {
                return 0;
            }
            let used = frames - 1;
            self.output.extend_from_slice(&slice[..used * channels]);
            self.head += used * channels;
            if self.head == self.input.len() {
                self.input.clear();
                self.head = 0;
            } else if self.head >= 4096 {
                self.input.drain(..self.head);
                self.head = 0;
            }
            return used;
        }
        let ramp = ramp.abs();
        if self.pitch == target && (ramp == 0.0 || !ramp.is_nan()) {
            if frames > 1 && (self.pos as usize) + 1 < frames {
                let step = f64::from(self.pitch);
                let mut est = (((frames - 1) as f64 - self.pos) / step).floor().max(0.0) as usize;
                let mut end_pos = self.pos + (est as f64) * step;
                while est > 0 && ((end_pos - step) as usize) + 1 >= frames {
                    est -= 1;
                    end_pos -= step;
                }
                while (end_pos as usize) + 1 < frames {
                    est += 1;
                    end_pos += step;
                }
                let out_samples = est * channels;
                self.output.reserve(out_samples);
                let mut pos = self.pos;
                if channels == 1 {
                    let dst = self.output.spare_capacity_mut();
                    let mut written = 0usize;
                    while (pos as usize) + 1 < frames && written < est {
                        let i = pos as usize;
                        let t = (pos - i as f64) as f32;
                        let a = slice[i];
                        let b = slice[i + 1];
                        dst[written].write(a + (b - a) * t);
                        written += 1;
                        pos += step;
                    }
                    // SAFETY: `written <= est <= dst.len()` elements were initialized.
                    unsafe { self.output.set_len(self.output.len() + written) };
                } else if channels == 2 {
                    let dst = self.output.spare_capacity_mut();
                    let mut written = 0usize;
                    while (pos as usize) + 1 < frames && written + 2 <= out_samples {
                        let i = pos as usize;
                        let t = (pos - i as f64) as f32;
                        let idx = i * 2;
                        let a0 = slice[idx];
                        let a1 = slice[idx + 1];
                        let b0 = slice[idx + 2];
                        let b1 = slice[idx + 3];
                        dst[written].write(a0 + (b0 - a0) * t);
                        dst[written + 1].write(a1 + (b1 - a1) * t);
                        written += 2;
                        pos += step;
                    }
                    // SAFETY: `written <= out_samples <= dst.len()` elements were initialized.
                    unsafe { self.output.set_len(self.output.len() + written) };
                } else {
                    for _ in 0..est {
                        if (pos as usize) + 1 >= frames {
                            break;
                        }
                        let i = pos as usize;
                        let t = (pos - i as f64) as f32;
                        let base = i * channels;
                        for c in 0..channels {
                            let (a, b) = (slice[base + c], slice[base + channels + c]);
                            self.output.push(a + (b - a) * t);
                        }
                        pos += step;
                    }
                }
                while (pos as usize) + 1 < frames {
                    let i = pos as usize;
                    let t = (pos - i as f64) as f32;
                    let base = i * channels;
                    for c in 0..channels {
                        let (a, b) = (slice[base + c], slice[base + channels + c]);
                        self.output.push(a + (b - a) * t);
                    }
                    pos += step;
                }
                self.pos = pos;
            }
        } else {
            while (self.pos as usize) + 1 < frames {
                let i = self.pos as usize;
                let t = (self.pos - i as f64) as f32;
                for c in 0..channels {
                    let (a, b) = (slice[i * channels + c], slice[(i + 1) * channels + c]);
                    self.output.push(a + (b - a) * t);
                }
                self.pos += f64::from(self.pitch);
                // No ramp: straight to the target.
                self.pitch = if ramp == 0.0 {
                    target
                } else if self.pitch < target {
                    (self.pitch + ramp).min(target)
                } else {
                    (self.pitch - ramp).max(target)
                };
            }
        }
        let used = (self.pos as usize).min(frames);
        self.head += used * channels;
        if self.head == self.input.len() {
            self.input.clear();
            self.head = 0;
        } else if self.head >= 4096 {
            self.input.drain(..self.head);
            self.head = 0;
        }
        self.pos -= used as f64;
        used
    }
}

/// Writes `src` (`give` frames) into `output`, deinterleaving stereo when requested.
///
/// # Safety
/// `output` must be valid, writable, non-overlapping with `src`, and hold at least
/// `(chunk + give) * 4` bytes when `deinterleaved` is true, or `src.len() * 4` bytes otherwise.
#[inline]
unsafe fn write_output_samples(
    src: &[f32],
    output: *mut u8,
    chunk: usize,
    give: usize,
    deinterleaved: bool,
) {
    if deinterleaved {
        // SAFETY: guaranteed by caller.
        unsafe {
            deinterleave_stereo_to_bytes(src, output, output.add(chunk * 4), give);
        }
    } else if cfg!(target_endian = "little") {
        // SAFETY: guaranteed by caller.
        unsafe {
            std::ptr::copy_nonoverlapping(src.as_ptr().cast::<u8>(), output, src.len() * 4);
        }
    } else {
        for (i, &v) in src.iter().enumerate() {
            // SAFETY: guaranteed by caller.
            unsafe { output.add(i * 4).cast::<[u8; 4]>().write_unaligned(v.to_le_bytes()) };
        }
    }
}

/// Deinterleaves `frames` stereo `f32` samples from `src` (`len >= frames * 2`)
/// into `left_out` and `right_out` byte buffers (`len >= frames * 4` each),
/// handling arbitrary unaligned destination pointers.
///
/// # Safety
/// `left_out` and `right_out` must be valid, writable, non-overlapping regions
/// of at least `frames * 4` bytes each, and must not overlap `src`.
#[inline]
unsafe fn deinterleave_stereo_to_bytes(
    src: &[f32],
    left_out: *mut u8,
    right_out: *mut u8,
    frames: usize,
) {
    debug_assert!(src.len() >= frames * 2);
    let mut i = 0usize;
    #[cfg(target_arch = "x86_64")]
    if cfg!(target_endian = "little") && frames >= 8 && std::is_x86_feature_detected!("avx2") {
        // SAFETY: AVX2 support verified above and buffer bounds guaranteed by caller.
        i = unsafe { deinterleave_stereo_avx2(src, left_out, right_out, frames) };
    }
    for j in i..frames {
        let l = src[j * 2].to_le_bytes();
        let r = src[j * 2 + 1].to_le_bytes();
        // SAFETY: caller guarantees `frames * 4` writable bytes per channel buffer.
        unsafe {
            left_out.add(j * 4).cast::<[u8; 4]>().write_unaligned(l);
            right_out.add(j * 4).cast::<[u8; 4]>().write_unaligned(r);
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn deinterleave_stereo_avx2(
    src: &[f32],
    left_out: *mut u8,
    right_out: *mut u8,
    frames: usize,
) -> usize {
    use std::arch::x86_64::*;
    let mut i = 0usize;
    let src_ptr = src.as_ptr();
    while i + 8 <= frames {
        // SAFETY: `i + 8 <= frames` ensures 16 f32 reads and 8 f32 unaligned writes per plane.
        unsafe {
            let v0 = _mm256_loadu_ps(src_ptr.add(i * 2));
            let v1 = _mm256_loadu_ps(src_ptr.add(i * 2 + 8));
            let l_mix = _mm256_shuffle_ps(v0, v1, 0x88);
            let r_mix = _mm256_shuffle_ps(v0, v1, 0xDD);
            let left = _mm256_castsi256_ps(_mm256_permute4x64_epi64(_mm256_castps_si256(l_mix), 0xD8));
            let right = _mm256_castsi256_ps(_mm256_permute4x64_epi64(_mm256_castps_si256(r_mix), 0xD8));
            _mm256_storeu_ps(left_out.add(i * 4).cast::<f32>(), left);
            _mm256_storeu_ps(right_out.add(i * 4).cast::<f32>(), right);
        }
        i += 8;
    }
    i
}

/// `VIVIVI_VOICE_LOG=<ms>`: every `ms`, a line per active stream with the
/// frames decoded for it since it was activated (`None`: deactivated).
#[cfg(feature = "diagnostics")]
fn opus_log(connection: *const Connection, stream: usize, frames: Option<u32>) {
    use std::collections::BTreeMap;
    use std::time::Instant;
    type Log = (Option<Instant>, BTreeMap<(usize, usize), u64>);
    static LOG: Mutex<Log> = Mutex::new((None, BTreeMap::new()));
    let Some(ms) = super::audio::voice_log_ms() else {
        return;
    };
    let mut log = LOG.lock().unwrap_or_else(|e| e.into_inner());
    let key = (connection as usize, stream);
    let Some(frames) = frames else {
        log.1.remove(&key);
        return;
    };
    *log.1.entry(key).or_default() += u64::from(frames);
    if log.0.is_some_and(|t| t.elapsed().as_millis() < ms) {
        return;
    }
    log.0 = Some(Instant::now());
    for (&(connection, stream), &frames) in &log.1 {
        tracing::info!(
            connection = format_args!("{connection:#x}"),
            stream,
            frames,
            "Opus stream position"
        );
    }
}

/// Returns the exact sample count per channel at 48 kHz encoded in an Opus
/// packet's RFC 6716 TOC header, or `None` if malformed.
#[inline]
fn opus_packet_samples_48k(packet: &[u8]) -> Option<usize> {
    let toc = *packet.first()?;
    let config = (toc >> 3) as usize;
    let frame_samples = if config < 12 {
        [480, 960, 1920, 2880][config & 3]
    } else if config < 16 {
        [480, 960][config & 1]
    } else {
        [120, 240, 480, 960][config & 3]
    };
    let frames = match toc & 3 {
        0 => 1,
        1 | 2 => 2,
        _ => {
            let count = (*packet.get(1)? & 0x3f) as usize;
            if count == 0 {
                return None;
            }
            count
        }
    };
    let total = frame_samples * frames;
    (total <= MAX_FRAMES).then_some(total)
}

/// Decodes one packet into the command's output buffer, keeping the frames
/// from `first_frame` on, at most `frame_count` of them.
fn process(decoder: &mut OpusDecoder, pcm: &mut [f32], options: u32, command: &Process, result: &mut ApuResult) {
    let channels = decoder.channels();
    let (input, input_length) = (command.input, command.input_length);
    let (output, output_length) = (command.output, command.output_length);
    result.input = input;
    result.input_length = input_length;
    result.output = output;
    if input.is_null() || output.is_null() || input_length == 0 {
        result.error = E_INVALIDARG;
        return;
    }
    // SAFETY: the title's packet in its connection memory.
    let packet = unsafe { std::slice::from_raw_parts(input, input_length as usize) };
    // Zero-copy direct decode into `command.output` when output is interleaved,
    // 4-byte aligned, starts at frame 0, and has room for the whole packet.
    let interleaved = options & DEINTERLEAVED_OUTPUT == 0 || channels == 1;
    if command.first_frame == 0
        && interleaved
        && cfg!(target_endian = "little")
        && (output as usize).is_multiple_of(4)
        && let Some(pkt_samples) = opus_packet_samples_48k(packet)
        && pkt_samples <= command.frame_count as usize
        && pkt_samples * channels * 4 <= output_length as usize
    {
        // SAFETY: `output` is non-null, 4-byte aligned, and holds at least
        // `pkt_samples * channels` f32 values inside connection memory.
        let direct_out = unsafe { std::slice::from_raw_parts_mut(output.cast::<f32>(), pkt_samples * channels) };
        match decoder.decode(packet, pkt_samples, direct_out) {
            Ok(decoded) => {
                let bytes = decoded * channels * 4;
                result.frames = decoded as u32;
                result.output_length = bytes as u32;
                return;
            }
            Err(_) => {
                result.error = BAD_PACKET;
                return;
            }
        }
    }
    let decoded = match decoder.decode(packet, MAX_FRAMES, pcm) {
        Ok(n) => n,
        Err(_) => {
            result.error = BAD_PACKET;
            return;
        }
    };
    let first = (command.first_frame as usize).min(decoded);
    let frames = (decoded - first)
        .min(command.frame_count as usize)
        .min(output_length as usize / (4 * channels));
    let kept = &pcm[first * channels..(first + frames) * channels];
    let bytes = frames * channels * 4;
    if bytes > 0 {
        // SAFETY: `output` is non-null and holds at least `bytes <= output_length` bytes;
        // writing raw bytes avoids requiring 4-byte alignment on the title's `*mut u8`.
        let out = unsafe { std::slice::from_raw_parts_mut(output, bytes) };
        if options & DEINTERLEAVED_OUTPUT != 0 && channels == 2 {
            // SAFETY: `output` holds at least `bytes == frames * 8` writable bytes,
            // non-overlapping with `kept`.
            unsafe {
                deinterleave_stereo_to_bytes(kept, output, output.add(frames * 4), frames);
            }
        } else if cfg!(target_endian = "little") {
            // SAFETY: `kept` is `bytes` bytes of little-endian f32 samples and
            // `output` is a valid non-overlapping buffer of at least `bytes` bytes.
            unsafe {
                std::ptr::copy_nonoverlapping(kept.as_ptr().cast::<u8>(), output, bytes);
            }
        } else {
            for (dst, &sample) in out.as_chunks_mut::<4>().0.iter_mut().zip(kept) {
                *dst = sample.to_le_bytes();
            }
        }
    }
    result.frames = frames as u32;
    result.output_length = bytes as u32;
}

pub extern "system" fn XApuDequeueResult(handle: *mut Connection, out: *mut ApuResult) -> HRESULT {
    if handle.is_null() || out.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: a connection from `XApuConnect`.
    let shared = &unsafe { &*handle }.shared;
    // Lock-free empty poll fast path: avoids contending on `shared.queue` with
    // worker threads while the title polls.
    if shared.ready_count.load(Ordering::Acquire) == 0 {
        #[cfg(windows)]
        super::audio::telemetry::OPUS_PENDING.hit();
        return PENDING_RESULTS;
    }
    let mut state = lock_queue(shared);
    let Some(result) = state.results.pop_front() else {
        #[cfg(windows)]
        super::audio::telemetry::OPUS_PENDING.hit();
        return PENDING_RESULTS;
    };
    shared.ready_count.fetch_sub(1, Ordering::AcqRel);
    let stream = result.id.stream as usize;
    shared.queued[stream].fetch_sub(1, Ordering::Release);
    state.dequeued = state.dequeued.wrapping_add(1);
    shared.dequeued_total.store(state.dequeued, Ordering::Release);
    // SAFETY: the title passes room for one result.
    unsafe { out.write_unaligned(result) };
    S_OK
}

pub extern "system" fn XApuGetResultCount(handle: *mut Connection, total: *mut u32) -> u32 {
    if handle.is_null() {
        return 0;
    }
    // SAFETY: a connection from `XApuConnect`.
    let shared = &unsafe { &*handle }.shared;
    let ready = shared.ready_count.load(Ordering::Acquire);
    if !total.is_null() {
        // SAFETY: optional out parameter.
        unsafe { total.write(shared.dequeued_total.load(Ordering::Acquire)) };
    }
    ready
}

pub(crate) fn module() -> HleModule {
    HleModule {
        name: "apu",
        dlls: &["xapu.dll"],
        exports: vec![
            hle_export!(XApuConnect),
            hle_export!(XApuDisconnect),
            hle_export!(XApuEnqueueCommand),
            hle_export!(XApuDequeueResult),
            hle_export!(XApuGetResultCount),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vivivi_opus::{Application, OpusEncoder};

    fn id(kind: u32, stream: u32) -> CommandId {
        CommandId {
            kind,
            stream,
            sequence: 7,
            options: 0,
            context: 0x1234,
        }
    }

    #[test]
    fn the_converter_follows_its_pitch() {
        // Pitch 1: the input as it is (behind by the one frame it needs).
        let mut c = Converter::new(1, 1.0);
        c.input.extend((0..100).map(|i| i as f32));
        assert_eq!(c.run(1.0, 0.0), 99);
        assert_eq!(c.output_slice(), (0..99).map(|i| i as f32).collect::<Vec<_>>());
        // Pitch 2: every other frame; half as many.
        let mut c = Converter::new(2, 2.0);
        c.input.extend((0..200).flat_map(|i| [i as f32, -(i as f32)]));
        c.run(2.0, 0.0);
        assert_eq!(c.output_len() / 2, 100);
        assert_eq!((c.output_slice()[2], c.output_slice()[3]), (2.0, -2.0));
        // Pitch 0.5: between frames, twice as many.
        let mut c = Converter::new(1, 0.5);
        c.input.extend([0.0, 1.0, 2.0]);
        c.run(0.5, 0.0);
        assert_eq!(c.output_slice(), [0.0, 0.5, 1.0, 1.5]);
        // A ramp moves the pitch by its rate per output frame, up to the target.
        let mut c = Converter::new(1, 1.0);
        c.input.extend(std::iter::repeat_n(0.0, 50));
        c.run(1.5, 0.01);
        assert!((c.pitch - 1.4).abs() < 0.02 || c.pitch == 1.5, "{}", c.pitch);
        c.input.extend(std::iter::repeat_n(0.0, 500));
        c.run(1.5, 0.01);
        assert_eq!(c.pitch, 1.5);
        // Pitches outside 1/8 to 8 are taken to the nearest.
        assert_eq!(Converter::new(1, 20.0).pitch, 8.0);
        // Flat output buffer compaction works cleanly across partial consumes.
        let mut c = Converter::new(2, 1.0);
        c.input.extend((0..3000).flat_map(|i| [i as f32, -(i as f32)]));
        assert_eq!(c.run(1.0, 0.0), 2999);
        assert_eq!(c.output_len(), 2999 * 2);
        c.consume_output(2100 * 2);
        assert_eq!(c.out_head, 0, "compacts past 4096 samples");
        assert_eq!(c.output_len(), 899 * 2);
        assert_eq!((c.output_slice()[0], c.output_slice()[1]), (2100.0, -2100.0));
    }

    #[test]
    fn avx2_stereo_deinterleave_matches_scalar_and_unaligned() {
        for frames in [0usize, 1, 7, 8, 9, 15, 16, 23, 64] {
            let src: Vec<f32> = (0..frames * 2).map(|i| (i as f32) * 0.25 - 10.0).collect();
            let mut buf = vec![0u8; frames * 8 + 7];
            let offset = 1usize; // intentionally misaligned
            let left_ptr = buf[offset..].as_mut_ptr();
            let right_ptr = buf[offset + frames * 4..].as_mut_ptr();
            unsafe {
                deinterleave_stereo_to_bytes(&src, left_ptr, right_ptr, frames);
            }
            for i in 0..frames {
                let l = f32::from_le_bytes(buf[offset + i * 4..offset + i * 4 + 4].try_into().unwrap());
                let r = f32::from_le_bytes(
                    buf[offset + frames * 4 + i * 4..offset + frames * 4 + i * 4 + 4].try_into().unwrap(),
                );
                assert_eq!((l, r), (src[i * 2], src[i * 2 + 1]), "frames={frames} i={i}");
            }
        }
    }

    fn connect(process: u32, chunk: u32, options: u32) -> (*mut Connection, *mut u8) {
        let input = ConnectInput { process, streams: 2, commands_per_stream: 4, memory: 0x4_0000, frames_per_output: chunk, options };
        let mut output = ConnectOutput { memory: std::ptr::null_mut(), result_event: std::ptr::null_mut() };
        let mut handle = std::ptr::null_mut();
        assert_eq!(XApuConnect(&input, &mut output, &mut handle), S_OK);
        (handle, output.memory.cast())
    }

    fn dequeue_wait(handle: *mut Connection) -> ApuResult {
        let mut result = std::mem::MaybeUninit::<ApuResult>::zeroed();
        loop {
            match XApuDequeueResult(handle, result.as_mut_ptr()) {
                S_OK => {
                    // SAFETY: written above.
                    return unsafe { result.assume_init() };
                }
                PENDING_RESULTS => std::thread::yield_now(),
                other => panic!("unexpected XApuDequeueResult status {other:#x}"),
            }
        }
    }

    fn run(handle: *mut Connection, command: *const CommandId) -> ApuResult {
        assert_eq!(XApuEnqueueCommand(handle, command, std::ptr::null_mut()), S_OK);
        dequeue_wait(handle)
    }

    fn activate(stream: u32, channels: u32, pitch: f32) -> Activate {
        Activate {
            id: id(ACTIVATE, stream),
            channels,
            init_length: 0,
            init: std::ptr::null(),
            start_pitch: pitch,
            processing_length: 0,
            processing: std::ptr::null_mut(),
        }
    }

    /// Float PCM converted at pitch 1 comes out in whole outputs of the
    /// connection's size, the rest kept; `Flush` gives out what there is.
    #[test]
    fn pcm_converts_in_whole_outputs() {
        // A converting kind needs an output size; decoding alone has none.
        let bad = ConnectInput { process: CONVERT_PCM, streams: 1, commands_per_stream: 1, memory: 0x1000, frames_per_output: 300, options: 0 };
        let mut out = ConnectOutput { memory: std::ptr::null_mut(), result_event: std::ptr::null_mut() };
        let mut h = std::ptr::null_mut();
        assert_eq!(XApuConnect(&bad, &mut out, &mut h), E_INVALIDARG);

        for deinterleaved in [false, true] {
            let options = if deinterleaved { DEINTERLEAVED_OUTPUT } else { 0 };
            let (handle, base) = connect(CONVERT_PCM, 256, options);
            let start = activate(0, 2, 1.0);
            let error = run(handle, (&raw const start).cast()).error;
            assert_eq!(error, S_OK);
            // 200 stereo frames: left counts up, right down.
            let frames = 200usize;
            let samples: Vec<f32> = (0..frames).flat_map(|i| [i as f32, -(i as f32)]).collect();
            // SAFETY: inside the connection memory.
            unsafe { std::ptr::copy_nonoverlapping(samples.as_ptr().cast::<u8>(), base, samples.len() * 4) };
            let mut command = Process {
                id: id(PROCESS, 0),
                pitch_ramp: 0.0,
                target_pitch: 1.0,
                first_frame: 0,
                frame_count: frames as u32,
                input_length: (samples.len() * 4) as u32,
                input: base,
                output_length: 256 * 2 * 4,
                output: base.wrapping_add(0x1_0000),
            };
            // 199 converted: less than an output, kept.
            let first = run(handle, (&raw const command).cast());
            let (error, given, state, data) = (first.error, first.frames, first.state, first.state_data);
            assert_eq!((error, given, state & NEED_MORE_INPUT), (S_OK, 0, NEED_MORE_INPUT));
            assert_eq!(data & 0xffff, 199, "converted and kept");
            // 399 converted: one output of 256 frames, 143 kept.
            let second = run(handle, (&raw const command).cast());
            let (given, state, data) = (second.frames, second.state, second.state_data);
            assert_eq!((given, state & OUTPUT_READY), (256, OUTPUT_READY));
            assert_eq!(data & 0xffff, 143);
            // SAFETY: the output just written.
            let pcm = unsafe { std::slice::from_raw_parts(base.wrapping_add(0x1_0000).cast::<f32>(), 512) };
            let frame = |i: usize| if deinterleaved { (pcm[i], pcm[256 + i]) } else { (pcm[2 * i], pcm[2 * i + 1]) };
            for i in [0, 1, 199, 200, 255] {
                assert_eq!(frame(i), ((i % 200) as f32, -((i % 200) as f32)), "frame {i}");
            }
            // Flush: the 143 kept (and what this command adds) at once.
            command.id.options = FLUSH;
            command.input_length = 0;
            let flushed = run(handle, (&raw const command).cast());
            let given = flushed.frames;
            assert_eq!(given, 143);
            assert_eq!(XApuDisconnect(handle), S_OK);
        }
    }

    /// Opus decoded and converted at pitch 2: half the frames, in outputs.
    #[test]
    fn decoded_opus_converts_at_its_pitch() {
        let tone: Vec<f32> = (0..960).map(|i| (i as f32 * 440.0 * std::f32::consts::TAU / 48_000.0).sin() * 0.5).collect();
        let mut encoder = OpusEncoder::new(48_000, 1, Application::Audio).unwrap();
        let mut packet = [0u8; 1500];
        let n = encoder.encode(&tone, 960, &mut packet).unwrap();
        let (handle, base) = connect(DECODE_CONVERT_OPUS, 480, 0);
        let start = activate(1, 1, 2.0);
        let error = run(handle, (&raw const start).cast()).error;
        assert_eq!(error, S_OK);
        // SAFETY: inside the connection memory.
        unsafe { std::ptr::copy_nonoverlapping(packet.as_ptr(), base, n) };
        let command = Process {
            id: id(PROCESS, 1),
            pitch_ramp: 0.0,
            target_pitch: 2.0,
            first_frame: 0,
            frame_count: u32::MAX,
            input_length: n as u32,
            input: base,
            output_length: 480 * 4,
            output: base.wrapping_add(0x1_0000),
        };
        // 960 frames at pitch 2: 480 out, one whole output.
        let result = run(handle, (&raw const command).cast());
        let (error, frames, pitch) = (result.error, result.frames, result.pitch);
        assert_eq!((error, frames, pitch), (S_OK, 480, 2.0));
        assert_eq!(XApuDisconnect(handle), S_OK);
    }

    #[test]
    fn decodes_opus_as_the_title_drives_it() {
        assert_eq!(size_of::<ApuResult>(), 0x50);
        // 256 mono/stereo streams, two commands each, as the title connects.
        let input = ConnectInput {
            process: DECODE_OPUS,
            streams: 256,
            commands_per_stream: 2,
            memory: 0x10_4000,
            frames_per_output: 0,
            options: 1,
        };
        let mut output = ConnectOutput {
            memory: std::ptr::null_mut(),
            result_event: std::ptr::null_mut(),
        };
        let mut handle = std::ptr::null_mut();
        assert_eq!(XApuConnect(&input, &mut output, &mut handle), S_OK);
        let base = output.memory.cast::<u8>();

        let activate = Activate {
            id: id(ACTIVATE, 3),
            channels: 2,
            init_length: 0,
            init: std::ptr::null(),
            start_pitch: 1.0,
            processing_length: 0,
            processing: std::ptr::null_mut(),
        };
        assert_eq!(
            XApuEnqueueCommand(handle, (&raw const activate).cast(), std::ptr::null_mut()),
            S_OK
        );

        // A 20 ms stereo packet of a 440 Hz tone.
        let tone: Vec<f32> = (0..960 * 2)
            .map(|i| ((i / 2) as f32 * 440.0 * std::f32::consts::TAU / 48_000.0).sin() * 0.5)
            .collect();
        let mut encoder = OpusEncoder::new(48_000, 2, Application::Audio).unwrap();
        let mut packet = [0u8; 1500];
        let n = encoder.encode(&tone, 960, &mut packet).unwrap();
        // SAFETY: inside the connection memory.
        unsafe { std::ptr::copy_nonoverlapping(packet.as_ptr(), base, n) };
        let process = Process {
            id: id(PROCESS, 3),
            pitch_ramp: 0.0,
            target_pitch: 1.0,
            first_frame: 0,
            frame_count: 960,
            input_length: n as u32,
            input: base,
            output_length: 0xf00 * 2,
            output: base.wrapping_add(0x14000),
        };
        let mut total = 0;
        assert_eq!(
            XApuEnqueueCommand(handle, (&raw const process).cast(), &mut total),
            S_OK
        );
        assert_eq!(total, 2);
        // Two results queued for stream 3: its queue is full.
        assert_eq!(
            XApuEnqueueCommand(handle, (&raw const process).cast(), &mut total),
            QUEUE_FULL
        );
        // Wait for async worker to finish both commands before checking result count.
        while XApuGetResultCount(handle, std::ptr::null_mut()) < 2 {
            std::thread::yield_now();
        }
        assert_eq!(XApuGetResultCount(handle, std::ptr::null_mut()), 2);

        let first = dequeue_wait(handle);
        let (kind, error, context) = (first.id.kind, first.error, first.id.context);
        assert_eq!((kind, error, context), (ACTIVATE, S_OK, 0x1234));
        let decoded = dequeue_wait(handle);
        let (kind, error, frames, length) = (
            decoded.id.kind,
            decoded.error,
            decoded.frames,
            decoded.output_length,
        );
        assert_eq!((kind, error, frames, length), (PROCESS, S_OK, 960, 960 * 8));
        // SAFETY: the decoder wrote 960 stereo frames there.
        let pcm =
            unsafe { std::slice::from_raw_parts(base.wrapping_add(0x14000).cast::<f32>(), 1920) };
        let energy: f32 = pcm.iter().map(|s| s * s).sum::<f32>() / 1920.0;
        assert!(energy > 0.01, "decoded a tone, energy {energy}");
        let mut result = std::mem::MaybeUninit::<ApuResult>::zeroed();
        assert_eq!(
            XApuDequeueResult(handle, result.as_mut_ptr()),
            PENDING_RESULTS
        );
        let mut dequeued = 0;
        assert_eq!(XApuGetResultCount(handle, &mut dequeued), 0);
        assert_eq!(dequeued, 2);

        // A process on a stream that was never activated fails in its result.
        let mut stray = process;
        stray.id.stream = 4;
        assert_eq!(
            XApuEnqueueCommand(handle, (&raw const stray).cast(), &mut total),
            S_OK
        );
        let error = dequeue_wait(handle).error;
        assert_eq!(error, INVALID_STREAM);
        assert_eq!(XApuDisconnect(handle), S_OK);
    }

    #[test]
    fn decodes_into_unaligned_output_interleaved_and_deinterleaved() {
        let tone: Vec<f32> = (0..960 * 2)
            .map(|i| {
                let phase = (i / 2) as f32 * std::f32::consts::TAU / 48_000.0;
                if i % 2 == 0 {
                    (phase * 440.0).sin() * 0.5
                } else {
                    (phase * 880.0).sin() * 0.25
                }
            })
            .collect();
        let mut encoder = OpusEncoder::new(48_000, 2, Application::Audio).unwrap();
        let mut packet = [0u8; 1500];
        let n = encoder.encode(&tone, 960, &mut packet).unwrap();

        for (options, deinterleaved) in [(0u32, false), (DEINTERLEAVED_OUTPUT, true)] {
            let input = ConnectInput {
                process: DECODE_OPUS,
                streams: 4,
                commands_per_stream: 4,
                memory: 0x4_0000,
                frames_per_output: 0,
                options,
            };
            let mut output = ConnectOutput {
                memory: std::ptr::null_mut(),
                result_event: std::ptr::null_mut(),
            };
            let mut handle = std::ptr::null_mut();
            assert_eq!(XApuConnect(&input, &mut output, &mut handle), S_OK);
            let base = output.memory.cast::<u8>();

            // Invalid channel counts fail cleanly without activating the stream.
            for bad_channels in [0u32, 3, u32::MAX] {
                let bad = Activate {
                    id: id(ACTIVATE, 0),
                    channels: bad_channels,
                    init_length: 0,
                    init: std::ptr::null(),
                    start_pitch: 1.0,
                    processing_length: 0,
                    processing: std::ptr::null_mut(),
                };
                assert_eq!(
                    XApuEnqueueCommand(handle, (&raw const bad).cast(), std::ptr::null_mut()),
                    S_OK
                );
                let err = dequeue_wait(handle).error;
                assert_eq!(err, E_INVALIDARG, "channels={bad_channels}");
            }

            // Activate two identical stereo decoders so aligned and unaligned outputs match bit-for-bit.
            for stream in [0u32, 1] {
                let activate = Activate {
                    id: id(ACTIVATE, stream),
                    channels: 2,
                    init_length: 0,
                    init: std::ptr::null(),
                    start_pitch: 1.0,
                    processing_length: 0,
                    processing: std::ptr::null_mut(),
                };
                assert_eq!(
                    XApuEnqueueCommand(handle, (&raw const activate).cast(), std::ptr::null_mut()),
                    S_OK
                );
                let err = dequeue_wait(handle).error;
                assert_eq!(err, S_OK);
            }

            // SAFETY: inside the connection memory.
            unsafe { std::ptr::copy_nonoverlapping(packet.as_ptr(), base, n) };
            let aligned_out = base.wrapping_add(0x10000);
            let unaligned_out = base.wrapping_add(0x20001); // 1 mod 4: misaligned for f32

            for (stream, out_ptr, frame_count) in [
                (0u32, aligned_out, 960u32),
                (1u32, unaligned_out, 960u32),
                (1u32, base.wrapping_add(0x30003), 0u32), // zero frames at misaligned ptr
            ] {
                let proc_cmd = Process {
                    id: id(PROCESS, stream),
                    pitch_ramp: 0.0,
                    target_pitch: 1.0,
                    first_frame: 0,
                    frame_count,
                    input_length: n as u32,
                    input: base,
                    output_length: 960 * 8,
                    output: out_ptr,
                };
                assert_eq!(
                    XApuEnqueueCommand(handle, (&raw const proc_cmd).cast(), std::ptr::null_mut()),
                    S_OK
                );
                let decoded = dequeue_wait(handle);
                let (err, frames, len) = (decoded.error, decoded.frames, decoded.output_length);
                assert_eq!((err, frames, len), (S_OK, frame_count, frame_count * 8));
            }

            // SAFETY: both output regions are inside connection memory and hold 960 * 8 bytes.
            let (aligned_bytes, unaligned_bytes) = unsafe {
                (
                    std::slice::from_raw_parts(aligned_out, 960 * 8),
                    std::slice::from_raw_parts(unaligned_out, 960 * 8),
                )
            };
            assert_eq!(
                unaligned_bytes, aligned_bytes,
                "unaligned output must match aligned output (deinterleaved={deinterleaved})"
            );
            let samples: Vec<f32> = unaligned_bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| f32::from_le_bytes(*c))
                .collect();
            let energy: f32 = samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32;
            assert!(
                energy > 0.01,
                "expected decoded tone (deinterleaved={deinterleaved}), energy={energy}"
            );
            assert_eq!(XApuDisconnect(handle), S_OK);
        }
    }
}

/// Sizes and offsets as the console lays them out.
#[cfg(test)]
mod abi {
    use super::*;

    #[test]
    fn layouts_match_the_console() {
        assert_layout!(ConnectInput, 24, {
            process: 0, streams: 4, commands_per_stream: 8, memory: 12, frames_per_output: 16, options: 20,
        });
        assert_layout!(ConnectOutput, 16, { memory: 0, result_event: 8 });
        assert_layout!(CommandId, 24, { kind: 0, stream: 4, sequence: 8, options: 12, context: 16 });
        assert_layout!(Activate, 56, {
            id: 0, channels: 24, init_length: 28, init: 32, start_pitch: 40, processing_length: 44,
            processing: 48,
        });
        assert_layout!(Process, 64, {
            id: 0, pitch_ramp: 24, target_pitch: 28, first_frame: 32, frame_count: 36,
            input_length: 40, input: 44, output_length: 52, output: 56,
        });
        assert_layout!(ApuResult, 80, {
            id: 0, state: 24, state_data: 28, usec: 36, error: 44, frames: 48, output_length: 52,
            output: 56, pitch: 64, input_length: 68, input: 72,
        });
    }
}
