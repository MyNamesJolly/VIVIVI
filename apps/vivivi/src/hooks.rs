//! Hooks in the title's own code, placed before it runs: the table for
//! the build is `vivivi_game::hooks`, the detours are the loader's, and
//! what a hook learns goes to the graphics side.

use std::sync::atomic::{AtomicUsize, Ordering};

/// `rdev_fence_wait_q(fence, target, flag)` as it was.
static FENCE_WAIT: AtomicUsize = AtomicUsize::new(0);

extern "system" fn fence_waited(fence: *const std::ffi::c_void, target: u64, flag: u32) {
    if vivivi_gpu::fence::wait_if_ours(fence, target) {
        return;
    }
    // SAFETY: original `rdev_fence_wait_q` with its exact arguments.
    let original: extern "system" fn(*const std::ffi::c_void, u64, u32) =
        unsafe { std::mem::transmute(FENCE_WAIT.load(Ordering::Acquire)) };
    original(fence, target, flag);
}

/// Replaces the title's `monitorx`/`mwaitx` + `Sleep(1)` GPU fence spin loop
/// (`rdev_fence_wait_q`) with `WaitOnAddress`/`WakeByAddressAll` on our
/// `Fence::value`, saving CPU time on the render thread and eliminating
/// `Sleep(1)` wake-up jitter. Disable with `VIVIVI_FENCE_WAIT_ON_ADDR=0`.
pub fn fence_wait(blake3_hex: &str, base: usize) {
    if std::env::var("VIVIVI_FENCE_WAIT_ON_ADDR")
        .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"))
    {
        return;
    }
    let Some(f) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.fence_wait) else {
        return;
    };
    // SAFETY: the table is for this exact image (its hash), mapped at `base`,
    // and no title code runs yet.
    match unsafe {
        vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, fence_waited as *const () as usize, &FENCE_WAIT)
    } {
        Ok(()) => tracing::info!("hook: rdev_fence_wait_q at title+{:#x} uses WaitOnAddress (VIVIVI_FENCE_WAIT_ON_ADDR)", f.rva),
        Err(e) => tracing::warn!("hook: rdev_fence_wait_q at title+{:#x} not placed: {e}", f.rva),
    }
}

// ---------------------------------------------------------------------------
// Wave 7C #1: Job-pool wake / idle-wait replacement (`VIVIVI_JOB_POOL_WAKE`)
// ---------------------------------------------------------------------------

mod job_wake {
    use std::cell::Cell;
    use std::ffi::c_void;
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

    type WaitOnAddressFn = unsafe extern "system" fn(*const c_void, *const c_void, usize, u32) -> i32;
    type WakeByAddressFn = unsafe extern "system" fn(*const c_void);

    struct SynchFns {
        wait: WaitOnAddressFn,
        wake_one: WakeByAddressFn,
        wake_all: WakeByAddressFn,
    }

    fn synch() -> Option<&'static SynchFns> {
        static FNS: OnceLock<Option<SynchFns>> = OnceLock::new();
        FNS.get_or_init(|| {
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
                let wake_one = GetProcAddress(module, b"WakeByAddressSingle\0".as_ptr())?;
                let wake_all = GetProcAddress(module, b"WakeByAddressAll\0".as_ptr())?;
                Some(SynchFns {
                    wait: std::mem::transmute::<_, WaitOnAddressFn>(wait),
                    wake_one: std::mem::transmute::<_, WakeByAddressFn>(wake_one),
                    wake_all: std::mem::transmute::<_, WakeByAddressFn>(wake_all),
                })
            }
        })
        .as_ref()
    }

    const MAX_SLOTS: usize = 128;

    #[repr(align(64))]
    struct WorkerWake {
        handle: AtomicUsize,
        signal: AtomicU32,
        parked: AtomicU32,
    }

    impl WorkerWake {
        const fn new() -> Self {
            Self {
                handle: AtomicUsize::new(0),
                signal: AtomicU32::new(0),
                parked: AtomicU32::new(0),
            }
        }
    }

    static SLOTS: [WorkerWake; MAX_SLOTS] = [const { WorkerWake::new() }; MAX_SLOTS];
    static ORIG_WAKE: AtomicUsize = AtomicUsize::new(0);
    static ORIG_WAIT: AtomicUsize = AtomicUsize::new(0);

    thread_local! {
        static TLS_SLOT: Cell<(usize, usize)> = const { Cell::new((0, usize::MAX)) };
    }

    #[inline]
    fn slot_for(event: usize) -> Option<&'static WorkerWake> {
        if event == 0 {
            return None;
        }
        let (cached_h, cached_idx) = TLS_SLOT.get();
        if cached_h == event && cached_idx < MAX_SLOTS {
            return Some(&SLOTS[cached_idx]);
        }
        for (idx, s) in SLOTS.iter().enumerate() {
            let h = s.handle.load(Ordering::Acquire);
            if h == event {
                TLS_SLOT.set((event, idx));
                return Some(s);
            }
            if h == 0
                && s.handle
                    .compare_exchange(0, event, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok()
            {
                TLS_SLOT.set((event, idx));
                return Some(s);
            }
            // Another thread claimed this slot with the same event just now.
            if s.handle.load(Ordering::Acquire) == event {
                TLS_SLOT.set((event, idx));
                return Some(s);
            }
        }
        None
    }

    #[inline]
    fn find_slot(event: usize) -> Option<&'static WorkerWake> {
        if event == 0 {
            return None;
        }
        for s in &SLOTS {
            let h = s.handle.load(Ordering::Acquire);
            if h == event {
                return Some(s);
            }
            if h == 0 {
                return None;
            }
        }
        None
    }

    extern "system" fn wake_workers(pool: *const u8, want: i32) {
        if pool.is_null() || want <= 0 {
            return;
        }
        // SAFETY: `pool` is a valid title `JobPool` (+0x00 workers, +0x14 n).
        let (workers, n) = unsafe {
            let n = pool.add(0x14).cast::<u32>().read_volatile();
            if n == 0 {
                return;
            }
            let workers = pool.cast::<usize>().read_volatile();
            (workers, n)
        };
        if workers == 0 {
            return;
        }
        let want_u = (want as u32).min(n);
        let mut busy = 0u32;
        for k in 0..n as usize {
            // SAFETY: each worker entry is 0x40 bytes; +0x10 is `busy` (0 or 1).
            let b = unsafe { &*((workers + k * 0x40 + 0x10) as *const AtomicU32) };
            if b.load(Ordering::Acquire) != 0 {
                busy += 1;
            }
        }
        if want_u <= busy {
            return;
        }
        let mut need = want_u - busy;
        let synch = synch();
        // Round-robin wake start index so 187.5 Hz audio mix jobs and game job
        // bursts distribute evenly across workers instead of hot-spotting worker 0.
        static CURSOR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n_usize = n as usize;
        let start = CURSOR.fetch_add(1, Ordering::Relaxed) % n_usize;
        for offset in 0..n_usize {
            if need == 0 {
                break;
            }
            let k = (start + offset) % n_usize;
            let w_ptr = workers + k * 0x40;
            // SAFETY: valid worker entry in `workers[0..n]`.
            let b = unsafe { &*((w_ptr + 0x10) as *const AtomicU32) };
            if b.load(Ordering::Relaxed) != 0 {
                continue;
            }
            // Atomic CAS eliminates multi-pusher duplicate wake storms on the same idle worker.
            if b.compare_exchange(0, 1, Ordering::AcqRel, Ordering::Relaxed).is_err() {
                continue;
            }
            need -= 1;
            // SAFETY: +0x18 is the worker's Windows event handle.
            let event = unsafe { ((w_ptr + 0x18) as *const usize).read_volatile() };
            if let (Some(fns), Some(slot)) = (synch, slot_for(event)) {
                slot.signal.store(1, Ordering::SeqCst);
                if slot.parked.load(Ordering::SeqCst) != 0 {
                    // SAFETY: valid address of `slot.signal`.
                    unsafe { (fns.wake_one)(slot.signal.as_ptr().cast()) };
                }
            } else if event != 0 {
                // SAFETY: fallback to the original Windows event handle.
                unsafe { windows_sys::Win32::System::Threading::SetEvent(event as *mut c_void) };
            }
        }
    }

    extern "system" fn worker_idle_wait(event: usize) -> u32 {
        let Some(fns) = synch() else {
            let orig: extern "system" fn(usize) -> u32 =
                unsafe { std::mem::transmute(ORIG_WAIT.load(Ordering::Acquire)) };
            return orig(event);
        };
        let Some(slot) = slot_for(event) else {
            let orig: extern "system" fn(usize) -> u32 =
                unsafe { std::mem::transmute(ORIG_WAIT.load(Ordering::Acquire)) };
            return orig(event);
        };
        // Fast path: already signalled while finishing the previous job (0 syscalls).
        if slot.signal.swap(0, Ordering::AcqRel) != 0 {
            return 0;
        }
        // Tiny ~0.2 us spin catches immediate child-job wakes without entering the kernel.
        for _ in 0..16 {
            std::hint::spin_loop();
            if slot.signal.load(Ordering::Acquire) != 0 && slot.signal.swap(0, Ordering::AcqRel) != 0 {
                return 0;
            }
        }
        // Park with Dekker `SeqCst` handshake so no wake can ever be lost.
        let zero: u32 = 0;
        loop {
            slot.parked.store(1, Ordering::SeqCst);
            if slot.signal.swap(0, Ordering::SeqCst) != 0 {
                slot.parked.store(0, Ordering::Relaxed);
                return 0;
            }
            // SAFETY: valid 4-byte atomic address and compare value; INFINITE wait.
            unsafe {
                (fns.wait)(
                    slot.signal.as_ptr().cast(),
                    (&raw const zero).cast(),
                    4,
                    windows_sys::Win32::System::Threading::INFINITE,
                );
            }
        }
    }

    extern "system" fn destroy_wake(event: usize) -> i32 {
        if let (Some(fns), Some(slot)) = (synch(), find_slot(event)) {
            slot.signal.store(1, Ordering::SeqCst);
            // SAFETY: valid address of `slot.signal`.
            unsafe { (fns.wake_all)(slot.signal.as_ptr().cast()) };
            1
        } else if event != 0 {
            // SAFETY: original Windows event handle.
            unsafe { windows_sys::Win32::System::Threading::SetEvent(event as *mut c_void) }
        } else {
            0
        }
    }

    pub fn install(blake3_hex: &str, base: usize) {
        if std::env::var("VIVIVI_JOB_POOL_WAKE")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"))
        {
            return;
        }
        let Some(jp) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.job_pool_wake) else {
            return;
        };
        if synch().is_none() {
            tracing::warn!("hook: job_pool_wake skipped: WaitOnAddress unavailable");
            return;
        }
        // Verify all 3 sites match exact bytes before patching any of them.
        // SAFETY: mapped title image; no title thread runs yet.
        let checks = [
            ("wake", jp.wake.rva, jp.wake.entry),
            ("worker_wait", jp.worker_wait.rva, jp.worker_wait.bytes.as_slice()),
            ("destroy_wake", jp.destroy_wake.rva, jp.destroy_wake.bytes.as_slice()),
        ];
        for (name, rva, want) in checks {
            let got = unsafe { std::slice::from_raw_parts((base + rva) as *const u8, want.len()) };
            if got != want {
                tracing::warn!("hook: job_pool_wake ({name}) at title+{rva:#x} bytes mismatch; nothing placed");
                return;
            }
        }
        // Decode original wait_infinite target from the rel32 call at `worker_wait` for fallback.
        let rel = i32::from_le_bytes([
            jp.worker_wait.bytes[1],
            jp.worker_wait.bytes[2],
            jp.worker_wait.bytes[3],
            jp.worker_wait.bytes[4],
        ]);
        let orig_wait = (base + jp.worker_wait.rva + 5).wrapping_add(rel as isize as usize);
        ORIG_WAIT.store(orig_wait, Ordering::Release);
        // SAFETY: verified entry and call sites; no title threads running yet.
        unsafe {
            if let Err(e) = vivivi_loader::call_site(
                base + jp.worker_wait.rva,
                &jp.worker_wait.bytes,
                worker_idle_wait as *const () as usize,
            ) {
                tracing::warn!("hook: job_pool_wake worker_wait not placed: {e}");
                return;
            }
            if let Err(e) = vivivi_loader::call_site(
                base + jp.destroy_wake.rva,
                &jp.destroy_wake.bytes,
                destroy_wake as *const () as usize,
            ) {
                tracing::warn!("hook: job_pool_wake destroy_wake not placed: {e}");
                return;
            }
            if let Err(e) = vivivi_loader::detour(
                base + jp.wake.rva,
                jp.wake.entry,
                jp.wake.rip_relative,
                wake_workers as *const () as usize,
                &ORIG_WAKE,
            ) {
                tracing::warn!("hook: job_pool_wake wake not placed: {e}");
                return;
            }
        }
        tracing::info!(
            "hook: job_pool_wake_workers (title+{:#x}) + worker_wait (title+{:#x}) use atomic CAS + WaitOnAddress (VIVIVI_JOB_POOL_WAKE)",
            jp.wake.rva,
            jp.worker_wait.rva
        );
    }
}

pub fn job_pool_wake(blake3_hex: &str, base: usize) {
    job_wake::install(blake3_hex, base);
}

// ---------------------------------------------------------------------------
// Wave 7C #2: O(N^2) -> O(N) pointer-dedup merge (`fn_50A1190`, `VIVIVI_DEDUP_MERGE`)
// ---------------------------------------------------------------------------

mod dedup_merge_hook {
    use std::cell::RefCell;
    use std::sync::atomic::AtomicUsize;

    static ORIG_DEDUP: AtomicUsize = AtomicUsize::new(0);

    #[repr(C)]
    struct Entry {
        _pad0: u64,
        ptr: usize,
        _pad10: u16,
        f12: u16,
        f14: u32,
        _pad18: u32,
        f1c: u16,
        f1e: u16,
    }

    struct HashSlot {
        key: usize,
        first_idx: u32,
        epoch: u32,
    }

    struct DedupTable {
        slots: Vec<HashSlot>,
        epoch: u32,
    }

    impl DedupTable {
        fn new() -> Self {
            Self { slots: Vec::new(), epoch: 0 }
        }

        #[inline]
        fn reset(&mut self, count: usize) {
            let need = (count * 2).next_power_of_two().max(64);
            if self.slots.len() < need {
                self.slots.resize_with(need, || HashSlot { key: 0, first_idx: 0, epoch: 0 });
            }
            self.epoch = self.epoch.wrapping_add(1);
            if self.epoch == 0 {
                for s in &mut self.slots {
                    s.epoch = 0;
                }
                self.epoch = 1;
            }
        }
    }

    thread_local! {
        static TABLE: RefCell<DedupTable> = RefCell::new(DedupTable::new());
    }

    #[inline(always)]
    unsafe fn eligible(p: usize) -> bool {
        // Original: `test rsi, rsi; je skip; cmp word ptr [rsi+0x14], 0; jns skip`
        p != 0 && unsafe { *((p + 0x14) as *const i16) } < 0
    }

    extern "system" fn dedup_merge_fast(bucket: *mut u8) {
        if bucket.is_null() {
            return;
        }
        // SAFETY: `bucket` has `count: u32` at +0x24 and `arr: *mut Entry` at +0x28.
        let (count, arr) = unsafe {
            let count = bucket.add(0x24).cast::<u32>().read() as usize;
            if count < 2 {
                return;
            }
            let arr = bucket.add(0x28).cast::<*mut Entry>().read();
            (count, arr)
        };
        if arr.is_null() {
            return;
        }
        // Small bucket fast path: register-hoisted loop without touching TLS table.
        if count <= 16 {
            // SAFETY: `arr[0..count]` are valid 32-byte entries.
            unsafe {
                let slice = std::slice::from_raw_parts_mut(arr, count);
                for i in 0..count - 1 {
                    let p = slice[i].ptr;
                    if !eligible(p) {
                        continue;
                    }
                    let mut f12 = slice[i].f12;
                    let mut f14 = slice[i].f14;
                    let mut f1c = slice[i].f1c;
                    let mut f1e = slice[i].f1e;
                    for j in (i + 1)..count {
                        if slice[j].ptr == p {
                            f12 |= slice[j].f12;
                            f14 |= slice[j].f14;
                            f1c |= slice[j].f1c;
                            f1e |= slice[j].f1e & 0x1f;
                            slice[j].ptr = 0;
                        }
                    }
                    slice[i].f12 = f12;
                    slice[i].f14 = f14;
                    slice[i].f1c = f1c;
                    slice[i].f1e = f1e;
                }
            }
            return;
        }
        // O(N) bit-exact left-to-right dedup merge using a TLS open-addressed hash table.
        TABLE.with(|cell| {
            let mut tbl = cell.borrow_mut();
            tbl.reset(count);
            let epoch = tbl.epoch;
            let mask = tbl.slots.len() - 1;
            let slots = tbl.slots.as_mut_slice();
            // SAFETY: `arr[0..count]` are valid 32-byte entries.
            let slice = unsafe { std::slice::from_raw_parts_mut(arr, count) };
            for i in 0..count {
                let p = slice[i].ptr;
                if unsafe { !eligible(p) } {
                    continue;
                }
                let mut h = ((p >> 4) ^ (p >> 16)).wrapping_mul(0x9E37_79B9_7F4A_7C15) & mask;
                loop {
                    let slot = &mut slots[h];
                    if slot.epoch != epoch {
                        slot.epoch = epoch;
                        slot.key = p;
                        slot.first_idx = i as u32;
                        break;
                    }
                    if slot.key == p {
                        let first = slot.first_idx as usize;
                        slice[first].f12 |= slice[i].f12;
                        slice[first].f14 |= slice[i].f14;
                        slice[first].f1c |= slice[i].f1c;
                        slice[first].f1e |= slice[i].f1e & 0x1f;
                        slice[i].ptr = 0;
                        break;
                    }
                    h = (h + 1) & mask;
                }
            }
        });
    }

    pub fn install(blake3_hex: &str, base: usize) {
        if std::env::var("VIVIVI_DEDUP_MERGE")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"))
        {
            return;
        }
        let Some(f) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.dedup_merge) else {
            return;
        };
        // SAFETY: exact verified leaf function; no title threads running yet.
        match unsafe {
            vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, dedup_merge_fast as *const () as usize, &ORIG_DEDUP)
        } {
            Ok(()) => tracing::info!("hook: fn_50A1190 at title+{:#x} uses O(N) flat hash dedup (VIVIVI_DEDUP_MERGE)", f.rva),
            Err(e) => tracing::warn!("hook: fn_50A1190 at title+{:#x} not placed: {e}", f.rva),
        }
    }
}

pub fn dedup_merge(blake3_hex: &str, base: usize) {
    dedup_merge_hook::install(blake3_hex, base);
}

// ---------------------------------------------------------------------------
// Wave 10B: Bit-by-bit -> 64-bit tzcnt/blsr sparse-bitset scanner (`fn_03e1f540`)
// ---------------------------------------------------------------------------

mod sparse_bitset_hook {
    use std::sync::atomic::{AtomicUsize, Ordering};

    static ORIG_COLLECT: AtomicUsize = AtomicUsize::new(0);
    static FLUSH_FN: AtomicUsize = AtomicUsize::new(0);

    #[repr(C)]
    struct OutBuf {
        cur: usize,
        chunk: usize,
    }

    extern "system" fn collect_fast(pool_table: *const u8, out_buf: *mut OutBuf) {
        if pool_table.is_null() || out_buf.is_null() {
            return;
        }
        let flush_addr = FLUSH_FN.load(Ordering::Acquire);
        if flush_addr == 0 {
            return;
        }
        // SAFETY: verified call target inside title image (`0x5086330`).
        let flush: extern "system" fn(*mut OutBuf) = unsafe { std::mem::transmute(flush_addr) };

        // SAFETY: `pool_table` holds `count: u32` at +0x48 and `arr: *const u8` at +0x50;
        // each pool entry is 0x68 bytes matching the disassembled layout of `0x03e1f540`.
        unsafe {
            let count = pool_table.add(0x48).cast::<u32>().read() as usize;
            if count == 0 {
                return;
            }
            let pools = pool_table.add(0x50).cast::<*const u8>().read();
            if pools.is_null() {
                return;
            }
            let mut cur = (*out_buf).cur;
            let mut chunk = (*out_buf).chunk;
            let mut end = if chunk != 0 { chunk.wrapping_add(0x800) } else { 0 };

            let mut idx = 0usize;
            while idx < count {
                let entry = pools.add(idx * 0x68);
                idx += 1;
                if entry.cast::<u32>().read() == 0 {
                    continue;
                }
                let base8 = entry.add(0x08).cast::<usize>().read();
                let ptr10 = entry.add(0x10).cast::<usize>().read();
                if ptr10 == base8 {
                    continue;
                }
                let tag30 = entry.add(0x30).cast::<u64>().read();
                if (tag30 & 7) == 1 {
                    continue;
                }
                let n18 = entry.add(0x18).cast::<u64>().read() as usize;
                if n18 == 0 {
                    continue;
                }
                let bitmap = entry.add(0x48).cast::<*const u32>().read();
                let stride = entry.add(0x20).cast::<usize>().read();
                let off2c = entry.add(0x2c).cast::<u16>().read() as usize;
                let align = entry.add(0x2e).cast::<u8>().read() as usize;
                let neg_align = align.wrapping_neg();
                let align_m1 = align.wrapping_sub(1);
                let base_plus_off = base8.wrapping_add(off2c);

                let full_u32 = n18 >> 5;
                let rem_bits = n18 & 31;
                let mut w_idx = 0usize;

                // Fast 64-bit word scan: skips 64 zero bits in 1 cycle!
                while w_idx + 2 <= full_u32 {
                    let lo = bitmap.add(w_idx).read() as u64;
                    let hi = bitmap.add(w_idx + 1).read() as u64;
                    let mut word = lo | (hi << 32);
                    if word != 0 {
                        let base_bit = w_idx << 5;
                        while word != 0 {
                            let tz = word.trailing_zeros() as usize;
                            word &= word - 1;
                            let bit = base_bit + tz;
                            if chunk == 0 || cur == end {
                                (*out_buf).cur = cur;
                                if chunk != 0 {
                                    (chunk as *mut u64).write(0x7f);
                                }
                                flush(out_buf);
                                cur = (*out_buf).cur;
                                chunk = (*out_buf).chunk;
                                end = if chunk != 0 { chunk.wrapping_add(0x800) } else { 0 };
                            }
                            let rbp = (bit as u32 as usize).wrapping_mul(stride).wrapping_add(base_plus_off);
                            let addr = rbp.wrapping_add(align_m1) & neg_align;
                            let out_addr = addr.wrapping_sub(off2c) as u64;
                            (cur as *mut u64).write(out_addr);
                            (cur.wrapping_add(8) as *mut u64).write(tag30);
                            cur = cur.wrapping_add(0x10);
                        }
                    }
                    w_idx += 2;
                }

                // Remaining single u32 word (if `full_u32` is odd).
                if w_idx < full_u32 {
                    let mut word = bitmap.add(w_idx).read();
                    if word != 0 {
                        let base_bit = w_idx << 5;
                        while word != 0 {
                            let tz = word.trailing_zeros() as usize;
                            word &= word - 1;
                            let bit = base_bit + tz;
                            if chunk == 0 || cur == end {
                                (*out_buf).cur = cur;
                                if chunk != 0 {
                                    (chunk as *mut u64).write(0x7f);
                                }
                                flush(out_buf);
                                cur = (*out_buf).cur;
                                chunk = (*out_buf).chunk;
                                end = if chunk != 0 { chunk.wrapping_add(0x800) } else { 0 };
                            }
                            let rbp = (bit as u32 as usize).wrapping_mul(stride).wrapping_add(base_plus_off);
                            let addr = rbp.wrapping_add(align_m1) & neg_align;
                            let out_addr = addr.wrapping_sub(off2c) as u64;
                            (cur as *mut u64).write(out_addr);
                            (cur.wrapping_add(8) as *mut u64).write(tag30);
                            cur = cur.wrapping_add(0x10);
                        }
                    }
                    w_idx += 1;
                }

                // Trailing partial bits (`0 < rem_bits < 32`).
                if rem_bits != 0 {
                    let mask = (1u32 << rem_bits) - 1;
                    let mut word = bitmap.add(w_idx).read() & mask;
                    if word != 0 {
                        let base_bit = w_idx << 5;
                        while word != 0 {
                            let tz = word.trailing_zeros() as usize;
                            word &= word - 1;
                            let bit = base_bit + tz;
                            if chunk == 0 || cur == end {
                                (*out_buf).cur = cur;
                                if chunk != 0 {
                                    (chunk as *mut u64).write(0x7f);
                                }
                                flush(out_buf);
                                cur = (*out_buf).cur;
                                chunk = (*out_buf).chunk;
                                end = if chunk != 0 { chunk.wrapping_add(0x800) } else { 0 };
                            }
                            let rbp = (bit as u32 as usize).wrapping_mul(stride).wrapping_add(base_plus_off);
                            let addr = rbp.wrapping_add(align_m1) & neg_align;
                            let out_addr = addr.wrapping_sub(off2c) as u64;
                            (cur as *mut u64).write(out_addr);
                            (cur.wrapping_add(8) as *mut u64).write(tag30);
                            cur = cur.wrapping_add(0x10);
                        }
                    }
                }
            }
            (*out_buf).cur = cur;
        }
    }

    pub fn install(blake3_hex: &str, base: usize) {
        if std::env::var("VIVIVI_SPARSE_BITSET_HOOK")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"))
        {
            return;
        }
        let Some(s) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.sparse_bitset_collect) else {
            return;
        };
        // Verify the call instruction bytes before resolving the flush target.
        let got = unsafe { std::slice::from_raw_parts((base + s.flush_call.rva) as *const u8, 5) };
        if got != s.flush_call.bytes {
            tracing::warn!("hook: fn_03e1f540 flush call bytes mismatch; nothing placed");
            return;
        }
        let rel = i32::from_le_bytes([
            s.flush_call.bytes[1],
            s.flush_call.bytes[2],
            s.flush_call.bytes[3],
            s.flush_call.bytes[4],
        ]);
        let flush_target = (base + s.flush_call.rva + 5).wrapping_add(rel as isize as usize);
        FLUSH_FN.store(flush_target, Ordering::Release);
        match unsafe {
            vivivi_loader::detour(
                base + s.collect.rva,
                s.collect.entry,
                s.collect.rip_relative,
                collect_fast as *const () as usize,
                &ORIG_COLLECT,
            )
        } {
            Ok(()) => tracing::info!(
                "hook: fn_03e1f540 at title+{:#x} uses 64-bit tzcnt/blsr sparse-bitset scan (VIVIVI_SPARSE_BITSET_HOOK)",
                s.collect.rva
            ),
            Err(e) => tracing::warn!("hook: fn_03e1f540 at title+{:#x} not placed: {e}", s.collect.rva),
        }
    }
}

pub fn sparse_bitset_collect(blake3_hex: &str, base: usize) {
    sparse_bitset_hook::install(blake3_hex, base);
}

// ---------------------------------------------------------------------------
// Wave 11B: Raise command-buffer chunk pool 216 -> 448 (`VIVIVI_CMDBUF_CHUNKS`)
// ---------------------------------------------------------------------------

mod cmdbuf_chunks_hook {
    use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

    const DEFAULT_CHUNKS: u32 = 448;
    const MIN_CHUNKS: u32 = 216;
    const MAX_CHUNKS: u32 = 512;

    static ORIG_POOL_INIT: AtomicUsize = AtomicUsize::new(0);
    static CHUNK_COUNT_ADDR: AtomicUsize = AtomicUsize::new(0);
    static TARGET_CHUNKS: AtomicU32 = AtomicU32::new(0);

