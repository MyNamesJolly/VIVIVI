//! Fences: a 64-bit value and the events waiting for it. Nothing runs on a
//! GPU yet, so only signals (the title's, later our queues') move one.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicU64, Ordering};

type WaitOnAddressFn = unsafe extern "system" fn(
    address: *const c_void,
    compare_address: *const c_void,
    address_size: usize,
    milliseconds: u32,
) -> i32;
type WakeByAddressAllFn = unsafe extern "system" fn(address: *const c_void);

#[cfg(windows)]
fn synch() -> Option<(WaitOnAddressFn, WakeByAddressAllFn)> {
    static FNS: OnceLock<Option<(WaitOnAddressFn, WakeByAddressAllFn)>> = OnceLock::new();
    *FNS.get_or_init(|| {
        use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress, LoadLibraryA};
        let dll = b"api-ms-win-core-synch-l1-2-0.dll\0";
        // SAFETY: NUL-terminated ASCII DLL and symbol names.
        unsafe {
            let mut module = GetModuleHandleA(dll.as_ptr());
            if module.is_null() {
                module = LoadLibraryA(dll.as_ptr());
            }
            if module.is_null() {
                return None;
            }
            let wait = GetProcAddress(module, b"WaitOnAddress\0".as_ptr())?;
            let wake = GetProcAddress(module, b"WakeByAddressAll\0".as_ptr())?;
            Some((
                std::mem::transmute::<_, WaitOnAddressFn>(wait),
                std::mem::transmute::<_, WakeByAddressAllFn>(wake),
            ))
        }
    })
}

#[cfg(not(windows))]
fn synch() -> Option<(WaitOnAddressFn, WakeByAddressAllFn)> {
    None
}

#[inline]
fn wake_value(value: &AtomicU64) {
    if let Some((_, wake)) = synch() {
        // SAFETY: `value` is a live 8-byte aligned address.
        unsafe { wake(std::ptr::from_ref(value).cast()) };
    }
}

/// Replaces the title's `monitorx`/`mwaitx` + `Sleep(1)` GPU fence spin loop
/// (`rdev_fence_wait_q`) with `WaitOnAddress` directly on `Fence::value`.
/// Returns `true` if handled (fence reached `target` under 56-bit wrap
/// comparison), or `false` to fall through to the original function (e.g.
/// non-ours fence, device-removed `u64::MAX`, or missing OS synch API).
pub fn wait_if_ours(this: *const c_void, target: u64) -> bool {
    if this.is_null() {
        return false;
    }
    let Some((wait_on_address, _)) = synch() else {
        return false;
    };
    // SAFETY: `this` is a COM object pointer passed to `rdev_fence_wait_q`;
    // its first qword is its vtable pointer, which matches `FUNCTIONS.0.as_ptr()`
    // if and only if it is one of our `Fence` objects.
    let vtbl = unsafe { *(this as *const *const *const ()) };
    if vtbl != FUNCTIONS.0.as_ptr() {
        return false;
    }
    let fence = fence(this.cast());
    let target56 = target & ((1u64 << 56) - 1);
    loop {
        let cur = fence.value.load(Ordering::Acquire);
        if cur == u64::MAX {
            // Fall through to the title's device-removed path.
            return false;
        }
        // Matches title's 56-bit wrap comparator (`sub rdx, rsi; bt rdx, 0x37`).
        if ((cur.wrapping_sub(target56)) >> 55) & 1 == 0 {
            return true;
        }
        // SAFETY: `fence.value` stays alive for the duration of the title's wait;
        // `cur` is a local 8-byte value; 50 ms safety timeout prevents lost wakeups.
        unsafe {
            wait_on_address(
                std::ptr::from_ref(&fence.value).cast(),
                std::ptr::from_ref(&cur).cast(),
                8,
                50,
            );
        }
    }
}

use crate::object::{self, E_NOTIMPL, FENCE, HRESULT, Iid, Object, S_OK, Table, This, guid};
use crate::resource::PAGEABLE_IIDS;

pub(crate) const FENCE_IIDS: [Iid; 4] = [
    guid(
        0x0a753dcf,
        0xc4d8,
        0x4b91,
        [0xad, 0xf6, 0xbe, 0x5a, 0x60, 0xd9, 0x5a, 0x76],
    ),
    PAGEABLE_IIDS[0],
    PAGEABLE_IIDS[1],
    PAGEABLE_IIDS[2],
];

#[repr(C)]
struct Fence {
    object: Object,
    /// Titles also read it straight from memory, at the fence's GPU
    /// address.
    value: AtomicU64,
    flags: u32,
    /// Events to set once the value reaches theirs (handles as integers).
    waiters: Mutex<Vec<(u64, usize)>>,
}

