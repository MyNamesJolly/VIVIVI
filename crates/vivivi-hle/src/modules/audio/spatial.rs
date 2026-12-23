//! Windows spatial-audio diagnostics and 5.1 Side->Back channel remap.
//! On 6-channel Windows 5.1 endpoints configured as Back L/R (`dwChannelMask == 0x3F`,
//! no Side speakers), Windows Sonic/Spatial Audio discards `AudioObjectType_SideLeft` (0x20)
//! and `AudioObjectType_SideRight` (0x40) unless relabeled to `BackLeft` (0x80) / `BackRight` (0x100).
//! Stereo, 5.1-side (0x60F), 7.1 (0x63F), and Atmos/Spatial endpoints are left untouched.

use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::mem::{ManuallyDrop, offset_of};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use super::{E_FAIL_HR, Guid, Hook, IID_AUDIO_CLIENT, Obj, ole, release, table};
use crate::modules::audio::telemetry;

const IID_SPATIAL_AUDIO_CLIENT: Guid = Guid {
    d1: 0xBBF8_E066,
    d2: 0xAAAA,
    d3: 0x49BE,
    d4: [0x9A, 0x4D, 0xFD, 0x2A, 0x85, 0x8E, 0xA2, 0x7F],
};
const IID_SPATIAL_AUDIO_OBJECT_RENDER_STREAM: Guid = Guid {
    d1: 0xBAB5_F473,
    d2: 0xB423,
    d3: 0x477B,
    d4: [0x85, 0xF5, 0xB5, 0xA3, 0x32, 0xA0, 0x41, 0x53],
};