    pub(super) fn parse_target(env: Option<&str>) -> Option<u32> {
        let Some(raw) = env else {
            return Some(DEFAULT_CHUNKS);
        };
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Some(DEFAULT_CHUNKS);
        }
        let lower = trimmed.to_ascii_lowercase();
        if matches!(lower.as_str(), "0" | "off" | "false" | "none") {
            return None;
        }
        match trimmed.parse::<u32>() {
            Ok(n) => Some(n.clamp(MIN_CHUNKS, MAX_CHUNKS)),
            Err(_) => {
                tracing::warn!(
                    "hook: VIVIVI_CMDBUF_CHUNKS={raw:?} is not a number or off; using default {DEFAULT_CHUNKS}"
                );
                Some(DEFAULT_CHUNKS)
            }
        }
    }

    extern "system" fn cmdbuf_pool_init_detour(a: usize, b: usize, c: usize, d: usize) -> usize {
        let ptr = CHUNK_COUNT_ADDR.load(Ordering::Acquire) as *mut u32;
        let target = TARGET_CHUNKS.load(Ordering::Acquire);
        if !ptr.is_null() && target != 0 {
            // SAFETY: `chunk_count` global (`0x0A94_3914`) in the mapped title image;
            // `cmdbuf_pool_init` (`0x05C5_FF00`) runs once during graphics init before
            // `transient_pool_init` or any recording worker reads `chunk_count`.
            let old = unsafe { ptr.read_volatile() };
            if old > 0 && old < target {
                // SAFETY: same aligned writable u32 global in the title's `.data` section.
                unsafe { ptr.write_volatile(target) };
                tracing::info!(
                    old,
                    new = target,
                    "hook: cmdbuf_pool_init raised chunk_count {old} -> {target} (VIVIVI_CMDBUF_CHUNKS)"
                );
            } else {
                tracing::info!(
                    old,
                    target,
                    "hook: cmdbuf_pool_init left chunk_count at {old} (target {target}, VIVIVI_CMDBUF_CHUNKS)"
                );
            }
        }
        // SAFETY: displaced prologue + jump-back stored by `vivivi_loader::detour` before
        // this hook can run; preserves all four register args and returns `rax` verbatim.
        let original: extern "system" fn(usize, usize, usize, usize) -> usize =
            unsafe { std::mem::transmute(ORIG_POOL_INIT.load(Ordering::Acquire)) };
        original(a, b, c, d)
    }

    pub fn install(blake3_hex: &str, base: usize) {
        let env = std::env::var("VIVIVI_CMDBUF_CHUNKS").ok();
        let Some(target) = parse_target(env.as_deref()) else {
            return;
        };
        let Some(phases) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.render_phases) else {
            return;
        };
        let f = phases.cmdbuf_pool_init;
        // Verify the 11-byte prologue before detouring; fail gracefully on mismatch.
        // SAFETY: `base` is the mapped title image and no title thread runs yet.
        let got = unsafe { std::slice::from_raw_parts((base + f.rva) as *const u8, f.entry.len()) };
        if got != f.entry {
            tracing::warn!(
                "hook: cmdbuf_pool_init at title+{:#x} prologue mismatch (got {:02x?}, expected {:02x?}); chunk_count unchanged",
                f.rva,
                got,
                f.entry
            );
            return;
        }
        CHUNK_COUNT_ADDR.store(base + phases.chunk_count, Ordering::Release);
        TARGET_CHUNKS.store(target, Ordering::Release);
        // SAFETY: exact verified 11-byte prologue with no RIP-relative operands; no title threads run yet.
        match unsafe {
            vivivi_loader::detour(
                base + f.rva,
                f.entry,
                f.rip_relative,
                cmdbuf_pool_init_detour as *const () as usize,
                &ORIG_POOL_INIT,
            )
        } {
            Ok(()) => tracing::info!(
                "hook: cmdbuf_pool_init at title+{:#x} raises chunk_count to {target} (VIVIVI_CMDBUF_CHUNKS)",
                f.rva
            ),
            Err(e) => tracing::warn!(
                "hook: cmdbuf_pool_init at title+{:#x} not placed: {e}; chunk_count unchanged",
                f.rva
            ),
        }
    }
}

/// Raises the title's command-buffer chunk pool count (`0x0A94_3914`, stock `216`)
/// to `448` (configurable via `VIVIVI_CMDBUF_CHUNKS`, clamped to `216..=512`,
/// `"0"` or `"off"` disables) right before `cmdbuf_pool_init` (`0x05C5_FF00`)
/// allocates the pool and calls `transient_pool_init`. Call before the title runs.
pub fn install_cmdbuf_chunks_hook(blake3_hex: &str, base: usize) {
    cmdbuf_chunks_hook::install(blake3_hex, base);
}

#[cfg(test)]
mod cmdbuf_chunks_tests {
    use super::cmdbuf_chunks_hook::parse_target;

    #[test]
    fn parse_cmdbuf_chunks_env() {
        assert_eq!(parse_target(None), Some(448));
        assert_eq!(parse_target(Some("")), Some(448));
        assert_eq!(parse_target(Some("0")), None);
        assert_eq!(parse_target(Some("off")), None);
        assert_eq!(parse_target(Some(" OFF ")), None);
        assert_eq!(parse_target(Some("false")), None);
        assert_eq!(parse_target(Some("100")), Some(216));
        assert_eq!(parse_target(Some("216")), Some(216));
        assert_eq!(parse_target(Some("384")), Some(384));
        assert_eq!(parse_target(Some("448")), Some(448));
        assert_eq!(parse_target(Some("512")), Some(512));
        assert_eq!(parse_target(Some("999")), Some(512));
        assert_eq!(parse_target(Some("bogus")), Some(448));
    }
}

// ---------------------------------------------------------------------------
// Wave 12B: Pure-math & read-only native game hooks
//   - Master gate: `VIVIVI_OPT_GAME_HOOKS` (default on; off when 0/off/false)
//   - Individual disable flags: `VIVIVI_VBAP_AVX2=0`, `VIVIVI_AMBISONICS_AVX2=0`,
//     `VIVIVI_HASH_FASTMOD=0`
// ---------------------------------------------------------------------------

#[inline]
fn opt_game_hook_enabled(specific_env: &str) -> bool {
    let disabled = |name: &str| {
        std::env::var(name)
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"))
    };
    !disabled("VIVIVI_OPT_GAME_HOOKS") && !disabled(specific_env)
}

// ---------------------------------------------------------------------------
// Wave 12B #1: AVX2 8-wide 3D audio VBAP (`0x04DA_09D0` + `0x04DA_0750`)
// ---------------------------------------------------------------------------

mod vbap_avx2_hook {
    use std::cell::RefCell;
    use std::sync::atomic::AtomicUsize;

    /// `9.999999974752427e-07f32` (`0x3586_37bd`), threshold in mode 1.
    pub(super) const VBAP_EPS: f32 = f32::from_bits(0x3586_37bd);
    /// `FLT_MIN` (`0x0080_0000`), minimum squared norm for normalization.
    const MIN_NORM_SQ: f32 = f32::MIN_POSITIVE;
    const MAX_CACHE_ENTRIES: usize = 8;

    static ORIG_FIND_TRI: AtomicUsize = AtomicUsize::new(0);
    static ORIG_ACCUM: AtomicUsize = AtomicUsize::new(0);

    #[repr(C)]
    pub(super) struct VbapMesh {
        pub _pad0: u32,
        pub count: i32,
        pub matrices: *const [[f32; 4]; 3],
    }

    struct SoaEntry {
        ptr: usize,
        count: i32,
        first_bits: [u32; 12],
        last_bits: [u32; 12],
        r0x: Vec<f32>,
        r0y: Vec<f32>,
        r0z: Vec<f32>,
        r1x: Vec<f32>,
        r1y: Vec<f32>,
        r1z: Vec<f32>,
        r2x: Vec<f32>,
        r2y: Vec<f32>,
        r2z: Vec<f32>,
        age: u64,
    }

    struct SoaCache {
        entries: Vec<SoaEntry>,
        clock: u64,
    }

    impl SoaCache {
        const fn new() -> Self {
            Self { entries: Vec::new(), clock: 0 }
        }

        #[inline]
        unsafe fn get_or_build(&mut self, matrices: *const [[f32; 4]; 3], count: i32) -> &SoaEntry {
            let ptr = matrices as usize;
            let count_usize = count as usize;
            // SAFETY: caller ensures `count > 0` and `matrices[0..count]` is valid.
            let first_bits = unsafe { mat_bits(&*matrices) };
            let last_bits = unsafe { mat_bits(&*matrices.add(count_usize - 1)) };
            self.clock = self.clock.wrapping_add(1);
            let now = self.clock;

            if let Some(pos) = self.entries.iter().position(|e| {
                e.ptr == ptr && e.count == count && e.first_bits == first_bits && e.last_bits == last_bits
            }) {
                self.entries[pos].age = now;
                return &self.entries[pos];
            }

            let padded = count_usize.div_ceil(8) * 8;
            let slot = if let Some(pos) = self.entries.iter().position(|e| e.ptr == ptr) {
                pos
            } else if self.entries.len() < MAX_CACHE_ENTRIES {
                self.entries.push(SoaEntry {
                    ptr: 0,
                    count: 0,
                    first_bits: [0; 12],
                    last_bits: [0; 12],
                    r0x: Vec::new(),
                    r0y: Vec::new(),
                    r0z: Vec::new(),
                    r1x: Vec::new(),
                    r1y: Vec::new(),
                    r1z: Vec::new(),
                    r2x: Vec::new(),
                    r2y: Vec::new(),
                    r2z: Vec::new(),
                    age: 0,
                });
                self.entries.len() - 1
            } else {
                self.entries
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, e)| e.age)
                    .map(|(i, _)| i)
                    .unwrap_or(0)
            };

            let e = &mut self.entries[slot];
            e.ptr = ptr;
            e.count = count;
            e.first_bits = first_bits;
            e.last_bits = last_bits;
            e.age = now;

            e.r0x.clear();
            e.r0y.clear();
            e.r0z.clear();
            e.r1x.clear();
            e.r1y.clear();
            e.r1z.clear();
            e.r2x.clear();
            e.r2y.clear();
            e.r2z.clear();
            e.r0x.resize(padded, 0.0);
            e.r0y.resize(padded, 0.0);
            e.r0z.resize(padded, 0.0);
            e.r1x.resize(padded, 0.0);
            e.r1y.resize(padded, 0.0);
            e.r1z.resize(padded, 0.0);
            e.r2x.resize(padded, 0.0);
            e.r2y.resize(padded, 0.0);
            e.r2z.resize(padded, 0.0);

            for i in 0..count_usize {
                // SAFETY: `i < count` within valid `matrices`.
                let m = unsafe { *matrices.add(i) };
                e.r0x[i] = m[0][0];
                e.r0y[i] = m[0][1];
                e.r0z[i] = m[0][2];
                e.r1x[i] = m[1][0];
                e.r1y[i] = m[1][1];
                e.r1z[i] = m[1][2];
                e.r2x[i] = m[2][0];
                e.r2y[i] = m[2][1];
                e.r2z[i] = m[2][2];
            }

            &self.entries[slot]
        }
    }

    thread_local! {
        static SOA_CACHE: RefCell<SoaCache> = const { RefCell::new(SoaCache::new()) };
    }

    #[inline(always)]
    fn mat_bits(m: &[[f32; 4]; 3]) -> [u32; 12] {
        [
            m[0][0].to_bits(),
            m[0][1].to_bits(),
            m[0][2].to_bits(),
            m[0][3].to_bits(),
            m[1][0].to_bits(),
            m[1][1].to_bits(),
            m[1][2].to_bits(),
            m[1][3].to_bits(),
            m[2][0].to_bits(),
            m[2][1].to_bits(),
            m[2][2].to_bits(),
            m[2][3].to_bits(),
        ]
    }

    #[inline]
    pub(super) unsafe fn vbap_find_tri_scalar(
        mode: i32,
        dir: &[f32; 4],
        mesh: &VbapMesh,
        out_w: &mut [f32; 4],
    ) -> i32 {
        *out_w = [0.0; 4];
        let count = mesh.count;
        if count <= 0 || mesh.matrices.is_null() {
            return -1;
        }
        let dx = dir[0];
        let dy = dir[1];
        let dz = dir[2];
        if (mode & !2) == 0 {
            let mut best_min = -f32::MAX;
            let mut best_neg = 3.0f32;
            let mut best_idx = -1i32;
            for i in 0..count as usize {
                // SAFETY: caller guarantees `matrices[0..count]` is valid.
                let m = unsafe { *mesh.matrices.add(i) };
                let w0 = m[0][2].mul_add(dz, m[0][1].mul_add(dy, dx * m[0][0]));
                let w1 = m[1][2].mul_add(dz, m[1][1].mul_add(dy, dx * m[1][0]));
                let w2 = m[2][2].mul_add(dz, m[2][1].mul_add(dy, dx * m[2][0]));
                let min_w = w0.min(w1).min(w2);
                if min_w > best_min {
                    // Strictly `< 0.0` counts as 1; `+0.0` and `-0.0` count as 0.
                    let neg = ((w0 < 0.0) as u32 + (w1 < 0.0) as u32 + (w2 < 0.0) as u32) as f32;
                    if neg <= best_neg {
                        best_idx = (i as i32) * 3;
                        *out_w = [w0, w1, w2, 0.0];
                        best_min = min_w;
                        best_neg = neg;
                    }
                }
            }
            best_idx
        } else if mode == 1 {
            let mut best_idx = -1i32;
            for i in 0..count as usize {
                // SAFETY: caller guarantees `matrices[0..count]` is valid.
                let m = unsafe { *mesh.matrices.add(i) };
                let w0 = m[0][2].mul_add(dz, m[0][1].mul_add(dy, dx * m[0][0]));
                let w1 = m[1][2].mul_add(dz, m[1][1].mul_add(dy, dx * m[1][0]));
                let w2 = m[2][2].mul_add(dz, m[2][1].mul_add(dy, dx * m[2][0]));
                let dot = w0 * w0 + w1 * w1 + w2 * w2;
                if dot >= MIN_NORM_SQ {
                    let inv = 1.0f32 / dot.sqrt();
                    if inv.is_finite() && inv > 0.0 {
                        let wn0 = w0 * inv;
                        let wn1 = w1 * inv;
                        let wn2 = w2 * inv;
                        if wn0 > VBAP_EPS && wn1 > VBAP_EPS && wn2 > VBAP_EPS {
                            *out_w = [wn0, wn1, wn2, 0.0];
                            best_idx = (i as i32) * 3;
                        }
                    }
                }
            }
            best_idx
        } else {
            -1
        }
    }

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    #[target_feature(enable = "avx2,fma")]
    unsafe fn vbap_find_tri_avx2(
        mode: i32,
        dir: &[f32; 4],
        soa: &SoaEntry,
        out_w: &mut [f32; 4],
    ) -> i32 {
        #[cfg(target_arch = "x86")]
        use std::arch::x86::*;
        #[cfg(target_arch = "x86_64")]
        use std::arch::x86_64::*;

        let count = soa.count as usize;
        let dx = _mm256_set1_ps(dir[0]);
        let dy = _mm256_set1_ps(dir[1]);
        let dz = _mm256_set1_ps(dir[2]);

        let r0x = soa.r0x.as_ptr();
        let r0y = soa.r0y.as_ptr();
        let r0z = soa.r0z.as_ptr();
        let r1x = soa.r1x.as_ptr();
        let r1y = soa.r1y.as_ptr();
        let r1z = soa.r1z.as_ptr();
        let r2x = soa.r2x.as_ptr();
        let r2y = soa.r2y.as_ptr();
        let r2z = soa.r2z.as_ptr();

        if (mode & !2) == 0 {
            let mut best_min = -f32::MAX;
            let mut best_neg = 3.0f32;
            let mut best_idx = -1i32;
            let mut best_min_v = _mm256_set1_ps(best_min);

            let mut base = 0usize;
            while base < count {
                // SAFETY: all SoA arrays are padded to `count.div_ceil(8) * 8`.
                unsafe {
                    let wx = _mm256_fmadd_ps(
                        dz,
                        _mm256_loadu_ps(r0z.add(base)),
                        _mm256_fmadd_ps(
                            dy,
                            _mm256_loadu_ps(r0y.add(base)),
                            _mm256_mul_ps(dx, _mm256_loadu_ps(r0x.add(base))),
                        ),
                    );
                    let wy = _mm256_fmadd_ps(
                        dz,
                        _mm256_loadu_ps(r1z.add(base)),
                        _mm256_fmadd_ps(
                            dy,
                            _mm256_loadu_ps(r1y.add(base)),
                            _mm256_mul_ps(dx, _mm256_loadu_ps(r1x.add(base))),
                        ),
                    );
                    let wz = _mm256_fmadd_ps(
                        dz,
                        _mm256_loadu_ps(r2z.add(base)),
                        _mm256_fmadd_ps(
                            dy,
                            _mm256_loadu_ps(r2y.add(base)),
                            _mm256_mul_ps(dx, _mm256_loadu_ps(r2x.add(base))),
                        ),
                    );
                    let min_w = _mm256_min_ps(_mm256_min_ps(wx, wy), wz);
                    let mut mask = _mm256_movemask_ps(_mm256_cmp_ps(best_min_v, min_w, _CMP_LT_OQ)) as u32;
                    if mask != 0 {
                        let mut wx_arr = [0.0f32; 8];
                        let mut wy_arr = [0.0f32; 8];
                        let mut wz_arr = [0.0f32; 8];
                        _mm256_storeu_ps(wx_arr.as_mut_ptr(), wx);
                        _mm256_storeu_ps(wy_arr.as_mut_ptr(), wy);
                        _mm256_storeu_ps(wz_arr.as_mut_ptr(), wz);
                        while mask != 0 {
                            let lane = mask.trailing_zeros() as usize;
                            mask &= mask - 1;
                            let i = base + lane;
                            if i >= count {
                                break;
                            }
                            let w0 = wx_arr[lane];
                            let w1 = wy_arr[lane];
                            let w2 = wz_arr[lane];
                            let min_s = w0.min(w1).min(w2);
                            if min_s > best_min {
                                let neg = ((w0 < 0.0) as u32 + (w1 < 0.0) as u32 + (w2 < 0.0) as u32) as f32;
                                if neg <= best_neg {
                                    best_idx = (i as i32) * 3;
                                    *out_w = [w0, w1, w2, 0.0];
                                    best_min = min_s;
                                    best_neg = neg;
                                    best_min_v = _mm256_set1_ps(best_min);
                                }
                            }
                        }
                    }
                }
                base += 8;
            }
            best_idx
        } else {
            // Mode 1: reverse-scan chunks & lanes so the first match is the last matching triangle.
            let zero_v = _mm256_setzero_ps();
            let mut chunk_start = count.div_ceil(8) * 8;
            while chunk_start > 0 {
                chunk_start -= 8;
                // SAFETY: all SoA arrays are padded to `count.div_ceil(8) * 8`.
                unsafe {
                    let wx = _mm256_fmadd_ps(
                        dz,
                        _mm256_loadu_ps(r0z.add(chunk_start)),
                        _mm256_fmadd_ps(
                            dy,
                            _mm256_loadu_ps(r0y.add(chunk_start)),
                            _mm256_mul_ps(dx, _mm256_loadu_ps(r0x.add(chunk_start))),
                        ),
                    );
                    let wy = _mm256_fmadd_ps(
                        dz,
                        _mm256_loadu_ps(r1z.add(chunk_start)),
                        _mm256_fmadd_ps(
                            dy,
                            _mm256_loadu_ps(r1y.add(chunk_start)),
                            _mm256_mul_ps(dx, _mm256_loadu_ps(r1x.add(chunk_start))),
                        ),
                    );
                    let wz = _mm256_fmadd_ps(
                        dz,
                        _mm256_loadu_ps(r2z.add(chunk_start)),
                        _mm256_fmadd_ps(
                            dy,
                            _mm256_loadu_ps(r2y.add(chunk_start)),
                            _mm256_mul_ps(dx, _mm256_loadu_ps(r2x.add(chunk_start))),
                        ),
                    );
                    let min_w = _mm256_min_ps(_mm256_min_ps(wx, wy), wz);
                    let mut mask = _mm256_movemask_ps(_mm256_cmp_ps(zero_v, min_w, _CMP_LT_OQ)) as u8;
                    if chunk_start + 8 > count {
                        let valid = count - chunk_start;
                        mask &= ((1u16 << valid) - 1) as u8;
                    }
                    if mask != 0 {
                        let mut wx_arr = [0.0f32; 8];
                        let mut wy_arr = [0.0f32; 8];
                        let mut wz_arr = [0.0f32; 8];
                        _mm256_storeu_ps(wx_arr.as_mut_ptr(), wx);
                        _mm256_storeu_ps(wy_arr.as_mut_ptr(), wy);
                        _mm256_storeu_ps(wz_arr.as_mut_ptr(), wz);
                        while mask != 0 {
                            let lane = 7 - (mask.leading_zeros() as usize);
                            mask &= !(1u8 << lane);
                            let w0 = wx_arr[lane];
                            let w1 = wy_arr[lane];
                            let w2 = wz_arr[lane];
                            let dot = w0 * w0 + w1 * w1 + w2 * w2;
                            if dot >= MIN_NORM_SQ {
                                let inv = 1.0f32 / dot.sqrt();
                                if inv.is_finite() && inv > 0.0 {
                                    let wn0 = w0 * inv;
                                    let wn1 = w1 * inv;
                                    let wn2 = w2 * inv;
                                    if wn0 > VBAP_EPS && wn1 > VBAP_EPS && wn2 > VBAP_EPS {
                                        *out_w = [wn0, wn1, wn2, 0.0];
                                        return ((chunk_start + lane) as i32) * 3;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            -1
        }
    }

    #[inline]
    pub(super) unsafe fn vbap_find_tri_inner(
        mode: i32,
        dir: *const [f32; 4],
        mesh: *const VbapMesh,
        out_w: *mut [f32; 4],
    ) -> i32 {
        if out_w.is_null() {
            return -1;
        }
        // SAFETY: caller guarantees `out_w` is writable.
        unsafe { *out_w = [0.0; 4] };
        if dir.is_null() || mesh.is_null() {
            return -1;
        }
        if (mode & !2) != 0 && mode != 1 {
            return -1;
        }
        // SAFETY: caller guarantees `mesh` and `dir` are valid.
        let m = unsafe { &*mesh };
        if m.count <= 0 || m.matrices.is_null() {
            return -1;
        }
        let d = unsafe { &*dir };
        let out = unsafe { &mut *out_w };

        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
            return SOA_CACHE.with(|cell| {
                let mut cache = cell.borrow_mut();
                // SAFETY: `m.count > 0` and `m.matrices` is valid.
                let soa = unsafe { cache.get_or_build(m.matrices, m.count) };
                // SAFETY: runtime-checked AVX2 + FMA.
                unsafe { vbap_find_tri_avx2(mode, d, soa, out) }
            });
        }
        // SAFETY: fallback scalar implementation.
        unsafe { vbap_find_tri_scalar(mode, d, m, out) }
    }

    pub(super) extern "system" fn vbap_find_tri(
        mode: i32,
        dir: *const [f32; 4],
        mesh: *const VbapMesh,
        out_w: *mut [f32; 4],
    ) -> i32 {
        // SAFETY: exact ABI match for `0x04DA_09D0`.
        unsafe { vbap_find_tri_inner(mode, dir, mesh, out_w) }
    }

    pub(super) extern "system" fn vbap_accum(
        mode: i32,
        dirs: *const [f32; 4],
        gains: *const f32,
        num_points: u32,
        layout: *const u8,
        out_gains: *mut f32,
        cached_idx: *const i32,
        cached_w: *const [f32; 4],
    ) {
        if num_points == 0 || layout.is_null() || out_gains.is_null() {
            return;
        }
        // SAFETY: verified layout offsets from `0x04DA_0750`.
        let (tri_indices, mesh) = unsafe {
            let tri_indices = layout.add(8).cast::<*const u16>().read();
            let mesh = layout.add(0x20).cast::<VbapMesh>();
            (tri_indices, mesh)
        };
        if tri_indices.is_null() {
            return;
        }
        let inv_n = 1.0f32 / (num_points as f32);
        let use_cache = !cached_idx.is_null() && !cached_w.is_null();
        if !use_cache && dirs.is_null() {
            return;
        }
        for i in 0..num_points as usize {
            let mut w = [0.0f32; 4];
            let idx = if use_cache {
                // SAFETY: `i < num_points` in caller-provided cache arrays.
                unsafe {
                    w = *cached_w.add(i);
                    *cached_idx.add(i)
                }
            } else {
                // SAFETY: `i < num_points` in caller-provided `dirs`.
                unsafe { vbap_find_tri_inner(mode, dirs.add(i), mesh, &mut w) }
            };
            if idx == -1 {
                continue;
            }
            // SAFETY: `gains` is either null or holds `num_points` floats.
            let g = if !gains.is_null() {
                unsafe { *gains.add(i) }
            } else {
                1.0
            };
            let dot = w[0] * w[0] + w[1] * w[1] + w[2] * w[2];
            let scale = if dot >= MIN_NORM_SQ {
                let inv = 1.0f32 / dot.sqrt();
                if inv.is_finite() { inv * inv_n * g } else { 0.0 }
            } else {
                0.0
            };
            let base = idx as usize;
            // SAFETY: valid triangle index triplet and speaker output array.
            unsafe {
                let i0 = *tri_indices.add(base) as usize;
                let i1 = *tri_indices.add(base + 1) as usize;
                let i2 = *tri_indices.add(base + 2) as usize;
                *out_gains.add(i0) += w[0] * scale;
                *out_gains.add(i1) += w[1] * scale;
                *out_gains.add(i2) += w[2] * scale;
            }
        }
    }

    pub fn install(blake3_hex: &str, base: usize) {
        if !super::opt_game_hook_enabled("VIVIVI_VBAP_AVX2") {
            return;
        }
        let Some(v) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.vbap) else {
            return;
        };
        // SAFETY: verified entry bytes for exact build hash; no title threads run yet.
        match unsafe {
            vivivi_loader::detour(
                base + v.find_tri.rva,
                v.find_tri.entry,
                v.find_tri.rip_relative,
                vbap_find_tri as *const () as usize,
                &ORIG_FIND_TRI,
            )
        } {
            Ok(()) => tracing::info!(
                "hook: vbap_find_tri at title+{:#x} uses AVX2 8-wide SoA (VIVIVI_VBAP_AVX2)",
                v.find_tri.rva
            ),
            Err(e) => tracing::warn!("hook: vbap_find_tri at title+{:#x} not placed: {e}", v.find_tri.rva),
        }
        // SAFETY: verified entry bytes for exact build hash; no title threads run yet.
        match unsafe {
            vivivi_loader::detour(
                base + v.accum.rva,
                v.accum.entry,
                v.accum.rip_relative,
                vbap_accum as *const () as usize,
                &ORIG_ACCUM,
            )
        } {
            Ok(()) => tracing::info!(
                "hook: vbap_accum at title+{:#x} uses AVX2 VBAP kernel (VIVIVI_VBAP_AVX2)",
                v.accum.rva
            ),
            Err(e) => tracing::warn!("hook: vbap_accum at title+{:#x} not placed: {e}", v.accum.rva),
        }
    }
}

pub fn vbap_avx2(blake3_hex: &str, base: usize) {
    vbap_avx2_hook::install(blake3_hex, base);
}

// ---------------------------------------------------------------------------
// Wave 12B #2: AVX2 36-channel Ambisonics MatVec (`0x04D9_E570`)
// ---------------------------------------------------------------------------

mod ambisonics_avx2_hook {
    use std::sync::atomic::AtomicUsize;

    const ROW_STRIDE_FLOATS: usize = 40; // 160 bytes
    const DOT_FLOATS: usize = 36;

    static ORIG_MATVEC: AtomicUsize = AtomicUsize::new(0);

    pub(super) unsafe fn matvec36_scalar(
        vec_a: *const f32,
        rows: *const f32,
        n_rows: usize,
        n_valid: usize,
        out: *mut f32,
    ) {
        let valid = n_rows.min(n_valid);
        for i in 0..valid {
            // SAFETY: `i < valid <= n_valid` and each row has stride 40 floats.
            unsafe {
                let row = rows.add(i * ROW_STRIDE_FLOATS);
                let mut sum = 0.0f32;
                for j in 0..DOT_FLOATS {
                    sum = (*vec_a.add(j)).mul_add(*row.add(j), sum);
                }
                *out.add(i) = sum;
            }
        }
        for i in valid..n_rows {
            // SAFETY: `i < n_rows`.
            unsafe { *out.add(i) = 0.0 };
        }
    }

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    #[target_feature(enable = "avx2,fma")]
    pub(super) unsafe fn matvec36_avx2(
        vec_a: *const f32,
        rows: *const f32,
        n_rows: usize,
        n_valid: usize,
        out: *mut f32,
    ) {
        #[cfg(target_arch = "x86")]
        use std::arch::x86::*;
        #[cfg(target_arch = "x86_64")]
        use std::arch::x86_64::*;

        // SAFETY: `vec_a` holds 36 floats (144 bytes).
        let (a0, a1, a2, a3, a4) = unsafe {
            (
                _mm256_loadu_ps(vec_a),
                _mm256_loadu_ps(vec_a.add(8)),
                _mm256_loadu_ps(vec_a.add(16)),
                _mm256_loadu_ps(vec_a.add(24)),
                _mm_loadu_ps(vec_a.add(32)),
            )
        };

        let valid = n_rows.min(n_valid);
        for i in 0..valid {
            // SAFETY: `i < valid` and each row has stride 40 floats (>= 36).
            unsafe {
                let row = rows.add(i * ROW_STRIDE_FLOATS);
                let r0 = _mm256_loadu_ps(row);
                let r1 = _mm256_loadu_ps(row.add(8));
                let r2 = _mm256_loadu_ps(row.add(16));
                let r3 = _mm256_loadu_ps(row.add(24));
                let r4 = _mm_loadu_ps(row.add(32));

                let acc0 = _mm256_fmadd_ps(a1, r1, _mm256_mul_ps(a0, r0));
                let acc1 = _mm256_fmadd_ps(a3, r3, _mm256_mul_ps(a2, r2));
                let acc = _mm256_add_ps(acc0, acc1);
                let lo = _mm256_castps256_ps128(acc);
                let hi = _mm256_extractf128_ps(acc, 1);
                let sum4 = _mm_fmadd_ps(a4, r4, _mm_add_ps(lo, hi));
                let sum2 = _mm_add_ps(sum4, _mm_movehl_ps(sum4, sum4));
                let sum1 = _mm_add_ss(sum2, _mm_shuffle_ps(sum2, sum2, 1));
                *out.add(i) = _mm_cvtss_f32(sum1);
            }
        }
        for i in valid..n_rows {
            // SAFETY: `i < n_rows`.
            unsafe { *out.add(i) = 0.0 };
        }
    }

    pub(super) extern "system" fn ambisonics_matvec36(
        vec_a: *const f32,
        mat_obj: *const u8,
        out_obj: *const u8,
    ) {
        if vec_a.is_null() || mat_obj.is_null() || out_obj.is_null() {
            return;
        }
        // SAFETY: verified offsets from `0x04D9_E570`.
        let (n_rows, n_valid, rows, out) = unsafe {
            let n_rows = mat_obj.add(0x64).cast::<u32>().read() as usize;
            if n_rows == 0 {
                return;
            }
            let n_valid = mat_obj.add(0x24).cast::<u32>().read() as usize;
            let rows = mat_obj.add(0x28).cast::<*const f32>().read();
            let out = out_obj.add(8).cast::<*mut f32>().read();
            (n_rows, n_valid, rows, out)
        };
        if out.is_null() {
            return;
        }
        if rows.is_null() {
            for i in 0..n_rows {
                // SAFETY: `out` has `n_rows` elements.
                unsafe { *out.add(i) = 0.0 };
            }
            return;
        }
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
            // SAFETY: runtime-checked AVX2 + FMA; valid buffers.
            unsafe { matvec36_avx2(vec_a, rows, n_rows, n_valid, out) };
            return;
        }
        // SAFETY: fallback scalar implementation.
        unsafe { matvec36_scalar(vec_a, rows, n_rows, n_valid, out) };
    }

    pub fn install(blake3_hex: &str, base: usize) {
        if !super::opt_game_hook_enabled("VIVIVI_AMBISONICS_AVX2") {
            return;
        }
        let Some(f) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.ambisonics_matvec) else {
            return;
        };
        // SAFETY: verified entry bytes for exact build hash; no title threads run yet.
        match unsafe {
            vivivi_loader::detour(
                base + f.rva,
                f.entry,
                f.rip_relative,
                ambisonics_matvec36 as *const () as usize,
                &ORIG_MATVEC,
            )
        } {
            Ok(()) => tracing::info!(
                "hook: ambisonics_matvec36 at title+{:#x} uses AVX2+FMA (VIVIVI_AMBISONICS_AVX2)",
                f.rva
            ),
            Err(e) => tracing::warn!(
                "hook: ambisonics_matvec36 at title+{:#x} not placed: {e}",
                f.rva
            ),
        }
    }
}

pub fn ambisonics_avx2(blake3_hex: &str, base: usize) {
    ambisonics_avx2_hook::install(blake3_hex, base);
}

// ---------------------------------------------------------------------------
// Wave 12B #3: Fast-mod hash lookups (`0x04F0_EC80`, `0x04F0_ED60`, `0x04F0_EC00`)
// ---------------------------------------------------------------------------

mod hash_fastmod_hook {
    use std::cell::Cell;
    use std::sync::atomic::AtomicUsize;

    static ORIG_FIND_64: AtomicUsize = AtomicUsize::new(0);
    static ORIG_FIND_PTR: AtomicUsize = AtomicUsize::new(0);
    static ORIG_MURMUR3: AtomicUsize = AtomicUsize::new(0);

    thread_local! {
        static MAGIC_CACHE: Cell<[(u32, u64); 4]> = const { Cell::new([(0, 0); 4]) };
    }

    /// Exact `key % (d as u64)` for all `key: u64` and `d >= 1`, avoiding x86 `div r64`.
    #[inline]
    pub(super) fn fast_mod_u64(key: u64, d: u32) -> usize {
        debug_assert!(d != 0);
        if d.is_power_of_two() {
            return (key & (d - 1) as u64) as usize;
        }
        let inv = MAGIC_CACHE.with(|cell| {
            let mut cache = cell.get();
            if cache[0].0 == d {
                return cache[0].1;
            }
            for i in 1..cache.len() {
                if cache[i].0 == d {
                    let entry = cache[i];
                    cache.copy_within(0..i, 1);
                    cache[0] = entry;
                    cell.set(cache);
                    return entry.1;
                }
            }
            let computed = ((1u128 << 64) / (d as u128)) as u64;
            cache.rotate_right(1);
            cache[0] = (d, computed);
            cell.set(cache);
            computed
        });
        let q = (((key as u128) * (inv as u128)) >> 64) as u64;
        let mut r = key.wrapping_sub(q.wrapping_mul(d as u64));
        while r >= d as u64 {
            r -= d as u64;
        }
        r as usize
    }

    pub(super) extern "system" fn hash_find_64(map: *const u8, key: u64) -> *mut u8 {
        // SAFETY: verified layout from `0x04F0_EC80`.
        unsafe {
            let n = map.add(8).cast::<u32>().read();
            if n == 0 {
                return std::ptr::null_mut();
            }
            let buckets = map.cast::<*const *const u8>().read();
            let idx = fast_mod_u64(key, n);
            let mut node = *buckets.add(idx);
            while !node.is_null() {
                if node.cast::<u64>().read() == key {
                    return node.add(8) as *mut u8;
                }
                node = node.add(0x20).cast::<*const u8>().read();
            }
            std::ptr::null_mut()
        }
    }

    pub(super) extern "system" fn hash_find_ptr(
        key_ptr: *const u8,
        map: *const u8,
        out0: *mut u32,
        out1: *mut u32,
    ) {
        // SAFETY: verified layout from `0x04F0_ED60`.
        unsafe {
            let n = map.add(8).cast::<u32>().read();
            if n != 0 {
                let buckets = map.cast::<*const *const u8>().read();
                let key = key_ptr as u64;
                let mut node = *buckets.add(fast_mod_u64(key, n));
                while !node.is_null() {
                    if node.cast::<u64>().read() == key {
                        *out0 = node.add(8).cast::<u32>().read();
                        *out1 = node.add(12).cast::<u32>().read();
                        return;
                    }
                    node = node.add(0x10).cast::<*const u8>().read();
                }
            }
            *out0 = key_ptr.cast::<u32>().read();
            *out1 = key_ptr.add(4).cast::<u16>().read() as u32;
        }
    }

    pub(super) extern "system" fn murmur3_lookup(table: *const u8, key: u32) -> *const u8 {
        // SAFETY: verified combined layout of `0x04F0_EC00` + `0x04F0_ECC0` + `0x04F0_EC50`.
        unsafe {
            let cap = table.add(0x68).cast::<u32>().read();
            if key == 0 || cap == 0 {
                return std::ptr::null();
            }
            let slots = table.add(0x70).cast::<*const u32>().read();
            if slots.is_null() {
                return std::ptr::null();
            }
            let mask = cap.wrapping_sub(1);
            let mut h = key ^ (key >> 16);
            h = h.wrapping_mul(0x85eb_ca6b);
            h ^= h >> 13;
            h = h.wrapping_mul(0xc2b2_ae35);
            h ^= h >> 16;

            let mut i = h & mask;
            let val = loop {
                let k = *slots.add((i as usize) * 2);
                if k == 0 {
                    return std::ptr::null();
                }
                if k == key {
                    break *slots.add((i as usize) * 2 + 1);
                }
                i = i.wrapping_add(1) & mask;
            };
            let idx = val & 0x3f_ffff;
            let limit = table.add(0x80).cast::<u16>().read() as u32;
            if idx == 0x3f_ffff || idx >= limit {
                return std::ptr::null();
            }
            let entries = table.add(0x78).cast::<*const u8>().read();
            if entries.is_null() {
                return std::ptr::null();
            }
            entries.add((idx as usize) << 4)
        }
    }

    pub fn install(blake3_hex: &str, base: usize) {
        if !super::opt_game_hook_enabled("VIVIVI_HASH_FASTMOD") {
            return;
        }
        let Some(h) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.hash_fastmod) else {
            return;
        };
        let detours: [(&str, vivivi_game::hooks::Function, usize, &AtomicUsize); 3] = [
            ("hash_find_64", h.find_64, hash_find_64 as *const () as usize, &ORIG_FIND_64),
            ("hash_find_ptr", h.find_ptr, hash_find_ptr as *const () as usize, &ORIG_FIND_PTR),
            ("murmur3_lookup", h.murmur3_lookup, murmur3_lookup as *const () as usize, &ORIG_MURMUR3),
        ];
        for (name, f, target, slot) in detours {
            // SAFETY: verified entry bytes for exact build hash; no title threads run yet.
            match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, target, slot) } {
                Ok(()) => tracing::info!(
                    "hook: {name} at title+{:#x} uses fast-mod/inline probe (VIVIVI_HASH_FASTMOD)",
                    f.rva
                ),
                Err(e) => tracing::warn!("hook: {name} at title+{:#x} not placed: {e}", f.rva),
            }
        }
    }
}