fn fence<'a>(this: This) -> &'a Fence {
    // SAFETY: called from fence methods only.
    unsafe { &*this.cast::<Fence>() }
}

pub(crate) extern "system" fn create(
    _: This,
    initial: u64,
    flags: u32,
    iid: *const Iid,
    out: *mut This,
) -> HRESULT {
    tracing::debug!(initial, flags, "fence: made");
    let fence = Box::new(Fence {
        object: Object::new(&FUNCTIONS),
        value: AtomicU64::new(initial),
        flags,
        waiters: Mutex::new(Vec::new()),
    });
    object::hand_out(FENCE, fence, iid, &FENCE_IIDS, out)
}

fn set_event(event: usize) {
    // SAFETY: the title passed an event handle.
    unsafe { windows_sys::Win32::System::Threading::SetEvent(event as *mut c_void) };
}

extern "system" fn query(this: This, iid: *const Iid, out: *mut This) -> HRESULT {
    object::answer(
        FENCE,
        iid,
        object::is(iid, &FENCE_IIDS).then_some(this),
        out,
    )
}
extern "system" fn release(this: This) -> u32 {
    object::release_boxed::<Fence>(this)
}
/// The title's call: the value.
extern "system" fn completed(this: This) -> u64 {
    let _zone = vivivi_tracy::zone_fine!("fence: completed value");
    fence(this).value.load(Ordering::Acquire)
}
/// The value, for the layer's own looks.
pub(crate) fn value(this: This) -> u64 {
    fence(this).value.load(Ordering::Acquire)
}
extern "system" fn set_event_on_completion(this: This, value: u64, event: *mut c_void) -> HRESULT {
    let _zone = vivivi_tracy::zone!("fence: SetEventOnCompletion");
    let fence = fence(this.cast());
    let mut waiters = fence.waiters.lock().unwrap_or_else(|e| e.into_inner());
    if fence.value.load(Ordering::Acquire) >= value {
        if !event.is_null() {
            set_event(event as usize);
        }
        return S_OK;
    }
    if event.is_null() {
        // With submissions sent to the card and not waited for
        // (`crate::host::late`) the signal may be behind them: they are
        // settled, which sets it.
        if crate::host::late() {
            drop(waiters);
            crate::host::settle_for_fence();
            if fence.value.load(Ordering::Acquire) >= value {
                return S_OK;
            }
            tracing::warn!(value, "fence: a blocking wait (no event) is not implemented; refused");
            return E_NOTIMPL;
        }
        // shortcut: a null event means "block until reached"; nothing can
        // reach it while no GPU work runs, so fail instead of hanging.
        tracing::warn!(value, "fence: a blocking wait (no event) is not implemented; refused");
        return E_NOTIMPL;
    }
    waiters.push((value, event as usize));
    #[cfg(feature = "diagnostics")]
    crate::copystat::fence_asked(event as usize);
    S_OK
}
/// Moves the fence to `value` and sets the events that waited for it.
pub(crate) fn set(this: This, value: u64) {
    let fence = fence(this.cast());
    let mut waiters = fence.waiters.lock().unwrap_or_else(|e| e.into_inner());
    fence.value.store(value, Ordering::Release);
    wake_value(&fence.value);
    crate::framewaits::reached(this as usize, value);
    waiters.retain(|&(wanted, event)| {
        let reached = wanted <= value;
        if reached {
            set_event(event);
            #[cfg(feature = "diagnostics")]
            crate::copystat::fence_set(event);
        }
        !reached
    });
}
pub(crate) extern "system" fn signal(this: This, value: u64) -> HRESULT {
    set(this, value);
    // A queue may have waited for it: what it held runs now.
    crate::queue::release_held(false, crate::queue::Releaser::Fence);
    S_OK
}

extern "system" fn creation_flags(this: This) -> u32 {
    fence(this).flags
}
/// Where the value lives (GPU addresses are CPU addresses).
extern "system" fn gpu_address(this: This) -> u64 {
    (&raw const fence(this).value) as u64
}

/// IUnknown 3, object 4, device child 1, fence 3, fence 1 (2, a console
/// one among them).
static FUNCTIONS: Table<24> = {
    let mut f = object::d3d12_object(object::missing_table::<FENCE, 24>());
    f[0] = query as *const ();
    f[2] = release as *const ();
    f[7] = object::parent_device as *const (); // 0x38
    f[8] = completed as *const (); // 0x40
    f[9] = set_event_on_completion as *const (); // 0x48
    f[10] = signal as *const (); // 0x50
    f[11] = creation_flags as *const (); // 0x58
    f[12] = gpu_address as *const (); // 0x60
    Table(f)
};