#[repr(C)]
#[derive(Clone, Copy)]
struct Blob {
    cb_size: u32,
    p_blob_data: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PropVariantBlob {
    vt: u16,
    w_reserved1: u16,
    w_reserved2: u16,
    w_reserved3: u16,
    blob: Blob,
}

#[repr(C, packed(1))]
#[derive(Clone, Copy)]
struct WaveFormatEx {
    w_format_tag: u16,
    n_channels: u16,
    n_samples_per_sec: u32,
    n_avg_bytes_per_sec: u32,
    n_block_align: u16,
    w_bits_per_sample: u16,
    cb_size: u16,
}

#[repr(C, packed(1))]
#[derive(Clone, Copy)]
struct WaveFormatExtensible {
    format: WaveFormatEx,
    w_valid_bits_per_sample: u16,
    dw_channel_mask: u32,
    sub_format: Guid,
}

#[repr(C, packed(1))]
struct SpatialAudioObjectRenderStreamActivationParams {
    object_format: *const WaveFormatEx,
    static_object_type_mask: i32,
    min_dynamic_object_count: u32,
    max_dynamic_object_count: u32,
    category: i32,
    event_handle: *mut c_void,
    notify_object: *mut c_void,
}

const VT_BLOB: u16 = 65;

type Activate =
    unsafe extern "system" fn(Obj, *const Guid, u32, *const PropVariantBlob, *mut Obj) -> i32;
type ActivateStream =
    unsafe extern "system" fn(Obj, *const PropVariantBlob, *const Guid, *mut Obj) -> i32;
type Begin = unsafe extern "system" fn(Obj, *mut u32, *mut u32) -> i32;
type End = unsafe extern "system" fn(Obj) -> i32;
type ActivateObject = unsafe extern "system" fn(Obj, i32, *mut Obj) -> i32;
type GetBuffer = unsafe extern "system" fn(Obj, *mut *mut u8, *mut u32) -> i32;
type AddRef = unsafe extern "system" fn(Obj) -> u32;
type MixFormat = unsafe extern "system" fn(Obj, *mut *mut WaveFormatEx) -> i32;
type CoTaskMemFreeFn = unsafe extern "system" fn(*const c_void);

// Verified COM vtable slot indices (IUnknown occupies slots 0..=2).
const ACTIVATE: usize = 3; // IMMDevice::Activate
const MIX_FORMAT: usize = 8; // IAudioClient::GetMixFormat
const ACTIVATE_STREAM: usize = 10; // ISpatialAudioClient::ActivateSpatialAudioStream
const GET_BUFFER: usize = 3; // ISpatialAudioObjectBase::GetBuffer
const BEGIN: usize = 8; // ISpatialAudioObjectRenderStreamBase::BeginUpdatingAudioObjects
const END: usize = 9; // ISpatialAudioObjectRenderStreamBase::EndUpdatingAudioObjects
const ACTIVATE_OBJECT: usize = 10; // ISpatialAudioObjectRenderStream::ActivateSpatialAudioObject

static DEVICE: Hook = Hook::new();
static CLIENT: Hook = Hook::new();
static STREAM_BEGIN: Hook = Hook::new();
static STREAM_END: Hook = Hook::new();
static STREAM_OBJECT: Hook = Hook::new();
static OBJECT_BUFFER: Hook = Hook::new();

const WAVE_FORMAT_EXTENSIBLE: u16 = 0xFFFE;
const SPEAKER_51_BACK_MASK: u32 = 0x3F;
const AUDIO_OBJECT_SIDE_LEFT: i32 = 0x20;
const AUDIO_OBJECT_SIDE_RIGHT: i32 = 0x40;
const AUDIO_OBJECT_BACK_LEFT: i32 = 0x80;
const AUDIO_OBJECT_BACK_RIGHT: i32 = 0x100;
const AUDIO_OBJECT_SIDES: i32 = AUDIO_OBJECT_SIDE_LEFT | AUDIO_OBJECT_SIDE_RIGHT;
const AUDIO_OBJECT_BACKS: i32 = AUDIO_OBJECT_BACK_LEFT | AUDIO_OBJECT_BACK_RIGHT;
const MAX_ACTIVATION_BLOB_BYTES: usize = 64 * 1024;

fn co_task_mem_free(ptr: *const c_void) {
    static FREE: OnceLock<Option<CoTaskMemFreeFn>> = OnceLock::new();
    let free = *FREE.get_or_init(|| {
        let addr = ole(b"CoTaskMemFree\0");
        // SAFETY: `CoTaskMemFree` has the `CoTaskMemFreeFn` signature.
        (addr != 0).then(|| unsafe { std::mem::transmute::<usize, CoTaskMemFreeFn>(addr) })
    });
    if let Some(f) = free {
        // SAFETY: pointer allocated by COM (`GetMixFormat`).
        unsafe { f(ptr) };
    }
}

fn is_51_back_endpoint(channels: u16, format_tag: u16, cb_size: u16, channel_mask: u32) -> bool {
    channels == 6
        && format_tag == WAVE_FORMAT_EXTENSIBLE
        && cb_size >= 22
        && channel_mask == SPEAKER_51_BACK_MASK
}

fn remap_static_mask_for_51_back(mask: i32, endpoint_is_51_back: bool) -> Option<i32> {
    if endpoint_is_51_back
        && (mask & AUDIO_OBJECT_SIDES) == AUDIO_OBJECT_SIDES
        && (mask & AUDIO_OBJECT_BACKS) == 0
    {
        Some((mask & !AUDIO_OBJECT_SIDES) | AUDIO_OBJECT_BACKS)
    } else {
        None
    }
}

fn remap_object_kind_for_51_back(kind: i32, relabeled: bool) -> i32 {
    if !relabeled {
        return kind;
    }
    match kind {
        AUDIO_OBJECT_SIDE_LEFT => AUDIO_OBJECT_BACK_LEFT,
        AUDIO_OBJECT_SIDE_RIGHT => AUDIO_OBJECT_BACK_RIGHT,
        other => other,
    }
}

fn remap_51_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        !std::env::var("VIVIVI_AUDIO_51_REMAP")
            .ok()
            .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"))
    })
}

fn pcm_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var("VIVIVI_AUDIO_SPATIAL_PCM").is_ok_and(|value| value.trim() == "1")
    })
}

// The rates are looked up at activation and when the render thread starts
// updating a stream. The small ring is bounded even across endpoint changes.
struct RecentRates {
    values: [(usize, u32); 8],
    next: usize,
}