pub fn hash_fastmod(blake3_hex: &str, base: usize) {
    hash_fastmod_hook::install(blake3_hex, base);
}

#[cfg(test)]
mod wave12b_tests {
    use super::ambisonics_avx2_hook::{ambisonics_matvec36, matvec36_scalar};
    use super::hash_fastmod_hook::{fast_mod_u64, hash_find_64, hash_find_ptr, murmur3_lookup};
    use super::vbap_avx2_hook::{
        VBAP_EPS, VbapMesh, vbap_accum, vbap_find_tri, vbap_find_tri_scalar,
    };

    struct Rng(u64);

    impl Rng {
        fn next_u64(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }

        fn next_f32(&mut self, scale: f32) -> f32 {
            let u = ((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32);
            (u * 2.0 - 1.0) * scale
        }
    }

    fn approx_eq(a: f32, b: f32, tol: f32) -> bool {
        (a - b).abs() <= tol * (1.0 + a.abs().max(b.abs()))
    }

    #[test]
    fn vbap_find_tri_matches_scalar_reference() {
        assert_eq!(VBAP_EPS.to_bits(), 0x3586_37bd);

        let mut rng = Rng(0x1234_5678_9abc_def0);
        // Structured edge counts including 0, 1, 7, 8, 9, 16, 23, 64.
        for &count in &[0usize, 1, 7, 8, 9, 16, 23, 64] {
            let mut mats = vec![[[0.0f32; 4]; 3]; count];
            for m in &mut mats {
                for r in m {
                    r[0] = rng.next_f32(2.0);
                    r[1] = rng.next_f32(2.0);
                    r[2] = rng.next_f32(2.0);
                    r[3] = 0.0;
                }
            }
            let mesh = VbapMesh {
                _pad0: 0,
                count: count as i32,
                matrices: mats.as_ptr(),
            };
            for mode in [0, 1, 2, 3, -1] {
                for _ in 0..8 {
                    let dir = [rng.next_f32(1.0), rng.next_f32(1.0), rng.next_f32(1.0), 0.0];
                    let mut w_ref = [0.0f32; 4];
                    let mut w_got = [0.0f32; 4];
                    let idx_ref = unsafe { vbap_find_tri_scalar(mode, &dir, &mesh, &mut w_ref) };
                    let idx_got = vbap_find_tri(mode, &dir, &mesh, &mut w_got);
                    assert_eq!(idx_got, idx_ref, "count={count} mode={mode} dir={dir:?}");
                    for k in 0..4 {
                        assert!(
                            approx_eq(w_got[k], w_ref[k], 1e-5),
                            "count={count} mode={mode} k={k} got={} ref={}",
                            w_got[k],
                            w_ref[k]
                        );
                    }
                }
            }
        }

        // Negative / zero / -0.0 / tie cases.
        let mats = [
            // Exact zeros and negative zero -> neg count must be 0.
            [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 0.0],
                [-0.0, 0.0, 0.0, 0.0],
            ],
            // Tied min_w with 1 negative component -> must NOT beat neg=0.
            [
                [1.0, 0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0, 0.0],
                [-0.0001, 0.0, 0.0, 0.0],
            ],
            // All strictly positive for mode 1.
            [
                [0.5, 0.1, 0.0, 0.0],
                [0.4, 0.2, 0.0, 0.0],
                [0.3, 0.3, 0.0, 0.0],
            ],
            // Another positive triangle later -> mode 1 must pick the LAST matching one.
            [
                [0.2, 0.1, 0.0, 0.0],
                [0.2, 0.2, 0.0, 0.0],
                [0.2, 0.3, 0.0, 0.0],
            ],
        ];
        let mut mats_vec = mats.to_vec();
        let mesh = VbapMesh {
            _pad0: 0,
            count: mats_vec.len() as i32,
            matrices: mats_vec.as_ptr(),
        };
        for dir in [
            [1.0f32, 0.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
            [0.5, 0.5, 0.0, 0.0],
        ] {
            for mode in [0, 1, 2] {
                let mut w_ref = [0.0f32; 4];
                let mut w_got = [0.0f32; 4];
                let idx_ref = unsafe { vbap_find_tri_scalar(mode, &dir, &mesh, &mut w_ref) };
                let idx_got = vbap_find_tri(mode, &dir, &mesh, &mut w_got);
                assert_eq!(idx_got, idx_ref, "edge dir={dir:?} mode={mode}");
                for k in 0..4 {
                    assert!(approx_eq(w_got[k], w_ref[k], 1e-5));
                }
            }
        }

        // Dynamic cache invalidation when first/last matrix changes in place.
        mats_vec[0][0] = [10.0, 10.0, 10.0, 0.0];
        mats_vec[0][1] = [10.0, 10.0, 10.0, 0.0];
        mats_vec[0][2] = [10.0, 10.0, 10.0, 0.0];
        let dir = [1.0f32, 1.0, 1.0, 0.0];
        let mut w_ref = [0.0f32; 4];
        let mut w_got = [0.0f32; 4];
        assert_eq!(
            vbap_find_tri(0, &dir, &mesh, &mut w_got),
            unsafe { vbap_find_tri_scalar(0, &dir, &mesh, &mut w_ref) }
        );
        assert_eq!(w_got[0], 30.0);

        // 120 randomized meshes.
        for _ in 0..120 {
            let count = ((rng.next_u64() % 40) + 1) as usize;
            let mut r_mats = vec![[[0.0f32; 4]; 3]; count];
            for m in &mut r_mats {
                for r in m {
                    r[0] = rng.next_f32(3.0);
                    r[1] = rng.next_f32(3.0);
                    r[2] = rng.next_f32(3.0);
                    r[3] = 0.0;
                }
            }
            let r_mesh = VbapMesh {
                _pad0: 0,
                count: count as i32,
                matrices: r_mats.as_ptr(),
            };
            let dir = [rng.next_f32(1.0), rng.next_f32(1.0), rng.next_f32(1.0), 0.0];
            for mode in [0, 1, 2] {
                let mut w_ref = [0.0f32; 4];
                let mut w_got = [0.0f32; 4];
                let idx_ref = unsafe { vbap_find_tri_scalar(mode, &dir, &r_mesh, &mut w_ref) };
                let idx_got = vbap_find_tri(mode, &dir, &r_mesh, &mut w_got);
                assert_eq!(idx_got, idx_ref, "rand count={count} mode={mode}");
                for k in 0..4 {
                    assert!(
                        approx_eq(w_got[k], w_ref[k], 1e-5),
                        "rand count={count} mode={mode} k={k} got={} ref={}",
                        w_got[k],
                        w_ref[k]
                    );
                }
            }
        }
    }

    #[test]
    fn vbap_accum_cache_and_gains() {
        let mats = [
            [
                [1.0f32, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
            ],
            [
                [0.0f32, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [1.0, 0.0, 0.0, 0.0],
            ],
        ];
        let tri_indices: [u16; 6] = [0, 1, 2, 1, 2, 3];
        let mut layout = vec![0u8; 0x30];
        unsafe {
            layout.as_mut_ptr().add(8).cast::<*const u16>().write(tri_indices.as_ptr());
            layout.as_mut_ptr().add(0x20).cast::<VbapMesh>().write(VbapMesh {
                _pad0: 0,
                count: mats.len() as i32,
                matrices: mats.as_ptr(),
            });
        }
        let dirs = [[0.6f32, 0.8, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];
        let gains = [2.0f32, 0.5];

        // 0 points -> untouched.
        let mut out_zero = [1.0f32; 4];
        vbap_accum(0, dirs.as_ptr(), gains.as_ptr(), 0, layout.as_ptr(), out_zero.as_mut_ptr(), std::ptr::null(), std::ptr::null());
        assert_eq!(out_zero, [1.0; 4]);

        // Without cache, with gains.
        let mut out_nocache = [0.0f32; 4];
        vbap_accum(0, dirs.as_ptr(), gains.as_ptr(), 2, layout.as_ptr(), out_nocache.as_mut_ptr(), std::ptr::null(), std::ptr::null());
        assert!(out_nocache.iter().any(|&v| v > 0.0));

        // Without cache, null gains (defaults to 1.0).
        let mut out_nogains = [0.0f32; 4];
        vbap_accum(0, dirs.as_ptr(), std::ptr::null(), 2, layout.as_ptr(), out_nogains.as_mut_ptr(), std::ptr::null(), std::ptr::null());
        assert!(out_nogains.iter().any(|&v| v > 0.0));

        // With cache including an `idx == -1` skipped entry.
        let cached_idx = [0i32, -1, 3];
        let cached_w = [
            [3.0f32, 4.0, 0.0, 0.0], // norm = 5 -> [0.6, 0.8, 0.0]
            [9.0f32, 9.0, 9.0, 0.0], // skipped
            [0.0f32, 0.0, 2.0, 0.0], // norm = 2 -> [0.0, 0.0, 1.0]
        ];
        let g3 = [3.0f32, 100.0, 6.0];
        let mut out_cached = [0.0f32; 4];
        vbap_accum(
            0,
            std::ptr::null(),
            g3.as_ptr(),
            3,
            layout.as_ptr(),
            out_cached.as_mut_ptr(),
            cached_idx.as_ptr(),
            cached_w.as_ptr(),
        );
        // inv_n = 1/3; point 0 adds 1.0 * [0.6, 0.8, 0.0] to [0, 1, 2];
        // point 1 skipped; point 2 adds 2.0 * [0.0, 0.0, 1.0] to [1, 2, 3].
        assert!(approx_eq(out_cached[0], 0.6, 1e-6));
        assert!(approx_eq(out_cached[1], 0.8, 1e-6));
        assert!(approx_eq(out_cached[2], 0.0, 1e-6));
        assert!(approx_eq(out_cached[3], 2.0, 1e-6));
    }

    #[test]
    fn ambisonics_matvec36_matches_scalar_reference() {
        let mut rng = Rng(0xfeed_face_cafe_babe);
        let mut vec_a = [0.0f32; 36];
        for v in &mut vec_a {
            *v = rng.next_f32(2.0);
        }

        for &(n_rows, n_valid) in &[(0usize, 0usize), (1, 1), (5, 3), (5, 0), (36, 36), (36, 17)] {
            let mut rows = vec![0.0f32; n_valid * 40];
            for r in &mut rows {
                *r = rng.next_f32(2.0);
            }
            let mut mat_obj = vec![0u8; 0x70];
            unsafe {
                mat_obj.as_mut_ptr().add(0x64).cast::<u32>().write(n_rows as u32);
                mat_obj.as_mut_ptr().add(0x24).cast::<u32>().write(n_valid as u32);
                mat_obj.as_mut_ptr().add(0x28).cast::<*const f32>().write(rows.as_ptr());
            }
            let mut out_got = vec![99.0f32; n_rows];
            let mut out_ref = vec![99.0f32; n_rows];
            let mut out_obj = vec![0u8; 0x10];
            unsafe {
                out_obj.as_mut_ptr().add(8).cast::<*mut f32>().write(out_got.as_mut_ptr());
            }
            ambisonics_matvec36(vec_a.as_ptr(), mat_obj.as_ptr(), out_obj.as_ptr());
            unsafe {
                matvec36_scalar(vec_a.as_ptr(), rows.as_ptr(), n_rows, n_valid, out_ref.as_mut_ptr());
            }
            for i in 0..n_rows {
                if i >= n_valid {
                    assert_eq!(out_got[i], 0.0, "n_rows={n_rows} n_valid={n_valid} i={i}");
                } else {
                    assert!(
                        approx_eq(out_got[i], out_ref[i], 1e-5),
                        "n_rows={n_rows} n_valid={n_valid} i={i} got={} ref={}",
                        out_got[i],
                        out_ref[i]
                    );
                }
            }
        }
    }

    #[test]
    fn fast_mod_and_hash_lookups() {
        let keys = [0u64, 1, 2, u32::MAX as u64, (u32::MAX as u64) + 1, u64::MAX - 1, u64::MAX];
        let divisors = [1u32, 2, 3, 7, 13, 256, 997, u32::MAX - 1, u32::MAX];
        for &d in &divisors {
            for &k in &keys {
                assert_eq!(fast_mod_u64(k, d) as u64, k % (d as u64), "k={k} d={d}");
            }
        }
        let mut rng = Rng(0x0123_4567_89ab_cdef);
        for _ in 0..500 {
            let k = rng.next_u64();
            let d = (rng.next_u64() as u32).max(1);
            assert_eq!(fast_mod_u64(k, d) as u64, k % (d as u64), "k={k} d={d}");
        }

        // hash_find_64: empty map, head hit, chained hit, miss.
        let mut empty_map = [0u8; 16];
        assert!(hash_find_64(empty_map.as_ptr(), 42).is_null());

        #[repr(C)]
        struct Node64 {
            key: u64,
            val: u64,
            pad: [u64; 2],
            next: *const Node64,
        }
        let k1 = 10u64;
        let k2 = 17u64; // collides with k1 mod 7
        let n2 = Node64 { key: k2, val: 0xbbbb, pad: [0; 2], next: std::ptr::null() };
        let n1 = Node64 { key: k1, val: 0xaaaa, pad: [0; 2], next: &n2 };
        let mut buckets64: [*const u8; 7] = [std::ptr::null(); 7];
        buckets64[(k1 % 7) as usize] = (&n1 as *const Node64).cast();
        unsafe {
            empty_map.as_mut_ptr().cast::<*const *const u8>().write(buckets64.as_ptr());
            empty_map.as_mut_ptr().add(8).cast::<u32>().write(7);
        }
        let hit1 = hash_find_64(empty_map.as_ptr(), k1);
        let hit2 = hash_find_64(empty_map.as_ptr(), k2);
        assert_eq!(unsafe { hit1.cast::<u64>().read() }, 0xaaaa);
        assert_eq!(unsafe { hit2.cast::<u64>().read() }, 0xbbbb);
        assert!(hash_find_64(empty_map.as_ptr(), 24).is_null());

        // hash_find_ptr: empty fallback, head hit, chained hit, miss fallback.
        #[repr(C)]
        struct NodePtr {
            key: u64,
            v0: u32,
            v1: u32,
            next: *const NodePtr,
        }
        let key_buf: [u8; 8] = [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x00, 0x00];
        let key_buf2: [u8; 8] = [0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x00, 0x00];
        let mut out0 = 0u32;
        let mut out1 = 0u32;
        let empty_pmap = [0u8; 16];
        hash_find_ptr(key_buf.as_ptr(), empty_pmap.as_ptr(), &mut out0, &mut out1);
        assert_eq!(out0, 0x4433_2211);
        assert_eq!(out1, 0x0000_6655);

        let pnode2 = NodePtr { key: key_buf2.as_ptr() as u64, v0: 77, v1: 88, next: std::ptr::null() };
        let pnode1 = NodePtr { key: key_buf.as_ptr() as u64, v0: 55, v1: 66, next: &pnode2 };
        let mut pbuckets: [*const u8; 5] = [std::ptr::null(); 5];
        pbuckets[(key_buf.as_ptr() as u64 % 5) as usize] = (&pnode1 as *const NodePtr).cast();
        let mut pmap = [0u8; 16];
        unsafe {
            pmap.as_mut_ptr().cast::<*const *const u8>().write(pbuckets.as_ptr());
            pmap.as_mut_ptr().add(8).cast::<u32>().write(5);
        }
        hash_find_ptr(key_buf.as_ptr(), pmap.as_ptr(), &mut out0, &mut out1);
        assert_eq!((out0, out1), (55, 66));
        // Walk from the same bucket regardless of key_buf2's address alignment.
        pbuckets[(key_buf2.as_ptr() as u64 % 5) as usize] = (&pnode1 as *const NodePtr).cast();
        hash_find_ptr(key_buf2.as_ptr(), pmap.as_ptr(), &mut out0, &mut out1);
        assert_eq!((out0, out1), (77, 88));

        let miss_key: [u8; 8] = [1, 2, 3, 4, 5, 6, 0, 0];
        hash_find_ptr(miss_key.as_ptr(), pmap.as_ptr(), &mut out0, &mut out1);
        assert_eq!(out0, 0x0403_0201);
        assert_eq!(out1, 0x0000_0605);

        // murmur3_lookup: direct hit, collision probe, miss, sentinel, out-of-range, key=0, cap=0.
        let mut slots = [0u32; 16]; // cap = 8 pairs
        let fmix32 = |key: u32| -> u32 {
            let mut h = key ^ (key >> 16);
            h = h.wrapping_mul(0x85eb_ca6b);
            h ^= h >> 13;
            h = h.wrapping_mul(0xc2b2_ae35);
            h ^ (h >> 16)
        };
        let target_bucket = (fmix32(101) & 7) as usize;
        let mut colliding = Vec::new();
        for cand in 102u32.. {
            if (fmix32(cand) & 7) as usize == target_bucket {
                colliding.push(cand);
                if colliding.len() == 3 {
                    break;
                }
            }
        }
        let (k_sent, k_oob, k_chain) = (colliding[0], colliding[1], colliding[2]);
        let s0 = target_bucket;
        slots[s0 * 2] = 101;
        slots[s0 * 2 + 1] = 2 | (0xaa << 22); // high bits masked off
        let s1 = (s0 + 1) & 7;
        slots[s1 * 2] = k_sent;
        slots[s1 * 2 + 1] = 0x3f_ffff; // sentinel -> null
        let s2 = (s0 + 2) & 7;
        slots[s2 * 2] = k_oob;
        slots[s2 * 2 + 1] = 5; // >= limit (4) -> null
        let s3 = (s0 + 3) & 7;
        slots[s3 * 2] = k_chain;
        slots[s3 * 2 + 1] = 1; // valid, reached after 3 collision probes

        let entries = [0u8; 4 * 16];
        let mut table = vec![0u8; 0x90];
        unsafe {
            table.as_mut_ptr().add(0x68).cast::<u32>().write(8);
            table.as_mut_ptr().add(0x70).cast::<*const u32>().write(slots.as_ptr());
            table.as_mut_ptr().add(0x78).cast::<*const u8>().write(entries.as_ptr());
            table.as_mut_ptr().add(0x80).cast::<u16>().write(4);
        }
        assert!(murmur3_lookup(table.as_ptr(), 0).is_null());
        assert_eq!(murmur3_lookup(table.as_ptr(), 101), unsafe { entries.as_ptr().add(2 * 16) });
        assert!(murmur3_lookup(table.as_ptr(), k_sent).is_null());
        assert!(murmur3_lookup(table.as_ptr(), k_oob).is_null());
        assert_eq!(murmur3_lookup(table.as_ptr(), k_chain), unsafe { entries.as_ptr().add(16) });
        assert!(murmur3_lookup(table.as_ptr(), 999).is_null());

        unsafe {
            table.as_mut_ptr().add(0x68).cast::<u32>().write(0);
        }
        assert!(murmur3_lookup(table.as_ptr(), 101).is_null());
    }
}

/// Patches the title's constant buffer uploads in the image at `base` to
/// allocate on 256 bytes of the transient pool, if it is a build we have
/// them for (`vivivi_game::hooks::Hooks::constant_alignments`): a table's
/// constant view in the fed graphics heap is then on 256 bytes of its card
/// buffer, and bound where it is with no copy where no heap view reads it
/// (`vivivi_gpu`'s `draw::table_constants`). Without them such a view is
/// copied into the list's scratch memory there, as any view off 256 bytes
/// is. Call before the title runs.
pub fn constant_uploads(blake3_hex: &str, base: usize) {
    let Some(hooks) = vivivi_game::hooks::hooks(blake3_hex).filter(|h| !h.constant_alignments.is_empty()) else {
        tracing::warn!("hook: none for this build (constant buffer uploads): tables' constant views are copied");
        return;
    };
    let placed = hooks
        .constant_alignments
        .iter()
        // SAFETY: the table is for this exact image (its hash), mapped at
        // `base`, and no title code runs yet; `mov r8d, 10h` becomes
        // `mov r8d, 100h`.
        .filter(|&&rva| match unsafe {
            vivivi_loader::patch(base + rva, &[0x41, 0xB8, 0x10, 0, 0, 0], &[0x41, 0xB8, 0, 1, 0, 0])
        } {
            Ok(()) => true,
            Err(e) => {
                tracing::warn!("hook: constant alignment at title+{rva:#x} not patched: {e}");
                false
            }
        })
        .count();
    tracing::debug!(
        "hook: {placed} of {} constant buffer uploads allocate on 256 bytes of the transient pool (bound in place)",
        hooks.constant_alignments.len()
    );
}

/// Whether the title is in its mode without an audio output, as the last
/// [`audio_output_mode`] saw it.
static AUDIO_NO_OUTPUT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Entered at `aud_engine_set_no_output_q(engine, on)`: says when the title
/// gives up on an audio output, and when it has one again after that.
unsafe extern "C" fn audio_output_mode(regs: *mut vivivi_loader::callhook::Regs) {
    // SAFETY: the thunk passes its saved registers.
    let on = unsafe { (*regs).rdx } & 0xFF != 0;
    let was = AUDIO_NO_OUTPUT.swap(on, Ordering::Relaxed);
    if on && !was {
        tracing::warn!(
            "audio: the title found no audio output it could use and runs without sound (it may stay silent until the playback device changes or the game restarts)"
        );
    } else if !on && was {
        tracing::info!("audio: the title has an output again");
    }
}

/// Points the early return of the title's audio mix, taken when it has no
/// output stream, at the function's own exit that gives the stream
/// manager's lock back, and says when the title runs without an output
/// (`vivivi_game::hooks::AudioMixUnlock`), if it is a build we have them
/// for. Without the first, once the title's setup of the playback device
/// has failed the audio thread waits for the lock forever and the title
/// breaks when an effect command buffer is full. Call before the title
/// runs.
pub fn audio_mix_unlock(blake3_hex: &str, base: usize) {
    let Some(p) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.audio_mix_unlock.as_ref()) else {
        tracing::warn!(
            "hook: none for this build (audio mix lock): without a playback device the title's audio stalls and it breaks"
        );
        return;
    };
    let f = &p.no_output;
    // SAFETY: the table is for this exact image (its hash), mapped at
    // `base`, and no title code runs yet; `hook_entry` checks the prologue,
    // which is whole instructions without a relative operand.
    if let Err(e) = unsafe { vivivi_loader::callhook::hook_entry(base + f.rva, f.entry, audio_output_mode) } {
        tracing::warn!("hook: audio output mode not watched: {e}");
    }
    // SAFETY: the table is for this exact image (its hash), mapped at
    // `base`; a read of its code.
    let tail = unsafe { std::slice::from_raw_parts((base + p.tail) as *const u8, p.tail_bytes.len()) };
    if tail != p.tail_bytes {
        tracing::warn!(
            "hook: audio mix lock not patched: the unlocking exit at title+{:#x} is {tail:02x?}, expected {:02x?}",
            p.tail,
            p.tail_bytes
        );
        return;
    }
    let Some(new) = p.patched() else {
        tracing::warn!("hook: audio mix lock not patched: the unlocking exit is out of a jump's reach");
        return;
    };
    // SAFETY: as above, and no title code runs yet; a `je rel32` becomes
    // one of the same length to another exit of the same function.
    match unsafe { vivivi_loader::patch(base + p.rva, &p.bytes, &new) } {
        Ok(()) => tracing::debug!("hook: the audio mix gives the stream lock back when it has no output stream"),
        Err(e) => tracing::warn!("hook: audio mix lock at title+{:#x} not patched: {e}", p.rva),
    }
}

/// The retail build (1.0.2.1) the fixed-address patches below are for.
const RETAIL_BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

/// `mov dword [rcx+0x90], 0x3F2AAAAB` (2/3) in the title's own temporal upscaler's
/// scale call (title+0x28F1E70, vtable 0x146300BF0 +0x48), and the same store of 1.0.
const SCENE_SCALE_AT: usize = 0x028F_1E78;
const SCENE_SCALE_TWO_THIRDS: [u8; 10] = [0xC7, 0x81, 0x90, 0x00, 0x00, 0x00, 0xAB, 0xAA, 0x2A, 0x3F];
const SCENE_SCALE_ONE: [u8; 10] = [0xC7, 0x81, 0x90, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x3F];

/// The largest output the world is drawn at whole: the console's own scene
/// (2560x1440, two thirds of its 3840x2160) is what the title's targets and
/// its write-combined heap are sized for.
const NATIVE_SCENE_MOST: u32 = 2560 * 1440;

/// Whether the world is drawn at the output size on the title's own upscaler path:
/// output at most 2560x1440, the scale 1/1, and not `VIVIVI_NATIVE_SCENE=off`.
pub fn native_scene_wanted(output: Option<(u32, u32)>, one_to_one: bool, env: Option<&str>) -> bool {
    one_to_one && !native_scene_off(env) && output.is_some_and(|(w, h)| w * h <= NATIVE_SCENE_MOST)
}

fn native_scene_off(env: Option<&str>) -> bool {
    env.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off"))
}

/// The world at the output size when the title's own upscaler draws it (the
/// upscaler off; DLSS and FSR answer the title's FidelityFX path, whose render
/// size is `fsr_render_size`'s). The title's size call (title+0x7E92F0) asks
/// the upscaler object it picks for the scene's scale, and the console's own
/// one (type 6) stores a fixed 2/3 at every call, whatever the settings'
/// scale: a 1920x1080 output drew its world at 1280x720 (runs SC1 at 2/3 and
/// NA1 at 1/1 equally sharp, 7 Dec; the old base's run g-1080d, 25 Nov). It
/// stores 1.0 here, as the old base's `VICTORY_RENDER_SIZE` did; the scale
/// 1/1 (`scaling_mode`, the default) keeps the title's ratio for the mode at
/// 1/1 too. Only for an output of at most 2560x1440 ([`NATIVE_SCENE_MOST`]);
/// `VIVIVI_NATIVE_SCENE=off` leaves the title's 2/3. Call before the title runs.
pub fn native_scene(blake3_hex: &str, base: usize, output: Option<(u32, u32)>, one_to_one: bool) {
    if blake3_hex != RETAIL_BUILD {
        return;
    }
    let env = std::env::var("VIVIVI_NATIVE_SCENE").ok();
    if !native_scene_wanted(output, one_to_one, env.as_deref()) {
        let why = if native_scene_off(env.as_deref()) {
            "VIVIVI_NATIVE_SCENE=off".to_owned()
        } else if !one_to_one {
            "scaling_mode is not 1/1".to_owned()
        } else if let Some((w, h)) = output {
            format!("output {w}x{h} is above 2560x1440")
        } else {
            "output at the title's 3840x2160".to_owned()
        };
        println!("resolution     world drawn at the title's 2/3 of the output on its own upscaler path ({why})");
        return;
    }
    // SAFETY: the retail build (its hash), mapped at `base`; the store's ten
    // bytes are compared first and replaced by one of the same length, and
    // no title code runs yet.
    match unsafe { vivivi_loader::patch(base + SCENE_SCALE_AT, &SCENE_SCALE_TWO_THIRDS, &SCENE_SCALE_ONE) } {
        Ok(()) => println!(
            "resolution     world drawn at the output size on the title's own upscaler path (its 2/3 made 1/1; VIVIVI_NATIVE_SCENE=off leaves it)"
        ),
        Err(e) => tracing::warn!("hook: the scene's scale at title+{SCENE_SCALE_AT:#x} not patched: {e}; the world is drawn at 2/3"),
    }
}

/// Computes the 2 MiB-aligned UI memory pool size for two 3840x2160 legacy UI
/// surfaces plus two `w x h` RGBA8 64 KiB-tiled (`SW_64KB_D_X`, 128x128 px/tile)
/// UI targets. The title asserts at `+0x247AF2D` that at most `0x1FFFFF` bytes
/// remain unused in this pool (Issues #7 & #14).
pub fn ui_pool_bytes_for(w: u32, h: u32) -> u32 {
    let surface_64k = |sw: u32, sh: u32| -> u64 {
        u64::from(sw.div_ceil(128)) * u64::from(sh.div_ceil(128)) * 65_536
    };
    let total = surface_64k(3840, 2160) * 2 + surface_64k(w, h) * 2;
    total.next_multiple_of(2 << 20) as u32
}

/// Patches the Series X (`+0x247AD4A`) and Series S (`+0x247AD45`) UI memory
/// pool sizes in the retail build when a custom output resolution is requested,
/// preventing the `+0x247AF2D` (`exit -2147483645`) assert at `System Init`.
pub fn ui_pool_for_resolution(blake3_hex: &str, base: usize, series_s: bool, (w, h): (u32, u32)) {
    const UI_POOL_X: usize = 0x0247_AD4A; // mov ecx, 0x04000000 (64 MiB)
    const UI_POOL_S: usize = 0x0247_AD45; // mov eax, 0x05200000 (82 MiB)
    if blake3_hex != RETAIL_BUILD {
        return;
    }
    // Stock Series X @ 3840x2160 (legacy flag 0) and Stock Series S @ 1920x1080 need no patch.
    if (!series_s && (w, h) == (3840, 2160)) || (series_s && (w, h) == (1920, 1080)) {
        return;
    }
    let pool = ui_pool_bytes_for(w, h);
    let bytes = pool.to_le_bytes();
    let (rva, expected, replacement) = if series_s {
        (
            UI_POOL_S,
            [0xB8, 0x00, 0x00, 0x20, 0x05],
            [0xB8, bytes[0], bytes[1], bytes[2], bytes[3]],
        )
    } else {
        (
            UI_POOL_X,
            [0xB9, 0x00, 0x00, 0x00, 0x04],
            [0xB9, bytes[0], bytes[1], bytes[2], bytes[3]],
        )
    };
    // SAFETY: verified retail build hash and exact stock opcode bytes before patching.
    match unsafe { vivivi_loader::patch(base + rva, &expected, &replacement) } {
        Ok(()) => {
            tracing::info!(
                width = w,
                height = h,
                pool_mb = pool >> 20,
                "hook: UI memory pool patched for custom resolution"
            );
            println!(
                "resolution     UI memory pool adjusted to {} MiB for {w}x{h}",
                pool >> 20
            );
        }
        Err(e) => {
            tracing::warn!("hook: UI pool at title+{rva:#x} not patched: {e}");
        }
    }
}

#[cfg(test)]
mod native_scene_tests {
    use super::*;

    #[test]
    fn the_scene_store_turns_two_thirds_into_one() {
        // Same instruction, only the immediate differs.
        assert_eq!(SCENE_SCALE_TWO_THIRDS[..6], SCENE_SCALE_ONE[..6]);
        let imm = |b: &[u8; 10]| f32::from_le_bytes([b[6], b[7], b[8], b[9]]);
        assert!((imm(&SCENE_SCALE_TWO_THIRDS) - 2.0 / 3.0).abs() < 1e-6);
        assert_eq!(imm(&SCENE_SCALE_ONE), 1.0);
    }

    #[test]
    fn the_scene_is_native_only_up_to_1440p_at_one_to_one() {
        assert!(native_scene_wanted(Some((1920, 1080)), true, None));
        assert!(native_scene_wanted(Some((2560, 1440)), true, None));
        assert!(!native_scene_wanted(Some((3840, 2160)), true, None));
        assert!(!native_scene_wanted(None, true, None));
        assert!(!native_scene_wanted(Some((1920, 1080)), false, None));
        assert!(!native_scene_wanted(Some((1920, 1080)), true, Some("off")));
        assert!(!native_scene_wanted(Some((1920, 1080)), true, Some(" 0 ")));
        assert!(native_scene_wanted(Some((1920, 1080)), true, Some("1")));
    }
}

#[cfg(test)]
mod ui_pool_tests {
    use super::ui_pool_bytes_for;

    #[test]
    fn ui_pool_matches_known_console_and_1440p_sizes() {
        assert_eq!(ui_pool_bytes_for(1920, 1080), 0x0520_0000); // 82 MiB (exact Series S stock)
        assert_eq!(ui_pool_bytes_for(2560, 1440), 0x05E0_0000); // 94 MiB (exact Darner 1440p)
        assert_eq!(ui_pool_bytes_for(3840, 2160), 0x0800_0000); // 128 MiB (exact Darner 4K S)
        assert_eq!(ui_pool_bytes_for(1664, 936), 0x04E0_0000); // 78 MiB
        assert_eq!(ui_pool_bytes_for(1280, 720), 0x0480_0000); // 72 MiB
    }
}

/// The write-combined heap's size given to the title in place of the
/// console's: the most its allocator's u32 offsets hold, on the heap's
/// 2 MiB pages.
const WC_HEAP: u64 = 0xF000_0000;
/// The alias pool's pages given to the title in place of the console's
/// (2 GiB): the title turns the count into bytes in 32 bits.
const ALIAS_PAGES: u32 = 0x8000;

/// `xmem_extheap_alloc_vfn` and `xmem_extheap_free_vfn` as they were.
static WC_HEAP_ALLOC: AtomicUsize = AtomicUsize::new(0);
static WC_HEAP_FREE: AtomicUsize = AtomicUsize::new(0);

/// In place of `xmem_extheap_alloc_vfn(allocator, size, align)`: the
/// function as it was, then the pages of what it handed out are committed
/// if the allocator is the write-combined heap's (`vivivi_gpu::wcdemand`).
extern "system" fn wc_heap_alloc(allocator: u64, size: u64, align: u64) -> u64 {
    // SAFETY: the function as it was, with its arguments.
    let original: extern "system" fn(u64, u64, u64) -> u64 =
        unsafe { std::mem::transmute(WC_HEAP_ALLOC.load(Ordering::Acquire)) };
    let at = original(allocator, size, align);
    vivivi_hle::wcdemand::allocated(allocator as usize, at as usize, size as usize);
    at
}

/// In place of `xmem_extheap_free_vfn(allocator, address)`: the pages only
/// this allocation holds are given back, then the function as it was.
extern "system" fn wc_heap_free(allocator: u64, at: u64) -> u64 {
    vivivi_hle::wcdemand::freeing(allocator as usize, at as usize);
    // SAFETY: the function as it was, with its arguments; its `rax` is passed back.
    let original: extern "system" fn(u64, u64) -> u64 =
        unsafe { std::mem::transmute(WC_HEAP_FREE.load(Ordering::Acquire)) };
    original(allocator, at)
}

/// Gives the title's write-combined heap and its alias pool room past the
/// console's (`vivivi_game::hooks::Capacities`), in the image at `base`,
/// if it is a build we have them for. Both are sized for the console's
/// memory, by the model the title sees, and the title stops at a break
/// when its render targets do not fit: at the render sizes and quality
/// options this host is given they do not (the pool's placer wanted 811
/// and 1293 MiB of its 710; the heap had no range for a target of the
/// output's size). Here neither size is memory: the heap is a reservation
/// committed as the title allocates from it (`vivivi_gpu::wcdemand`), and
/// the pool's pages are a section never committed, its targets and buffers
/// on the card only (`vivivi_gpu::regions`).
///
/// The pool's page numbers lie in a table in the image with room for 1 GiB
/// of pages, so the table moves to memory of ours near the image and the
/// four instructions that address it are aimed there; without that the
/// pool keeps the console's size. Call before the title runs.
/// `slot_ensure` as it was, and the title's lock functions and the range
/// allocator's lock token, as addresses (`vivivi_game::hooks::RangeAllocator`).
static SLOT_ENSURE: AtomicUsize = AtomicUsize::new(0);
static RANGE_LOCK: [AtomicUsize; 3] = [const { AtomicUsize::new(0) }; 3];

/// In place of `slot_ensure(owner, size, slot)`: the function, with the range
/// allocator's lock held from its unlocked size check to its last allocation, so
/// two workers cannot both allocate a slot's live node. The lock is the title's
/// own and recursive: the frees and allocations inside take it again as they did.
extern "system" fn slot_ensuring(owner: u64, size: u64, slot: u64) -> u64 {
    let [lock_fn, unlock_fn, lock] = [0, 1, 2].map(|i| RANGE_LOCK[i].load(Ordering::Acquire));
    // SAFETY: the title's function as it was and its lock functions, whose
    // addresses were stored before the detour was placed; the registers reach
    // the function as its caller set them.
    unsafe {
        let original: extern "system" fn(u64, u64, u64) -> u64 = std::mem::transmute(SLOT_ENSURE.load(Ordering::Acquire));
        let enter: extern "system" fn(usize) = std::mem::transmute(lock_fn);
        let leave: extern "system" fn(usize) = std::mem::transmute(unlock_fn);
        enter(lock);
        let result = original(owner, size, slot);
        leave(lock);
        result
    }
}

/// Detours the title's `slot_ensure` in the image at `base` to run under its
/// range allocator's lock, if it is a build we have the offsets for
/// (`vivivi_game::hooks::RangeAllocator`). Without it two workers can link one
/// node twice, and the title hangs minutes to hours into play at a busy place
/// and ends at its watchdog. Call before the title runs.
pub fn range_allocator(blake3_hex: &str, base: usize) {
    let Some(r) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.range_allocator) else {
        tracing::warn!("hook: none for this build (range allocator): its race can hang the title");
        return;
    };
    for (i, rva) in [r.lock_fn, r.unlock_fn, r.lock].into_iter().enumerate() {
        RANGE_LOCK[i].store(base + rva, Ordering::Release);
    }
    let f = r.slot_ensure;
    // SAFETY: the table is for this exact image (its hash), mapped at `base`;
    // `detour` compares the entry's bytes; no title code runs yet.
    match unsafe {
        vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, slot_ensuring as *const () as usize, &SLOT_ENSURE)
    } {
        Ok(()) => tracing::info!("hook: range allocator's slot_ensure at title+{:#x} runs under its lock", f.rva),
        Err(e) => tracing::warn!("hook: range allocator's slot_ensure at title+{:#x} not placed: {e}; its race can hang the title", f.rva),
    }
}

pub fn capacities(blake3_hex: &str, base: usize) {
    let Some(c) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.capacities.as_ref()) else {
        tracing::warn!("hook: none for this build (capacities): the write-combined heap and the alias pool are the console's");
        return;
    };
    vivivi_hle::title_wc_heap(base + c.wc_heap_allocator);
    // The heap committed as it is used: both entries hooked, or the heap
    // stays the title's own commit (at the size patched below).
    let entries = [
        ("xmem_extheap_alloc_vfn", c.wc_heap_alloc, wc_heap_alloc as *const () as usize, &WC_HEAP_ALLOC),
        ("xmem_extheap_free_vfn", c.wc_heap_free, wc_heap_free as *const () as usize, &WC_HEAP_FREE),
    ];
    // SAFETY: the image is mapped at `base`; each entry's bytes are read.
    let differs = entries
        .iter()
        .find(|(_, f, ..)| unsafe { std::slice::from_raw_parts((base + f.rva) as *const u8, f.entry.len()) } != f.entry);
    match differs {
        Some((name, f, ..)) => tracing::warn!("hook: {name} at title+{:#x} is not the code the table names", f.rva),
        None => {
            // SAFETY: the table is for this exact image (its hash), mapped at `base`, its
            // entries compared above, and no title code runs yet. The alloc's detour goes
            // first: alone it commits pages that are committed already.
            let placed = entries.iter().all(|&(name, f, hook, original)| {
                match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, original) } {
                    Ok(()) => true,
                    Err(e) => {
                        tracing::warn!("hook: {name} at title+{:#x} not placed: {e}", f.rva);
                        false
                    }
                }
            });
            if placed {
                vivivi_hle::wcdemand::arm(base + c.wc_heap_allocator);
                tracing::debug!("hook: write-combined heap reserved, committed as the title allocates from it");
            }
        }
    }
    // SAFETY (every patch below): the table is for this exact image (its
    // hash), mapped at `base`; each patch replaces bytes it compares
    // first with as many, and no title code runs yet.
    let heap = c
        .wc_heap
        .iter()
        .filter(|&&(rva, size)| match unsafe {
            vivivi_loader::patch(base + rva, &size.to_le_bytes(), &WC_HEAP.to_le_bytes())
        } {
            Ok(()) => true,
            Err(e) => {
                tracing::warn!("hook: write-combined heap size at title+{rva:#x} not patched: {e}");
                false
            }
        })
        .count();
    tracing::debug!(
        "hook: write-combined heap of {WC_HEAP:#x} bytes in {heap} of {} rows of the title's sizes",
        c.wc_heap.len()
    );

    let table = match vivivi_loader::near_data(base + c.alias_page_table, ALIAS_PAGES as usize * 8) {
        Ok(table) => table,
        Err(e) => {
            tracing::warn!("hook: alias pool not enlarged: {e}");
            return;
        }
    };
    // An instruction that addresses the table, aimed at `to`.
    let lea = |rva: usize, head: [u8; 3], to: usize| -> Option<[u8; 7]> {
        let disp = i32::try_from(to as i64 - (base + rva + 7) as i64).ok()?;
        let mut code = [0u8; 7];
        code[..3].copy_from_slice(&head);
        code[3..].copy_from_slice(&disp.to_le_bytes());
        Some(code)
    };
    let image = base + c.alias_page_table;
    let mut moved = 0;
    for &(rva, head) in &c.alias_page_table_uses {
        let done = match (lea(rva, head, image), lea(rva, head, table)) {
            (Some(old), Some(new)) => unsafe { vivivi_loader::patch(base + rva, &old, &new) }.map_err(|e| e.to_string()),
            _ => Err("the table of ours is out of reach".to_owned()),
        };
        if let Err(e) = done {
            tracing::warn!("hook: alias pool not enlarged: its page table's use at title+{rva:#x}: {e}");
            break;
        }
        moved += 1;
    }
    if moved < c.alias_page_table_uses.len() {
        // All four or none: the page allocation fills the table the placer reads.
        for &(rva, head) in &c.alias_page_table_uses[..moved] {
            if let (Some(old), Some(new)) = (lea(rva, head, image), lea(rva, head, table)) {
                // SAFETY: as above; the bytes written a moment ago.
                let _ = unsafe { vivivi_loader::patch(base + rva, &new, &old) };
            }
        }
        return;
    }
    let pages = c
        .alias_pages
        .iter()
        .filter(|&&(rva, opcode, count)| {
            let code = |n: u32| {
                let mut code = [opcode; 5];
                code[1..].copy_from_slice(&n.to_le_bytes());
                code
            };
            match unsafe { vivivi_loader::patch(base + rva, &code(count), &code(ALIAS_PAGES)) } {
                Ok(()) => true,
                Err(e) => {
                    tracing::warn!("hook: alias pool page count at title+{rva:#x} not patched: {e}");
                    false
                }
            }
        })
        .count();
    if pages > 0 {
        vivivi_hle::alias_pool_pages(ALIAS_PAGES as usize);
    }
    tracing::debug!(
        "hook: alias pool of {ALIAS_PAGES:#x} pages ({} MiB) in {pages} of {} console models' counts, its page table moved to {table:#x}",
        ALIAS_PAGES as usize >> 4,
        c.alias_pages.len()
    );
}

/// The title's functions as they were, for the detours below, and where
/// its globals for the pager's windows are.
static RELEASE: AtomicUsize = AtomicUsize::new(0);
static RELEASE_MAP: AtomicUsize = AtomicUsize::new(0);
static VERTEX_FILLS: [AtomicUsize; 3] = [const { AtomicUsize::new(0) }; 3];
static WINDOW_GLOBALS: [AtomicUsize; 3] = [const { AtomicUsize::new(0) }; 3];

/// The pager's windows as the title's globals hold them now.
fn pager_windows() -> vivivi_hle::streamed::Windows {
    // SAFETY: the title's globals, eight bytes each, in its mapped image
    // (their addresses were stored before any detour could run).
    let read = |i: usize| unsafe { (WINDOW_GLOBALS[i].load(Ordering::Relaxed) as *const usize).read_volatile() };
    vivivi_hle::streamed::Windows { cpu: read(0), size: read(1), gpu: read(2) }
}

/// The physical chunks of a resource map as the title lays it out: counts
/// of virtual and physical chunks at +0 and +1, chunks of 24 bytes
/// `{source, destination, size}` from +16, the physical ones after the
/// virtual ones; (destination, size) of each.
///
/// # Safety
/// `map` is a resource map the title passed to one of its functions, alive
/// for the call.
unsafe fn physical_chunks(map: *const u8) -> Vec<(usize, usize)> {
    // SAFETY: by the contract, the header and the chunks it counts.
    unsafe {
        let (virtuals, physicals) = (usize::from(map.read()), usize::from(map.add(1).read()));
        (virtuals..virtuals + physicals)
            .map(|i| {
                let chunk = map.add(16 + 24 * i).cast::<u64>();
                (chunk.add(1).read_unaligned() as usize, chunk.add(2).read_unaligned() as usize)
            })
            .collect()
    }
}

/// In place of `xmem_pager_writeback_ranges_if_unaliased_q(map)`, with the
/// layer's allocator in the pager's place (`vivivi_gpu::pager`): the map's
/// physical chunks are final. The title's function does nothing else on a
/// console with a GPU, and with the pager's windows one it writes the
/// chunks' cache lines back, which is the console's concern and not the
/// host's. It has no result (what it leaves in the register is the window's
/// address or its loop's counter).
extern "system" fn chunks_placed(map: *const u8) {
    // SAFETY: the map the title passed, alive for this call.
    let chunks = unsafe { physical_chunks(map) };
    vivivi_hle::streamed::placed(pager_windows(), &chunks);
}

/// In place of `xmem_stream_free_single_chunk_q(address, size,
/// is_physical)`: a physical chunk stops being final, then the function
/// gives it back (from then on it can be handed out again).
extern "system" fn chunk_released(address: u64, size: u64, is_physical: u64) -> u64 {
    // SAFETY: as above, three arguments.
    let original: extern "system" fn(u64, u64, u64) -> u64 =
        unsafe { std::mem::transmute(RELEASE.load(Ordering::Acquire)) };
    // A byte, in the low byte of its register.
    if is_physical & 0xff != 0 {
        vivivi_hle::streamed::released(
            pager_windows(),
            address as usize,
            size as usize,
            vivivi_hle::streamed::Release::Chunk,
        );
    }
    original(address, size, is_physical)
}

/// In place of `xmem_resource_map_release_q(manager, map)`: the map's
/// physical chunks that go back other than through
/// `xmem_stream_free_single_chunk_q` (under 0x801 bytes, to the tiny slab;
/// all of a map with a page count at +2) stop being final, then the
/// function releases the map.
extern "system" fn map_released(manager: usize, map: *const u8) -> u64 {
    // One priority raise for the whole call (VIVIVI_FLOOR_ONCE): it takes several of the layer's
    // locks (vivivi_gpu::floor_call).
    let _floor = vivivi_gpu::floor_call();
    // SAFETY: as above, two arguments.
    let original: extern "system" fn(usize, *const u8) -> u64 =
        unsafe { std::mem::transmute(RELEASE_MAP.load(Ordering::Acquire)) };
    // SAFETY: the map the title passed, alive for this call.
    let (whole, chunks) = unsafe { (map.add(2).cast::<u16>().read_unaligned() != 0, physical_chunks(map)) };
    let windows = pager_windows();
    for (address, size) in chunks {
        if address != 0 && (whole || size < 0x801) {
            vivivi_hle::streamed::released(windows, address, size, vivivi_hle::streamed::Release::InMap);
        }
    }
    original(manager, map)
}

/// In place of one of the three functions that write the vertices of a
/// vertex-buffer editor copy (`fn(owner, ...)`): the function itself, then
/// the bytes of the vertex buffer of the copy the owner now shows are final
/// (`vivivi_gpu::streamed::filled`). The buffer has no resource of the API
/// (bind 9: `gbuf_wants_d3d_resource` is false), so its range is read from
/// the title's buffer object.
fn vertex_copy_filled<const N: usize>(owner: u64, b: u64, c: u64, d: u64) -> u64 {
    // SAFETY: the function as it was; it takes at most four integer
    // arguments and its `rax` is passed back as it comes.
    let original: extern "system" fn(u64, u64, u64, u64) -> u64 =
        unsafe { std::mem::transmute(VERTEX_FILLS[N].load(Ordering::Acquire)) };
    let result = original(owner, b, c, d);
    // SAFETY: the owner the title passed, alive for this call: its current
    // copy at +32 (null if none was made), the copy's vertex buffer object
    // at +32 (null if its creation failed), which the copy keeps alive.
    let (memory, len) = unsafe {
        let copy = (owner as *const u8).add(32).cast::<usize>().read_unaligned();
        let buffer = if copy == 0 { 0 } else { (copy as *const u8).add(32).cast::<usize>().read_unaligned() };
        if buffer == 0 {
            (0, 0)
        } else {
            let buffer = resource_at(buffer as *const u8);
            (buffer.memory, buffer.len)
        }
    };
    vivivi_hle::streamed::filled(pager_windows(), memory, len);
    result
}

extern "system" fn vertex_copy_filled_0(owner: u64, b: u64, c: u64, d: u64) -> u64 {
    vertex_copy_filled::<0>(owner, b, c, d)
}

extern "system" fn vertex_copy_filled_1(owner: u64, b: u64, c: u64, d: u64) -> u64 {
    vertex_copy_filled::<1>(owner, b, c, d)
}

extern "system" fn vertex_copy_filled_2(owner: u64, b: u64, c: u64, d: u64) -> u64 {
    vertex_copy_filled::<2>(owner, b, c, d)
}

/// Detours the streaming pager's placement and releases of chunks in the
/// image at `base`, if it is a build we have them for: what they say makes
/// physical chunks final for the host copies (`vivivi_gpu::streamed`).
/// Call before the title runs.
pub fn streamed_final(blake3_hex: &str, base: usize) {
    let Some(chunks) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.streamed) else {
        tracing::warn!("hook: none for this build (streamed chunks): no streamed chunk is final");
        return;
    };
    for (slot, rva) in WINDOW_GLOBALS.iter().zip([chunks.window_a, chunks.window_size, chunks.window_b]) {
        slot.store(base + rva, Ordering::Relaxed);
    }
    // The vertex copies' fills: without them a vertex copy's piece keeps
    // the bytes it had when it was made (`vivivi_gpu::pieces::filled`).
    let fills = [
        ("gbuf_vertex_copy_fill_q", vertex_copy_filled_0 as *const () as usize),
        ("gbuf_vertex_copy_fill_from_editor_q", vertex_copy_filled_1 as *const () as usize),
        ("gbuf_vertex_copy_fill_b_q", vertex_copy_filled_2 as *const () as usize),
    ];
    for (((name, hook), f), original) in fills.into_iter().zip(&chunks.vertex_copy_fills).zip(&VERTEX_FILLS) {
        // SAFETY: the table is for this exact image (its hash), mapped at
        // `base`, and no title code runs yet.
        match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, original) } {
            Ok(()) => tracing::debug!("hook: {name} at title+{:#x} (streamed chunks)", f.rva),
            Err(e) => tracing::warn!(
                "hook: {name} at title+{:#x} not placed: {e}; vertex copies it fills keep the bytes \
                 they were made with (streamed chunks)",
                f.rva
            ),
        }
    }
    // The releases first: a placement detoured without them would leave
    // ranges final after their release.
    let detours = [
        ("xmem_stream_free_single_chunk_q", &chunks.release, chunk_released as *const () as usize, &RELEASE),
        ("xmem_resource_map_release_q", &chunks.release_map, map_released as *const () as usize, &RELEASE_MAP),
    ];
    for (name, f, hook, original) in detours {
        // SAFETY: the table is for this exact image (its hash), mapped at
        // `base`, and no title code runs yet.
        match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, original) } {
            Ok(()) => tracing::debug!("hook: {name} at title+{:#x} (streamed chunks)", f.rva),
            Err(e) => {
                tracing::warn!(
                    "hook: {name} at title+{:#x} not placed: {e}; no streamed chunk is final \
                     (streamed chunks)",
                    f.rva
                );
                return;
            }
        }
    }
    let f = &chunks.place;
    // SAFETY: as above; the function is replaced for good (its entry is
    // compared first).
    match unsafe { vivivi_loader::replace(base + f.rva, f.entry, chunks_placed as *const () as usize) } {
        Ok(()) => tracing::debug!(
            "hook: xmem_pager_writeback_ranges_if_unaliased_q at title+{:#x} replaced (streamed chunks)",
            f.rva
        ),
        Err(e) => {
            tracing::warn!(
                "hook: xmem_pager_writeback_ranges_if_unaliased_q at title+{:#x} not replaced: {e}; no \
                 streamed chunk is final (streamed chunks)",
                f.rva
            );
            return;
        }
    }
}