impl RecentRates {
    const fn new() -> Mutex<Self> {
        Mutex::new(Self {
            values: [(0, 0); 8],
            next: 0,
        })
    }

    fn insert(&mut self, obj: Obj, rate: u32) {
        let key = obj as usize;
        if let Some(entry) = self.values.iter_mut().find(|(id, _)| *id == key) {
            entry.1 = rate;
        } else {
            self.values[self.next] = (key, rate);
            self.next = (self.next + 1) % self.values.len();
        }
    }

    fn get(&self, obj: Obj) -> u32 {
        self.values
            .iter()
            .find(|(id, _)| *id == obj as usize)
            .map_or(0, |(_, rate)| *rate)
    }
}

struct RecentFlags {
    values: [(usize, bool); 8],
    next: usize,
}

impl RecentFlags {
    const fn new() -> Mutex<Self> {
        Mutex::new(Self {
            values: [(0, false); 8],
            next: 0,
        })
    }

    fn set(&mut self, obj: Obj, value: bool) {
        let key = obj as usize;
        if let Some(entry) = self.values.iter_mut().find(|(id, _)| *id == key) {
            entry.1 = value;
        } else {
            self.values[self.next] = (key, value);
            self.next = (self.next + 1) % self.values.len();
        }
    }

    fn get(&self, obj: Obj) -> bool {
        self.values
            .iter()
            .find(|(id, _)| *id == obj as usize)
            .is_some_and(|(_, value)| *value)
    }
}

static ENDPOINT_RATE: Mutex<RecentRates> = RecentRates::new();
static ENDPOINT_IS_51_BACK: Mutex<RecentFlags> = RecentFlags::new();
static STREAM_RATE: Mutex<RecentRates> = RecentRates::new();
static RELABELED_STREAMS: Mutex<RecentFlags> = RecentFlags::new();

pub(super) fn install(device: Obj) -> bool {
    // SAFETY: the probe passes its live IMMDevice.
    DEVICE.install(
        unsafe { table(device) },
        ACTIVATE,
        activate as Activate as usize,
    )
}

unsafe extern "system" fn activate(
    this: Obj,
    iid: *const Guid,
    context: u32,
    params: *const PropVariantBlob,
    out: *mut Obj,
) -> i32 {
    // SAFETY: this hook is installed only on IMMDevice::Activate.
    unsafe {
        let Some(address) = DEVICE.original(table(this)) else {
            return E_FAIL_HR;
        };
        let original = std::mem::transmute::<usize, Activate>(address);
        let hr = original(this, iid, context, params, out);
        if hr >= 0
            && iid.as_ref() == Some(&IID_SPATIAL_AUDIO_CLIENT)
            && !out.is_null()
            && !(*out).is_null()
        {
            let info = endpoint_info(original, this, context);
            ENDPOINT_RATE
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(*out, info.rate);
            ENDPOINT_IS_51_BACK
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .set(*out, info.is_51_back);
            if !CLIENT.install(
                table(*out),
                ACTIVATE_STREAM,
                activate_stream as ActivateStream as usize,
            ) {
                tracing::warn!("audio spatial client: diagnostics hook unavailable");
            }
        }
        hr
    }
}

#[derive(Clone, Copy, Default)]
struct EndpointInfo {
    rate: u32,
    is_51_back: bool,
}

unsafe fn endpoint_info(activate: Activate, device: Obj, context: u32) -> EndpointInfo {
    let mut audio_client = std::ptr::null_mut();
    // SAFETY: GetMixFormat on an IAudioClient from this same endpoint.
    unsafe {
        if activate(
            device,
            &IID_AUDIO_CLIENT,
            context,
            std::ptr::null(),
            &mut audio_client,
        ) < 0
            || audio_client.is_null()
        {
            return EndpointInfo::default();
        }
        let mix_format =
            std::mem::transmute::<usize, MixFormat>(*table(audio_client).add(MIX_FORMAT));
        let mut format = std::ptr::null_mut();
        let info = if mix_format(audio_client, &mut format) >= 0 && !format.is_null() {
            let rate = std::ptr::addr_of!((*format).n_samples_per_sec).read_unaligned();
            let channels = std::ptr::addr_of!((*format).n_channels).read_unaligned();
            let tag = std::ptr::addr_of!((*format).w_format_tag).read_unaligned();
            let cb_size = std::ptr::addr_of!((*format).cb_size).read_unaligned();
            let mask = if tag == WAVE_FORMAT_EXTENSIBLE && cb_size >= 22 {
                let ext = format.cast::<WaveFormatExtensible>();
                std::ptr::addr_of!((*ext).dw_channel_mask).read_unaligned()
            } else {
                0
            };
            EndpointInfo {
                rate,
                is_51_back: is_51_back_endpoint(channels, tag, cb_size, mask),
            }
        } else {
            EndpointInfo::default()
        };
        if !format.is_null() {
            co_task_mem_free(format.cast());
        }
        release(audio_client);
        info
    }
}