/// Where the title keeps what the replacements of its pager read: the
/// windows' bases and size, the prereserved window and its size (offsets
/// resolved to addresses), and the functions the readback's destination
/// calls.
static PAGER_GLOBALS: std::sync::OnceLock<PagerGlobals> = std::sync::OnceLock::new();

struct PagerGlobals {
    window_a: usize,
    window_size: usize,
    window_b: usize,
    prereserved: usize,
    prereserved_size: usize,
    readback: vivivi_game::hooks::ReadbackCalls,
    base: usize,
}

fn pager_globals() -> &'static PagerGlobals {
    PAGER_GLOBALS.get().expect("set before the replacements are placed")
}

/// In place of `xmem_pager_init(window_size, pool_size)`: the arena of the
/// layer's allocator, of the window's size (the prereserved window's, which
/// overrides the argument as in the title's code), in the title's window's
/// address range (XMem flags 0x21: from 4 GiB to 2^40), published as both
/// windows; no pool, no pool view, no queue. Beside it, by the same call,
/// the range of the pieces' addresses (`vivivi_gpu::pieces`), of the
/// same size: reserved, never backed. 0 if the windows are set already, or
/// the arena cannot be reserved (said).
extern "system" fn pager_init(window_size: u64, _pool_size: u64) -> u64 {
    let g = pager_globals();
    // SAFETY: the title's globals, eight bytes each, in its mapped image.
    let read = |at: usize| unsafe { (at as *const u64).read_volatile() };
    if read(g.window_a) != 0 {
        return 0;
    }
    let (pre, pre_size) = (read(g.prereserved), read(g.prereserved_size));
    let size = if pre != 0 && pre_size != 0 { pre_size } else { window_size } as usize;
    const MEM_RESERVE: u32 = 0x2000;
    const PAGE_READWRITE: u32 = 4;
    let arena =
        vivivi_hle::modules::xmem::XMemVirtualAlloc(std::ptr::null_mut(), size, MEM_RESERVE, 0x21, PAGE_READWRITE);
    if arena.is_null() {
        vivivi_hle::pager::not_reserved(size);
        return 0;
    }
    vivivi_hle::pager::open(arena as usize, size);
    let pieces =
        vivivi_hle::modules::xmem::XMemVirtualAlloc(std::ptr::null_mut(), size, MEM_RESERVE, 0x21, PAGE_READWRITE);
    if pieces.is_null() {
        vivivi_hle::pieces::not_reserved(size);
    } else {
        vivivi_hle::pieces::open(pieces as usize, size);
    }
    // SAFETY: the title's globals, as above; no title thread reads them
    // before the init returns.
    unsafe {
        (g.window_size as *mut u64).write_volatile(size as u64);
        (g.window_b as *mut u64).write_volatile(arena as u64);
        (g.window_a as *mut u64).write_volatile(arena as u64);
    }
    1
}

/// In place of `xmem_pager_alloc_resource_map(cmds, map)`.
extern "system" fn pager_alloc_map(_cmds: usize, map: *mut u8) -> u64 {
    // SAFETY: the title's resource map, alive for the call.
    u64::from(unsafe { vivivi_hle::pager::alloc_map(map) })
}

/// In place of `xmem_pager_free_resource_map(cmds, map)`.
extern "system" fn pager_free_map(_cmds: usize, map: *mut u8) {
    // SAFETY: as above.
    unsafe { vivivi_hle::pager::free_map(map) }
}

/// In place of `xmem_pager_span_encode(address, size)`: no span of pool
/// pages, so every read names its destination by address.
extern "system" fn pager_span_encode(_address: u64, _size: u64) -> u64 {
    0
}

/// In place of `xmem_readback_item_alloc_dest_q(item)` (0x1409799E0, read
/// in its disassembly): it sizes the item and says where the CPU reads the
/// texture, as the title's does with three differences. The copy into a
/// block of the general heap is made whenever `tex_readback_copy_wanted_q`
/// says so (the title's test that window A is not window B is gone: the
/// card's memory is apart from the processor's here, always); the
/// texture's address is taken as it is (the title moves one in window B
/// into window A; the allocator's arena is both windows); and an item over
/// a texture the card writes reads a block of the layer's (below).
///
/// The item (`rage_tex_readback_item`): +8 its descriptor (width +8, height
/// +0xA, depth +0xC, dimension +0xE, format +0xF), +0x18 the CPU's source,
/// +0x24 the size, +0x30 the texture, +0x38 the getter, +0x40 the mip
/// (eight bytes copied), +0x48 the kind, +0x50 the copy's destination,
/// +0x58 the row pitch. The texture (`rage_gpu_resource`): +8 the count,
/// +0xC the stride (low 12 bits), +0xE the bind flags, +0x10 the memory
/// flags, +0x18 the memory, +0x20 the resource, +0x30 the attribute list,
/// +0x38 its descriptor, whose byte +0xC (+0x44) holds the flags.
extern "system" fn readback_dest(item: *mut u8) -> u64 {
    let g = pager_globals();
    let calls = &g.readback;
    let at = |rva: usize| g.base + rva;
    // SAFETY: the title's functions at their offsets in this build, with
    // the signatures read in their disassembly.
    let (substitute, blocks, bits, getter, set_getter, copy_wanted, new16, plain_size) = unsafe {
        (
            std::mem::transmute::<usize, extern "system" fn(u32) -> u32>(at(calls.substitute)),
            std::mem::transmute::<usize, extern "system" fn(u32, u32, u32) -> u32>(at(calls.blocks)),
            std::mem::transmute::<usize, extern "system" fn(u32) -> u32>(at(calls.bits)),
            std::mem::transmute::<usize, extern "system" fn(*mut u8) -> usize>(at(calls.getter)),
            std::mem::transmute::<usize, extern "system" fn(*mut u8, usize)>(at(calls.set_getter)),
            std::mem::transmute::<usize, extern "system" fn(usize, u8) -> u64>(at(calls.copy_wanted)),
            std::mem::transmute::<usize, extern "system" fn(u64) -> u64>(at(calls.new16)),
            std::mem::transmute::<usize, extern "system" fn(*mut u8) -> u32>(at(calls.plain_size)),
        )
    };
    // SAFETY: the item the title passed and its texture, alive for the call,
    // at the offsets above.
    unsafe {
        let mut format = u32::from(item.add(0xF).read());
        if (format <= 0x37 && (0x0080_0100_0010_0000u64 >> format) & 1 != 0) || format == 0x76 {
            format = substitute(format);
            item.add(0xF).write(format as u8);
        }
        let texture = item.add(0x30).cast::<*mut u8>().read_unaligned();
        // Block-compressed formats (BC1 to BC5, BC6H and BC7, and 121 to 124):
        // a row of blocks is four rows of pixels.
        let bc = (format.wrapping_sub(0x46) as u8) < 0xF
            || (format.wrapping_sub(0x5E) as u8) < 6
            || (format.wrapping_sub(0x79) as u8) < 4;
        let shift = u32::from(bc) * 2;
        let width = blocks(u32::from(item.add(8).cast::<u16>().read_unaligned()), format, 0);
        let height = blocks(u32::from(item.add(0xA).cast::<u16>().read_unaligned()), format, 0);
        // Bits times width, in bytes (per row of blocks for a compressed
        // format), on 256 bytes, at least 256.
        let row = (bits(format).wrapping_mul(width) >> ((shift ^ 3) & 31)).wrapping_add(0xFF) & 0xFFFF_FF00;
        let pitch = if row >= 0x101 { row } else { 0x100 };
        item.add(0x58).cast::<u32>().write_unaligned(pitch);
        let depth =
            if item.add(0xE).read() == 3 { u32::from(item.add(0xC).cast::<u16>().read_unaligned()) } else { 1 };
        item.add(0x24).cast::<u32>().write_unaligned(depth.wrapping_mul(height).wrapping_mul(pitch >> shift));
        item.add(0x50).cast::<u64>().write_unaligned(0);
        // A texture the card writes: the console's reader read its memory
        // in place, through a layout of the texture's. Here the item reads
        // a block of the layer's holding the item's level, rows in order at
        // the item's pitch (`crate::copyback::item_block`), through the
        // layout of the item's description (its level the first) in the
        // plain layout: swizzle mode (byte 8) 0 and flags byte 0xC without
        // 0x10, which would force a tiled mode (`tex_desc_to_d3d_desc`).
        let resource = texture.add(0x20).cast::<usize>().read_unaligned();
        if crate::copyback::card_written(resource) {
            let mut block = [0u64; 4];
            let b = block.as_mut_ptr().cast::<u8>();
            std::ptr::copy_nonoverlapping(item.add(8).cast_const(), b, 14);
            b.add(8).write(0);
            b.add(0xC).write(b.add(0xC).read() & !0x10);
            b.add(0xE).write(texture.add(0x10).read() & 3);
            b.add(0x18).cast::<u32>().write_unaligned(u32::from(texture.add(0xE).cast::<u16>().read_unaligned()));
            b.add(0x1C).write(item.add(0x48).read());
            let layout = getter(b);
            set_getter(item, layout);
            return crate::copyback::item_block(item as usize, resource, layout);
        }
        // The getter's block: the texture's descriptor (its first 14
        // bytes), the memory flags' low two bits, the item's mip (eight
        // bytes), the bind flags, the kind. The title leaves byte 15 and
        // the last three as its stack held them; here they are 0.
        let mut block = [0u64; 4];
        let b = block.as_mut_ptr().cast::<u8>();
        b.cast::<u64>().write_unaligned(texture.add(0x38).cast::<u64>().read_unaligned());
        b.add(6).cast::<u64>().write_unaligned(texture.add(0x3E).cast::<u64>().read_unaligned());
        b.add(0xE).write(texture.add(0x10).read() & 3);
        b.add(0x10).cast::<u64>().write_unaligned(item.add(0x40).cast::<u64>().read_unaligned());
        b.add(0x18).cast::<u32>().write_unaligned(u32::from(texture.add(0xE).cast::<u16>().read_unaligned()));
        b.add(0x1C).write(item.add(0x48).read());
        set_getter(item, getter(b));
        let mut memory = texture.add(0x18).cast::<u64>().read_unaligned();
        if memory == 0 {
            // The resource's GPU address (its vtable's +88).
            let resource = texture.add(0x20).cast::<*mut usize>().read_unaligned();
            let vtable = resource.read() as *const usize;
            let gpu_address: extern "system" fn(*mut usize) -> u64 = std::mem::transmute(vtable.add(11).read());
            memory = gpu_address(resource);
        }
        let bytes = u32::from(texture.add(0xC).cast::<u16>().read_unaligned() & 0xFFF)
            .wrapping_mul(texture.add(8).cast::<u32>().read_unaligned());
        if copy_wanted(texture.add(0x30).cast::<usize>().read_unaligned(), texture.add(0x44).read()) != 0 {
            memory = new16(u64::from(bytes));
            item.add(0x50).cast::<u64>().write_unaligned(memory);
        }
        item.add(0x18).cast::<u64>().write_unaligned(memory);
        let size = if bytes != 0 { bytes } else { plain_size(item.add(8)) };
        item.add(0x24).cast::<u32>().write_unaligned(size);
        u64::from(size)
    }
}

/// Replaces the streaming pager's entry points in the image at `base` with
/// the layer's allocator (`vivivi_gpu::pager`). All or none: every entry
/// is compared before the first is written. The layer serves streamed
/// memory only through the allocator, so a build with no table, or an
/// image whose entries are not the code the table names, is an error that
/// stops the run. Call before the title runs, and before
/// [`streamed_final`], which follows it.
/// `budget`: the pool budget the launch asked for in the title's place, in
/// bytes (`vivivi_gpu::pager`, `lower_budget`).
pub fn stream_pager(blake3_hex: &str, base: usize, budget: Option<u64>) -> Result<(), String> {
    let Some(p) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.stream_pager) else {
        return Err("no table of the streaming pager's entry points for this build (stream pager): the layer serves \
                    streamed memory only through its allocator in the pager's place"
            .into());
    };
    let replacements = [
        ("xmem_pager_init", p.init, pager_init as *const () as usize),
        ("xmem_pager_alloc_resource_map", p.alloc_map, pager_alloc_map as *const () as usize),
        ("xmem_pager_free_resource_map", p.free_map, pager_free_map as *const () as usize),
        ("xmem_pager_span_encode", p.span_encode, pager_span_encode as *const () as usize),
        ("xmem_readback_item_alloc_dest_q", p.readback_dest, readback_dest as *const () as usize),
    ];
    // SAFETY: the image is mapped at `base`; each entry's bytes are read.
    let differs = replacements
        .iter()
        .find(|(_, f, _)| unsafe { std::slice::from_raw_parts((base + f.rva) as *const u8, f.entry.len()) } != f.entry);
    if let Some((name, f, _)) = differs {
        return Err(format!(
            "{name} at title+{:#x} is not the code the table names (stream pager): the layer serves streamed memory \
             only through its allocator in the pager's place",
            f.rva
        ));
    }
    let _ = PAGER_GLOBALS.set(PagerGlobals {
        window_a: base + p.window_a,
        window_size: base + p.window_size,
        window_b: base + p.window_b,
        prereserved: base + p.prereserved,
        prereserved_size: base + p.prereserved_size,
        readback: p.readback_calls,
        base,
    });
    vivivi_hle::pager::install(
        vivivi_hle::pager::Title {
            lock: base + p.lock,
            lock_fn: base + p.lock_fn,
            unlock_fn: base + p.unlock_fn,
            used: base + p.used,
            budget: base + p.budget,
            starved: base + p.starved,
            peak: base + p.peak,
            categories: base + p.categories,
        },
        vivivi_hle::modules::dstorage::destination_in_flight,
        budget,
    );
    for (name, f, hook) in replacements {
        // SAFETY: the table is for this exact image (its hash), mapped at
        // `base`, its entries compared above, and no title code runs yet.
        match unsafe { vivivi_loader::replace(base + f.rva, f.entry, hook) } {
            Ok(()) => tracing::debug!("hook: {name} at title+{:#x} replaced (stream pager)", f.rva),
            // With some replaced and not all, hand-outs and releases would
            // go to two allocators.
            Err(e) => panic!("{name} at title+{:#x} not replaced after its entry was compared: {e}; the pager would be \
                              half replaced", f.rva),
        }
    }
    Ok(())
}

/// The title's function that calls a render phase, as it was; the offset
/// of the phase's number in its record; and for each number the names of
/// its zone on the card's rows and of its zone on the recording thread.
static PHASE_INVOKE: AtomicUsize = AtomicUsize::new(0);
static PHASE_ID: AtomicUsize = AtomicUsize::new(0);
static PHASE_NAMES: std::sync::OnceLock<Vec<(&'static str, &'static str)>> = std::sync::OnceLock::new();

/// In place of the title's call of a render phase: the same call, with the
/// phase named to the layer for as long as it records
/// (`vivivi_hle::cardzones::title_records`), and a zone on this thread.
extern "system" fn phase_invoke(phase: usize) -> u64 {
    // SAFETY: the address the detour stored, of the function's moved start.
    let original: extern "system" fn(usize) -> u64 = unsafe { std::mem::transmute(PHASE_INVOKE.load(Ordering::Acquire)) };
    // SAFETY: the title's record of the phase, which it is about to read.
    let id = unsafe { ((phase + PHASE_ID.load(Ordering::Relaxed)) as *const u32).read_unaligned() };
    let names = PHASE_NAMES.get().and_then(|names| names.get(id as usize)).copied();
    let _zone = vivivi_tracy::Zone::named(names.map_or("title records a phase", |n| n.1));
    let before = vivivi_hle::cardzones::title_records(names.map(|n| n.0));
    if id == vivivi_hle::phasetimes::BEGIN_OF_DRAWS {
        vivivi_hle::modules::placement::render_thread();
    }
    let timed = vivivi_hle::phasetimes::on().then(|| vivivi_hle::phasetimes::begin(id));
    let result = original(phase);
    if let Some(began) = timed {
        vivivi_hle::phasetimes::end(id, began);
    }
    vivivi_hle::cardzones::title_records(before);
    result
}

/// `cmdbuf_chunk_take` as it was.
static CHUNK_WAIT: AtomicUsize = AtomicUsize::new(0);

/// In place of the title's take of a command-buffer chunk: the take, timed with the wait
/// for budget inside it (`vivivi_hle::phasetimes::waited`).
extern "system" fn chunk_waited(context: usize, a: usize, b: usize) -> u64 {
    // SAFETY: the address the detour stored, of the function's moved start; its own arguments
    // (the context and two places it writes the chunk's start and size to).
    let original: extern "system" fn(usize, usize, usize) -> u64 = unsafe { std::mem::transmute(CHUNK_WAIT.load(Ordering::Acquire)) };
    // The context leaves its page here (`VIVIVI_TRANSIENT_FLOOR`).
    crate::heap_events::page_taking(context);
    let timed = vivivi_hle::phasetimes::on().then(std::time::Instant::now);
    let result = original(context, a, b);
    if let Some(began) = timed {
        vivivi_hle::phasetimes::waited(began.elapsed().as_nanos() as u64);
    }
    crate::heap_events::page_taken(result as usize);
    result
}

/// `frame_render_phase_task_build` as it was.
static TASK_BUILD: AtomicUsize = AtomicUsize::new(0);

/// In place of the title's fill of a worker's task, which its render thread
/// calls right before it puts the task on the workers' ring: first the
/// tasks that still wait there are put in the order asked
/// (`vivivi_hle::phasetimes::order_waiting`, `VIVIVI_PHASE_ORDER`), then
/// the fill as it was.
extern "system" fn task_built(task: usize, record: usize, sequence: u32, in_group: u32, counted: u32) {
    vivivi_hle::phasetimes::order_waiting();
    // SAFETY: the address the detour stored, of the function's moved start; its own arguments.
    let original: extern "system" fn(usize, usize, u32, u32, u32) =
        unsafe { std::mem::transmute(TASK_BUILD.load(Ordering::Acquire)) };
    original(task, record, sequence, in_group, counted)
}

/// In a build that is a profiler's client: detours the title's call of a
/// render phase in the image at `base`, if it is a build we have it for,
/// so the zones of the card's time are grouped by the phase whose work
/// they are. Call before the title runs.
pub fn render_phases(blake3_hex: &str, base: usize) {
    // The take of a transient page: timed with the phases, and where a page's floor is
    // learned (`VIVIVI_TRANSIENT_FLOOR`); placed for either.
    if (vivivi_hle::phasetimes::on() || crate::heap_events::floors_on())
        && let Some(phases) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.render_phases)
    {
        vivivi_hle::phasetimes::set_pool(base + phases.chunk_size, base + phases.chunk_count);
        let f = phases.chunk_wait;
        // SAFETY: the table is for this exact image (its hash), mapped at `base`, and no
        // title code runs yet.
        match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, chunk_waited as *const () as usize, &CHUNK_WAIT) } {
            Ok(()) => tracing::info!("hook: transient_page_take at title+{:#x} (timed; pages' floors)", f.rva),
            Err(e) => tracing::warn!(
                "hook: transient_page_take at title+{:#x} not placed: {e}; takes of pages are not timed, and transient \
                 pages go up whole whatever VIVIVI_TRANSIENT_FLOOR says",
                f.rva
            ),
        }
    }
    // (The render thread is known by the phase it begins the draws with: the hook is placed
    // for its raise too, `VIVIVI_RENDER_PRIORITY`.)
    if !vivivi_tracy::ON && !vivivi_hle::phasetimes::on() && !vivivi_hle::modules::placement::render_raised() {
        return;
    }
    const WITHOUT: &str = "the zones of the card's time are not grouped by the title's phases";
    let Some(phases) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.render_phases) else {
        tracing::warn!("hook: none for this build (render phases): {WITHOUT}");
        return;
    };
    PHASE_ID.store(phases.id, Ordering::Relaxed);
    let _ = PHASE_NAMES.set(
        (0..256u32)
            .map(|id| -> (&'static str, &'static str) {
                let text = match phases.names.iter().find(|(n, _)| *n == id) {
                    Some((_, name)) => format!("phase {id}: {name}"),
                    None => format!("phase {id}"),
                };
                let recorded = format!("title records {text}");
                (Box::leak(text.into_boxed_str()), Box::leak(recorded.into_boxed_str()))
            })
            .collect(),
    );
    let f = phases.invoke;
    // SAFETY: the table is for this exact image (its hash), mapped at
    // `base`, and no title code runs yet.
    match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, phase_invoke as *const () as usize, &PHASE_INVOKE) } {
        Ok(()) => tracing::debug!("hook: frame_render_phase_invoke at title+{:#x} (render phases)", f.rva),
        Err(e) => tracing::warn!("hook: frame_render_phase_invoke at title+{:#x} not placed: {e}; {WITHOUT} (render phases)", f.rva),
    }
    vivivi_hle::phasetimes::set_names(phases.names);
    if vivivi_hle::phasetimes::order() == vivivi_hle::phasetimes::Order::Title {
        return;
    }
    // The order the workers take their tasks in (`VIVIVI_PHASE_ORDER`).
    let (f, r) = (phases.task_build, phases.ring);
    vivivi_hle::phasetimes::set_ring(vivivi_hle::phasetimes::Ring {
        lock: base + r.lock,
        lock_fn: base + r.lock_fn,
        unlock_fn: base + r.unlock_fn,
        entries: base + r.entries,
        put: base + r.put,
        taken: base + r.taken,
        waiting: base + r.waiting,
        task_id: r.task_id,
    });
    // SAFETY: the table is for this exact image (its hash), mapped at
    // `base`, and no title code runs yet.
    match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, task_built as *const () as usize, &TASK_BUILD) } {
        Ok(()) => tracing::info!("hook: frame_render_phase_task_build at title+{:#x} (the order of the workers' tasks)", f.rva),
        Err(e) => tracing::warn!("hook: frame_render_phase_task_build at title+{:#x} not placed: {e}; the workers take their tasks in the title's order", f.rva),
    }
}

/// `frame_render_phases_create` as it was.
static PHASES_CREATE: AtomicUsize = AtomicUsize::new(0);

/// In place of `frame_render_phases_create()`: the function, which ends
/// with the title's own wait for all its pipeline jobs, then the layer's
/// wait for the host pipelines of what it created
/// (`vivivi_gpu::pipeline`, `make::wait_until_all_made`).
extern "system" fn phases_created() -> u64 {
    // SAFETY: the function as it was; it takes no argument.
    let original: extern "system" fn() -> u64 = unsafe { std::mem::transmute(PHASES_CREATE.load(Ordering::Acquire)) };
    let result = original();
    vivivi_hle::modules::d3d12x::wait_until_all_made();
    result
}

/// Detours the routine that builds the title's render phases in the image
/// at `base`, if it is a build we have it for: the title then waits there
/// for the host pipelines too, and its world does not start before they
/// are made. Call before the title runs.
pub fn render_phases_create(blake3_hex: &str, base: usize) {
    const WITHOUT: &str = "a first run's world starts while its pipelines are still being made";
    let Some(f) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.render_phases_create) else {
        tracing::warn!("hook: none for this build (frame_render_phases_create): {WITHOUT}");
        return;
    };
    // SAFETY: the table is for this exact image (its hash), mapped at
    // `base`, and no title code runs yet.
    match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, phases_created as *const () as usize, &PHASES_CREATE) } {
        Ok(()) => tracing::debug!("hook: frame_render_phases_create at title+{:#x} (held until every pipeline is made)", f.rva),
        Err(e) => tracing::warn!("hook: frame_render_phases_create at title+{:#x} not placed: {e}; {WITHOUT}", f.rva),
    }
}

/// `frame_game_state_ingame_tick_q` as it was.
static INGAME_TICK: AtomicUsize = AtomicUsize::new(0);

/// In place of `frame_game_state_ingame_tick_q(state)`: the driver's Anti-Lag
/// 2 update just before the tick reads the pad (`vivivi_gpu::antilag`), then
/// the driver's sleep with the start of a frame's simulation and that
/// simulation's end (`vivivi_gpu::reflex`).
///
/// Anti-Lag 2 goes first, as the SDK asks for its `Update` immediately
/// before the input is read. The two are never on together on one card (a
/// card has NVAPI's driver or AMD's, not both), but the order stays fixed
/// for the day one does.
extern "system" fn ingame_ticking(state: usize) -> usize {
    // SAFETY: the function as it was; its caller passes the state alone.
    let original: extern "system" fn(usize) -> usize = unsafe { std::mem::transmute(INGAME_TICK.load(Ordering::Acquire)) };
    #[cfg(windows)]
    vivivi_hle::antilag::tick_start();
    vivivi_hle::reflex::tick_begin();
    vivivi_hle::phasetimes::thread_role("game tick");
    let began = tick_gaps::mark(0);
    let result = original(state);
    tick_gaps::took(began);
    vivivi_hle::reflex::tick_end();
    result
}

/// `VIVIVI_TICK_GAPS=1` (a measurement, 12 December; off unless set): the log gets a line when
/// 200 ms or more passed between two game ticks, when one tick took as long, and when the
/// render thread posted no frame for as long. The user saw the whole picture stand still for
/// half a second to a second in the middle of a drive whose frame log has no frame over
/// 116 ms: this says whether the game's update or its render thread stood still then.
mod tick_gaps {
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    use std::time::Instant;

    const LONG_NS: u64 = 200_000_000;
    const NAMES: [&str; 2] = ["game ticks", "frames posted by the render thread"];
    /// When each kind last came, in ns since the first (0: not yet).
    static LAST: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

    fn on() -> bool {
        static ON: OnceLock<bool> = OnceLock::new();
        *ON.get_or_init(|| {
            let on = std::env::var("VIVIVI_TICK_GAPS").is_ok_and(|v| v.trim() == "1");
            if on {
                tracing::info!("tick gaps: gaps of 200 ms or more between game ticks or posted frames, and ticks as long, are said (VIVIVI_TICK_GAPS)");
            }
            on
        })
    }

    fn now() -> u64 {
        static FIRST: OnceLock<Instant> = OnceLock::new();
        FIRST.get_or_init(Instant::now).elapsed().as_nanos() as u64 + 1
    }

    /// One of `which` comes now; when it came, if the measurement is on.
    pub(super) fn mark(which: usize) -> Option<u64> {
        if !on() {
            return None;
        }
        let now = now();
        let last = LAST[which].swap(now, Relaxed);
        if last != 0 && now - last >= LONG_NS {
            tracing::info!("tick gaps: {:.0} ms between two {} (VIVIVI_TICK_GAPS)", (now - last) as f64 / 1e6, NAMES[which]);
        }
        Some(now)
    }

    /// The game tick that began at `began` has ended.
    pub(super) fn took(began: Option<u64>) {
        if let Some(began) = began {
            let ns = now() - began;
            if ns >= LONG_NS {
                tracing::info!("tick gaps: a game tick took {:.0} ms (VIVIVI_TICK_GAPS)", ns as f64 / 1e6);
            }
        }
    }
}

/// `frame_post_frame_token` as it was.
static POST_FRAME_TOKEN: AtomicUsize = AtomicUsize::new(0);

/// In place of `frame_post_frame_token(token)`, which the render thread
/// calls as it begins a frame: the frame takes its number
/// (`vivivi_gpu::reflex`), a change of upscaler not yet taken asks for the
/// title's frame reset (`vivivi_gpu::dlss` `render_frame_begins`), then
/// the function, which posts the item the submit thread runs.
extern "system" fn frame_token_posting(token: u64) -> u64 {
    // SAFETY: the function as it was.
    let original: extern "system" fn(u64) -> u64 = unsafe { std::mem::transmute(POST_FRAME_TOKEN.load(Ordering::Acquire)) };
    vivivi_hle::reflex::frame_posted(token);
    vivivi_hle::dlss::render_frame_begins();
    tick_gaps::mark(1);
    original(token)
}