#[derive(Default)]
struct Format {
    rate: u32,
    channels: u16,
    bits: u16,
    tag: u16,
    static_objects: u32,
    min_dynamic: u32,
    max_dynamic: u32,
}

unsafe fn stream_format(params: *const PropVariantBlob) -> Option<Format> {
    // SAFETY: a successful call for the ordinary render stream on this
    // interface accepts a VT_BLOB with the documented activation parameters.
    unsafe {
        let params = params.as_ref()?;
        if params.vt != VT_BLOB {
            return None;
        }
        let blob = params.blob;
        if (blob.cb_size as usize) < size_of::<SpatialAudioObjectRenderStreamActivationParams>()
            || blob.p_blob_data.is_null()
        {
            return None;
        }
        let activation = blob
            .p_blob_data
            .cast::<SpatialAudioObjectRenderStreamActivationParams>();
        let wave = std::ptr::addr_of!((*activation).object_format)
            .read_unaligned()
            .as_ref()?;
        let rate = std::ptr::addr_of!(wave.n_samples_per_sec).read_unaligned();
        let channels = std::ptr::addr_of!(wave.n_channels).read_unaligned();
        let bits = std::ptr::addr_of!(wave.w_bits_per_sample).read_unaligned();
        let tag = std::ptr::addr_of!(wave.w_format_tag).read_unaligned();
        let static_mask = std::ptr::addr_of!((*activation).static_object_type_mask).read_unaligned();
        let min_dynamic = std::ptr::addr_of!((*activation).min_dynamic_object_count).read_unaligned();
        let max_dynamic = std::ptr::addr_of!((*activation).max_dynamic_object_count).read_unaligned();
        Some(Format {
            rate,
            channels,
            bits,
            tag,
            static_objects: (static_mask as u32).count_ones(),
            min_dynamic,
            max_dynamic,
        })
    }
}

/// Attempts to copy a `VT_BLOB` activation `PROPVARIANT` and remap `SideLeft|SideRight`
/// (`0x60`) to `BackLeft|BackRight` (`0x180`) for 6-channel `0x3F` 5.1 endpoints.
/// Returns `(copied_blob_storage, non_dropping_propvariant_copy, orig_mask, new_mask)`.
unsafe fn try_build_51_back_params(
    params: *const PropVariantBlob,
    endpoint_is_51_back: bool,
) -> Option<(Vec<u8>, ManuallyDrop<PropVariantBlob>, i32, i32)> {
    if !endpoint_is_51_back || !remap_51_enabled() {
        return None;
    }
    // SAFETY: inspect caller's PROPVARIANT blob without taking ownership.
    unsafe {
        let raw = params.as_ref()?;
        if raw.vt != VT_BLOB {
            return None;
        }
        let blob = raw.blob;
        let len = blob.cb_size as usize;
        if len < size_of::<SpatialAudioObjectRenderStreamActivationParams>()
            || len > MAX_ACTIVATION_BLOB_BYTES
            || blob.p_blob_data.is_null()
        {
            return None;
        }
        let mask_offset = offset_of!(
            SpatialAudioObjectRenderStreamActivationParams,
            static_object_type_mask
        );
        let orig_mask = blob
            .p_blob_data
            .add(mask_offset)
            .cast::<i32>()
            .read_unaligned();
        let new_mask = remap_static_mask_for_51_back(orig_mask, true)?;

        let mut copy = std::slice::from_raw_parts(blob.p_blob_data, len).to_vec();
        copy.as_mut_ptr()
            .add(mask_offset)
            .cast::<i32>()
            .write_unaligned(new_mask);

        // Shallow bit-copy wrapped in `ManuallyDrop` so cleanup never runs on our
        // stack copy (the caller owns the real PROPVARIANT; `copy` owns the temporary
        // blob buffer for the duration of `original(...)`).
        let mut modified = ManuallyDrop::new(std::ptr::read(raw));
        modified.blob.p_blob_data = copy.as_mut_ptr();
        Some((copy, modified, orig_mask, new_mask))
    }
}