/// Detours the title's in-game tick and its render thread's posting of a
/// frame's token item in the image at `base`, if it is a build we have them
/// for: the driver's low latency mode then decides when a frame's
/// simulation starts, the frame's number goes with it to its present, and
/// the render thread's frame begin is where the upscaler asks for a frame reset
/// (the third place, the frame heaps' flip, is a heap event's hook). Call
/// before the title runs.
pub fn reflex(blake3_hex: &str, base: usize) {
    let hooks = vivivi_game::hooks::hooks(blake3_hex);
    const NO_TICK: &str = "Reflex's markers have no simulation and its sleep is not called";
    const NO_POST: &str = "no present carries its tick's frame number, and a change of upscaler waits for the next start";
    let places = [
        ("frame_game_state_ingame_tick_q", hooks.and_then(|h| h.ingame_tick), ingame_ticking as *const () as usize, &INGAME_TICK, NO_TICK),
        ("frame_post_frame_token", hooks.and_then(|h| h.post_frame_token), frame_token_posting as *const () as usize, &POST_FRAME_TOKEN, NO_POST),
    ];
    for (name, function, replacement, original, without) in places {
        let Some(f) = function else {
            tracing::warn!("hook: none for this build ({name}): {without}");
            continue;
        };
        // SAFETY: the table is for this exact image (its hash), mapped at
        // `base`, and no title code runs yet.
        match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, replacement, original) } {
            Ok(()) => {
                tracing::debug!("hook: {name} at title+{:#x} (Reflex)", f.rva);
                if std::ptr::eq(original, &POST_FRAME_TOKEN) {
                    vivivi_hle::dlss::render_thread_hooked();
                }
            }
            Err(e) => tracing::warn!("hook: {name} at title+{:#x} not placed: {e}; {without}", f.rva),
        }
    }
}

/// The two functions that bind a global block's shared table, as they
/// were; where the title's byte per block is and how many blocks there are;
/// the lock one thread holds while a block's table is rewritten; first
/// binds that took the lock, and those of them that found another thread
/// holding it.
static GLOBAL_TABLE_BINDS: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];
static GLOBAL_TABLE_WRITTEN: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];
static GLOBAL_TABLE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
static GLOBAL_TABLE_COUNTS: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];
/// A lock for each block (`VIVIVI_GLOBAL_TABLE_LOCKS=block`), and since the start: binds
/// inside another block's rewrite, and those of them that could not have the block's lock
/// in time and went on without it.
static GLOBAL_TABLE_BLOCK_LOCKS: [std::sync::Mutex<()>; 64] = [const { std::sync::Mutex::new(()) }; 64];
static GLOBAL_TABLE_NESTED: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

/// `VIVIVI_GLOBAL_TABLE_LOCKS=block`: a lock for each block in place of one for all.
///
/// What the lock is for is one table: no thread records from a block's table while
/// another rewrites it. One lock for all 62 blocks also makes a thread that needs block B
/// wait for another thread's rewrite of block A, and a rewrite is long (it copies the
/// block's views and announces the bytes to the fed heap). Sampled on the drive route
/// (11 December): the recording workers stand waiting 19% of their phases' time, 73% of
/// that on this lock.
///
/// A block's setter may bind another block. Under the one lock that inner bind runs
/// unlocked, covered by the outer one. Here it waits for the inner block's lock, or for
/// the title's byte to say the block's table is written (the thread that held the lock
/// has rewritten it: the address alone is bound then, as any bind of a written block),
/// for 20 ms at most; only then does it go on without the lock (an ERROR, counted: two
/// threads whose rewrites bind each other's blocks would otherwise stop each other for
/// good, and going on is the title's own way, with the null entry for a frame the lock
/// is there against). No such inner bind was seen in any test run of 11 December. Not
/// with lists written down (`VIVIVI_DEFER_LISTS`), whose table locks expect one rewrite
/// at a time.
fn global_table_locks_by_block() -> bool {
    static BY_BLOCK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *BY_BLOCK.get_or_init(|| {
        let asked = std::env::var("VIVIVI_GLOBAL_TABLE_LOCKS").is_ok_and(|v| v.trim().eq_ignore_ascii_case("block"));
        let deferred = std::env::var("VIVIVI_DEFER_LISTS").is_ok_and(|v| !matches!(v.trim(), "" | "0" | "off"));
        if asked && deferred {
            tracing::warn!("VIVIVI_GLOBAL_TABLE_LOCKS=block: not with VIVIVI_DEFER_LISTS, the one lock stays");
        }
        let on = asked && !deferred;
        if on {
            tracing::info!("global tables: a lock for each block in place of one for all (VIVIVI_GLOBAL_TABLE_LOCKS=block)");
        }
        on
    })
}

/// Whether the title's byte says block `index`'s table is written this frame.
fn global_table_written(index: usize) -> bool {
    index < GLOBAL_TABLE_WRITTEN[1].load(Ordering::Relaxed)
        // SAFETY: the title's array of a byte per block, in its image.
        && unsafe { ((GLOBAL_TABLE_WRITTEN[0].load(Ordering::Relaxed) + index) as *const u8).read_volatile() } & 1 != 0
}

/// [`global_table_bound`] with a lock for each block ([`global_table_locks_by_block`]).
fn global_table_bound_by_block(original: extern "system" fn(u64, u64) -> u64, context: u64, block: u64, index: usize) -> u64 {
    let lock = &GLOBAL_TABLE_BLOCK_LOCKS[index];
    if GLOBAL_TABLE_INSIDE.get() {
        // Inside another block's rewrite: this block's lock, or its table written by the
        // thread that holds it, for 20 ms at most.
        let nested = GLOBAL_TABLE_NESTED[0].fetch_add(1, Ordering::Relaxed) + 1;
        if nested.is_power_of_two() {
            tracing::info!("global tables: a block's rewrite bound another block not yet written {nested} times so far");
        }
        let began = std::time::Instant::now();
        let mut round = 0u32;
        let held = loop {
            match lock.try_lock() {
                Ok(held) => break Some(held),
                Err(std::sync::TryLockError::Poisoned(e)) => break Some(e.into_inner()),
                Err(std::sync::TryLockError::WouldBlock) => {}
            }
            if global_table_written(index) {
                // (Rewritten meanwhile: bound as a written block is, with no lock.)
                return original(context, block);
            }
            round += 1;
            if round % 64 == 0 {
                if began.elapsed().as_millis() >= 20 {
                    break None;
                }
                std::thread::yield_now();
            } else {
                std::hint::spin_loop();
            }
        };
        if held.is_none() {
            let unlocked = GLOBAL_TABLE_NESTED[1].fetch_add(1, Ordering::Relaxed) + 1;
            if unlocked.is_power_of_two() {
                tracing::error!(
                    "global tables: a bind inside another block's rewrite waited 20 ms for its block's lock and went on \
                     without it, {unlocked} times so far (a table may be read while it is rewritten)"
                );
            }
        }
        // (With the lock: the block may have been written while this thread waited; the
        // function then binds the address alone.)
        let result = original(context, block);
        drop(held);
        return result;
    }
    let held = match lock.try_lock() {
        Ok(held) => held,
        Err(std::sync::TryLockError::Poisoned(e)) => e.into_inner(),
        Err(std::sync::TryLockError::WouldBlock) => {
            GLOBAL_TABLE_COUNTS[1].fetch_add(1, Ordering::Relaxed);
            lock.lock().unwrap_or_else(|e| e.into_inner())
        }
    };
    // Rewritten by the thread waited for: the address alone is bound, with the lock let go.
    if global_table_written(index) {
        drop(held);
        return original(context, block);
    }
    GLOBAL_TABLE_COUNTS[0].fetch_add(1, Ordering::Relaxed);
    GLOBAL_TABLE_INSIDE.set(true);
    let result = original(context, block);
    GLOBAL_TABLE_INSIDE.set(false);
    drop(held);
    result
}
thread_local! {
    /// This thread is inside a bind that holds the lock (a block's setter
    /// may bind another block).
    static GLOBAL_TABLE_INSIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// In place of `desc_global_table_bind_gfx_q(context, block)` and
/// `desc_global_table_bind_compute_q(context, block)`: the function, with
/// one thread at a time in it while the block's byte says its table is not
/// written this frame. The first thread rewrites the table and sets the
/// byte; the others wait, find the byte set and bind the address alone, so
/// no thread rewrites a table that another already records draws from
/// (`vivivi_game::hooks::GlobalTables`). A bind that finds the byte set
/// takes no lock: the byte is set after the last entry is written.
///
/// The title takes no lock here: two threads that find the byte clear both
/// rewrite the table, and a rewrite first writes the entry of the render
/// slot's state as the null view and then puts a view of a fresh copy
/// there. The console's card reads the entries when the lists run, after
/// every rewrite; the layer reads them as each draw is recorded
/// (`vivivi_gpu` `table_lists`), where a draw on one thread met another
/// thread's rewrite and read that entry as null for one frame.
fn global_table_bound<const N: usize>(context: u64, block: u64) -> u64 {
    // SAFETY: the function as it was, two integer arguments.
    let original: extern "system" fn(u64, u64) -> u64 =
        unsafe { std::mem::transmute(GLOBAL_TABLE_BINDS[N].load(Ordering::Acquire)) };
    let index = block as u32 as usize;
    let written = global_table_written(index);
    if written {
        return original(context, block);
    }
    if index < GLOBAL_TABLE_BLOCK_LOCKS.len() && global_table_locks_by_block() {
        return global_table_bound_by_block(original, context, block, index);
    }
    if GLOBAL_TABLE_INSIDE.get() {
        return original(context, block);
    }
    let held = match GLOBAL_TABLE_LOCK.try_lock() {
        Ok(held) => held,
        Err(std::sync::TryLockError::Poisoned(e)) => e.into_inner(),
        Err(std::sync::TryLockError::WouldBlock) => {
            let waited = GLOBAL_TABLE_COUNTS[1].fetch_add(1, Ordering::Relaxed) + 1;
            if waited.is_power_of_two() {
                tracing::debug!(
                    "global tables: a frame's first bind found another thread in one {waited} times so far, of {} \
                     first binds",
                    GLOBAL_TABLE_COUNTS[0].load(Ordering::Relaxed) + 1
                );
            }
            GLOBAL_TABLE_LOCK.lock().unwrap_or_else(|e| e.into_inner())
        }
    };
    GLOBAL_TABLE_COUNTS[0].fetch_add(1, Ordering::Relaxed);
    // Lists written down (`VIVIVI_DEFER_LISTS`): the tables the rewrite writes
    // are kept from the draws being translated until it ends. Under the lock
    // above: one rewrite at a time takes the tables' locks.
    let drained = vivivi_hle::thin_drain();
    GLOBAL_TABLE_INSIDE.set(true);
    let result = original(context, block);
    GLOBAL_TABLE_INSIDE.set(false);
    drop(drained);
    drop(held);
    result
}

extern "system" fn global_table_bound_gfx(context: u64, block: u64) -> u64 {
    global_table_bound::<0>(context, block)
}

extern "system" fn global_table_bound_compute(context: u64, block: u64) -> u64 {
    global_table_bound::<1>(context, block)
}

/// Detours the two functions that bind a global block's shared table in
/// the image at `base`, if it is a build we have them for, so that one
/// thread rewrites a block's table in a frame and no other thread records
/// from it meanwhile. Call before the title runs.
pub fn global_tables(blake3_hex: &str, base: usize) {
    const WITHOUT: &str = "threads that record may rewrite a shared table of views while another reads it";
    let Some(tables) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.global_tables) else {
        tracing::warn!("hook: none for this build (global tables): {WITHOUT}");
        return;
    };
    GLOBAL_TABLE_WRITTEN[0].store(base + tables.written, Ordering::Relaxed);
    GLOBAL_TABLE_WRITTEN[1].store(tables.blocks, Ordering::Relaxed);
    let binds = [
        ("desc_global_table_bind_gfx_q", global_table_bound_gfx as *const () as usize),
        ("desc_global_table_bind_compute_q", global_table_bound_compute as *const () as usize),
    ];
    for (((name, hook), f), original) in binds.into_iter().zip(&tables.binds).zip(&GLOBAL_TABLE_BINDS) {
        // SAFETY: the table is for this exact image (its hash), mapped at
        // `base`, and no title code runs yet.
        match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, original) } {
            Ok(()) => tracing::debug!("hook: {name} at title+{:#x} (global tables)", f.rva),
            Err(e) => tracing::warn!("hook: {name} at title+{:#x} not placed: {e}; {WITHOUT} (global tables)", f.rva),
        }
    }
}

/// The two fill functions as they were (graphics, async compute).
static TABLE_FILLS: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];

/// In place of a descriptor table fill `fn(binding block, layout, table)`:
/// the function fills the table, then the layer is told the table and its
/// layout, for the bind that follows on this thread
/// (`vivivi_gpu::tablefill`).
fn table_filled<const N: usize>(block: u64, layout: u64, table: u64) -> u64 {
    // SAFETY: the function as it was, three integer arguments; it returns
    // nothing, and `rax` is passed back as it comes.
    let original: extern "system" fn(u64, u64, u64) -> u64 =
        unsafe { std::mem::transmute(TABLE_FILLS[N].load(Ordering::Acquire)) };
    let result = original(block, layout, table);
    vivivi_hle::tablefill::filled(table, layout);
    result
}

extern "system" fn table_filled_gfx(block: u64, layout: u64, table: u64) -> u64 {
    table_filled::<0>(block, layout, table)
}

extern "system" fn table_filled_compute(block: u64, layout: u64, table: u64) -> u64 {
    table_filled::<1>(block, layout, table)
}

/// Detours the two functions that fill a transient descriptor table in the
/// image at `base`, and places the title's array of persistent tables, so
/// that the layer is told what each table a draw binds holds. Without them
/// (another build, or a detour not placed) no transient table is described
/// and every draw or dispatch that reads one is dropped: the layer has no
/// other way to a table's contents. Call before the title runs.
pub fn descriptor_tables(blake3_hex: &str, base: usize) {
    const WITHOUT: &str = "every draw or dispatch that reads a transient descriptor table is dropped";
    let Some(tables) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.descriptor_tables) else {
        tracing::error!("hook: none for this build (descriptor table fills): {WITHOUT}");
        return;
    };
    vivivi_hle::tablefill::persistent_tables(
        base + tables.objects,
        tables.count,
        base + tables.made,
        tables.layout_at,
        tables.table_at,
    );
    let fills = [
        ("descriptor_table_fill", table_filled_gfx as *const () as usize),
        ("cctx_descriptor_table_fill_impl", table_filled_compute as *const () as usize),
    ];
    for (((name, hook), f), original) in fills.into_iter().zip(&tables.fills).zip(&TABLE_FILLS) {
        // SAFETY: the table is for this exact image (its hash), mapped at
        // `base`, and no title code runs yet.
        match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, original) } {
            Ok(()) => tracing::debug!("hook: {name} at title+{:#x} (descriptor tables)", f.rva),
            Err(e) => tracing::error!("hook: {name} at title+{:#x} not placed: {e}; {WITHOUT}", f.rva),
        }
    }
}

/// The title's functions as they were, for the write-combined heap's
/// detours below.
#[cfg(feature = "diagnostics")]
static RING_LOCK: AtomicUsize = AtomicUsize::new(0);
static TEX_UNLOCK: AtomicUsize = AtomicUsize::new(0);
static RELEASE_PARTS: AtomicUsize = AtomicUsize::new(0);
static RING_FILL: AtomicUsize = AtomicUsize::new(0);
static BUFFER_RELEASE: AtomicUsize = AtomicUsize::new(0);
/// The functions that make rings whose members are taken, as they were.
static TAKEN_RINGS: [AtomicUsize; 4] = [const { AtomicUsize::new(0) }; 4];
/// The functions that make rings whose members are buffer objects, as they
/// were.
static OBJECT_RINGS: [AtomicUsize; 1] = [const { AtomicUsize::new(0) }; 1];
/// The open-lock diagnostic's rings: where their globals are, and their
/// offsets in the image (their names).
#[cfg(feature = "diagnostics")]
static WATCHED_RINGS: [(AtomicUsize, AtomicUsize); 2] = [const { (AtomicUsize::new(0), AtomicUsize::new(0)) }; 2];

/// A title buffer's fields the write-combined heap's events need, as
/// `vivivi_game::hooks::WcHeapWrites` lays them out, and its bind flags
/// (+0xE, two bytes) for the diagnostics.
///
/// # Safety
/// `resource` is a resource object the title passed to one of its
/// functions, alive for the call.
pub(crate) unsafe fn resource_at(resource: *const u8) -> vivivi_hle::wcheap::Resource {
    // SAFETY: by the contract, the object's header.
    unsafe {
        let count = resource.add(8).cast::<u32>().read_unaligned() as usize;
        let stride = (resource.add(0xC).cast::<u16>().read_unaligned() & 0xFFF) as usize;
        vivivi_hle::wcheap::Resource {
            mem_flags: resource.add(0x10).cast::<u16>().read_unaligned(),
            bind: resource.add(0xE).cast::<u16>().read_unaligned(),
            memory: resource.add(0x18).cast::<u64>().read_unaligned() as usize,
            len: count * stride,
        }
    }
}

/// A title lock as it is now (`rage_tex_lock`).
///
/// # Safety
/// `lock` is a lock the title passed to one of its functions, alive for
/// the call; its resource, if not null, is alive too.
pub(crate) unsafe fn lock_at(lock: *const u8) -> vivivi_hle::wcheap::Lock {
    // SAFETY: by the contract, the lock's 64 bytes and its resource.
    unsafe {
        let resource = lock.add(0x30).cast::<u64>().read_unaligned() as *const u8;
        vivivi_hle::wcheap::Lock {
            ptr: lock.cast::<u64>().read_unaligned() as usize,
            size: lock.add(0x18).cast::<u32>().read_unaligned() as usize,
            mode: lock.add(0x3C).read(),
            resource: (!resource.is_null()).then(|| resource_at(resource)),
        }
    }
}

/// In place of `gbuf_ring_lock_write(ring, lock) -> bool` (diagnostics
/// builds): the function (which ends in `tex_lock`, told above), then a
/// lock of a watched ring is told to the open-lock diagnostic.
#[cfg(feature = "diagnostics")]
extern "system" fn ring_locked(ring: usize, lock: *mut u8) -> u64 {
    // SAFETY: as above, two arguments.
    let original: extern "system" fn(usize, *mut u8) -> u64 =
        unsafe { std::mem::transmute(RING_LOCK.load(Ordering::Acquire)) };
    let result = original(ring, lock);
    if result & 0xff != 0 {
        watched_ring_locked(ring, lock);
    }
    result
}

/// A ring lock that succeeded, if the ring is one the open-lock
/// diagnostic watches: its member locked, its members and its counter.
#[cfg(feature = "diagnostics")]
fn watched_ring_locked(ring: usize, lock: *const u8) {
    for (global, name) in &WATCHED_RINGS {
        let global = global.load(Ordering::Relaxed);
        // SAFETY: the title's global, eight bytes in its mapped image.
        if global == 0 || unsafe { (global as *const usize).read_volatile() } != ring {
            continue;
        }
        // SAFETY: the ring the title locked and the lock it passed, alive
        // for this call (`rage_gpu_buffer_ring`: members +0, flags +0x18,
        // counter +0x20; the lock's resource +0x30; a member's memory
        // +0x18).
        unsafe {
            let ring_at = ring as *const u8;
            let count: u8 = if ring_at.add(0x18).cast::<u32>().read_unaligned() & 2 != 0 { 3 } else { 2 };
            let resource = lock.add(0x30).cast::<usize>().read_unaligned();
            let mut members = [0usize; 3];
            let mut member = None;
            for i in 0..count as usize {
                let buffer = ring_at.add(8 * i).cast::<usize>().read_unaligned();
                if buffer != 0 {
                    members[i] = (buffer as *const u8).add(0x18).cast::<usize>().read_unaligned();
                }
                if buffer == resource {
                    member = Some(i as u8);
                }
            }
            let counter = ring_at.add(0x20).cast::<u64>().read_unaligned();
            vivivi_hle::wcheap::watched_ring_locked(name.load(Ordering::Relaxed), ring, member, members, count, counter);
        }
        return;
    }
}

/// In place of `tex_unlock(lock)`: the end of the write window is told,
/// then the function runs with the lock's mode left for the Unmap it makes
/// (the texture events take it there: `tex_lock` never passes the mode to
/// the API), and the mode is taken back after it.
extern "system" fn tex_unlocking(lock: *mut u8) -> u64 {
    // SAFETY: as above, one argument; `rax` is passed back as it comes.
    let original: extern "system" fn(*mut u8) -> u64 =
        unsafe { std::mem::transmute(TEX_UNLOCK.load(Ordering::Acquire)) };
    // SAFETY: the lock the title passed, alive for this call.
    let l = unsafe { lock_at(lock) };
    vivivi_hle::wcheap::unlocking(l);
    vivivi_hle::texevents::unlocking(Some(l.mode));
    let result = original(lock);
    vivivi_hle::texevents::unlocking(None);
    result
}

/// In place of `gbuf_release(buffer)`: a buffer on borrowed memory is told
/// released (one that owns its memory is told by `gbuf_release_parts`,
/// which this calls) and a buffer over streamed memory ended, its piece
/// with it (`vivivi_gpu::pieces`: this is where the title ends a buffer
/// object's resource, from every class's destructor and for an object it
/// makes again); then the function runs.
extern "system" fn buffer_released(buffer: *const u8) -> u64 {
    // SAFETY: as above, one argument; `rax` passed back.
    let original: extern "system" fn(*const u8) -> u64 =
        unsafe { std::mem::transmute(BUFFER_RELEASE.load(Ordering::Acquire)) };
    // SAFETY: the buffer the title passed, alive for this call.
    let resource = unsafe { resource_at(buffer) };
    vivivi_hle::pieces::ended(buffer as usize, resource.memory);
    vivivi_hle::wcheap::buffer_releasing(resource);
    original(buffer)
}

/// In place of `gbuf_ring_fill(ring, flags, factory) -> bool`: the buffers
/// created while it runs on this thread are ring members.
extern "system" fn ring_filled(ring: *mut u8, flags: u32, factory: *const u8) -> u64 {
    // SAFETY: as above, three arguments; `rax` passed back.
    let original: extern "system" fn(*mut u8, u32, *const u8) -> u64 =
        unsafe { std::mem::transmute(RING_FILL.load(Ordering::Acquire)) };
    vivivi_hle::wcheap::ring_filling(true);
    let result = original(ring, flags, factory);
    vivivi_hle::wcheap::ring_filling(false);
    result
}

/// In place of function `N` of those that make rings whose members are
/// taken (at most three arguments; the four argument registers are passed
/// as found): the ring members made while it runs on this thread are the
/// GPU's.
extern "system" fn taken_rings_made<const N: usize>(a: u64, b: u64, c: u64, d: u64) -> u64 {
    // SAFETY: the function as it was; `rax` passed back.
    let original: extern "system" fn(u64, u64, u64, u64) -> u64 =
        unsafe { std::mem::transmute(TAKEN_RINGS[N].load(Ordering::Acquire)) };
    vivivi_hle::wcheap::taken_rings_making(true);
    let result = original(a, b, c, d);
    vivivi_hle::wcheap::taken_rings_making(false);
    result
}

/// In place of function `N` of those that make rings whose members are
/// buffer objects despite their bind (at most three arguments; the four
/// argument registers are passed as found): the ring members made while it
/// runs on this thread are in the CPU-written class.
extern "system" fn object_rings_made<const N: usize>(a: u64, b: u64, c: u64, d: u64) -> u64 {
    // SAFETY: the function as it was; `rax` passed back.
    let original: extern "system" fn(u64, u64, u64, u64) -> u64 =
        unsafe { std::mem::transmute(OBJECT_RINGS[N].load(Ordering::Acquire)) };
    vivivi_hle::wcheap::object_rings_making(true);
    let result = original(a, b, c, d);
    vivivi_hle::wcheap::object_rings_making(false);
    result
}

/// In place of `gbuf_release_parts(parts)`: the buffer's memory is told
/// released, then the function gives it back.
extern "system" fn buffer_parts_released(parts: *const u8) -> u64 {
    // SAFETY: as above, one argument; `rax` passed back.
    let original: extern "system" fn(*const u8) -> u64 =
        unsafe { std::mem::transmute(RELEASE_PARTS.load(Ordering::Acquire)) };
    // SAFETY: the parts record the title passed, alive for this call.
    let (memory, cpu_kind) =
        unsafe { (parts.add(0x18).cast::<u64>().read_unaligned() as usize, parts.add(0x10).read()) };
    vivivi_hle::wcheap::released(memory, cpu_kind);
    original(parts)
}

/// Detours the write-combined heap's write windows (`gbuf_ring_lock_write`,
/// `tex_unlock`) and its buffers' release in the image at `base`, if it is
/// a build we have them for, and has the replacements of `tex_lock` and
/// `gbuf_create_resource` tell their events (`crate::pieces`): what they
/// say makes buffers there final for the host copies
/// (`vivivi_gpu::wcheap`). Call before the title runs.
pub fn wcheap_final(blake3_hex: &str, base: usize) {
    let Some(writes) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.wcheap) else {
        tracing::warn!("hook: none for this build (write-combined heap): nothing in the write-combined heap is final");
        return;
    };
    // The ends first: the release (without it a range would stay final
    // over memory handed to another owner), the unlock, then the lock's
    // event and the ring fill, then the creation's event. A failure leaves
    // the rest unplaced, and what is placed makes nothing final without
    // what follows it. The ring fill goes before the creation's event:
    // without it a ring member could not be told apart from a buffer the GPU
    // is given, and no creation is seen.
    let detours = [
        ("gbuf_release_parts", &writes.release, buffer_parts_released as *const () as usize, &RELEASE_PARTS),
        ("tex_unlock", &writes.unlock, tex_unlocking as *const () as usize, &TEX_UNLOCK),
        ("gbuf_ring_fill", &writes.ring_fill, ring_filled as *const () as usize, &RING_FILL),
    ];
    for (i, (name, f, hook, original)) in detours.into_iter().enumerate() {
        // SAFETY: the table is for this exact image (its hash), mapped at
        // `base`, and no title code runs yet.
        match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, original) } {
            Ok(()) => tracing::debug!("hook: {name} at title+{:#x} (write-combined heap)", f.rva),
            Err(e) => {
                tracing::warn!(
                    "hook: {name} at title+{:#x} not placed: {e}; the hooks after it are not placed \
                     (write-combined heap)",
                    f.rva
                );
                if i == 2 {
                    crate::pieces::wcheap_hooked(false);
                }
                return;
            }
        }
    }
    crate::pieces::wcheap_hooked(true);
    // The rings whose members are taken: without a hook its rings'
    // members are mirrored ring members, as every other ring's.
    let hooks = [
        taken_rings_made::<0> as *const () as usize,
        taken_rings_made::<1> as *const () as usize,
        taken_rings_made::<2> as *const () as usize,
        taken_rings_made::<3> as *const () as usize,
    ];
    for ((f, hook), original) in writes.taken_rings.iter().zip(hooks).zip(&TAKEN_RINGS) {
        // SAFETY: as above.
        match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, original) } {
            Ok(()) => tracing::debug!("hook: a creation of taken rings at title+{:#x} (write-combined heap)", f.rva),
            Err(e) => tracing::warn!(
                "hook: a creation of taken rings at title+{:#x} not placed: {e}; its rings' members are \
                 mirrored (write-combined heap)",
                f.rva
            ),
        }
    }
    // The rings whose members are buffer objects: without a hook its rings'
    // members are mirrored ring members, as every other ring's with a
    // copy-destination bind.
    let hooks = [object_rings_made::<0> as *const () as usize];
    for ((f, hook), original) in writes.object_rings.iter().zip(hooks).zip(&OBJECT_RINGS) {
        // SAFETY: as above.
        match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, original) } {
            Ok(()) => tracing::debug!("hook: a creation of object rings at title+{:#x} (write-combined heap)", f.rva),
            Err(e) => tracing::warn!(
                "hook: a creation of object rings at title+{:#x} not placed: {e}; its rings' members are \
                 mirrored (write-combined heap)",
                f.rva
            ),
        }
    }
    // The open-lock diagnostic's rings and its detour of the ring lock.
    #[cfg(feature = "diagnostics")]
    {
        let watched = &writes.watched_rings;
        for ((global, name), &rva) in WATCHED_RINGS.iter().zip(watched.rings) {
            global.store(base + rva, Ordering::Relaxed);
            name.store(rva, Ordering::Relaxed);
        }
        vivivi_hle::wcheap::watch_rings(vivivi_hle::wcheap::RingWatch {
            tls_index: vivivi_loader::title_tls_index(),
            flags_at: watched.thread_flags,
            flags_mask: watched.thread_mask,
            live_counter: base + watched.live_counter,
            snapshot_counter: base + watched.snapshot_counter,
        });
        let f = &writes.ring_lock;
        let hook = ring_locked as *const () as usize;
        // SAFETY: as above.
        match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, &RING_LOCK) } {
            Ok(()) => tracing::debug!("hook: gbuf_ring_lock_write at title+{:#x} (write-combined heap, diagnostics)", f.rva),
            Err(e) => tracing::debug!(
                "hook: gbuf_ring_lock_write at title+{:#x} not placed: {e}; the watched rings' line is empty \
                 (write-combined heap, diagnostics)",
                f.rva
            ),
        }
    }
    // The release of a buffer on borrowed memory: without it no such
    // buffer is registered (`vivivi_gpu::wcheap::created_borrowed`), and
    // a piece ends only when its object is made again or the allocator
    // takes its memory back (so too where a failure above left this
    // unplaced).
    let f = &writes.buffer_release;
    let hook = buffer_released as *const () as usize;
    // SAFETY: as above.
    match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, &BUFFER_RELEASE) } {
        Ok(()) => {
            vivivi_hle::wcheap::borrowed_releases_seen();
            tracing::debug!("hook: gbuf_release at title+{:#x} (write-combined heap; a piece's end)", f.rva);
        }
        Err(e) => tracing::warn!(
            "hook: gbuf_release at title+{:#x} not placed: {e}; no buffer on borrowed memory is registered \
             (write-combined heap), and no piece ends with its buffer object",
            f.rva
        ),
    }
}