unsafe extern "system" fn activate_stream(
    this: Obj,
    params: *const PropVariantBlob,
    iid: *const Guid,
    out: *mut Obj,
) -> i32 {
    // SAFETY: this hook is installed only on ISpatialAudioClient's slot.
    unsafe {
        let Some(address) = CLIENT.original(table(this)) else {
            return E_FAIL_HR;
        };
        let original = std::mem::transmute::<usize, ActivateStream>(address);
        let is_render_stream = iid.as_ref() == Some(&IID_SPATIAL_AUDIO_OBJECT_RENDER_STREAM);
        let endpoint_is_51_back = is_render_stream
            && ENDPOINT_IS_51_BACK
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(this);

        let mut relabeled = false;
        let mut mask_remap: Option<(i32, i32)> = None;
        let hr = if let Some((_blob_storage, modified, orig_mask, new_mask)) =
            try_build_51_back_params(params, endpoint_is_51_back)
        {
            let relabeled_hr = original(this, &*modified, iid, out);
            if relabeled_hr >= 0 {
                relabeled = true;
                mask_remap = Some((orig_mask, new_mask));
                relabeled_hr
            } else {
                tracing::warn!(
                    hresult = format_args!("{:#010x}", relabeled_hr as u32),
                    orig_mask = format_args!("{orig_mask:#x}"),
                    new_mask = format_args!("{new_mask:#x}"),
                    "audio spatial stream: 5.1 Side->Back relabeled activation failed; falling back to original mask"
                );
                original(this, params, iid, out)
            }
        } else {
            original(this, params, iid, out)
        };

        if hr >= 0 && is_render_stream && !out.is_null() && !(*out).is_null() {
            let format = stream_format(params).unwrap_or_default();
            let endpoint_rate = ENDPOINT_RATE
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(this);
            STREAM_RATE
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(*out, format.rate);
            RELABELED_STREAMS
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .set(*out, relabeled);
            let end_hooked = STREAM_END.install(table(*out), END, end as End as usize);
            let observed =
                end_hooked && STREAM_BEGIN.install(table(*out), BEGIN, begin as Begin as usize);
            let need_object_hook = relabeled || (observed && pcm_enabled());
            let object_hooked = need_object_hook
                && STREAM_OBJECT.install(
                    table(*out),
                    ACTIVATE_OBJECT,
                    activate_object as ActivateObject as usize,
                );
            if relabeled && !object_hooked {
                tracing::warn!(
                    "audio spatial stream: 5.1 Side->Back ActivateSpatialAudioObject hook unavailable"
                );
            }
            let pcm_observed = observed && pcm_enabled() && object_hooked;
            tracing::info!(
                stream_rate = format.rate,
                endpoint_rate,
                channels = format.channels,
                bits = format.bits,
                format_tag = format.tag,
                static_objects = format.static_objects,
                min_dynamic = format.min_dynamic,
                max_dynamic = format.max_dynamic,
                endpoint_is_51_back,
                relabeled_51_back = relabeled,
                remapped_mask = ?mask_remap.map(|(from, to)| format!("{from:#x}->{to:#x}")),
                observed,
                pcm_observed,
                "audio spatial stream activated"
            );
        }
        hr
    }
}