/// The title's upscaler pick as it was, and where its caps are.
static PICK_MODE: AtomicUsize = AtomicUsize::new(0);
static UPSCALER_CAPS: AtomicUsize = AtomicUsize::new(0);

/// In place of `frame_upscaler_pick_mode() -> u32`: the function itself,
/// then where it picked the title's own upscaler (6) on a device that is
/// not a Series S, FidelityFX (7) under the same condition on the caps as
/// its Series S branch (0x40), read after the call (it fills them on first
/// use), while the settings have DLSS or FSR as the title last took them
/// (`vivivi_gpu::dlss` `answers`). FidelityFX is then answered by that.
extern "system" fn upscaler_mode_picked() -> u32 {
    // SAFETY: what the detour stored before this could be reached: the
    // function as it was, which takes nothing and returns the mode in eax.
    let original: extern "system" fn() -> u32 = unsafe { std::mem::transmute(PICK_MODE.load(Ordering::Acquire)) };
    let picked = original();
    // SAFETY: the title's global, a byte in its mapped image.
    let caps = unsafe { (UPSCALER_CAPS.load(Ordering::Relaxed) as *const u8).read_volatile() };
    let answered = if picked == 6 && caps & 0x40 != 0 && vivivi_hle::dlss::answers() { 7 } else { picked };
    vivivi_hle::dlss::mode_picked(picked, answered);
    answered
}

/// The title's viewport records, as addresses ([`camera_source`]).
static VIEWPORTS: std::sync::OnceLock<(vivivi_game::hooks::Viewports, usize, u32)> = std::sync::OnceLock::new();

/// The calling thread's block of the title's static thread-local data.
/// The title's code reads it as slot 0 of the thread's TLS array (it was
/// built as the process's executable); the loader maps the title as a
/// library with a TLS index of its own and redirects those loads
/// (`vivivi_loader::title_tls_index`), so code of ours that does what a
/// title function does takes the block from that index. Slot 0 is another
/// module's block: a write at a title offset there lands past its end, in
/// whatever the heap put behind it.
pub(crate) fn title_tls_block() -> usize {
    let array: usize;
    // SAFETY: reads the TEB's pointer to the calling thread's TLS array.
    unsafe { std::arch::asm!("mov {}, gs:[0x58]", out(reg) array, options(nostack, readonly, preserves_flags)) };
    let index = vivivi_loader::title_tls_index().unwrap_or(0) as usize;
    // SAFETY: the array has a slot for every TLS index of the process.
    unsafe { ((array + index * 8) as *const usize).read() }
}

/// The camera of the frame the calling thread draws, from the title's
/// viewport record: the one `pass_postfx_chain_q` takes its upscaler's
/// planes and field of view from, picked as it picks it (by the thread's
/// flags). For frame generation (`vivivi_gpu::dlssfg`), which checks it
/// against the dispatch.
fn camera() -> Option<vivivi_hle::dlssfg::Camera> {
    let (v, base, tls_index) = VIEWPORTS.get()?;
    let array: usize;
    // SAFETY: reads the TEB's pointer to the calling thread's TLS array.
    unsafe { std::arch::asm!("mov {}, gs:[0x58]", out(reg) array, options(nostack, readonly, preserves_flags)) };
    if array == 0 {
        return None;
    }
    // SAFETY: the thread's TLS array and, if the thread has one, the
    // title's static block in it (the dispatch is recorded by a thread of
    // the title's); the title's globals in its mapped image, the index
    // bounded so that the record read is inside it.
    unsafe {
        let block = ((array + 8 * *tls_index as usize) as *const usize).read();
        if block == 0 {
            return None;
        }
        let flags = ((block + v.thread_flags) as *const u32).read_unaligned();
        let index = ((base + v.index[usize::from(flags & v.thread_mask != 0)]) as *const i32).read_volatile();
        if !(0..16).contains(&index) {
            return None;
        }
        let record = base + v.table + index as usize * v.record;
        let matrix = ((record + v.camera) as *const [[f32; 4]; 4]).read_volatile();
        let [near, far, fov_degrees, aspect] = ((record + v.perspective) as *const [f32; 4]).read_volatile();
        Some(vivivi_hle::dlssfg::Camera { matrix, near, far, fov_degrees, aspect })
    }
}

/// Gives frame generation the title's camera, if this build's viewport
/// records are known; false if not. Call before the title runs.
pub fn camera_source(blake3_hex: &str, base: usize) -> bool {
    let Some(viewports) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.viewports) else {
        return false;
    };
    let Some(tls_index) = vivivi_loader::title_tls_index() else {
        return false;
    };
    let _ = VIEWPORTS.set((viewports, base, tls_index));
    vivivi_hle::dlssfg::set_camera_source(camera);
    true
}

/// The FidelityFX object's render size as it was.
static FSR_RENDER_SIZE: AtomicUsize = AtomicUsize::new(0);

/// The frame reset's callback that sets the sizes, as it was.
static RESET_SIZES: AtomicUsize = AtomicUsize::new(0);

/// In place of `frame_reset_cb_output_render_size()`: what the settings ask
/// of the upscaler is taken (`vivivi_gpu::dlss` `resetting`), then the function
/// itself, which asks the upscaler's pick and render size, as does every
/// callback of the reset after it.
extern "system" fn reset_sizes() {
    vivivi_hle::dlss::resetting();
    // SAFETY: what the detour stored before this could be reached: the
    // function as it was, which takes nothing and returns nothing.
    let original: extern "system" fn() = unsafe { std::mem::transmute(RESET_SIZES.load(Ordering::Acquire)) };
    original()
}

/// In place of `frame_upscaler_fsr_render_size`: the function itself, then
/// a render size of ours over its results. On a device that is not a
/// Series S the function gives the output size, which no state of the
/// title renders at (its own upscaler renders at 0.6667 of the output on
/// both consoles, its Series S branch here too) and whose render targets
/// the title's write-combined heap has no room for.
/// The render size on the path DLSS or FSR answers is the part of the output size
/// the settings ask for, on the title's grid (`vivivi_gpu::dlss`
/// `render_size`); the title's own on its consoles is 0.6667, DLSS Quality.
extern "system" fn fsr_render_size(fsr: usize, width: *mut i32, height: *mut i32, out_width: i32, out_height: i32) -> i32 {
    type Original = extern "system" fn(usize, *mut i32, *mut i32, i32, i32) -> i32;
    // SAFETY: what the detour stored before this could be reached: the
    // function as it was.
    let original: Original = unsafe { std::mem::transmute(FSR_RENDER_SIZE.load(Ordering::Acquire)) };
    original(fsr, width, height, out_width, out_height);
    let (w, h) = vivivi_hle::dlss::render_size(out_width, out_height);
    // SAFETY: the two results the title's function has just written.
    unsafe {
        width.write(w);
        height.write(h);
    }
    h
}

/// Detours the title's upscaler pick in the image at `base` so that the
/// FidelityFX path is taken (`VIVIVI_UPSCALER`), and that path's render size;
/// false if not placed, which leaves the pick as it was. Call before the
/// title runs.
pub fn upscaler_mode(base: usize, mode: &vivivi_game::hooks::UpscalerMode) -> bool {
    UPSCALER_CAPS.store(base + mode.caps, Ordering::Relaxed);
    // The render size first: the path is not taken without it.
    let f = &mode.render_size;
    let entry = fsr_render_size as *const () as usize;
    // SAFETY: the table is for this exact image (its hash), mapped at
    // `base`, and no title code runs yet.
    match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, entry, &FSR_RENDER_SIZE) } {
        Ok(()) => tracing::debug!(
            "hook: frame_upscaler_fsr_render_size at title+{:#x} (VIVIVI_UPSCALER): the settings' part of the output size",
            f.rva
        ),
        Err(e) => {
            println!("dlss           not used: frame_upscaler_fsr_render_size at title+{:#x} not placed: {e}", f.rva);
            vivivi_hle::dlss::not_used("a hook of the title's upscaler was not placed");
            return false;
        }
    }
    let f = &mode.pick;
    let entry = upscaler_mode_picked as *const () as usize;
    // SAFETY: the table is for this exact image (its hash), mapped at
    // `base`, and no title code runs yet.
    match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, entry, &PICK_MODE) } {
        Ok(()) => {
            tracing::debug!(
                "hook: frame_upscaler_pick_mode at title+{:#x} (VIVIVI_UPSCALER): the FidelityFX path, answered by DLSS or FSR",
                f.rva
            );
            // The frame reset last: a change of the settings while the
            // title runs needs it, the start does not.
            let f = &mode.reset_sizes;
            let entry = reset_sizes as *const () as usize;
            // SAFETY: as above.
            match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, entry, &RESET_SIZES) } {
                Ok(()) => {
                    vivivi_hle::dlss::reset_hooked(base + mode.reset_request);
                    tracing::debug!(
                        "hook: frame_reset_cb_output_render_size at title+{:#x} (VIVIVI_UPSCALER): the settings' \
                         upscaler and render size taken at the title's frame reset",
                        f.rva
                    );
                }
                Err(e) => tracing::warn!(
                    "upscaler: frame_reset_cb_output_render_size at title+{:#x} not placed: {e}; a change of upscaler \
                     or its render size waits for the next start",
                    f.rva
                ),
            }
            true
        }
        Err(e) => {
            println!("dlss           not used: frame_upscaler_pick_mode at title+{:#x} not placed: {e}", f.rva);
            vivivi_hle::dlss::not_used("a hook of the title's upscaler was not placed");
            false
        }
    }
}

/// `xmem_alloc_wc_256_or_break` and `xmem_free_bvh` as they were.
static BVH_ALLOC: AtomicUsize = AtomicUsize::new(0);
static BVH_FREE: AtomicUsize = AtomicUsize::new(0);

/// In place of `xmem_alloc_wc_256_or_break(size)`: a host buffer's card address
/// (`vivivi_gpu::bvh::structure_block`), or what the function as it was makes, a block of the
/// write-combined heap.
extern "system" fn bvh_alloc(size: u64) -> u64 {
    vivivi_hle::bvh::structure_block(size, |size| {
        // SAFETY: the function as it was, which takes the size and returns the address.
        let original: extern "system" fn(u64) -> u64 =
            unsafe { std::mem::transmute(BVH_ALLOC.load(Ordering::Acquire)) };
        original(size)
    })
}

/// In place of `xmem_free_bvh(memory)`: the layer ends what it holds at the address
/// (`vivivi_gpu::bvh::structure_freed`), then the function as it was gives the memory back
/// unless it was a buffer of the layer's. The function returns nothing (it ends in jumps to
/// the two frees, or returns what a test left in `rax`; the callers read in the database call
/// it for nothing back), so 0 stands for it when it does not run.
extern "system" fn bvh_freed(memory: u64) -> u64 {
    if !vivivi_hle::bvh::structure_freed(memory) {
        return 0;
    }
    // SAFETY: the function as it was, which takes the address; its `rax` is passed back.
    let original: extern "system" fn(u64) -> u64 = unsafe { std::mem::transmute(BVH_FREE.load(Ordering::Acquire)) };
    original(memory)
}

/// Detours `xmem_alloc_wc_256_or_break` and `xmem_free_bvh` in the image at `base`, both or
/// neither (both entries compared first), and gives `vivivi_gpu::bvh` the structure arena's
/// global and the allocation-failure counts. True when both are in place: only then may the
/// builder's imports be hooked (`run.rs` `bvh_builder`), so that the title's structure memory
/// is the layer's buffers exactly when the layer builds the title's structures. Until the
/// imports are hooked the detours run the functions as they were. Call before the title runs.
pub fn bvh_memory(blake3_hex: &str, base: usize) -> bool {
    let hooks = vivivi_game::hooks::hooks(blake3_hex);
    let (Some(alloc), Some(free), Some(arena)) =
        (hooks.and_then(|h| h.bvh_alloc), hooks.and_then(|h| h.bvh_free), hooks.and_then(|h| h.bvh_arena))
    else {
        tracing::warn!("hook: none for this build (xmem_alloc_wc_256_or_break, xmem_free_bvh, g_mem_bvh_arena_q)");
        return false;
    };
    // SAFETY: the image is mapped at `base`; each entry's bytes are read.
    let differs = [("xmem_alloc_wc_256_or_break", alloc), ("xmem_free_bvh", free)]
        .into_iter()
        .find(|(_, f)| unsafe { std::slice::from_raw_parts((base + f.rva) as *const u8, f.entry.len()) } != f.entry);
    if let Some((name, f)) = differs {
        tracing::warn!("hook: {name} at title+{:#x} is not the code the table names", f.rva);
        return false;
    }
    vivivi_hle::bvh::arena_at(base + arena, hooks.and_then(|h| h.bvh_alloc_fail).map(|rva| base + rva));
    let placed = [
        ("xmem_alloc_wc_256_or_break", alloc, bvh_alloc as *const () as usize, &BVH_ALLOC),
        ("xmem_free_bvh", free, bvh_freed as *const () as usize, &BVH_FREE),
    ];
    for (name, f, hook, original) in placed {
        // SAFETY: the table is for this exact image (its hash), mapped at `base`, its entry
        // compared above, and no title code runs yet. A detour placed before the other fails
        // runs the function as it was until the imports are hooked, which they then are not.
        match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, original) } {
            Ok(()) => tracing::debug!("hook: {name} at title+{:#x} (host ray tracing)", f.rva),
            Err(e) => {
                tracing::warn!("hook: {name} at title+{:#x} not placed: {e}", f.rva);
                return false;
            }
        }
    }
    true
}

/// `desc_view_pool_free` as it was.
static VIEW_POOL_FREE: AtomicUsize = AtomicUsize::new(0);

/// In place of `desc_view_pool_free(slot)`: the layer is told that the
/// slot is no texture's any more; the slot's record is made to read as no
/// view and the slot is held back from the title's pool until no list in
/// flight can name it, when the function as it was pushes it
/// (`vivivi_gpu::slotfree`); then the layer is told that the slot holds no
/// view (`vivivi_gpu::descriptor`). The function's `rax` was its
/// compare-and-exchange's leftover, which no caller reads:
/// `desc_view_free_slot` and `gbuf_release_parts` return nothing, and
/// `desc_view_free_slot_nocheck` leaves `rax` as it came when the view has
/// no slot.
extern "system" fn view_pool_freed(slot: u64) -> u64 {
    vivivi_hle::view_slot_freeing(slot);
    vivivi_hle::slotfree::defer(slot);
    vivivi_hle::view_slot_freed(slot);
    0
}

/// Detours `desc_view_pool_free` in the image at `base`, if it is a build
/// we have it for: a view slot the title frees is told to the layer, which
/// no device call does. Call before the title runs.
pub fn view_pool_free(blake3_hex: &str, base: usize) {
    const WITHOUT: &str = "a freed view slot is found by the sweep of the buffer views picked by index";
    let Some(f) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.view_pool_free) else {
        tracing::warn!("hook: none for this build (desc_view_pool_free): {WITHOUT}");
        return;
    };
    // SAFETY: the table is for this exact image (its hash), mapped at `base`, and no title
    // code runs yet.
    match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, view_pool_freed as *const () as usize, &VIEW_POOL_FREE) } {
        Ok(()) => {
            vivivi_hle::slotfree::placed(VIEW_POOL_FREE.load(Ordering::Acquire));
            tracing::debug!("hook: desc_view_pool_free at title+{:#x} (freed view slots, held back from the pool)", f.rva);
        }
        Err(e) => tracing::warn!("hook: desc_view_pool_free at title+{:#x} not placed: {e}; {WITHOUT}", f.rva),
    }
}

/// In place of `tex_stream_band_from_thresholds(d2, thresholds, n, scale)`:
/// the title's band (`vivivi_game::hooks` `Hooks::stream_band` has its
/// rule), less the levels the texture detail asks for
/// (`vivivi_hle::cardmem::texture_drop`), at least 0.
///
/// The title asks for a texture's levels by band, one mip level a band, 3
/// the finest, from its distance against thresholds four times apart (two
/// times in distance). So every band less k is every streamed texture asked
/// for k levels coarser at every distance: the finest k levels of those
/// near the camera, and as far out as their bands reach. Scaling the
/// thresholds instead (the title's free-memory scale, the view's scale
/// terms) moves the bands outward but leaves the nearest textures whole, and
/// misses paths that build thresholds without that term or shrinks the
/// range of entities streamed at all. The title drops the
/// levels through its own jobs and sets its own views; a texture whose
/// class has fewer levels is capped by the title after this, as before.
extern "system" fn stream_band(d2: f32, thresholds: *const f32, n: u32, scale: f32) -> u32 {
    let x = d2 * scale;
    // With none the title reads nothing (the pointer need not be one).
    let i = if n == 0 {
        0
    } else {
        // SAFETY: the title's `n` thresholds, as the function it replaces
        // reads them.
        let thresholds = unsafe { std::slice::from_raw_parts(thresholds, n as usize) };
        thresholds.iter().position(|&t| t > x).unwrap_or(n as usize)
    };
    let band = 3u32.saturating_sub(i as u32);
    band.saturating_sub(vivivi_hle::cardmem::texture_drop())
}

/// Replaces the title's band choice of streamed textures in the image at
/// `base` ([`stream_band`]), if it is a build we have it for: the texture
/// detail of the menu then takes effect. Call before the title runs.
pub fn stream_band_choice(blake3_hex: &str, base: usize) {
    const WITHOUT: &str = "the texture detail option does nothing";
    let Some(f) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.stream_band) else {
        tracing::warn!("hook: none for this build (tex_stream_band_from_thresholds): {WITHOUT}");
        return;
    };
    // SAFETY: the table is for this exact image (its hash), mapped at `base`, its entry compared by
    // the call; the replacement has the function's signature and no title code runs yet.
    match unsafe { vivivi_loader::replace(base + f.rva, f.entry, stream_band as *const () as usize) } {
        Ok(()) => {
            vivivi_hle::cardmem::texture_drop_placed();
            tracing::debug!("hook: tex_stream_band_from_thresholds at title+{:#x} replaced (texture detail)", f.rva);
        }
        Err(e) => tracing::warn!("hook: tex_stream_band_from_thresholds at title+{:#x} not replaced: {e}; {WITHOUT}", f.rva),
    }
}

/// `frame_settings_mgr_apply` and `frame_settings_mgr_update` as they were.
static SETTINGS_APPLY: AtomicUsize = AtomicUsize::new(0);
#[cfg(feature = "diagnostics")]
static SETTINGS_UPDATE: AtomicUsize = AtomicUsize::new(0);
/// `frame_settings_mgr_needs_update` as it was.
static SETTINGS_ASK: AtomicUsize = AtomicUsize::new(0);

/// In place of `frame_settings_mgr_apply(manager, settings, flag)`: the
/// layer's settings go into the block (`vivivi_hle::settings`), then the
/// function applies it. Every reader of the settings reads them from the
/// block this makes current.
extern "system" fn settings_applied(manager: usize, settings: usize, flag: u32) -> u64 {
    // SAFETY: the title's settings block, 0x6F8 bytes, which it is about to
    // read whole on this thread.
    unsafe { vivivi_hle::settings::applying(settings as *mut u8) };
    // SAFETY: the function as it was, with its own arguments.
    let original: extern "system" fn(usize, usize, u32) -> u64 =
        unsafe { std::mem::transmute(SETTINGS_APPLY.load(Ordering::Acquire)) };
    original(manager, settings, flag)
}

/// In place of `frame_settings_mgr_update(manager)`, in a diagnostics
/// build: counted (`vivivi_hle::settings`). The function takes its one
/// argument in rcx and returns in al.
#[cfg(feature = "diagnostics")]
extern "system" fn settings_updated(manager: usize) -> u64 {
    // SAFETY: the title's settings manager.
    unsafe { vivivi_hle::settings::updating(manager) };
    // SAFETY: the function as it was, with its argument.
    let original: extern "system" fn(usize) -> u64 = unsafe { std::mem::transmute(SETTINGS_UPDATE.load(Ordering::Acquire)) };
    original(manager)
}

/// In place of `frame_settings_mgr_needs_update(manager)`, the condition
/// of the update's node: a change of the layer's settings that takes
/// effect in this run goes to the manager's set first
/// (`vivivi_hle::settings::asking`), then the condition answers with what
/// the set left pending. One argument in rcx; `al` returned.
extern "system" fn settings_asked(manager: usize) -> u64 {
    // SAFETY: the title's settings manager, at the entry of its update's
    // condition.
    unsafe { vivivi_hle::settings::asking(manager) };
    // SAFETY: the function as it was, with its argument.
    let original: extern "system" fn(usize) -> u64 = unsafe { std::mem::transmute(SETTINGS_ASK.load(Ordering::Acquire)) };
    original(manager)
}

/// `strm_remove_q` as it was.
static STREAM_REMOVE: AtomicUsize = AtomicUsize::new(0);
/// The title's map-data store, for [`stream_remove_kept`].
static MAP_STORE: AtomicUsize = AtomicUsize::new(0);
/// `VIVIVI_KEEP_MAP_SECTIONS`: the map-data keys kept, and whether each was
/// said.
static KEPT_SECTIONS: std::sync::OnceLock<Vec<(u32, std::sync::atomic::AtomicBool)>> = std::sync::OnceLock::new();

/// In place of `strm_remove_q(store, id, request)`: a listed map section
/// is not removed (0, the caller's status 4, as when its time limit is
/// up); anything else goes to the function as it was.
extern "system" fn stream_remove_kept(store: usize, id: u32, request: usize) -> u64 {
    let map = MAP_STORE.load(Ordering::Relaxed);
    // SAFETY: the title's map-data store, a static object of the image:
    // its first streaming id (+8) and its module number (+0xC).
    let (first, module) = unsafe { (*((map + 8) as *const u32), *((map + 0xC) as *const u32) & 0x3F) };
    static SAID_STORE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !SAID_STORE.swap(true, Ordering::Relaxed) {
        tracing::info!("map data: store's first streaming id {first:#x}, module {module} (VIVIVI_KEEP_MAP_SECTIONS)");
    }
    for (key, said) in KEPT_SECTIONS.get().map(Vec::as_slice).unwrap_or(&[]) {
        if key >> 22 == module && (key & 0x3F_FFFF).wrapping_add(first) & 0xFFF_FFFF == id & 0xFFF_FFFF {
            if !said.swap(true, Ordering::Relaxed) {
                tracing::info!(
                    "map data: section {key:#010x} (streaming id {:#x}) kept (VIVIVI_KEEP_MAP_SECTIONS)",
                    id & 0xFFF_FFFF
                );
            }
            return 0;
        }
    }
    // SAFETY: the function as it was, with its own arguments.
    let original: extern "system" fn(usize, u32, usize) -> u64 = unsafe { std::mem::transmute(STREAM_REMOVE.load(Ordering::Acquire)) };
    if PACE.get().copied().unwrap_or(false) {
        // SAFETY: the map-data store, a static object of the image: its id count (+0x10).
        let count = unsafe { *((map + 0x10) as *const u32) };
        if (id & 0xFFF_FFFF).wrapping_sub(first) < count {
            let t = std::time::Instant::now();
            let r = original(store, id, request);
            pace_removal_timed(t.elapsed().as_secs_f64() * 1e6);
            return r;
        }
    }
    original(store, id, request)
}

/// `VIVIVI_PACE_MAP_FLUSH` (ag-decode7, 7 Dec): on, the map-data removal budget the title sets each frame
/// (0x142294750) is scaled by what a removal costs here against what the title's model says it costs, so each
/// frame removes about as many sections as removals at the model's cost would, not 3-4 times as many:
///
/// `budget' = max(1, floor(budget * min(1, measured_us / model_us)))`, where
/// `model_us = 96 + 64 * n58 / n54` (the title's cost per pending section: its budget is
/// `(96 * n54 + 64 * n58) / frames left`, n54 the pending sections and n58 the sum of their sizes, def +0x10,
/// at [0x1485644e8] +0x54 / +0x58, read before the title's function) and
/// `measured_us` = the mean time of this run's map-data `strm_remove_q` calls (each capped at 500 us; a plain
/// mean over the first 32, then each new call weighs 1/32). Not scaled before 16 calls, nor when n54 is 0.
/// No wait is added and nothing is held or kept. Unset: [`PACE_MAP_FLUSH_DEFAULT`]; `on` / `1` on;
/// `off`, `0`, `none` or empty off.
static PACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
/// `VIVIVI_PACE_MAP_FLUSH` when unset.
const PACE_MAP_FLUSH_DEFAULT: bool = false;
/// Map-data removals timed (for the warm-up and the plain mean), and their mean in microseconds (f64 bits).
static PACE_COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static PACE_MEAN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn pace_removal_timed(us: f64) {
    let us = us.min(500.0);
    let n = PACE_COUNT.load(Ordering::Relaxed);
    let mean = f64::from_bits(PACE_MEAN.load(Ordering::Relaxed));
    let w = if n < 32 { 1.0 / (n + 1) as f64 } else { 1.0 / 32.0 };
    PACE_MEAN.store((mean + (us - mean) * w).to_bits(), Ordering::Relaxed);
    PACE_COUNT.store(n.saturating_add(1), Ordering::Relaxed);
}

/// The scale `VIVIVI_PACE_MAP_FLUSH` puts on the budget, and the model's and our cost of a removal (us).
fn pace_scale(n54: i32, n58: i32) -> Option<(f64, f64, f64)> {
    if n54 <= 0 || PACE_COUNT.load(Ordering::Relaxed) < 16 {
        return None;
    }
    let model = 96.0 + 64.0 * f64::from(n58.max(0)) / f64::from(n54);
    let measured = f64::from_bits(PACE_MEAN.load(Ordering::Relaxed));
    Some(((measured / model).min(1.0), model, measured))
}

/// The title's map-data removal budget, set each frame by `0x142294750` (streaming object [0x14764b240]
/// +0x166c8, microseconds a frame, from its own cost model of 96 us a section + 64 us a size unit over the time
/// left at 30 frames a second): the function as it was, and the image's base, for [`budget_scaled`].
static BUDGET_SET: AtomicUsize = AtomicUsize::new(0);
static BUDGET_BASE: AtomicUsize = AtomicUsize::new(0);

extern "system" fn budget_scaled(obj: usize) -> u64 {
    // SAFETY: the function as it was, with its own argument.
    let original: extern "system" fn(usize) -> u64 = unsafe { std::mem::transmute(BUDGET_SET.load(Ordering::Acquire)) };
    // SAFETY: the title's removal-budget object, its argument: the pending sections (+0x54) and their sizes (+0x58).
    let (n54, n58) = unsafe { (((obj + 0x54) as *const i32).read_volatile(), ((obj + 0x58) as *const i32).read_volatile()) };
    let r = original(obj);
    let scale = if PACE.get().copied().unwrap_or(false) {
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        let paced = pace_scale(n54, n58);
        if CALLS.fetch_add(1, Ordering::Relaxed) % 64 == 0 {
            let (s, model, measured) = paced.unwrap_or((1.0, 0.0, f64::from_bits(PACE_MEAN.load(Ordering::Relaxed))));
            tracing::info!(
                n54,
                n58,
                model_us = format!("{model:.1}"),
                measured_us = format!("{measured:.1}"),
                timed = PACE_COUNT.load(Ordering::Relaxed),
                scale = format!("{s:.3}"),
                "map data: removal budget paced (VIVIVI_PACE_MAP_FLUSH)"
            );
        }
        paced.map_or(1.0, |p| p.0)
    } else {
        1.0
    };
    if scale >= 1.0 {
        return r;
    }
    let base = BUDGET_BASE.load(Ordering::Relaxed);
    // SAFETY: the title's streaming object pointer, a static of the image, and its budget word, which only
    // this function writes and the streaming update reads on this frame.
    unsafe {
        let store = *((base + 0x764_b240) as *const usize);
        if store != 0 {
            let at = (store + 0x1_66c8) as *mut u32;
            let b = at.read_volatile();
            if b != 0 {
                at.write_volatile(((f64::from(b) * scale) as u32).max(1));
            }
        }
    }
    r
}

fn budget_scale(base: usize, pace: bool) {
    if !pace {
        return;
    }
    BUDGET_BASE.store(base, Ordering::Relaxed);
    // 0x142294750: push rsi; push rdi; sub rsp, 0x28.
    // SAFETY: the image whose hash has the stream_remove table (checked by the caller), mapped at `base`;
    // no title code runs yet.
    match unsafe { vivivi_loader::detour(base + 0x229_4750, &[0x56, 0x57, 0x48, 0x83, 0xec, 0x28], &[], budget_scaled as *const () as usize, &BUDGET_SET) } {
        Ok(()) => tracing::info!("map data: removal budget paced to our removal time (VIVIVI_PACE_MAP_FLUSH)"),
        Err(e) => tracing::warn!("map data: removal budget hook not placed: {e}"),
    }
}

/// The sections kept when `VIVIVI_KEEP_MAP_SECTIONS` is unset: the office's
/// low-detail section, which the boat save's street scene removes and its
/// cutscene never asks for again (the office haze; ag-decode6 K4-K7, 7 Dec).
/// Kept, the desk shot is right 11 of 11 (off: hazy 13 of 13), at the same
/// frame times and no measurable memory (HM1-HM2, 7 Dec).
const DEFAULT_KEPT_SECTIONS: &str = "05010210";