unsafe extern "system" fn activate_object(this: Obj, kind: i32, out: *mut Obj) -> i32 {
    // SAFETY: installed only on the recognized spatial render-stream slot.
    unsafe {
        let Some(address) = STREAM_OBJECT.original(table(this)) else {
            return E_FAIL_HR;
        };
        let original = std::mem::transmute::<usize, ActivateObject>(address);
        let relabeled = RELABELED_STREAMS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(this);
        let effective_kind = remap_object_kind_for_51_back(kind, relabeled);
        let hr = original(this, effective_kind, out);
        if hr >= 0
            && pcm_enabled()
            && !out.is_null()
            && !(*out).is_null()
            && !OBJECT_BUFFER.install(table(*out), GET_BUFFER, get_buffer as GetBuffer as usize)
        {
            tracing::warn!("audio spatial object: PCM diagnostic hook unavailable");
        }
        hr
    }
}

struct ObjectBuffer {
    object: Obj,
    data: *const u8,
    len: usize,
}

impl Drop for ObjectBuffer {
    fn drop(&mut self) {
        // SAFETY: GetBuffer retained the object with AddRef on this thread.
        unsafe { release(self.object) };
    }
}

const MAX_OBJECTS: usize = 64;
const MAX_OBJECT_BYTES: usize = 16 * 1024;

struct PcmUpdate {
    stream: Obj,
    buffers: [Option<ObjectBuffer>; MAX_OBJECTS],
    incomplete: bool,
}

thread_local! {
    static PCM_UPDATE: RefCell<Option<PcmUpdate>> = const { RefCell::new(None) };
}

unsafe extern "system" fn get_buffer(this: Obj, data: *mut *mut u8, len: *mut u32) -> i32 {
    // SAFETY: from ISpatialAudioObject::GetBuffer, with its original arguments.
    let hr = unsafe {
        let Some(address) = OBJECT_BUFFER.original(table(this)) else {
            return E_FAIL_HR;
        };
        let original = std::mem::transmute::<usize, GetBuffer>(address);
        original(this, data, len)
    };
    PCM_UPDATE.with(|cell| {
        let mut update = cell.borrow_mut();
        let Some(update) = update.as_mut() else {
            return;
        };
        if hr < 0 || data.is_null() || len.is_null() {
            update.incomplete = true;
            return;
        }
        // SAFETY: successful GetBuffer initializes both outputs.
        let (data, len) = unsafe { (data.read(), len.read() as usize) };
        if data.is_null() || len == 0 || len > MAX_OBJECT_BYTES {
            update.incomplete = true;
            return;
        }
        if let Some(same) = update
            .buffers
            .iter_mut()
            .flatten()
            .find(|buffer| buffer.object == this)
        {
            same.data = data;
            same.len = len;
        } else if let Some(slot) = update.buffers.iter_mut().find(|slot| slot.is_none()) {
            // SAFETY: IUnknown::AddRef in slot 1 retains the object until End.
            unsafe { std::mem::transmute::<usize, AddRef>(*table(this).add(1))(this) };
            *slot = Some(ObjectBuffer {
                object: this,
                data,
                len,
            });
        } else {
            update.incomplete = true;
        }
    });
    hr
}

#[derive(Clone, Copy)]
struct Cycle {
    stream: Obj,
    rate: u32,
    begin: Instant,
    period_us: u64,
    in_update: bool,
}

thread_local! {
    static CYCLE: Cell<Option<Cycle>> = const { Cell::new(None) };
}

fn period_us(rate: u32, frames: u32) -> u64 {
    (u64::from(frames) * 1_000_000)
        .checked_div(u64::from(rate))
        .unwrap_or(0)
}

unsafe extern "system" fn begin(this: Obj, available: *mut u32, frames: *mut u32) -> i32 {
    // SAFETY: the original and the out parameters belong to this COM method.
    let hr = unsafe {
        let Some(address) = STREAM_BEGIN.original(table(this)) else {
            return E_FAIL_HR;
        };
        let original = std::mem::transmute::<usize, Begin>(address);
        original(this, available, frames)
    };
    if hr < 0 {
        telemetry::SPATIAL_BEGIN_ERROR.hit();
        return hr;
    }
    if frames.is_null() {
        return hr;
    }
    // SAFETY: the successful call initialized the frame count.
    let frames = unsafe { frames.read() };
    telemetry::SPATIAL_UPDATES.hit();
    if frames == 0 {
        telemetry::SPATIAL_ZERO_FRAMES.hit();
    }
    if pcm_enabled() {
        let next = PcmUpdate {
            stream: this,
            buffers: [const { None }; MAX_OBJECTS],
            incomplete: false,
        };
        let previous = PCM_UPDATE.with(|cell| cell.replace(Some(next)));
        drop(previous);
    }
    let now = Instant::now();
    CYCLE.with(|cell| {
        let same = cell.get().filter(|c| c.stream == this);
        let rate = same.map_or_else(
            || {
                STREAM_RATE
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .get(this)
            },
            |c| c.rate,
        );
        if let Some(previous) = same {
            let gap = now.saturating_duration_since(previous.begin).as_micros() as u64;
            if previous.period_us != 0 && gap > previous.period_us * 3 / 2 && gap < 1_000_000 {
                telemetry::SPATIAL_GAP.record(gap);
            }
        }
        let period_us = period_us(rate, frames);
        cell.set(Some(Cycle {
            stream: this,
            rate,
            begin: now,
            period_us,
            in_update: true,
        }));
    });
    hr
}