/// `VIVIVI_KEEP_MAP_SECTIONS=<hex keys, comma-separated>`: the streaming
/// store does not remove the map sections with these keys (module << 22 |
/// index, as an entity's +0xCC holds it; the boat save's office LOD section
/// is 05010210). Unset: [`DEFAULT_KEPT_SECTIONS`]. `off`, `none`, `0` or
/// empty: no hook at all. A work-around until the removal's cause is
/// found. Call before the title runs.
pub fn keep_map_sections(blake3_hex: &str, base: usize) {
    let pace = *PACE.get_or_init(|| match std::env::var("VIVIVI_PACE_MAP_FLUSH") {
        Err(_) => PACE_MAP_FLUSH_DEFAULT,
        Ok(v) => !matches!(v.trim().to_ascii_lowercase().as_str(), "" | "0" | "off" | "none"),
    });
    if vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.stream_remove.as_ref()).is_some() {
        budget_scale(base, pace);
    }
    let list = std::env::var("VIVIVI_KEEP_MAP_SECTIONS").unwrap_or_else(|_| DEFAULT_KEPT_SECTIONS.to_owned());
    let off = matches!(list.trim().to_ascii_lowercase().as_str(), "" | "0" | "off" | "none");
    if off && !pace {
        return;
    }
    // Off, with VIVIVI_PACE_MAP_FLUSH on: the hook times map-data removals for it and keeps nothing.
    let keys: Vec<u32> = if off {
        Vec::new()
    } else {
        list.split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .filter_map(|s| u32::from_str_radix(s.trim_start_matches("0x").trim_start_matches("0X"), 16).ok())
            .collect()
    };
    if keys.is_empty() && !off {
        tracing::warn!("map data: VIVIVI_KEEP_MAP_SECTIONS={list:?} names no key; nothing kept");
        if !pace {
            return;
        }
    }
    let Some(r) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.stream_remove.as_ref()) else {
        tracing::warn!("hook: none for this build (strm_remove_q): VIVIVI_KEEP_MAP_SECTIONS keeps nothing");
        return;
    };
    let _ = KEPT_SECTIONS.set(keys.iter().map(|&k| (k, std::sync::atomic::AtomicBool::new(false))).collect());
    MAP_STORE.store(base + r.map_store, Ordering::Relaxed);
    let f = &r.remove;
    // SAFETY: the table is for this exact image (its hash), mapped at `base`, and no title
    // code runs yet.
    match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, stream_remove_kept as *const () as usize, &STREAM_REMOVE) } {
        Ok(()) if keys.is_empty() => tracing::info!("map data: strm_remove_q at title+{:#x} hooked to time removals; nothing kept (VIVIVI_PACE_MAP_FLUSH)", f.rva),
        Ok(()) => tracing::info!("map data: strm_remove_q at title+{:#x} hooked; sections kept: {keys:08x?} (VIVIVI_KEEP_MAP_SECTIONS)", f.rva),
        Err(e) => tracing::warn!("hook: strm_remove_q at title+{:#x} not placed: {e}; VIVIVI_KEEP_MAP_SECTIONS keeps nothing", f.rva),
    }
}

/// `pass_rain_collision_render_prepare_q` as it was.
static RAIN_PREPARE: AtomicUsize = AtomicUsize::new(0);

/// In place of `pass_rain_collision_render_prepare_q(phase)`: the function
/// copies the phase's view for its depth draws, then the layer copies the
/// height range that goes with that view (`vivivi_hle::rainrange`).
extern "system" fn rain_collision_prepared(phase: usize) -> u64 {
    // SAFETY: the function as it was, with its own argument.
    let original: extern "system" fn(usize) -> u64 = unsafe { std::mem::transmute(RAIN_PREPARE.load(Ordering::Acquire)) };
    let result = original(phase);
    // SAFETY: the rain collision phase object, whose prepare this is.
    unsafe { vivivi_hle::rainrange::prepared(phase) };
    result
}

/// In place of `pass_rain_collision_phase_get()` at the height map build's
/// two calls: the load after each reads the copy's top or bottom.
extern "system" fn rain_height_range_read() -> usize {
    vivivi_hle::rainrange::read()
}

/// Detours the rain collision phase's prepare and retargets the height
/// map build's two reads of the phase's height range in the image at
/// `base`, if it is a build we have them for: the build then turns a
/// frame's depth into heights with the range that depth was drawn with,
/// not with what the next tick has made of it (`vivivi_hle::rainrange`).
/// Call before the title runs.
pub fn rain_height_range(blake3_hex: &str, base: usize) {
    const WITHOUT: &str = "the height map's build reads the range as the tick leaves it (heights off for a frame when it changes)";
    let Some(r) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.rain_height_range.as_ref()) else {
        tracing::warn!("hook: none for this build (rain height range): {WITHOUT}");
        return;
    };
    for site in &r.reads {
        // SAFETY: the table is for this exact image (its hash), mapped at `base`.
        if unsafe { std::slice::from_raw_parts((base + site.rva) as *const u8, 5) } != site.bytes {
            tracing::warn!("hook: the height map build's call at title+{:#x} is not the code the table names: {WITHOUT}", site.rva);
            return;
        }
    }
    vivivi_hle::rainrange::hooked(r);
    let f = &r.prepare;
    // SAFETY: the table is for this exact image (its hash), mapped at `base`, and no title
    // code runs yet.
    match unsafe {
        vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, rain_collision_prepared as *const () as usize, &RAIN_PREPARE)
    } {
        Ok(()) => tracing::debug!("hook: pass_rain_collision_render_prepare_q at title+{:#x} (the height range copied with the view)", f.rva),
        Err(e) => {
            tracing::warn!("hook: pass_rain_collision_render_prepare_q at title+{:#x} not placed: {e}; {WITHOUT}", f.rva);
            return;
        }
    }
    for site in &r.reads {
        // SAFETY: a direct call of this exact image, compared above; the hook has the called
        // function's signature; no title code runs yet.
        match unsafe { vivivi_loader::call_site(base + site.rva, &site.bytes, rain_height_range_read as *const () as usize) } {
            Ok(()) => tracing::debug!("hook: the height map build's call at title+{:#x} reads the copied height range", site.rva),
            Err(e) => panic!(
                "the height map build's call at title+{:#x} not changed after it was compared: {e}; its two reads would \
                 be of different ranges",
                site.rva
            ),
        }
    }
}

/// Detours the title's settings apply and its settings manager's update
/// in the image at `base`, if it is a build we have them for: the layer's
/// settings (the settings file and the menu, `vivivi_hle::settings`,
/// among them the frame-rate cap of `VIVIVI_FRAME_RATE`) reach the title
/// at its own points. Call before the title runs, after the settings are
/// loaded.
pub fn settings(blake3_hex: &str, base: usize) {
    let Some(m) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.settings.as_ref()) else {
        tracing::warn!("hook: none for this build (frame_settings_mgr_apply): the title's settings are not changed");
        return;
    };
    let f = &m.apply;
    // SAFETY: the table is for this exact image (its hash), mapped at `base`, and no title
    // code runs yet.
    match unsafe {
        vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, settings_applied as *const () as usize, &SETTINGS_APPLY)
    } {
        Ok(()) => tracing::debug!("hook: frame_settings_mgr_apply at title+{:#x} (settings)", f.rva),
        Err(e) => {
            tracing::warn!("settings: frame_settings_mgr_apply at title+{:#x} not placed: {e}; the title's settings are not changed", f.rva);
            return;
        }
    }
    let f = &m.needs_update;
    // SAFETY: as above.
    let live = match unsafe {
        vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, settings_asked as *const () as usize, &SETTINGS_ASK)
    } {
        Ok(()) => {
            tracing::debug!("hook: frame_settings_mgr_needs_update at title+{:#x} (settings changed while the title runs)", f.rva);
            true
        }
        Err(e) => {
            tracing::warn!("settings: frame_settings_mgr_needs_update at title+{:#x} not placed: {e}; every change waits for the next start", f.rva);
            false
        }
    };
    #[cfg(feature = "diagnostics")]
    {
        let f = &m.update;
        // SAFETY: as above.
        match unsafe {
            vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, settings_updated as *const () as usize, &SETTINGS_UPDATE)
        } {
            Ok(()) => tracing::debug!("hook: frame_settings_mgr_update at title+{:#x} (counted)", f.rva),
            Err(e) => tracing::debug!("settings: frame_settings_mgr_update at title+{:#x} not placed: {e}; its calls are not counted", f.rva),
        }
    }
    vivivi_hle::settings::hooked(m, live);
}

/// The title's camera selector as it was, the accessor of the object that
/// holds the view mode, and the mode's offset in it
/// (`vivivi_game::hooks::FirstPerson`).
static FIRST_PERSON_SELECT: AtomicUsize = AtomicUsize::new(0);
static FIRST_PERSON_STATE: AtomicUsize = AtomicUsize::new(0);
static FIRST_PERSON_MODE_AT: AtomicUsize = AtomicUsize::new(0);

/// At the entry of the title's camera selector, on its camera thread: the
/// view mode is held at first person or given back
/// (`vivivi_hle::firstperson`).
extern "C" fn first_person_selecting() {
    // SAFETY: the title's own accessor, which takes no arguments, called on the camera thread
    // as the title calls it.
    let state = unsafe { std::mem::transmute::<usize, extern "C" fn() -> usize>(FIRST_PERSON_STATE.load(Ordering::Acquire)) }();
    if state != 0 {
        // SAFETY: the live object whose view mode the title's own test reads.
        unsafe { vivivi_hle::firstperson::selecting((state + FIRST_PERSON_MODE_AT.load(Ordering::Acquire)) as *mut u32) };
    }
}

/// In place of the camera selector, whose arguments are not known: the
/// flags and every register a caller may pass something in are kept over
/// [`first_person_selecting`] (called with its shadow space, the stack on
/// 16 bytes), then the selector as it was runs with them.
#[unsafe(naked)]
extern "C" fn first_person_select() {
    core::arch::naked_asm!(
        "pushfq",
        "push rax",
        "push rcx",
        "push rdx",
        "push r8",
        "push r9",
        "push r10",
        "push r11",
        "sub rsp, 0x88",
        "movups [rsp + 0x20], xmm0",
        "movups [rsp + 0x30], xmm1",
        "movups [rsp + 0x40], xmm2",
        "movups [rsp + 0x50], xmm3",
        "movups [rsp + 0x60], xmm4",
        "movups [rsp + 0x70], xmm5",
        "call {selecting}",
        "movups xmm0, [rsp + 0x20]",
        "movups xmm1, [rsp + 0x30]",
        "movups xmm2, [rsp + 0x40]",
        "movups xmm3, [rsp + 0x50]",
        "movups xmm4, [rsp + 0x60]",
        "movups xmm5, [rsp + 0x70]",
        "add rsp, 0x88",
        "pop r11",
        "pop r10",
        "pop r9",
        "pop r8",
        "pop rdx",
        "pop rcx",
        "pop rax",
        "popfq",
        "jmp qword ptr [rip + {original}]",
        selecting = sym first_person_selecting,
        original = sym FIRST_PERSON_SELECT,
    )
}

/// Detours the title's camera selector in the image at `base`, if it is a
/// build we have it for: the `first_person` option (the settings file, the
/// menu's row, F7) then switches the title's first-person view. Call
/// before the title runs.
pub fn first_person(blake3_hex: &str, base: usize) {
    let Some(p) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.first_person.as_ref()) else {
        tracing::warn!("hook: none for this build (camera selector): the first-person option does nothing");
        return;
    };
    FIRST_PERSON_STATE.store(base + p.view_state, Ordering::Release);
    FIRST_PERSON_MODE_AT.store(p.view_mode_at, Ordering::Release);
    let f = &p.select;
    // SAFETY: the table is for this exact image (its hash), mapped at `base`, and no title
    // code runs yet; the hook keeps the selector's registers and stack.
    match unsafe {
        vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, first_person_select as *const () as usize, &FIRST_PERSON_SELECT)
    } {
        Ok(()) => tracing::debug!("hook: the camera selector at title+{:#x} (first-person view, F7 or the menu)", f.rva),
        Err(e) => tracing::warn!("hook: the camera selector at title+{:#x} not placed: {e}; the first-person option does nothing", f.rva),
    }
}

/// Mip streaming's decisions as they were, for the diagnostics counts
/// (`vivivi_gpu::texevents::mips`): add entry, eligible, lower caps,
/// records' expiry, handle release, record init, owner band (the swap-in's
/// count is taken by its replacement, `crate::mips`).
#[cfg(feature = "diagnostics")]
static MIP_COUNTS: [AtomicUsize; 7] = [const { AtomicUsize::new(0) }; 7];

/// # Safety
/// Slot `i` of [`MIP_COUNTS`] holds the function as it was, of type `F`.
#[cfg(feature = "diagnostics")]
unsafe fn mip_original<F: Copy>(i: usize) -> F {
    let at = MIP_COUNTS[i].load(Ordering::Acquire);
    // SAFETY: by the contract, a function pointer of type `F`.
    unsafe { std::mem::transmute_copy(&at) }
}

/// In place of `tex_mip_job_add_entry_q(job, texinfo, target, prio)`:
/// four register arguments, nothing read above its return address; `rax`
/// (0 added, 1 the job's pages, 2 its ring) passed back.
#[cfg(feature = "diagnostics")]
extern "system" fn mip_add_entry(job: u64, texinfo: u64, target: u64, prio: u64) -> u64 {
    use vivivi_hle::texevents::mips;
    // SAFETY: the function as it was (`mip_counts`).
    let original: extern "system" fn(u64, u64, u64, u64) -> u64 = unsafe { mip_original(0) };
    let queued = mips::queued(texinfo as usize);
    let outcome = original(job, texinfo, target, prio);
    mips::asked(texinfo as usize, target as u8, queued, outcome as u32);
    outcome
}

/// In place of `tex_mip_request_eligible_q(class, slot, job, target,
/// force)`: the fifth argument is on the stack and is passed on there;
/// the result is al.
#[cfg(feature = "diagnostics")]
extern "system" fn mip_eligible(class: u64, slot: u64, job: u64, target: u64, force: u64) -> u64 {
    // SAFETY: the function as it was (`mip_counts`).
    let original: extern "system" fn(u64, u64, u64, u64, u64) -> u64 = unsafe { mip_original(1) };
    let result = original(class, slot, job, target, force);
    vivivi_hle::texevents::mips::eligible(
        class as u32,
        slot as u16,
        job as usize,
        target as u8,
        force as u8 != 0,
        result as u8 != 0,
    );
    result
}

/// In place of `tex_stream_budget_lower_caps(&saved, shortfall, lo, hi)`.
#[cfg(feature = "diagnostics")]
extern "system" fn mip_lower_caps(saved: u64, shortfall: u64, lo: u64, hi: u64) -> u64 {
    // SAFETY: the function as it was (`mip_counts`).
    let original: extern "system" fn(u64, u64, u64, u64) -> u64 = unsafe { mip_original(2) };
    let read = || {
        if saved == 0 {
            return 0;
        }
        // SAFETY: the title's i64 the function adds to, alive through its call.
        unsafe { (saved as *const i64).read_unaligned() }
    };
    let before = read();
    let result = original(saved, shortfall, lo, hi);
    vivivi_hle::texevents::mips::lowered(shortfall as i64, read().wrapping_sub(before));
    result
}

/// In place of `tex_stream_records_expire_q(map)`: the thread marked while
/// it runs.
#[cfg(feature = "diagnostics")]
extern "system" fn mip_expire(map: u64) -> u64 {
    // SAFETY: the function as it was (`mip_counts`).
    let original: extern "system" fn(u64) -> u64 = unsafe { mip_original(3) };
    vivivi_hle::texevents::mips::expiring(true);
    let result = original(map);
    vivivi_hle::texevents::mips::expiring(false);
    result
}

/// In place of `tex_stream_handle_release(&handle)`: a live handle counted
/// before the call (which clears it).
#[cfg(feature = "diagnostics")]
extern "system" fn mip_release(handle: u64) -> u64 {
    // SAFETY: the function as it was (`mip_counts`).
    let original: extern "system" fn(u64) -> u64 = unsafe { mip_original(4) };
    // SAFETY: the title's handle dword, alive through its own call.
    if handle != 0 && unsafe { (handle as *const u32).read_unaligned() } & 0x1FFF_FFFF != 0 {
        vivivi_hle::texevents::mips::released();
    }
    original(handle)
}

/// In place of `tex_stream_record_init_q`: seven arguments, the last three
/// on the stack (the sixth a float, passed on by its bits).
#[cfg(feature = "diagnostics")]
extern "system" fn mip_record_init(a: u64, b: u64, c: u64, d: u64, e: u64, f: u64, g: u64) -> u64 {
    // SAFETY: the function as it was (`mip_counts`).
    let original: extern "system" fn(u64, u64, u64, u64, u64, u64, u64) -> u64 = unsafe { mip_original(5) };
    vivivi_hle::texevents::mips::record_made();
    original(a, b, c, d, e, f, g)
}

/// In place of `tex_stream_owner_set_band(owner, band)`: the owner's band
/// (+13 bits 4-6) read before the call.
#[cfg(feature = "diagnostics")]
extern "system" fn mip_set_band(owner: u64, band: u64) -> u64 {
    // SAFETY: the function as it was (`mip_counts`).
    let original: extern "system" fn(u64, u64) -> u64 = unsafe { mip_original(6) };
    // SAFETY: the title's owner, alive through its own call.
    let old = if owner != 0 { (unsafe { (owner as *const u8).add(13).read() } >> 4) & 7 } else { 4 };
    vivivi_hle::texevents::mips::band_set(old, band as u8);
    original(owner, band)
}

/// Diagnostics builds: detours mip streaming's decisions and the stream
/// records' life in the image at `base`, if it is a build we have them
/// for, for the counts that follow each mip slot and the stream memory's
/// state (`vivivi_gpu::texevents::mips`). Call before the title runs.
#[cfg(feature = "diagnostics")]
pub fn mip_counts(blake3_hex: &str, base: usize) {
    let Some(m) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.mip_counts) else {
        tracing::debug!("hook: none for this build (mip counts): mip slots are not followed");
        return;
    };
    vivivi_hle::texevents::mips::hooked(vivivi_hle::texevents::mips::Globals {
        slots: base + m.slots,
        classes: base + m.classes,
        limits: base + m.limits,
        starved: base + m.starved,
        pressure: base + m.pressure,
        reserve: base + m.reserve,
        used: base + m.used,
        budget: base + m.budget,
        step: base + m.step,
        view: base + m.view,
        scales: base + m.scales,
        mip_bias: base + m.mip_bias,
        motion: base + m.motion,
    });
    let detours: [(&str, &vivivi_game::hooks::Function, usize); 7] = [
        ("tex_mip_job_add_entry_q", &m.add_entry, mip_add_entry as *const () as usize),
        ("tex_mip_request_eligible_q", &m.eligible, mip_eligible as *const () as usize),
        ("tex_stream_budget_lower_caps", &m.lower_caps, mip_lower_caps as *const () as usize),
        ("tex_stream_records_expire_q", &m.expire, mip_expire as *const () as usize),
        ("tex_stream_handle_release", &m.release, mip_release as *const () as usize),
        ("tex_stream_record_init_q", &m.record_init, mip_record_init as *const () as usize),
        ("tex_stream_owner_set_band", &m.set_band, mip_set_band as *const () as usize),
    ];
    for (i, (name, f, hook)) in detours.into_iter().enumerate() {
        // SAFETY: the table is for this exact image (its hash), mapped at
        // `base`, and no title code runs yet.
        match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, &MIP_COUNTS[i]) } {
            Ok(()) => tracing::debug!("hook: {name} at title+{:#x} (mip counts)", f.rva),
            Err(e) => tracing::debug!("hook: {name} at title+{:#x} not placed: {e} (mip counts)", f.rva),
        }
    }
}

/// `tex_bink_writeback_frame_planes` as it was, and where its player's
/// fields are (`vivivi_game::hooks::VideoPlanes`).
static WRITEBACK: AtomicUsize = AtomicUsize::new(0);
static VIDEO_FIELDS: [AtomicUsize; 9] = [const { AtomicUsize::new(0) }; 9];

/// In place of `tex_bink_writeback_frame_planes(player)`: the function
/// itself (it only writes cache lines back), then, as it decides, the
/// present planes of the set just decoded are told to the texture events
/// (`vivivi_gpu::texevents::video_written`) with their window-A pointers,
/// or why it did nothing. Wrapped: one argument in rcx, nothing read above
/// its return address; the other argument registers are passed on as they
/// come and `rax` is passed back.
extern "system" fn planes_written_back(player: u64, _b: u64, _c: u64, _d: u64) -> u64 {
    use vivivi_hle::texevents::VideoSkip;
    // Skip `tex_bink_writeback_frame_planes`'s Xbox `clwb` cache-writeback loops
    // (coherent on PC x86; void function, we upload planes via `video_written` below).
    let result = 0u64;
    let field = |i: usize| VIDEO_FIELDS[i].load(Ordering::Relaxed);
    let [no_textures_at, state_at, playing, set_at, sets_at, set_stride, plane_stride, sets, planes] =
        std::array::from_fn(field);
    let p = player as *const u8;
    if p.is_null() {
        return result;
    }
    // SAFETY: the player the title passed, alive through its own call; the
    // offsets are the build's (`VideoPlanes`).
    let (no_textures, state) = unsafe { (p.add(no_textures_at).read(), p.add(state_at).read()) };
    if no_textures != 0 {
        vivivi_hle::texevents::video_skipped(VideoSkip::NoTextures);
        return result;
    }
    if usize::from(state) != playing {
        vivivi_hle::texevents::video_skipped(VideoSkip::NotPlaying);
        return result;
    }
    // SAFETY: as above.
    let set = unsafe { p.add(set_at).cast::<u32>().read_unaligned() };
    if set as usize >= sets {
        vivivi_hle::texevents::video_skipped(VideoSkip::SetIndex);
        return result;
    }
    let mut present = Vec::with_capacity(planes);
    for plane in 0..planes {
        // SAFETY: as above: the set's planes, 16 bytes each.
        let (buffer, allocate) = unsafe {
            let at = p.add(sets_at + set_stride * set as usize + plane_stride * plane);
            (at.cast::<u64>().read_unaligned(), at.add(8).cast::<u32>().read_unaligned())
        };
        if allocate != 0 && buffer != 0 {
            present.push((plane as u32, buffer as usize));
        }
    }
    vivivi_hle::texevents::video_written(pager_windows(), player as usize, set, &present);
    result
}

/// Detours the video player's write-back of a decoded frame's planes in
/// the image at `base`, if it is a build we have it for and the pager's
/// windows are known (`streamed_final` placed its detours: the plane
/// pointers are window-A addresses): each plane of the set just decoded
/// goes up whole into the host textures at its window-B address
/// (`vivivi_gpu::texevents`). Call after `streamed_final`, before the
/// title runs.
pub fn video_planes(blake3_hex: &str, base: usize) {
    let Some(v) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.video_planes) else {
        tracing::warn!("hook: none for this build (video planes): video planes get no statement of their write-back (texture events)");
        return;
    };
    if WINDOW_GLOBALS[0].load(Ordering::Relaxed) == 0 {
        tracing::warn!(
            "hook: tex_bink_writeback_frame_planes not placed: the pager's windows are not known; video \
             planes get no statement of their write-back (texture events)"
        );
        return;
    }
    let fields = [
        v.no_textures_at,
        v.state_at,
        usize::from(v.playing),
        v.set_at,
        v.sets_at,
        v.set_stride,
        v.plane_stride,
        v.sets as usize,
        v.planes as usize,
    ];
    for (slot, value) in VIDEO_FIELDS.iter().zip(fields) {
        slot.store(value, Ordering::Relaxed);
    }
    let f = &v.writeback;
    // SAFETY: the table is for this exact image (its hash), mapped at
    // `base`, and no title code runs yet.
    match unsafe {
        vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, planes_written_back as *const () as usize, &WRITEBACK)
    } {
        Ok(()) => tracing::debug!("hook: tex_bink_writeback_frame_planes at title+{:#x} (texture events)", f.rva),
        Err(e) => tracing::warn!(
            "hook: tex_bink_writeback_frame_planes at title+{:#x} not placed: {e}; video planes get no \
             statement of their write-back (texture events)",
            f.rva
        ),
    }
}

/// TEMPORARY (phone audio): `aud_speech_line_play_q` and the two speech
/// prepares as they were.
#[cfg(feature = "diagnostics")]
static LINE_PLAY: AtomicUsize = AtomicUsize::new(0);
#[cfg(feature = "diagnostics")]
static PREPARE_SOUND: AtomicUsize = AtomicUsize::new(0);
#[cfg(feature = "diagnostics")]
static PREPARE_WITH_DSP: AtomicUsize = AtomicUsize::new(0);

/// A title string of at most 96 bytes, or `-` for a null pointer.
#[cfg(feature = "diagnostics")]
fn title_str(at: usize) -> String {
    if at == 0 {
        return "-".into();
    }
    // SAFETY: a string the title reads in the same function.
    let bytes = (0..96).map(|i| unsafe { ((at + i) as *const u8).read() }).take_while(|&b| b != 0);
    String::from_utf8_lossy(&bytes.collect::<Vec<_>>()).into_owned()
}

/// In place of `aud_speech_line_play_q(line, params)`: the function, and a
/// line naming the line, its volume type and route, the player index the
/// route set, the result and the speech sound and owner it made, which the
/// prepare lines name.
#[cfg(feature = "diagnostics")]
extern "system" fn speech_line_play(line: usize, params: usize) -> u64 {
    // SAFETY: the function as it was.
    let original: extern "system" fn(usize, usize) -> u64 = unsafe { std::mem::transmute(LINE_PLAY.load(Ordering::Acquire)) };
    // SAFETY: the title's line and its sound parameters, which the function reads.
    let ((context, other, kind), route, player) = unsafe {
        let desc = ((line + 48) as *const usize).read();
        let names = if desc == 0 {
            ("-".to_string(), "-".to_string(), u32::MAX)
        } else {
            (
                title_str((desc as *const usize).read()),
                title_str(((desc + 8) as *const usize).read()),
                ((desc + 16) as *const u32).read(),
            )
        };
        (names, ((params + 96) as *const u32).read(), ((params + 404) as *const u8).read())
    };
    let result = original(line, params);
    // SAFETY: as above; the sound the function stored, live unless its state is 6.
    let (sound, owner) = unsafe {
        let sound = ((line + 24) as *const usize).read();
        let live = sound != 0 && ((sound + 532) as *const u32).read() != 6;
        (sound, if live { ((sound + 456) as *const usize).read() } else { 0 })
    };
    tracing::debug!(
        %context,
        %other,
        volume_type = kind,
        route = format_args!("{route:#010x}"),
        player,
        played = result as u8,
        sound = format_args!("{sound:#x}"),
        owner = format_args!("{owner:#x}"),
        "speech line"
    );
    result
}

/// The last result each speech owner's prepare gave, by function.
#[cfg(feature = "diagnostics")]
fn speech_prepared(which: &'static str, owner: usize, slot: usize, result: u32) {
    static LAST: std::sync::Mutex<Option<std::collections::HashMap<(&'static str, usize), u32>>> = std::sync::Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let before = last.get_or_insert_with(Default::default).insert((which, owner), result);
    if before != Some(result) {
        tracing::debug!(
            owner = format_args!("{owner:#x}"),
            slot = format_args!("{slot:#x}"),
            before = ?before,
            result,
            "speech {which}: result changed (0 ready, 1 pending, 2 failed)"
        );
    }
}

#[cfg(feature = "diagnostics")]
extern "system" fn speech_prepare_sound(owner: usize, slot: usize, a3: usize) -> u64 {
    // SAFETY: the function as it was.
    let original: extern "system" fn(usize, usize, usize) -> u64 = unsafe { std::mem::transmute(PREPARE_SOUND.load(Ordering::Acquire)) };
    let result = original(owner, slot, a3);
    speech_prepared("prepare", owner, slot, result as u32);
    result
}

#[cfg(feature = "diagnostics")]
extern "system" fn speech_prepare_with_dsp(owner: usize, slot: usize, a3: usize) -> u64 {
    // SAFETY: the function as it was.
    let original: extern "system" fn(usize, usize, usize) -> u64 = unsafe { std::mem::transmute(PREPARE_WITH_DSP.load(Ordering::Acquire)) };
    let result = original(owner, slot, a3);
    speech_prepared("prepare with DSP presets", owner, slot, result as u32);
    result
}

/// TEMPORARY (phone audio): detours the title's speech line play and its
/// speech prepares, in a diagnostics build, to log what each line does.
/// Call before the title runs.
#[cfg(feature = "diagnostics")]
pub fn speech(blake3_hex: &str, base: usize) {
    let Some(s) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.speech) else {
        tracing::warn!("hook: none for this build (speech): no speech lines are logged");
        return;
    };
    let hooks: [(&str, vivivi_game::hooks::Function, usize, &AtomicUsize); 3] = [
        ("aud_speech_line_play_q", s.line_play, speech_line_play as *const () as usize, &LINE_PLAY),
        ("aud_speech_prepare_sound_q", s.prepare_sound, speech_prepare_sound as *const () as usize, &PREPARE_SOUND),
        ("aud_speech_prepare_with_dsp_q", s.prepare_with_dsp, speech_prepare_with_dsp as *const () as usize, &PREPARE_WITH_DSP),
    ];
    for (name, f, hook, original) in hooks {
        // SAFETY: the table is for this exact image (its hash), mapped at
        // `base`, and no title code runs yet.
        match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, original) } {
            Ok(()) => tracing::debug!("hook: {name} at title+{:#x} (speech lines)", f.rva),
            Err(e) => tracing::warn!("hook: {name} at title+{:#x} not placed: {e} (speech lines)", f.rva),
        }
    }
}