unsafe extern "system" fn end(this: Obj) -> i32 {
    let pcm = if pcm_enabled() {
        PCM_UPDATE.with(|cell| {
            let mut slot = cell.borrow_mut();
            if slot.as_ref().is_some_and(|cycle| cycle.stream == this) {
                slot.take()
            } else {
                None
            }
        })
    } else {
        None
    };
    // GetBuffer's pointer is valid only until End. Sample only completed
    // application writes in this opt-in diagnostic, before calling End.
    let zero = pcm
        .as_ref()
        .filter(|update| !update.incomplete && update.buffers[0].is_some())
        .map(|update| {
            update.buffers.iter().flatten().all(|buffer| {
                // SAFETY: this is the active pass, and GetBuffer supplied this
                // bounded range. Retained objects stay alive through End.
                unsafe { std::slice::from_raw_parts(buffer.data, buffer.len) }
                    .iter()
                    .all(|&byte| byte == 0)
            })
        });
    // SAFETY: this hook is installed only on the base render stream end slot.
    let hr = unsafe {
        let Some(address) = STREAM_END.original(table(this)) else {
            return E_FAIL_HR;
        };
        let original = std::mem::transmute::<usize, End>(address);
        original(this)
    };
    drop(pcm);
    if let Some(zero) = zero.filter(|_| hr >= 0) {
        telemetry::SPATIAL_PCM_OBSERVED.hit();
        if zero {
            telemetry::SPATIAL_PCM_ZERO.hit();
        }
    }
    if hr < 0 {
        telemetry::SPATIAL_END_ERROR.hit();
    }
    CYCLE.with(|cell| {
        if let Some(mut cycle) = cell.get().filter(|c| c.stream == this && c.in_update) {
            let elapsed = cycle.begin.elapsed().as_micros() as u64;
            if cycle.period_us != 0 && elapsed > cycle.period_us {
                telemetry::SPATIAL_LATE_UPDATE.record(elapsed);
            }
            cycle.in_update = false;
            cell.set(Some(cycle));
        }
    });
    hr
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn win32_spatial_abi_layouts_match_windows_x64() {
        assert_eq!(size_of::<PropVariantBlob>(), 24);
        assert_eq!(offset_of!(PropVariantBlob, blob), 8);
        assert_eq!(offset_of!(Blob, p_blob_data), 8);
        assert_eq!(size_of::<WaveFormatEx>(), 18);
        assert_eq!(size_of::<WaveFormatExtensible>(), 40);
        assert_eq!(offset_of!(WaveFormatExtensible, dw_channel_mask), 20);
        assert_eq!(size_of::<SpatialAudioObjectRenderStreamActivationParams>(), 40);
        assert_eq!(
            offset_of!(SpatialAudioObjectRenderStreamActivationParams, static_object_type_mask),
            8
        );
    }

    #[test]
    fn spatial_period_comes_from_the_stream_format_and_frames() {
        assert_eq!(period_us(48_000, 480), 10_000);
        assert_eq!(period_us(44_100, 441), 10_000);
        assert_eq!(period_us(48_000, 0), 0);
        assert_eq!(period_us(0, 480), 0);
    }

    #[test]
    fn endpoint_51_back_detection_matches_only_6ch_0x3f_extensible() {
        // Stereo (2ch, 0x3) -> untouched.
        assert!(!is_51_back_endpoint(2, WAVE_FORMAT_EXTENSIBLE, 22, 0x3));
        // Standard Windows 5.1 back-channel layout (6ch, 0x3F) -> matches.
        assert!(is_51_back_endpoint(6, WAVE_FORMAT_EXTENSIBLE, 22, 0x3F));
        assert!(is_51_back_endpoint(6, WAVE_FORMAT_EXTENSIBLE, 40, 0x3F));
        // 5.1 side-channel layout (6ch, 0x60F) -> untouched.
        assert!(!is_51_back_endpoint(6, WAVE_FORMAT_EXTENSIBLE, 22, 0x60F));
        // 7.1 surround (8ch, 0x63F) -> untouched.
        assert!(!is_51_back_endpoint(8, WAVE_FORMAT_EXTENSIBLE, 22, 0x63F));
        // Non-extensible PCM or truncated cbSize -> untouched.
        assert!(!is_51_back_endpoint(6, 1, 22, 0x3F));
        assert!(!is_51_back_endpoint(6, WAVE_FORMAT_EXTENSIBLE, 18, 0x3F));
    }

    #[test]
    fn static_mask_and_object_remap_preserve_stereo_51_side_and_71() {
        // 5.1 static mask with FL|FR|FC|LFE|SideL|SideR (0x7F) on 0x3F endpoint -> remaps 0x60 -> 0x180 (0x19F).
        let mask_51_side = 0x02 | 0x04 | 0x08 | 0x10 | AUDIO_OBJECT_SIDES;
        let expected_51_back = 0x02 | 0x04 | 0x08 | 0x10 | AUDIO_OBJECT_BACKS;
        assert_eq!(
            remap_static_mask_for_51_back(mask_51_side, true),
            Some(expected_51_back)
        );
        // Same mask on non-0x3F endpoint (stereo, 5.1-side 0x60F, 7.1 0x63F, Atmos) -> untouched.
        assert_eq!(remap_static_mask_for_51_back(mask_51_side, false), None);
        // 7.1 mask already containing BackL|BackR (0x180) -> untouched even if endpoint is 0x3F.
        let mask_71 = mask_51_side | AUDIO_OBJECT_BACKS;
        assert_eq!(remap_static_mask_for_51_back(mask_71, true), None);
        // Stereo / quad without both side bits -> untouched.
        assert_eq!(remap_static_mask_for_51_back(0x02 | 0x04, true), None);
        assert_eq!(
            remap_static_mask_for_51_back(0x02 | 0x04 | AUDIO_OBJECT_SIDE_LEFT, true),
            None
        );

        // Object activation remaps only SideL/SideR on relabeled streams.
        assert_eq!(
            remap_object_kind_for_51_back(AUDIO_OBJECT_SIDE_LEFT, true),
            AUDIO_OBJECT_BACK_LEFT
        );
        assert_eq!(
            remap_object_kind_for_51_back(AUDIO_OBJECT_SIDE_RIGHT, true),
            AUDIO_OBJECT_BACK_RIGHT
        );
        assert_eq!(remap_object_kind_for_51_back(0x02, true), 0x02); // FrontLeft
        assert_eq!(remap_object_kind_for_51_back(0x01, true), 0x01); // Dynamic
        assert_eq!(
            remap_object_kind_for_51_back(AUDIO_OBJECT_SIDE_LEFT, false),
            AUDIO_OBJECT_SIDE_LEFT
        );
        assert_eq!(
            remap_object_kind_for_51_back(AUDIO_OBJECT_SIDE_RIGHT, false),
            AUDIO_OBJECT_SIDE_RIGHT
        );
    }
}
