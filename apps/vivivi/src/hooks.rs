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
    if crate::title_opt::opt_fence_wait_active() {
        tracing::debug!(
            "hook: rdev_fence_wait_q (0x4fb0a90) skipped (superseded by VIVIVI_OPT_FENCE_WAIT on 0x4fb0ad0)"
        );
        return;
    }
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
        crate::poolfix::on_gpu_slabs_init(|| original(a, b, c, d))
    }

    pub fn install(blake3_hex: &str, base: usize) {
        let env = std::env::var("VIVIVI_CMDBUF_CHUNKS").ok();
        let target = parse_target(env.as_deref()).unwrap_or(0);
        if target == 0 && !crate::poolfix::active() {
            return;
        }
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
                "hook: cmdbuf_pool_init at title+{:#x} active (VIVIVI_CMDBUF_CHUNKS={target}, poolfix={})",
                f.rva,
                crate::poolfix::active()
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
    use std::cell::UnsafeCell;
    use std::sync::atomic::AtomicUsize;

    /// `9.999999974752427e-07f32` (`0x3586_37bd`), threshold in mode 1.
    pub(super) const VBAP_EPS: f32 = f32::from_bits(0x3586_37bd);
    /// `FLT_MIN` (`0x0080_0000`), minimum squared norm for normalization.
    const MIN_NORM_SQ: f32 = f32::MIN_POSITIVE;
    const MAX_CACHE_ENTRIES: usize = 32;

    static ORIG_FIND_TRI: AtomicUsize = AtomicUsize::new(0);
    static ORIG_ACCUM: AtomicUsize = AtomicUsize::new(0);

    #[repr(C)]
    pub(super) struct VbapMesh {
        pub _pad0: u32,
        pub count: i32,
        pub matrices: *const [[f32; 4]; 3],
    }

    /// 32-byte-aligned packed SoA chunk holding 8 triangles × 9 matrix floats:
    /// `[r0x, r0y, r0z, r1x, r1y, r1z, r2x, r2y, r2z]`.
    #[repr(C, align(32))]
    struct VbapChunk([[f32; 8]; 9]);

    struct SoaEntry {
        ptr: usize,
        count: i32,
        first_bits: [u64; 6],
        last_bits: [u64; 6],
        chunks: Vec<VbapChunk>,
        age: u64,
    }

    impl SoaEntry {
        const fn empty() -> Self {
            Self {
                ptr: 0,
                count: 0,
                first_bits: [0; 6],
                last_bits: [0; 6],
                chunks: Vec::new(),
                age: 0,
            }
        }
    }

    struct SoaCache {
        /// Inlined MRU slot-0 avoids a `Vec<SoaEntry>` pointer chase on cache hits.
        mru0: SoaEntry,
        rest: Vec<SoaEntry>,
        clock: u64,
    }

    impl SoaCache {
        const fn new() -> Self {
            Self { mru0: SoaEntry::empty(), rest: Vec::new(), clock: 0 }
        }

        #[cfg(target_arch = "x86_64")]
        #[target_feature(enable = "avx2")]
        #[inline]
        unsafe fn mats_equal_avx2(
            first_p: *const [[f32; 4]; 3],
            last_p: *const [[f32; 4]; 3],
            cached_first: &[u64; 6],
            cached_last: &[u64; 6],
        ) -> bool {
            use std::arch::x86_64::*;
            // Each matrix is 48 bytes; overlapping 32-byte loads at byte offsets 0 and 16
            // cover all 48 bytes with pure YMM ops (`vmovdqu`/`vpxor`/`vpor`/`vptest`).
            unsafe {
                let fp = first_p.cast::<u8>();
                let lp = last_p.cast::<u8>();
                let cfp = cached_first.as_ptr().cast::<u8>();
                let clp = cached_last.as_ptr().cast::<u8>();
                let d0 = _mm256_xor_si256(
                    _mm256_loadu_si256(fp.cast()),
                    _mm256_loadu_si256(cfp.cast()),
                );
                let d1 = _mm256_xor_si256(
                    _mm256_loadu_si256(fp.add(16).cast()),
                    _mm256_loadu_si256(cfp.add(16).cast()),
                );
                let d2 = _mm256_xor_si256(
                    _mm256_loadu_si256(lp.cast()),
                    _mm256_loadu_si256(clp.cast()),
                );
                let d3 = _mm256_xor_si256(
                    _mm256_loadu_si256(lp.add(16).cast()),
                    _mm256_loadu_si256(clp.add(16).cast()),
                );
                let any = _mm256_or_si256(_mm256_or_si256(d0, d1), _mm256_or_si256(d2, d3));
                _mm256_testz_si256(any, any) != 0
            }
        }

        #[inline]
        unsafe fn get_or_build(&mut self, matrices: *const [[f32; 4]; 3], count: i32) -> &SoaEntry {
            let ptr = matrices as usize;
            let count_usize = count as usize;
            // SAFETY: caller ensures `count > 0` and `matrices[0..count]` is valid.
            let last_p = unsafe { matrices.add(count_usize - 1) };

            // Inlined MRU slot-0 fast path (no `Vec` deref, no clock bump, no rebuild).
            if self.mru0.ptr == ptr && self.mru0.count == count {
                #[cfg(target_arch = "x86_64")]
                let eq = unsafe {
                    Self::mats_equal_avx2(matrices, last_p, &self.mru0.first_bits, &self.mru0.last_bits)
                };
                #[cfg(not(target_arch = "x86_64"))]
                let eq = unsafe {
                    mat_bits_u64(matrices) == self.mru0.first_bits
                        && mat_bits_u64(last_p) == self.mru0.last_bits
                };
                if eq {
                    return &self.mru0;
                }
            }

            let first_bits = unsafe { mat_bits_u64(matrices) };
            let last_bits = unsafe { mat_bits_u64(last_p) };
            self.clock = self.clock.wrapping_add(1);
            let now = self.clock;

            if let Some(pos) = self.rest.iter().position(|e| {
                e.ptr == ptr && e.count == count && e.first_bits == first_bits && e.last_bits == last_bits
            }) {
                self.rest[pos].age = now;
                if pos != 0 {
                    self.rest[..=pos].rotate_right(1);
                }
                std::mem::swap(&mut self.mru0, &mut self.rest[0]);
                return &self.mru0;
            }

            let num_chunks = count_usize.div_ceil(8);
            let target: &mut SoaEntry = if self.mru0.ptr == 0 || self.mru0.ptr == ptr {
                &mut self.mru0
            } else if let Some(pos) = self.rest.iter().position(|e| e.ptr == ptr) {
                if pos != 0 {
                    self.rest[..=pos].rotate_right(1);
                }
                std::mem::swap(&mut self.mru0, &mut self.rest[0]);
                &mut self.mru0
            } else if self.rest.len() + 1 < MAX_CACHE_ENTRIES {
                let old = std::mem::replace(&mut self.mru0, SoaEntry::empty());
                self.rest.insert(0, old);
                &mut self.mru0
            } else {
                let pos = self
                    .rest
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, e)| e.age)
                    .map(|(i, _)| i)
                    .unwrap_or(0);
                if pos != 0 {
                    self.rest[..=pos].rotate_right(1);
                }
                std::mem::swap(&mut self.mru0, &mut self.rest[0]);
                &mut self.mru0
            };

            target.ptr = ptr;
            target.count = count;
            target.first_bits = first_bits;
            target.last_bits = last_bits;
            target.age = now;

            target.chunks.clear();
            target.chunks.resize_with(num_chunks, || VbapChunk([[0.0; 8]; 9]));

            for ci in 0..num_chunks {
                let base = ci * 8;
                let end = (base + 8).min(count_usize);
                let dst = &mut target.chunks[ci].0;
                for lane in 0..(end - base) {
                    // SAFETY: `base + lane < count` within valid `matrices`.
                    let m = unsafe { *matrices.add(base + lane) };
                    dst[0][lane] = m[0][0];
                    dst[1][lane] = m[0][1];
                    dst[2][lane] = m[0][2];
                    dst[3][lane] = m[1][0];
                    dst[4][lane] = m[1][1];
                    dst[5][lane] = m[1][2];
                    dst[6][lane] = m[2][0];
                    dst[7][lane] = m[2][1];
                    dst[8][lane] = m[2][2];
                }
            }

            &self.mru0
        }
    }

    // Non-reentrant leaf cache; `UnsafeCell` avoids `RefCell` borrow flag overhead.
    thread_local! {
        static SOA_CACHE: UnsafeCell<SoaCache> = const { UnsafeCell::new(SoaCache::new()) };
    }

    #[inline(always)]
    unsafe fn mat_bits_u64(m: *const [[f32; 4]; 3]) -> [u64; 6] {
        // SAFETY: `m` points to a valid 48-byte `[[f32; 4]; 3]`; `read_unaligned` is safe at any alignment.
        unsafe {
            let p = m.cast::<u64>();
            [
                p.read_unaligned(),
                p.add(1).read_unaligned(),
                p.add(2).read_unaligned(),
                p.add(3).read_unaligned(),
                p.add(4).read_unaligned(),
                p.add(5).read_unaligned(),
            ]
        }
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

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    #[inline]
    unsafe fn eval_chunk_mode0(
        chunk: &VbapChunk,
        base: usize,
        count: usize,
        dx: std::arch::x86_64::__m256,
        dy: std::arch::x86_64::__m256,
        dz: std::arch::x86_64::__m256,
        best_min: &mut f32,
        best_neg: &mut f32,
        best_idx: &mut i32,
        best_min_v: &mut std::arch::x86_64::__m256,
        out_w: &mut [f32; 4],
    ) {
        use std::arch::x86_64::*;
        // SAFETY: `VbapChunk` is 32-byte aligned.
        let p = &chunk.0;
        let (wx, wy, wz) = unsafe {
            let wx = _mm256_fmadd_ps(
                dz,
                _mm256_load_ps(p[2].as_ptr()),
                _mm256_fmadd_ps(
                    dy,
                    _mm256_load_ps(p[1].as_ptr()),
                    _mm256_mul_ps(dx, _mm256_load_ps(p[0].as_ptr())),
                ),
            );
            let wy = _mm256_fmadd_ps(
                dz,
                _mm256_load_ps(p[5].as_ptr()),
                _mm256_fmadd_ps(
                    dy,
                    _mm256_load_ps(p[4].as_ptr()),
                    _mm256_mul_ps(dx, _mm256_load_ps(p[3].as_ptr())),
                ),
            );
            let wz = _mm256_fmadd_ps(
                dz,
                _mm256_load_ps(p[8].as_ptr()),
                _mm256_fmadd_ps(
                    dy,
                    _mm256_load_ps(p[7].as_ptr()),
                    _mm256_mul_ps(dx, _mm256_load_ps(p[6].as_ptr())),
                ),
            );
            (wx, wy, wz)
        };
        let min_w = _mm256_min_ps(_mm256_min_ps(wx, wy), wz);
        let mut mask = _mm256_movemask_ps(_mm256_cmp_ps(*best_min_v, min_w, _CMP_LT_OQ)) as u32;
        if mask != 0 {
            let mut wx_arr = [0.0f32; 8];
            let mut wy_arr = [0.0f32; 8];
            let mut wz_arr = [0.0f32; 8];
            // SAFETY: local stack arrays.
            unsafe {
                _mm256_storeu_ps(wx_arr.as_mut_ptr(), wx);
                _mm256_storeu_ps(wy_arr.as_mut_ptr(), wy);
                _mm256_storeu_ps(wz_arr.as_mut_ptr(), wz);
            }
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
                if min_s > *best_min {
                    let neg = ((w0 < 0.0) as u32 + (w1 < 0.0) as u32 + (w2 < 0.0) as u32) as f32;
                    if neg <= *best_neg {
                        *best_idx = (i as i32) * 3;
                        *out_w = [w0, w1, w2, 0.0];
                        *best_min = min_s;
                        *best_neg = neg;
                        *best_min_v = _mm256_set1_ps(*best_min);
                    }
                }
            }
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    #[inline]
    unsafe fn eval_chunk_mode1(
        chunk: &VbapChunk,
        base: usize,
        count: usize,
        dx: std::arch::x86_64::__m256,
        dy: std::arch::x86_64::__m256,
        dz: std::arch::x86_64::__m256,
        zero_v: std::arch::x86_64::__m256,
        out_w: &mut [f32; 4],
    ) -> i32 {
        use std::arch::x86_64::*;
        let p = &chunk.0;
        // SAFETY: `VbapChunk` is 32-byte aligned.
        let (wx, wy, wz) = unsafe {
            let wx = _mm256_fmadd_ps(
                dz,
                _mm256_load_ps(p[2].as_ptr()),
                _mm256_fmadd_ps(
                    dy,
                    _mm256_load_ps(p[1].as_ptr()),
                    _mm256_mul_ps(dx, _mm256_load_ps(p[0].as_ptr())),
                ),
            );
            let wy = _mm256_fmadd_ps(
                dz,
                _mm256_load_ps(p[5].as_ptr()),
                _mm256_fmadd_ps(
                    dy,
                    _mm256_load_ps(p[4].as_ptr()),
                    _mm256_mul_ps(dx, _mm256_load_ps(p[3].as_ptr())),
                ),
            );
            let wz = _mm256_fmadd_ps(
                dz,
                _mm256_load_ps(p[8].as_ptr()),
                _mm256_fmadd_ps(
                    dy,
                    _mm256_load_ps(p[7].as_ptr()),
                    _mm256_mul_ps(dx, _mm256_load_ps(p[6].as_ptr())),
                ),
            );
            (wx, wy, wz)
        };
        let min_w = _mm256_min_ps(_mm256_min_ps(wx, wy), wz);
        let mut mask = _mm256_movemask_ps(_mm256_cmp_ps(zero_v, min_w, _CMP_LT_OQ)) as u8;
        if base + 8 > count {
            let valid = count - base;
            mask &= ((1u16 << valid) - 1) as u8;
        }
        if mask != 0 {
            let mut wx_arr = [0.0f32; 8];
            let mut wy_arr = [0.0f32; 8];
            let mut wz_arr = [0.0f32; 8];
            // SAFETY: local stack arrays.
            unsafe {
                _mm256_storeu_ps(wx_arr.as_mut_ptr(), wx);
                _mm256_storeu_ps(wy_arr.as_mut_ptr(), wy);
                _mm256_storeu_ps(wz_arr.as_mut_ptr(), wz);
            }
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
                            return ((base + lane) as i32) * 3;
                        }
                    }
                }
            }
        }
        -1
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    #[inline]
    unsafe fn eval_chunk_weights(
        chunk: &VbapChunk,
        dx: std::arch::x86_64::__m256,
        dy: std::arch::x86_64::__m256,
        dz: std::arch::x86_64::__m256,
    ) -> (
        std::arch::x86_64::__m256,
        std::arch::x86_64::__m256,
        std::arch::x86_64::__m256,
        std::arch::x86_64::__m256,
    ) {
        use std::arch::x86_64::*;
        let p = &chunk.0;
        // SAFETY: `VbapChunk` is 32-byte aligned.
        let (wx, wy, wz) = unsafe {
            let wx = _mm256_fmadd_ps(
                dz,
                _mm256_load_ps(p[2].as_ptr()),
                _mm256_fmadd_ps(
                    dy,
                    _mm256_load_ps(p[1].as_ptr()),
                    _mm256_mul_ps(dx, _mm256_load_ps(p[0].as_ptr())),
                ),
            );
            let wy = _mm256_fmadd_ps(
                dz,
                _mm256_load_ps(p[5].as_ptr()),
                _mm256_fmadd_ps(
                    dy,
                    _mm256_load_ps(p[4].as_ptr()),
                    _mm256_mul_ps(dx, _mm256_load_ps(p[3].as_ptr())),
                ),
            );
            let wz = _mm256_fmadd_ps(
                dz,
                _mm256_load_ps(p[8].as_ptr()),
                _mm256_fmadd_ps(
                    dy,
                    _mm256_load_ps(p[7].as_ptr()),
                    _mm256_mul_ps(dx, _mm256_load_ps(p[6].as_ptr())),
                ),
            );
            (wx, wy, wz)
        };
        let min_w = _mm256_min_ps(_mm256_min_ps(wx, wy), wz);
        (wx, wy, wz, min_w)
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    #[inline]
    unsafe fn mode1_check_mask(
        mut mask: u8,
        base: usize,
        wx: std::arch::x86_64::__m256,
        wy: std::arch::x86_64::__m256,
        wz: std::arch::x86_64::__m256,
        out_w: &mut [f32; 4],
    ) -> i32 {
        use std::arch::x86_64::*;
        let mut wx_arr = [0.0f32; 8];
        let mut wy_arr = [0.0f32; 8];
        let mut wz_arr = [0.0f32; 8];
        // SAFETY: local stack arrays.
        unsafe {
            _mm256_storeu_ps(wx_arr.as_mut_ptr(), wx);
            _mm256_storeu_ps(wy_arr.as_mut_ptr(), wy);
            _mm256_storeu_ps(wz_arr.as_mut_ptr(), wz);
        }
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
                        return ((base + lane) as i32) * 3;
                    }
                }
            }
        }
        -1
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe fn vbap_find_tri_avx2(
        mode: i32,
        dir: &[f32; 4],
        soa: &SoaEntry,
        out_w: &mut [f32; 4],
    ) -> i32 {
        use std::arch::x86_64::*;

        let count = soa.count as usize;
        let chunks = soa.chunks.as_slice();
        let n_chunks = chunks.len();
        let dx = _mm256_set1_ps(dir[0]);
        let dy = _mm256_set1_ps(dir[1]);
        let dz = _mm256_set1_ps(dir[2]);

        if (mode & !2) == 0 {
            // 100% branchless 2×-interleaved Mode 0 fast path.
            // Padded unused lanes in the last chunk are masked to -inf so they can never win
            // or falsely satisfy `global_max >= 0.0`.
            let neg_max = _mm256_set1_ps(-f32::MAX);
            let neg_inf = _mm256_set1_ps(f32::NEG_INFINITY);
            let zero_v = _mm256_setzero_ps();
            let lane_offs = _mm256_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7);
            let count_v = _mm256_set1_epi32(count as i32);
            let neg_one_i = _mm256_set1_epi32(-1);

            let mut bmin0 = neg_max;
            let mut bwx0 = zero_v;
            let mut bwy0 = zero_v;
            let mut bwz0 = zero_v;
            let mut bidx0 = neg_one_i;

            let mut bmin1 = neg_max;
            let mut bwx1 = zero_v;
            let mut bwy1 = zero_v;
            let mut bwz1 = zero_v;
            let mut bidx1 = neg_one_i;

            let mut ci = 0usize;
            while ci + 1 < n_chunks {
                let base0 = (ci * 8) as i32;
                let base1 = base0 + 8;
                let (wx0, wy0, wz0, mw0) = unsafe { eval_chunk_weights(&chunks[ci], dx, dy, dz) };
                let (wx1, wy1, wz1, mut mw1) = unsafe { eval_chunk_weights(&chunks[ci + 1], dx, dy, dz) };
                let idx0 = _mm256_add_epi32(_mm256_set1_epi32(base0), lane_offs);
                let idx1 = _mm256_add_epi32(_mm256_set1_epi32(base1), lane_offs);
                if base1 + 8 > count as i32 {
                    let valid1 = _mm256_castsi256_ps(_mm256_cmpgt_epi32(count_v, idx1));
                    mw1 = _mm256_blendv_ps(neg_inf, mw1, valid1);
                }
                // Strict `>` in ascending chunk order preserves lowest index on ties.
                let gt0 = _mm256_cmp_ps::<_CMP_GT_OQ>(mw0, bmin0);
                let gt1 = _mm256_cmp_ps::<_CMP_GT_OQ>(mw1, bmin1);
                bmin0 = _mm256_blendv_ps(bmin0, mw0, gt0);
                bwx0 = _mm256_blendv_ps(bwx0, wx0, gt0);
                bwy0 = _mm256_blendv_ps(bwy0, wy0, gt0);
                bwz0 = _mm256_blendv_ps(bwz0, wz0, gt0);
                bidx0 = _mm256_castps_si256(_mm256_blendv_ps(
                    _mm256_castsi256_ps(bidx0),
                    _mm256_castsi256_ps(idx0),
                    gt0,
                ));
                bmin1 = _mm256_blendv_ps(bmin1, mw1, gt1);
                bwx1 = _mm256_blendv_ps(bwx1, wx1, gt1);
                bwy1 = _mm256_blendv_ps(bwy1, wy1, gt1);
                bwz1 = _mm256_blendv_ps(bwz1, wz1, gt1);
                bidx1 = _mm256_castps_si256(_mm256_blendv_ps(
                    _mm256_castsi256_ps(bidx1),
                    _mm256_castsi256_ps(idx1),
                    gt1,
                ));
                ci += 2;
            }
            if ci < n_chunks {
                let base0 = (ci * 8) as i32;
                let (wx0, wy0, wz0, mut mw0) = unsafe { eval_chunk_weights(&chunks[ci], dx, dy, dz) };
                let idx0 = _mm256_add_epi32(_mm256_set1_epi32(base0), lane_offs);
                if base0 + 8 > count as i32 {
                    let valid0 = _mm256_castsi256_ps(_mm256_cmpgt_epi32(count_v, idx0));
                    mw0 = _mm256_blendv_ps(neg_inf, mw0, valid0);
                }
                let gt0 = _mm256_cmp_ps::<_CMP_GT_OQ>(mw0, bmin0);
                bmin0 = _mm256_blendv_ps(bmin0, mw0, gt0);
                bwx0 = _mm256_blendv_ps(bwx0, wx0, gt0);
                bwy0 = _mm256_blendv_ps(bwy0, wy0, gt0);
                bwz0 = _mm256_blendv_ps(bwz0, wz0, gt0);
                bidx0 = _mm256_castps_si256(_mm256_blendv_ps(
                    _mm256_castsi256_ps(bidx0),
                    _mm256_castsi256_ps(idx0),
                    gt0,
                ));
            }

            // Merge even & odd accumulators with lowest-index tie-breaking.
            let gt = _mm256_cmp_ps::<_CMP_GT_OQ>(bmin1, bmin0);
            let eq = _mm256_cmp_ps::<_CMP_EQ_OQ>(bmin1, bmin0);
            let lt_idx = _mm256_castsi256_ps(_mm256_cmpgt_epi32(bidx0, bidx1));
            let take1 = _mm256_or_ps(gt, _mm256_and_ps(eq, lt_idx));
            let bmin = _mm256_blendv_ps(bmin0, bmin1, take1);
            let bwx = _mm256_blendv_ps(bwx0, bwx1, take1);
            let bwy = _mm256_blendv_ps(bwy0, bwy1, take1);
            let bwz = _mm256_blendv_ps(bwz0, bwz1, take1);
            let bidx = _mm256_castps_si256(_mm256_blendv_ps(
                _mm256_castsi256_ps(bidx0),
                _mm256_castsi256_ps(bidx1),
                take1,
            ));

            // Single 8-lane horizontal max with lowest-index tie-breaking.
            let mut min_arr = [0.0f32; 8];
            let mut idx_arr = [0i32; 8];
            let mut wx_arr = [0.0f32; 8];
            let mut wy_arr = [0.0f32; 8];
            let mut wz_arr = [0.0f32; 8];
            unsafe {
                _mm256_storeu_ps(min_arr.as_mut_ptr(), bmin);
                _mm256_storeu_si256(idx_arr.as_mut_ptr().cast(), bidx);
                _mm256_storeu_ps(wx_arr.as_mut_ptr(), bwx);
                _mm256_storeu_ps(wy_arr.as_mut_ptr(), bwy);
                _mm256_storeu_ps(wz_arr.as_mut_ptr(), bwz);
            }
            let mut gmax = -f32::MAX;
            let mut gidx = -1i32;
            let mut glane = 0usize;
            for lane in 0..8usize {
                let id = idx_arr[lane];
                if id >= 0 {
                    let v = min_arr[lane];
                    if v > gmax || (v == gmax && id < gidx) {
                        gmax = v;
                        gidx = id;
                        glane = lane;
                    }
                }
            }

            if gidx >= 0 && gmax >= 0.0 {
                // Bit-exact fast path: `neg == 0 <= best_neg` always holds when `gmax >= 0.0`.
                *out_w = [wx_arr[glane], wy_arr[glane], wz_arr[glane], 0.0];
                return gidx * 3;
            }

            // Rare fallback (`global_max < 0.0`, ~0.1% of calls): exact `neg`-tracking scan.
            let mut best_min = -f32::MAX;
            let mut best_neg = 3.0f32;
            let mut best_idx = -1i32;
            let mut best_min_v = neg_max;
            for (ci, chunk) in chunks.iter().enumerate() {
                unsafe {
                    eval_chunk_mode0(
                        chunk,
                        ci * 8,
                        count,
                        dx,
                        dy,
                        dz,
                        &mut best_min,
                        &mut best_neg,
                        &mut best_idx,
                        &mut best_min_v,
                        out_w,
                    );
                }
            }
            best_idx
        } else {
            // Mode 1: 2× interleaved reverse scan, single branch on `(m1 | m0) != 0`.
            let zero_v = _mm256_setzero_ps();
            let mut ci = n_chunks;
            while ci >= 2 {
                ci -= 2;
                let base0 = ci * 8;
                let base1 = base0 + 8;
                let (wx1, wy1, wz1, mw1) = unsafe { eval_chunk_weights(&chunks[ci + 1], dx, dy, dz) };
                let (wx0, wy0, wz0, mw0) = unsafe { eval_chunk_weights(&chunks[ci], dx, dy, dz) };
                let mut m1 = _mm256_movemask_ps(_mm256_cmp_ps::<_CMP_LT_OQ>(zero_v, mw1)) as u8;
                let m0 = _mm256_movemask_ps(_mm256_cmp_ps::<_CMP_LT_OQ>(zero_v, mw0)) as u8;
                if base1 + 8 > count {
                    let valid = count - base1;
                    m1 &= ((1u16 << valid) - 1) as u8;
                }
                if (m1 | m0) != 0 {
                    if m1 != 0 {
                        let hit1 = unsafe { mode1_check_mask(m1, base1, wx1, wy1, wz1, out_w) };
                        if hit1 != -1 {
                            return hit1;
                        }
                    }
                    if m0 != 0 {
                        let hit0 = unsafe { mode1_check_mask(m0, base0, wx0, wy0, wz0, out_w) };
                        if hit0 != -1 {
                            return hit0;
                        }
                    }
                }
            }
            if ci == 1 {
                // SAFETY: index 0 in bounds; AVX2+FMA enabled.
                unsafe { eval_chunk_mode1(&chunks[0], 0, count, dx, dy, dz, zero_v, out_w) }
            } else {
                -1
            }
        }
    }

    /// Processes up to 4 directions per aligned SoA chunk load in Mode 0.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe fn vbap_find_tri_mode0_batch4_avx2(
        dirs: &[[f32; 4]; 4],
        soa: &SoaEntry,
        out_idx: &mut [i32; 4],
        out_w: &mut [[f32; 4]; 4],
    ) {
        use std::arch::x86_64::*;

        let count = soa.count as usize;
        let mut best_min = [-f32::MAX; 4];
        let mut best_neg = [3.0f32; 4];
        *out_idx = [-1i32; 4];
        *out_w = [[0.0f32; 4]; 4];
        let mut best_min_v = [_mm256_set1_ps(-f32::MAX); 4];

        let dx = [
            _mm256_set1_ps(dirs[0][0]),
            _mm256_set1_ps(dirs[1][0]),
            _mm256_set1_ps(dirs[2][0]),
            _mm256_set1_ps(dirs[3][0]),
        ];
        let dy = [
            _mm256_set1_ps(dirs[0][1]),
            _mm256_set1_ps(dirs[1][1]),
            _mm256_set1_ps(dirs[2][1]),
            _mm256_set1_ps(dirs[3][1]),
        ];
        let dz = [
            _mm256_set1_ps(dirs[0][2]),
            _mm256_set1_ps(dirs[1][2]),
            _mm256_set1_ps(dirs[2][2]),
            _mm256_set1_ps(dirs[3][2]),
        ];

        for (ci, chunk) in soa.chunks.iter().enumerate() {
            let base = ci * 8;
            let p = &chunk.0;
            // SAFETY: `VbapChunk` is 32-byte aligned; load all 9 rows once for 4 directions.
            let (r0x, r0y, r0z, r1x, r1y, r1z, r2x, r2y, r2z) = unsafe {
                (
                    _mm256_load_ps(p[0].as_ptr()),
                    _mm256_load_ps(p[1].as_ptr()),
                    _mm256_load_ps(p[2].as_ptr()),
                    _mm256_load_ps(p[3].as_ptr()),
                    _mm256_load_ps(p[4].as_ptr()),
                    _mm256_load_ps(p[5].as_ptr()),
                    _mm256_load_ps(p[6].as_ptr()),
                    _mm256_load_ps(p[7].as_ptr()),
                    _mm256_load_ps(p[8].as_ptr()),
                )
            };
            for d in 0..4 {
                let wx = _mm256_fmadd_ps(dz[d], r0z, _mm256_fmadd_ps(dy[d], r0y, _mm256_mul_ps(dx[d], r0x)));
                let wy = _mm256_fmadd_ps(dz[d], r1z, _mm256_fmadd_ps(dy[d], r1y, _mm256_mul_ps(dx[d], r1x)));
                let wz = _mm256_fmadd_ps(dz[d], r2z, _mm256_fmadd_ps(dy[d], r2y, _mm256_mul_ps(dx[d], r2x)));
                let min_w = _mm256_min_ps(_mm256_min_ps(wx, wy), wz);
                let mut mask = _mm256_movemask_ps(_mm256_cmp_ps(best_min_v[d], min_w, _CMP_LT_OQ)) as u32;
                if mask != 0 {
                    let mut wx_arr = [0.0f32; 8];
                    let mut wy_arr = [0.0f32; 8];
                    let mut wz_arr = [0.0f32; 8];
                    // SAFETY: local stack arrays.
                    unsafe {
                        _mm256_storeu_ps(wx_arr.as_mut_ptr(), wx);
                        _mm256_storeu_ps(wy_arr.as_mut_ptr(), wy);
                        _mm256_storeu_ps(wz_arr.as_mut_ptr(), wz);
                    }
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
                        if min_s > best_min[d] {
                            let neg = ((w0 < 0.0) as u32 + (w1 < 0.0) as u32 + (w2 < 0.0) as u32) as f32;
                            if neg <= best_neg[d] {
                                out_idx[d] = (i as i32) * 3;
                                out_w[d] = [w0, w1, w2, 0.0];
                                best_min[d] = min_s;
                                best_neg[d] = neg;
                                best_min_v[d] = _mm256_set1_ps(best_min[d]);
                            }
                        }
                    }
                }
            }
        }
    }

    /// Processes 2 directions per aligned SoA chunk load in Mode 0.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe fn vbap_find_tri_mode0_batch2_avx2(
        dirs: &[[f32; 4]; 2],
        soa: &SoaEntry,
        out_idx: &mut [i32; 2],
        out_w: &mut [[f32; 4]; 2],
    ) {
        use std::arch::x86_64::*;

        let count = soa.count as usize;
        let mut best_min = [-f32::MAX; 2];
        let mut best_neg = [3.0f32; 2];
        *out_idx = [-1i32; 2];
        *out_w = [[0.0f32; 4]; 2];
        let mut best_min_v = [_mm256_set1_ps(-f32::MAX); 2];

        let dx = [_mm256_set1_ps(dirs[0][0]), _mm256_set1_ps(dirs[1][0])];
        let dy = [_mm256_set1_ps(dirs[0][1]), _mm256_set1_ps(dirs[1][1])];
        let dz = [_mm256_set1_ps(dirs[0][2]), _mm256_set1_ps(dirs[1][2])];

        for (ci, chunk) in soa.chunks.iter().enumerate() {
            let base = ci * 8;
            let p = &chunk.0;
            // SAFETY: `VbapChunk` is 32-byte aligned.
            let (r0x, r0y, r0z, r1x, r1y, r1z, r2x, r2y, r2z) = unsafe {
                (
                    _mm256_load_ps(p[0].as_ptr()),
                    _mm256_load_ps(p[1].as_ptr()),
                    _mm256_load_ps(p[2].as_ptr()),
                    _mm256_load_ps(p[3].as_ptr()),
                    _mm256_load_ps(p[4].as_ptr()),
                    _mm256_load_ps(p[5].as_ptr()),
                    _mm256_load_ps(p[6].as_ptr()),
                    _mm256_load_ps(p[7].as_ptr()),
                    _mm256_load_ps(p[8].as_ptr()),
                )
            };
            for d in 0..2 {
                let wx = _mm256_fmadd_ps(dz[d], r0z, _mm256_fmadd_ps(dy[d], r0y, _mm256_mul_ps(dx[d], r0x)));
                let wy = _mm256_fmadd_ps(dz[d], r1z, _mm256_fmadd_ps(dy[d], r1y, _mm256_mul_ps(dx[d], r1x)));
                let wz = _mm256_fmadd_ps(dz[d], r2z, _mm256_fmadd_ps(dy[d], r2y, _mm256_mul_ps(dx[d], r2x)));
                let min_w = _mm256_min_ps(_mm256_min_ps(wx, wy), wz);
                let mut mask = _mm256_movemask_ps(_mm256_cmp_ps(best_min_v[d], min_w, _CMP_LT_OQ)) as u32;
                if mask != 0 {
                    let mut wx_arr = [0.0f32; 8];
                    let mut wy_arr = [0.0f32; 8];
                    let mut wz_arr = [0.0f32; 8];
                    // SAFETY: local stack arrays.
                    unsafe {
                        _mm256_storeu_ps(wx_arr.as_mut_ptr(), wx);
                        _mm256_storeu_ps(wy_arr.as_mut_ptr(), wy);
                        _mm256_storeu_ps(wz_arr.as_mut_ptr(), wz);
                    }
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
                        if min_s > best_min[d] {
                            let neg = ((w0 < 0.0) as u32 + (w1 < 0.0) as u32 + (w2 < 0.0) as u32) as f32;
                            if neg <= best_neg[d] {
                                out_idx[d] = (i as i32) * 3;
                                out_w[d] = [w0, w1, w2, 0.0];
                                best_min[d] = min_s;
                                best_neg[d] = neg;
                                best_min_v[d] = _mm256_set1_ps(best_min[d]);
                            }
                        }
                    }
                }
            }
        }
    }

    #[inline(always)]
    unsafe fn accum_one(
        tri_indices: *const u16,
        out_gains: *mut f32,
        idx: i32,
        w: [f32; 4],
        g: f32,
        inv_n: f32,
        already_normalized: bool,
    ) {
        if idx == -1 {
            return;
        }
        let scale = if already_normalized {
            inv_n * g
        } else {
            let dot = w[0] * w[0] + w[1] * w[1] + w[2] * w[2];
            if dot >= MIN_NORM_SQ {
                let inv = 1.0f32 / dot.sqrt();
                if inv.is_finite() { inv * inv_n * g } else { 0.0 }
            } else {
                0.0
            }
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

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe fn vbap_accum_avx2(
        mode: i32,
        dirs: *const [f32; 4],
        gains: *const f32,
        num_points: usize,
        tri_indices: *const u16,
        soa: &SoaEntry,
        out_gains: *mut f32,
    ) {
        let inv_n = 1.0f32 / (num_points as f32);
        let is_mode0 = (mode & !2) == 0;
        let is_mode1 = mode == 1;
        let mut i = 0usize;

        if is_mode0 {
            while i + 4 <= num_points {
                // SAFETY: `i + 4 <= num_points`.
                let d4 = unsafe {
                    [
                        *dirs.add(i),
                        *dirs.add(i + 1),
                        *dirs.add(i + 2),
                        *dirs.add(i + 3),
                    ]
                };
                let mut idxs = [-1i32; 4];
                let mut ws = [[0.0f32; 4]; 4];
                // SAFETY: AVX2+FMA enabled.
                unsafe { vbap_find_tri_mode0_batch4_avx2(&d4, soa, &mut idxs, &mut ws) };
                for k in 0..4 {
                    let g = if !gains.is_null() {
                        // SAFETY: `i + k < num_points`.
                        unsafe { *gains.add(i + k) }
                    } else {
                        1.0
                    };
                    // SAFETY: valid output arrays.
                    unsafe { accum_one(tri_indices, out_gains, idxs[k], ws[k], g, inv_n, false) };
                }
                i += 4;
            }
            if i + 2 <= num_points {
                // SAFETY: `i + 2 <= num_points`.
                let d2 = unsafe { [*dirs.add(i), *dirs.add(i + 1)] };
                let mut idxs = [-1i32; 2];
                let mut ws = [[0.0f32; 4]; 2];
                // SAFETY: AVX2+FMA enabled.
                unsafe { vbap_find_tri_mode0_batch2_avx2(&d2, soa, &mut idxs, &mut ws) };
                for k in 0..2 {
                    let g = if !gains.is_null() {
                        // SAFETY: `i + k < num_points`.
                        unsafe { *gains.add(i + k) }
                    } else {
                        1.0
                    };
                    // SAFETY: valid output arrays.
                    unsafe { accum_one(tri_indices, out_gains, idxs[k], ws[k], g, inv_n, false) };
                }
                i += 2;
            }
        }

        while i < num_points {
            let mut w = [0.0f32; 4];
            // SAFETY: `i < num_points`, runtime AVX2+FMA enabled.
            let idx = unsafe { vbap_find_tri_avx2(mode, &*dirs.add(i), soa, &mut w) };
            let g = if !gains.is_null() {
                unsafe { *gains.add(i) }
            } else {
                1.0
            };
            // Mode 1 already normalized `w` in `eval_chunk_mode1` — skip duplicate `dot.sqrt()`.
            unsafe { accum_one(tri_indices, out_gains, idx, w, g, inv_n, is_mode1) };
            i += 1;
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

        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
            return SOA_CACHE.with(|cell| {
                // SAFETY: non-reentrant leaf hook; sole mutable access on current thread.
                let cache = unsafe { &mut *cell.get() };
                let soa = unsafe { cache.get_or_build(m.matrices, m.count) };
                unsafe { vbap_find_tri_avx2(mode, d, soa, out) }
            });
        }
        // SAFETY: fallback scalar implementation.
        unsafe { vbap_find_tri_scalar(mode, d, m, out) }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    pub(super) unsafe extern "system" fn vbap_find_tri_avx2_entry(
        mode: i32,
        dir: *const [f32; 4],
        mesh: *const VbapMesh,
        out_w: *mut [f32; 4],
    ) -> i32 {
        if out_w.is_null() {
            return -1;
        }
        unsafe { *out_w = [0.0; 4] };
        if dir.is_null() || mesh.is_null() {
            return -1;
        }
        if (mode & !2) != 0 && mode != 1 {
            return -1;
        }
        let m = unsafe { &*mesh };
        if m.count <= 0 || m.matrices.is_null() {
            return -1;
        }
        let d = unsafe { &*dir };
        let out = unsafe { &mut *out_w };
        SOA_CACHE.with(|cell| {
            let cache = unsafe { &mut *cell.get() };
            let soa = unsafe { cache.get_or_build(m.matrices, m.count) };
            unsafe { vbap_find_tri_avx2(mode, d, soa, out) }
        })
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

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    pub(super) unsafe extern "system" fn vbap_accum_avx2_entry(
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
        let (tri_indices, mesh) = unsafe {
            let tri_indices = layout.add(8).cast::<*const u16>().read();
            let mesh = layout.add(0x20).cast::<VbapMesh>();
            (tri_indices, mesh)
        };
        if tri_indices.is_null() {
            return;
        }
        let n = num_points as usize;
        if !cached_idx.is_null() && !cached_w.is_null() {
            let inv_n = 1.0f32 / (num_points as f32);
            for i in 0..n {
                unsafe {
                    let idx = *cached_idx.add(i);
                    let w = *cached_w.add(i);
                    let g = if !gains.is_null() { *gains.add(i) } else { 1.0 };
                    accum_one(tri_indices, out_gains, idx, w, g, inv_n, false);
                }
            }
            return;
        }
        if dirs.is_null() || mesh.is_null() {
            return;
        }
        if (mode & !2) != 0 && mode != 1 {
            return;
        }
        let m = unsafe { &*mesh };
        if m.count <= 0 || m.matrices.is_null() {
            return;
        }
        SOA_CACHE.with(|cell| {
            let cache = unsafe { &mut *cell.get() };
            let soa = unsafe { cache.get_or_build(m.matrices, m.count) };
            unsafe { vbap_accum_avx2(mode, dirs, gains, n, tri_indices, soa, out_gains) };
        });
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
        let n = num_points as usize;
        let use_cache = !cached_idx.is_null() && !cached_w.is_null();
        if use_cache {
            let inv_n = 1.0f32 / (num_points as f32);
            for i in 0..n {
                // SAFETY: caller-provided cache arrays have `num_points` elements.
                unsafe {
                    let idx = *cached_idx.add(i);
                    let w = *cached_w.add(i);
                    let g = if !gains.is_null() { *gains.add(i) } else { 1.0 };
                    accum_one(tri_indices, out_gains, idx, w, g, inv_n, false);
                }
            }
            return;
        }
        if dirs.is_null() || mesh.is_null() {
            return;
        }
        if (mode & !2) != 0 && mode != 1 {
            return;
        }
        // SAFETY: `mesh` is valid.
        let m = unsafe { &*mesh };
        if m.count <= 0 || m.matrices.is_null() {
            return;
        }

        // Hoist runtime CPU feature detection and SoA cache lookup ONCE outside the loop.
        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
            SOA_CACHE.with(|cell| {
                // SAFETY: non-reentrant leaf hook; sole mutable access on current thread.
                let cache = unsafe { &mut *cell.get() };
                let soa = unsafe { cache.get_or_build(m.matrices, m.count) };
                unsafe { vbap_accum_avx2(mode, dirs, gains, n, tri_indices, soa, out_gains) };
            });
            return;
        }

        let inv_n = 1.0f32 / (num_points as f32);
        let is_mode1 = mode == 1;
        for i in 0..n {
            let mut w = [0.0f32; 4];
            // SAFETY: fallback scalar path.
            unsafe {
                let idx = vbap_find_tri_scalar(mode, &*dirs.add(i), m, &mut w);
                let g = if !gains.is_null() { *gains.add(i) } else { 1.0 };
                accum_one(tri_indices, out_gains, idx, w, g, inv_n, is_mode1);
            }
        }
    }

    #[cfg(test)]
    pub(super) fn cache_len_and_chunk_aligned() -> (usize, bool) {
        SOA_CACHE.with(|cell| {
            // SAFETY: test-only inspection on current thread.
            let cache = unsafe { &*cell.get() };
            let mru_len = usize::from(cache.mru0.ptr != 0);
            let mru_aligned = cache.mru0.chunks.is_empty()
                || (cache.mru0.chunks.as_ptr() as usize) % 32 == 0;
            let rest_aligned = cache.rest.iter().all(|e| {
                e.chunks.is_empty() || (e.chunks.as_ptr() as usize) % 32 == 0
            });
            (mru_len + cache.rest.len(), mru_aligned && rest_aligned)
        })
    }

    pub fn install(blake3_hex: &str, base: usize) {
        if !super::opt_game_hook_enabled("VIVIVI_VBAP_AVX2") {
            return;
        }
        let Some(v) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.vbap) else {
            return;
        };
        #[cfg(target_arch = "x86_64")]
        let (find_tri_fn, accum_fn) = if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
            (vbap_find_tri_avx2_entry as *const () as usize, vbap_accum_avx2_entry as *const () as usize)
        } else {
            (vbap_find_tri as *const () as usize, vbap_accum as *const () as usize)
        };
        #[cfg(not(target_arch = "x86_64"))]
        let (find_tri_fn, accum_fn) = (vbap_find_tri as *const () as usize, vbap_accum as *const () as usize);
        // SAFETY: verified entry bytes for exact build hash; no title threads run yet.
        match unsafe {
            vivivi_loader::detour(
                base + v.find_tri.rva,
                v.find_tri.entry,
                v.find_tri.rip_relative,
                find_tri_fn,
                &ORIG_FIND_TRI,
            )
        } {
            Ok(()) => tracing::info!(
                "hook: vbap_find_tri at title+{:#x} uses AVX2 v2 packed 32B SoA (VIVIVI_VBAP_AVX2)",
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
                accum_fn,
                &ORIG_ACCUM,
            )
        } {
            Ok(()) => tracing::info!(
                "hook: vbap_accum at title+{:#x} uses AVX2 v2 batched VBAP kernel (VIVIVI_VBAP_AVX2)",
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
        let mut i = 0usize;
        while i + 4 <= valid {
            // SAFETY: `i + 4 <= valid` and each row has stride 40 floats (>= 36).
            unsafe {
                let row0 = rows.add(i * ROW_STRIDE_FLOATS);
                let row1 = row0.add(ROW_STRIDE_FLOATS);
                let row2 = row1.add(ROW_STRIDE_FLOATS);
                let row3 = row2.add(ROW_STRIDE_FLOATS);

                let acc0 = _mm256_add_ps(
                    _mm256_fmadd_ps(a1, _mm256_loadu_ps(row0.add(8)), _mm256_mul_ps(a0, _mm256_loadu_ps(row0))),
                    _mm256_fmadd_ps(a3, _mm256_loadu_ps(row0.add(24)), _mm256_mul_ps(a2, _mm256_loadu_ps(row0.add(16)))),
                );
                let s0 = _mm_fmadd_ps(
                    a4,
                    _mm_loadu_ps(row0.add(32)),
                    _mm_add_ps(_mm256_castps256_ps128(acc0), _mm256_extractf128_ps::<1>(acc0)),
                );

                let acc1 = _mm256_add_ps(
                    _mm256_fmadd_ps(a1, _mm256_loadu_ps(row1.add(8)), _mm256_mul_ps(a0, _mm256_loadu_ps(row1))),
                    _mm256_fmadd_ps(a3, _mm256_loadu_ps(row1.add(24)), _mm256_mul_ps(a2, _mm256_loadu_ps(row1.add(16)))),
                );
                let s1 = _mm_fmadd_ps(
                    a4,
                    _mm_loadu_ps(row1.add(32)),
                    _mm_add_ps(_mm256_castps256_ps128(acc1), _mm256_extractf128_ps::<1>(acc1)),
                );

                let acc2 = _mm256_add_ps(
                    _mm256_fmadd_ps(a1, _mm256_loadu_ps(row2.add(8)), _mm256_mul_ps(a0, _mm256_loadu_ps(row2))),
                    _mm256_fmadd_ps(a3, _mm256_loadu_ps(row2.add(24)), _mm256_mul_ps(a2, _mm256_loadu_ps(row2.add(16)))),
                );
                let s2 = _mm_fmadd_ps(
                    a4,
                    _mm_loadu_ps(row2.add(32)),
                    _mm_add_ps(_mm256_castps256_ps128(acc2), _mm256_extractf128_ps::<1>(acc2)),
                );

                let acc3 = _mm256_add_ps(
                    _mm256_fmadd_ps(a1, _mm256_loadu_ps(row3.add(8)), _mm256_mul_ps(a0, _mm256_loadu_ps(row3))),
                    _mm256_fmadd_ps(a3, _mm256_loadu_ps(row3.add(24)), _mm256_mul_ps(a2, _mm256_loadu_ps(row3.add(16)))),
                );
                let s3 = _mm_fmadd_ps(
                    a4,
                    _mm_loadu_ps(row3.add(32)),
                    _mm_add_ps(_mm256_castps256_ps128(acc3), _mm256_extractf128_ps::<1>(acc3)),
                );

                let t01 = _mm_hadd_ps(s0, s1);
                let t23 = _mm_hadd_ps(s2, s3);
                _mm_storeu_ps(out.add(i), _mm_hadd_ps(t01, t23));
            }
            i += 4;
        }
        while i < valid {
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
            i += 1;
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

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    pub(super) unsafe extern "system" fn ambisonics_matvec36_avx2_entry(
        vec_a: *const f32,
        mat_obj: *const u8,
        out_obj: *const u8,
    ) {
        if vec_a.is_null() || mat_obj.is_null() || out_obj.is_null() {
            return;
        }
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
                unsafe { *out.add(i) = 0.0 };
            }
            return;
        }
        unsafe { matvec36_avx2(vec_a, rows, n_rows, n_valid, out) };
    }

    pub fn install(blake3_hex: &str, base: usize) {
        if !super::opt_game_hook_enabled("VIVIVI_AMBISONICS_AVX2") {
            return;
        }
        let Some(f) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.ambisonics_matvec) else {
            return;
        };
        #[cfg(target_arch = "x86_64")]
        let hook_fn = if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
            ambisonics_matvec36_avx2_entry as *const () as usize
        } else {
            ambisonics_matvec36 as *const () as usize
        };
        #[cfg(not(target_arch = "x86_64"))]
        let hook_fn = ambisonics_matvec36 as *const () as usize;
        // SAFETY: verified entry bytes for exact build hash; no title threads run yet.
        match unsafe {
            vivivi_loader::detour(
                base + f.rva,
                f.entry,
                f.rip_relative,
                hook_fn,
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

// ===========================================================================
// Wave 13A: 14 Game Detours + 5 In-Place Patches
//   Batch A: 9 Audio/DSP functions (`VIVIVI_W13_AUDIO_HOOKS` / `VIVIVI_W13_PATCHES`)
//   Batch B: 5 Job/Core functions (`VIVIVI_W13_JOB_HOOKS` / `VIVIVI_W13_PATCHES`)
//   Batch C: 5 Draw-prep & helper functions (`VIVIVI_W13_HELPER_HOOKS` / `VIVIVI_W13_PATCHES`)
// ===========================================================================

fn apply_w13_patch(base: usize, name: &str, p: &vivivi_game::hooks::Patch) -> bool {
    // SAFETY: exact byte verification inside `vivivi_loader::patch` with `VirtualProtect` + `FlushInstructionCache`.
    match unsafe { vivivi_loader::patch(base + p.rva, p.old, p.new) } {
        Ok(()) => {
            tracing::info!("hook: w13 patch {name} at title+{:#x} applied ({}B)", p.rva, p.new.len());
            true
        }
        Err(e) => {
            tracing::warn!("hook: w13 patch {name} at title+{:#x} skipped: {e}", p.rva);
            false
        }
    }
}

// ---------------------------------------------------------------------------
// Wave 13A Batch A — Audio/DSP (7 detours + 2 patches = 9 functions)
// ---------------------------------------------------------------------------

mod wave13_audio_hook {
    use std::sync::atomic::AtomicUsize;

    static ORIG_BIQUAD_DF1: AtomicUsize = AtomicUsize::new(0);
    static ORIG_BIQUAD_TDF2_2X: AtomicUsize = AtomicUsize::new(0);
    static ORIG_ENV_FOLLOWER: AtomicUsize = AtomicUsize::new(0);
    static ORIG_BEZIER_CURVE: AtomicUsize = AtomicUsize::new(0);
    static ORIG_U32_BSEARCH: AtomicUsize = AtomicUsize::new(0);
    static ORIG_DELAY_TAP: AtomicUsize = AtomicUsize::new(0);
    static ORIG_ONEPOLE_IIR: AtomicUsize = AtomicUsize::new(0);
    static GAME_BASE: AtomicUsize = AtomicUsize::new(0);

    // ---- GO 0x04dcd7d0: Biquad DF1 (256 samples) ----

    pub(super) fn biquad_df1_scalar(
        samples: &mut [f32; 256],
        b0: f32,
        b1: f32,
        b2: f32,
        a1: f32,
        a2: f32,
        state: &mut [f32; 4],
    ) {
        let mut ym1 = state[0];
        let mut ym2 = state[1];
        let mut xm1 = state[2];
        let mut xm2 = state[3];
        for s in samples.iter_mut() {
            let x = *s;
            let y = b0 * x + b1 * xm1 + b2 * xm2 - a1 * ym1 - a2 * ym2;
            *s = y;
            xm2 = xm1;
            xm1 = x;
            ym2 = ym1;
            ym1 = y;
        }
        *state = [ym1, ym2, xm1, xm2];
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    pub(super) unsafe fn biquad_df1_avx2(
        samples: *mut [f32; 256],
        b0: f32,
        b1: f32,
        b2: f32,
        a1: f32,
        a2: f32,
        state: *mut [f32; 4],
    ) {
        use std::arch::x86_64::*;

        // Impulse response h[0..8] and initial-condition responses c1[0..8], c2[0..8].
        let mut h = [0.0f32; 8];
        h[0] = 1.0;
        h[1] = -a1;
        for k in 2..8 {
            h[k] = (-a1).mul_add(h[k - 1], -a2 * h[k - 2]);
        }
        let mut c1 = [0.0f32; 8];
        c1[0] = -a1;
        c1[1] = a1.mul_add(a1, -a2);
        for k in 2..8 {
            c1[k] = (-a1).mul_add(c1[k - 1], -a2 * c1[k - 2]);
        }
        let mut c2 = [0.0f32; 8];
        for k in 0..8 {
            c2[k] = -a2 * h[k];
        }

        // SAFETY: local stack arrays; AVX2+FMA enabled.
        let (hcol, c1_v, c2_v, b0_v, b1_v, b2_v) = unsafe {
            let mut hcol = [_mm256_setzero_ps(); 8];
            for j in 0..8 {
                let mut col = [0.0f32; 8];
                for k in j..8 {
                    col[k] = h[k - j];
                }
                hcol[j] = _mm256_loadu_ps(col.as_ptr());
            }
            (
                hcol,
                _mm256_loadu_ps(c1.as_ptr()),
                _mm256_loadu_ps(c2.as_ptr()),
                _mm256_set1_ps(b0),
                _mm256_set1_ps(b1),
                _mm256_set1_ps(b2),
            )
        };

        // SAFETY: `state` has 4 floats.
        let st = unsafe { *state };
        let mut ym1_v = _mm256_set1_ps(st[0]);
        let mut ym2_v = _mm256_set1_ps(st[1]);
        let mut x_prev_v = _mm256_setr_ps(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, st[3], st[2]);

        let base_ptr = samples as *mut f32;
        for blk in 0..32usize {
            let p = unsafe { base_ptr.add(blk * 8) };
            let x0_v = unsafe { _mm256_loadu_ps(p) };
            // Pure register shifts across the 256-bit window (no stack arrays).
            let pair = _mm256_permute2f128_ps::<0x21>(x_prev_v, x0_v);
            let x1_v = _mm256_castsi256_ps(_mm256_alignr_epi8::<12>(
                _mm256_castps_si256(x0_v),
                _mm256_castps_si256(pair),
            ));
            let x2_v = _mm256_castsi256_ps(_mm256_alignr_epi8::<8>(
                _mm256_castps_si256(x0_v),
                _mm256_castps_si256(pair),
            ));
            x_prev_v = x0_v;

            let u_v = _mm256_fmadd_ps(b2_v, x2_v, _mm256_fmadd_ps(b1_v, x1_v, _mm256_mul_ps(b0_v, x0_v)));
            let u_lo = _mm256_permute2f128_ps::<0x00>(u_v, u_v);
            let u_hi = _mm256_permute2f128_ps::<0x11>(u_v, u_v);

            let mut y_v = _mm256_fmadd_ps(c2_v, ym2_v, _mm256_mul_ps(c1_v, ym1_v));
            y_v = _mm256_fmadd_ps(hcol[0], _mm256_permute_ps::<0x00>(u_lo), y_v);
            y_v = _mm256_fmadd_ps(hcol[1], _mm256_permute_ps::<0x55>(u_lo), y_v);
            y_v = _mm256_fmadd_ps(hcol[2], _mm256_permute_ps::<0xAA>(u_lo), y_v);
            y_v = _mm256_fmadd_ps(hcol[3], _mm256_permute_ps::<0xFF>(u_lo), y_v);
            y_v = _mm256_fmadd_ps(hcol[4], _mm256_permute_ps::<0x00>(u_hi), y_v);
            y_v = _mm256_fmadd_ps(hcol[5], _mm256_permute_ps::<0x55>(u_hi), y_v);
            y_v = _mm256_fmadd_ps(hcol[6], _mm256_permute_ps::<0xAA>(u_hi), y_v);
            y_v = _mm256_fmadd_ps(hcol[7], _mm256_permute_ps::<0xFF>(u_hi), y_v);

            let y_hi = _mm256_extractf128_ps::<1>(y_v);
            let ym_pair = _mm_shuffle_ps::<0xEE>(y_hi, y_hi); // lanes [2, 3, 2, 3]
            ym2_v = _mm256_broadcastss_ps(ym_pair);
            ym1_v = _mm256_broadcastss_ps(_mm_shuffle_ps::<0x55>(ym_pair, ym_pair));

            unsafe { _mm256_storeu_ps(p, y_v) };
        }
        let x_hi = _mm256_extractf128_ps::<1>(x_prev_v);
        let xm_pair = _mm_shuffle_ps::<0xEE>(x_hi, x_hi);
        let xm2 = _mm_cvtss_f32(xm_pair);
        let xm1 = _mm_cvtss_f32(_mm_shuffle_ps::<0x55>(xm_pair, xm_pair));
        let ym1 = _mm256_cvtss_f32(ym1_v);
        let ym2 = _mm256_cvtss_f32(ym2_v);
        unsafe { *state = [ym1, ym2, xm1, xm2] };
    }

    pub(super) extern "win64" fn biquad_df1(
        samples: *mut [f32; 256],
        b0: f32,
        b1: f32,
        b2: f32,
        a1: f32,
        a2: f32,
        state: *mut [f32; 4],
    ) {
        if samples.is_null() || state.is_null() {
            return;
        }
        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
            unsafe { biquad_df1_avx2(samples, b0, b1, b2, a1, a2, state) };
            return;
        }
        unsafe { biquad_df1_scalar(&mut *samples, b0, b1, b2, a1, a2, &mut *state) };
    }

    // ---- GO 0x04dccdd0: Cascaded 2× TDF-II Biquad (f64 AVX2 Block-8) ----

    pub(super) fn biquad_tdf2_2x_scalar(
        samples: &mut [f32; 256],
        b0: f32,
        b1: f32,
        b2: f32,
        a1: f32,
        a2: f32,
        state: &mut [f32; 4],
    ) {
        let (b0, b1, b2, a1, a2) = (b0 as f64, b1 as f64, b2 as f64, a1 as f64, a2 as f64);
        let mut s0_1 = state[0] as f64;
        let mut s0_2 = state[1] as f64;
        let mut s1_1 = state[2] as f64;
        let mut s1_2 = state[3] as f64;
        for s in samples.iter_mut() {
            let x = *s as f64;
            let y1 = b0 * x + s0_1;
            s0_1 = b1 * x - a1 * y1 + s0_2;
            s0_2 = b2 * x - a2 * y1;
            let y2 = b0 * y1 + s1_1;
            s1_1 = b1 * y1 - a1 * y2 + s1_2;
            s1_2 = b2 * y1 - a2 * y2;
            *s = y2 as f32;
        }
        *state = [s0_1 as f32, s0_2 as f32, s1_1 as f32, s1_2 as f32];
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    pub(super) unsafe fn biquad_tdf2_2x_avx2(
        samples: *mut [f32; 256],
        b0: f32,
        b1: f32,
        b2: f32,
        a1: f32,
        a2: f32,
        state: *mut [f32; 4],
    ) {
        use std::arch::x86_64::*;

        let (b0, b1, b2, a1, a2) = (b0 as f64, b1 as f64, b2 as f64, a1 as f64, a2 as f64);
        let mut h = [0.0f64; 8];
        h[0] = 1.0;
        h[1] = -a1;
        for k in 2..8 {
            h[k] = (-a1).mul_add(h[k - 1], -a2 * h[k - 2]);
        }
        let mut c1 = [0.0f64; 8];
        c1[0] = -a1;
        c1[1] = a1.mul_add(a1, -a2);
        for k in 2..8 {
            c1[k] = (-a1).mul_add(c1[k - 1], -a2 * c1[k - 2]);
        }
        let mut c2 = [0.0f64; 8];
        for k in 0..8 {
            c2[k] = -a2 * h[k];
        }

        // Precompute lower-triangular Toeplitz columns as 2 × __m256d.
        let mut hlo = [_mm256_setzero_pd(); 8];
        let mut hhi = [_mm256_setzero_pd(); 8];
        for j in 0..8 {
            let mut col = [0.0f64; 8];
            for k in j..8 {
                col[k] = h[k - j];
            }
            unsafe {
                hlo[j] = _mm256_loadu_pd(col.as_ptr());
                hhi[j] = _mm256_loadu_pd(col.as_ptr().add(4));
            }
        }
        let (c1_lo, c1_hi, c2_lo, c2_hi) = unsafe {
            (
                _mm256_loadu_pd(c1.as_ptr()),
                _mm256_loadu_pd(c1.as_ptr().add(4)),
                _mm256_loadu_pd(c2.as_ptr()),
                _mm256_loadu_pd(c2.as_ptr().add(4)),
            )
        };
        let b0_v = _mm256_set1_pd(b0);
        let b1_v = _mm256_set1_pd(b1);
        let b2_v = _mm256_set1_pd(b2);

        let st = unsafe { *state };
        let (s0_1_init, s0_2_init) = (st[0] as f64, st[1] as f64);
        let (s1_1_init, s1_2_init) = (st[2] as f64, st[3] as f64);

        let mut y1m1 = 0.0f64;
        let mut y1m2 = 0.0f64;
        let mut x1m1 = 0.0f64;
        let mut x1m2 = 0.0f64;

        let mut y2m1 = 0.0f64;
        let mut y2m2 = 0.0f64;
        let mut x2m1 = 0.0f64;
        let mut x2m2 = 0.0f64;

        #[inline(always)]
        unsafe fn run_block8(
            x: &[f64; 8],
            xm1: &mut f64,
            xm2: &mut f64,
            ym1: &mut f64,
            ym2: &mut f64,
            s1_add: f64,
            s2_add: f64,
            b0_v: __m256d,
            b1_v: __m256d,
            b2_v: __m256d,
            c1_lo: __m256d,
            c1_hi: __m256d,
            c2_lo: __m256d,
            c2_hi: __m256d,
            hlo: &[__m256d; 8],
            hhi: &[__m256d; 8],
            out: &mut [f64; 8],
        ) {
            unsafe {
                let x0_lo = _mm256_loadu_pd(x.as_ptr());
                let x0_hi = _mm256_loadu_pd(x.as_ptr().add(4));
                let x_m1 = [*xm1, x[0], x[1], x[2], x[3], x[4], x[5], x[6]];
                let x_m2 = [*xm2, *xm1, x[0], x[1], x[2], x[3], x[4], x[5]];
                let u_lo = _mm256_fmadd_pd(
                    b2_v,
                    _mm256_loadu_pd(x_m2.as_ptr()),
                    _mm256_fmadd_pd(b1_v, _mm256_loadu_pd(x_m1.as_ptr()), _mm256_mul_pd(b0_v, x0_lo)),
                );
                let u_hi = _mm256_fmadd_pd(
                    b2_v,
                    _mm256_loadu_pd(x_m2.as_ptr().add(4)),
                    _mm256_fmadd_pd(b1_v, _mm256_loadu_pd(x_m1.as_ptr().add(4)), _mm256_mul_pd(b0_v, x0_hi)),
                );
                let mut u = [0.0f64; 8];
                _mm256_storeu_pd(u.as_mut_ptr(), u_lo);
                _mm256_storeu_pd(u.as_mut_ptr().add(4), u_hi);
                u[0] += s1_add;
                u[1] += s2_add;

                let ym1_v = _mm256_set1_pd(*ym1);
                let ym2_v = _mm256_set1_pd(*ym2);
                let mut y_lo = _mm256_fmadd_pd(c2_lo, ym2_v, _mm256_mul_pd(c1_lo, ym1_v));
                let mut y_hi = _mm256_fmadd_pd(c2_hi, ym2_v, _mm256_mul_pd(c1_hi, ym1_v));
                for j in 0..4 {
                    let uj = _mm256_set1_pd(u[j]);
                    y_lo = _mm256_fmadd_pd(hlo[j], uj, y_lo);
                    y_hi = _mm256_fmadd_pd(hhi[j], uj, y_hi);
                }
                for j in 4..8 {
                    let uj = _mm256_set1_pd(u[j]);
                    y_hi = _mm256_fmadd_pd(hhi[j], uj, y_hi);
                }
                _mm256_storeu_pd(out.as_mut_ptr(), y_lo);
                _mm256_storeu_pd(out.as_mut_ptr().add(4), y_hi);
                *xm2 = x[6];
                *xm1 = x[7];
                *ym2 = out[6];
                *ym1 = out[7];
            }
        }

        let base_ptr = samples as *mut f32;
        for blk in 0..32usize {
            let p = unsafe { base_ptr.add(blk * 8) };
            let (s0_1, s0_2, s1_1, s1_2) = if blk == 0 {
                (s0_1_init, s0_2_init, s1_1_init, s1_2_init)
            } else {
                (0.0, 0.0, 0.0, 0.0)
            };
            let x_f64 = unsafe {
                let xf = _mm256_loadu_ps(p);
                let lo = _mm256_cvtps_pd(_mm256_castps256_ps128(xf));
                let hi = _mm256_cvtps_pd(_mm256_extractf128_ps::<1>(xf));
                let mut a = [0.0f64; 8];
                _mm256_storeu_pd(a.as_mut_ptr(), lo);
                _mm256_storeu_pd(a.as_mut_ptr().add(4), hi);
                a
            };
            let mut y1 = [0.0f64; 8];
            let mut y2 = [0.0f64; 8];
            unsafe {
                run_block8(
                    &x_f64, &mut x1m1, &mut x1m2, &mut y1m1, &mut y1m2,
                    s0_1, s0_2, b0_v, b1_v, b2_v,
                    c1_lo, c1_hi, c2_lo, c2_hi, &hlo, &hhi, &mut y1,
                );
                run_block8(
                    &y1, &mut x2m1, &mut x2m2, &mut y2m1, &mut y2m2,
                    s1_1, s1_2, b0_v, b1_v, b2_v,
                    c1_lo, c1_hi, c2_lo, c2_hi, &hlo, &hhi, &mut y2,
                );
                let lo = _mm256_cvtpd_ps(_mm256_loadu_pd(y2.as_ptr()));
                let hi = _mm256_cvtpd_ps(_mm256_loadu_pd(y2.as_ptr().add(4)));
                _mm256_storeu_ps(p, _mm256_set_m128(hi, lo));
            }
        }

        let s0_1_fin = b1 * x1m1 + b2 * x1m2 - a1 * y1m1 - a2 * y1m2;
        let s0_2_fin = b2 * x1m1 - a2 * y1m1;
        let s1_1_fin = b1 * x2m1 + b2 * x2m2 - a1 * y2m1 - a2 * y2m2;
        let s1_2_fin = b2 * x2m1 - a2 * y2m1;
        unsafe { *state = [s0_1_fin as f32, s0_2_fin as f32, s1_1_fin as f32, s1_2_fin as f32] };
    }

    pub(super) extern "win64" fn biquad_tdf2_2x(
        samples: *mut [f32; 256],
        b0: f32,
        b1: f32,
        b2: f32,
        a1: f32,
        a2: f32,
        state: *mut [f32; 4],
    ) {
        if samples.is_null() || state.is_null() {
            return;
        }
        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
            unsafe { biquad_tdf2_2x_avx2(samples, b0, b1, b2, a1, a2, state) };
            return;
        }
        unsafe { biquad_tdf2_2x_scalar(&mut *samples, b0, b1, b2, a1, a2, &mut *state) };
    }

    // ---- GO 0x055d6820: Attack/Release Envelope Follower ----

    #[inline]
    pub(super) fn env_coeff(time: f32) -> f32 {
        let t = time.max(f32::from_bits(0x3727_c5ac));
        let inv = 1.0f32 / t;
        let arg = (inv * f32::from_bits(0xb911_2323))
            .clamp(f32::from_bits(0xc2fd_ffff), f32::from_bits(0x4301_0000));
        let n = (arg - 0.5).round_ties_even() as i32;
        let f = arg - (n as f32);
        let poly = (((f32::from_bits(0x3c5d_be69) * f + f32::from_bits(0x3d55_09f9)) * f
            + f32::from_bits(0x3e77_3cc5))
            * f
            + f32::from_bits(0x3f31_68b3))
            * f
            + f32::from_bits(0x3f80_0016);
        poly * f32::from_bits(((n << 23).wrapping_add(0x3f80_0000u32 as i32)) as u32)
    }

    const ENV_FLUSH_THRESH: f32 = f32::from_bits(0x2338_77aa);

    pub(super) fn env_follower_scalar(
        samples: &mut [f32; 256],
        attack_time: f32,
        release_time: f32,
        state: &mut [f32; 4],
    ) {
        let c_att = env_coeff(attack_time);
        let c_rel = env_coeff(release_time);
        let mut prev = state[0];
        for s in samples.iter_mut() {
            let x = *s;
            let c = if x <= prev { c_rel } else { c_att };
            prev = (prev - x) * c + x;
            *s = if prev >= ENV_FLUSH_THRESH { prev } else { 0.0 };
        }
        *state = [prev; 4];
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    pub(super) unsafe fn env_follower_avx2(
        samples: *mut [f32; 256],
        attack_time: f32,
        release_time: f32,
        state: *mut [f32; 4],
    ) {
        use std::arch::x86_64::*;

        let c_att = env_coeff(attack_time);
        let c_rel = env_coeff(release_time);
        let mut prev = unsafe { (*state)[0] };

        let zero_v = _mm256_setzero_ps();
        let thresh_v = _mm256_set1_ps(ENV_FLUSH_THRESH);
        let idx_s1 = _mm256_set_epi32(6, 5, 4, 3, 2, 1, 0, 0);
        let idx_s2 = _mm256_set_epi32(5, 4, 3, 2, 1, 0, 0, 0);
        let idx_s4 = _mm256_set_epi32(3, 2, 1, 0, 0, 0, 0, 0);
        let mask_s1 = _mm256_castsi256_ps(_mm256_set_epi32(-1, -1, -1, -1, -1, -1, -1, 0));
        let mask_s2 = _mm256_castsi256_ps(_mm256_set_epi32(-1, -1, -1, -1, -1, -1, 0, 0));
        let mask_s4 = _mm256_castsi256_ps(_mm256_set_epi32(-1, -1, -1, -1, 0, 0, 0, 0));

        // Precompute Kogge-Stone gain powers for both coefficients.
        #[inline(always)]
        fn ks_gains(c: f32) -> (f32, f32, f32, [f32; 8]) {
            let c2 = c * c;
            let c4 = c2 * c2;
            let c3 = c2 * c;
            let c5 = c4 * c;
            let c6 = c4 * c2;
            let c7 = c6 * c;
            let c8 = c4 * c4;
            (c2, c4, c8, [c, c2, c3, c4, c5, c6, c7, c8])
        }
        let att_ks = ks_gains(c_att);
        let rel_ks = ks_gains(c_rel);

        let base_ptr = samples as *mut f32;
        for blk in 0..32usize {
            let p = unsafe { base_ptr.add(blk * 8) };
            let x_v = unsafe { _mm256_loadu_ps(p) };
            let x_i = _mm256_castps_si256(x_v);

            // Fast silence skip: prev == 0 and all 8 input samples are +0.0/-0.0.
            if prev == 0.0 && _mm256_testz_si256(x_i, _mm256_set1_epi32(0x7fff_ffff)) != 0 {
                unsafe { _mm256_storeu_ps(p, zero_v) };
                continue;
            }

            let use_rel = _mm256_cvtss_f32(x_v) <= prev;
            let (c, (c2, c4, _c8, c_pow)) = if use_rel { (c_rel, rel_ks) } else { (c_att, att_ks) };

            let c_v = _mm256_set1_ps(c);
            let omc_v = _mm256_set1_ps(1.0 - c);
            // Kogge-Stone parallel prefix for y[k] = c * y[k-1] + (1 - c) * x[k].
            let b0 = _mm256_mul_ps(x_v, omc_v);
            let b1 = _mm256_fmadd_ps(c_v, _mm256_and_ps(_mm256_permutevar8x32_ps(b0, idx_s1), mask_s1), b0);
            let b2 = _mm256_fmadd_ps(_mm256_set1_ps(c2), _mm256_and_ps(_mm256_permutevar8x32_ps(b1, idx_s2), mask_s2), b1);
            let b3 = _mm256_fmadd_ps(_mm256_set1_ps(c4), _mm256_and_ps(_mm256_permutevar8x32_ps(b2, idx_s4), mask_s4), b2);
            let cpow_v = unsafe { _mm256_loadu_ps(c_pow.as_ptr()) };
            let y_spec = _mm256_fmadd_ps(cpow_v, _mm256_set1_ps(prev), b3);

            // Verify all 8 lanes match the speculated branch decision.
            let y_prev = _mm256_blend_ps::<0x01>(_mm256_permutevar8x32_ps(y_spec, idx_s1), _mm256_set1_ps(prev));
            let cmp = if use_rel {
                _mm256_cmp_ps::<_CMP_LE_OQ>(x_v, y_prev)
            } else {
                _mm256_cmp_ps::<_CMP_GT_OQ>(x_v, y_prev)
            };
            let ok = _mm256_movemask_ps(cmp) == 0xff;
            if ok {
                let flush_mask = _mm256_cmp_ps::<_CMP_GE_OQ>(y_spec, thresh_v);
                let out_v = _mm256_and_ps(y_spec, flush_mask);
                unsafe { _mm256_storeu_ps(p, out_v) };
                let hi = _mm256_extractf128_ps::<1>(y_spec);
                prev = _mm_cvtss_f32(_mm_shuffle_ps::<0xFF>(hi, hi));
            } else {
                // Transition block: exact branchless scalar recurrence.
                let mut x_arr = [0.0f32; 8];
                unsafe { _mm256_storeu_ps(x_arr.as_mut_ptr(), x_v) };
                for i in 0..8 {
                    let x = x_arr[i];
                    let ci = if x <= prev { c_rel } else { c_att };
                    prev = (prev - x) * ci + x;
                    unsafe { *p.add(i) = if prev >= ENV_FLUSH_THRESH { prev } else { 0.0 } };
                }
            }
        }
        unsafe { *state = [prev; 4] };
    }

    pub(super) extern "win64" fn env_follower(
        samples: *mut [f32; 256],
        attack_time: f32,
        release_time: f32,
        state: *mut [f32; 4],
    ) {
        if samples.is_null() || state.is_null() {
            return;
        }
        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
            unsafe { env_follower_avx2(samples, attack_time, release_time, state) };
            return;
        }
        unsafe { env_follower_scalar(&mut *samples, attack_time, release_time, &mut *state) };
    }

    // ---- GO 0x04da0190: Quadratic Bezier Curve Evaluator ----

    pub(super) fn bezier_curve_scalar(curve: *const u8, x: f32) -> f32 {
        if curve.is_null() {
            return 0.0;
        }
        // SAFETY: verified layout `+0x10: u32 N`, `+0x14: [Knot; N]`, `+0x18 + N*8: [Ctrl; N-1]`.
        unsafe {
            let n = curve.add(0x10).cast::<u32>().read() as usize;
            if n == 0 {
                return 0.0;
            }
            let knots = curve.add(0x14).cast::<[f32; 2]>();
            let k0 = *knots;
            if k0[0] >= x {
                return k0[1];
            }
            let kn = *knots.add(n - 1);
            if x >= kn[0] {
                return kn[1];
            }
            let xc = if x > kn[0] { kn[0] } else { x };
            let xc = if k0[0] > xc { k0[0] } else { xc };

            let mut idx = n - 1;
            if n > 1 {
                for i in 1..n {
                    let kx = (*knots.add(i))[0];
                    if kx > xc {
                        idx = i;
                        break;
                    }
                }
            } else {
                idx = 1;
            }
            let p1 = *knots.add(idx);
            let p0 = *knots.add(idx - 1);
            if p1[0] == p0[0] {
                return if p1[0] > xc { p0[1] } else { p1[1] };
            }
            let ctrls = curve.add(0x18 + n * 8).cast::<[f32; 2]>();
            let c = *ctrls.add(idx - 1);
            let eps = f32::from_bits(0x3586_37bd);
            let d0 = p1[0] - p0[0];
            let denom0 = if eps > d0 { eps } else { d0 };
            let t = (xc - p0[0]) / denom0;
            let ax = (c[0] - p0[0]).mul_add(t, p0[0]);
            let bx = (p1[0] - c[0]).mul_add(t, c[0]);
            let d1 = bx - ax;
            let denom1 = if eps > d1 { eps } else { d1 };
            let raw_u = (xc - ax) / denom1;
            let u = if raw_u > 1.0 { 1.0 } else { raw_u };
            let u = if 0.0 > raw_u { 0.0 } else { u };
            let ay = (c[1] - p0[1]).mul_add(t, p0[1]);
            let by = (p1[1] - c[1]).mul_add(t, c[1]);
            (by - ay).mul_add(u, ay)
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    pub(super) unsafe fn bezier_curve_avx2(curve: *const u8, x: f32) -> f32 {
        use std::arch::x86_64::*;

        if curve.is_null() {
            return 0.0;
        }
        unsafe {
            let n = curve.add(0x10).cast::<u32>().read() as usize;
            if n == 0 {
                return 0.0;
            }
            let knots = curve.add(0x14).cast::<[f32; 2]>();
            let k0 = *knots;
            if k0[0] >= x {
                return k0[1];
            }
            let kn = *knots.add(n - 1);
            if x >= kn[0] {
                return kn[1];
            }
            let xc = if x > kn[0] { kn[0] } else { x };
            let xc = if k0[0] > xc { k0[0] } else { xc };

            let mut idx = n - 1;
            if n > 1 {
                // AVX2 4-knot scan: each knot is 8 bytes (x at lane 0, 2, 4, 6).
                let xc_v = _mm256_set1_ps(xc);
                let mut i = 1usize;
                let mut found = false;
                while i + 4 <= n {
                    let raw = _mm256_loadu_ps(knots.add(i).cast::<f32>());
                    let cmp = _mm256_cmp_ps::<_CMP_GT_OQ>(raw, xc_v);
                    let mask = (_mm256_movemask_ps(cmp) as u32) & 0x55; // lanes 0, 2, 4, 6
                    if mask != 0 {
                        idx = i + (mask.trailing_zeros() as usize) / 2;
                        found = true;
                        break;
                    }
                    i += 4;
                }
                if !found {
                    while i < n {
                        if (*knots.add(i))[0] > xc {
                            idx = i;
                            break;
                        }
                        i += 1;
                    }
                }
            } else {
                idx = 1;
            }

            let p1 = *knots.add(idx);
            let p0 = *knots.add(idx - 1);
            if p1[0] == p0[0] {
                return if p1[0] > xc { p0[1] } else { p1[1] };
            }
            let ctrls = curve.add(0x18 + n * 8).cast::<[f32; 2]>();
            let c = *ctrls.add(idx - 1);
            let eps = f32::from_bits(0x3586_37bd);
            let d0 = p1[0] - p0[0];
            let denom0 = if eps > d0 { eps } else { d0 };
            let t = (xc - p0[0]) / denom0;
            let ax = (c[0] - p0[0]).mul_add(t, p0[0]);
            let bx = (p1[0] - c[0]).mul_add(t, c[0]);
            let d1 = bx - ax;
            let denom1 = if eps > d1 { eps } else { d1 };
            let raw_u = (xc - ax) / denom1;
            let u = if raw_u > 1.0 { 1.0 } else { raw_u };
            let u = if 0.0 > raw_u { 0.0 } else { u };
            let ay = (c[1] - p0[1]).mul_add(t, p0[1]);
            let by = (p1[1] - c[1]).mul_add(t, c[1]);
            (by - ay).mul_add(u, ay)
        }
    }

    pub(super) extern "win64" fn bezier_curve(curve: *const u8, x: f32) -> f32 {
        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
            return unsafe { bezier_curve_avx2(curve, x) };
        }
        bezier_curve_scalar(curve, x)
    }

    // ---- GO 0x04db5c90: Branchless u32 Table Binary Search ----

    pub(super) extern "win64" fn u32_table_bsearch(table: *const u8, key: u32) -> i32 {
        if table.is_null() {
            return -1;
        }
        // SAFETY: verified layout `+0x08: i32 count`, `+0x0C: [[u32; 2]; count]`.
        unsafe {
            let count = table.add(0x08).cast::<i32>().read();
            if count <= 0 {
                return -1;
            }
            let entries = table.add(0x0c).cast::<[u32; 2]>();
            let mut base = 0usize;
            let mut len = count as usize;
            while len > 1 {
                let half = len / 2;
                let mid = base + half;
                let mk = (*entries.add(mid))[0];
                base = if mk <= key { mid } else { base };
                len -= half;
            }
            if (*entries.add(base))[0] == key {
                base as i32
            } else {
                -1
            }
        }
    }

    // ---- GO 0x04dcd260: Delay Tap Pointer Update + AVX2 f32->i16 Quantize ----

    pub(super) unsafe fn delay_tap_quantize_with_global(
        obj: *mut u8,
        samples: *const [f32; 256],
        tap_ptrs: *mut [*mut i16; 22],
    ) {
        if obj.is_null() || samples.is_null() || tap_ptrs.is_null() {
            return;
        }
        // SAFETY: verified offsets from `0x04dcd260` and `0x04dcd540`.
        unsafe {
            let buf = obj.add(0x5e0).cast::<*mut i16>().read();
            let write_pos = obj.add(0x5e8).cast::<u32>().read();
            let delays = obj.add(0x5b4).cast::<u16>();
            for k in 0..22usize {
                let d = *delays.add(k) as u32;
                let ptr = if d == 0xffff {
                    std::ptr::null_mut()
                } else {
                    let idx = write_pos.wrapping_sub(d).wrapping_add(0x1200) % 0x1200;
                    if idx >= 0x1101 {
                        std::ptr::null_mut()
                    } else {
                        buf.add(idx as usize)
                    }
                };
                (*tap_ptrs)[k] = ptr;
            }
            obj.add(0x0a6).write(0u8);
            let next = if write_pos.wrapping_add(0x100) <= 0x1200 {
                let dst = buf.add(write_pos as usize);
                let src = samples.cast::<f32>();
                #[cfg(target_arch = "x86_64")]
                if is_x86_feature_detected!("avx2") {
                    quantize_256_avx2(src, dst);
                } else {
                    quantize_256_scalar(src, dst);
                }
                #[cfg(not(target_arch = "x86_64"))]
                quantize_256_scalar(src, dst);
                obj.add(0x5e8).cast::<u32>().read().wrapping_add(0x100)
            } else {
                write_pos.wrapping_add(0x100)
            };
            obj.add(0x5e8).cast::<u32>().write(if next < 0x1200 { next } else { 0 });
        }
    }

    #[inline]
    unsafe fn quantize_256_scalar(src: *const f32, dst: *mut i16) {
        for i in 0..256usize {
            let v = unsafe { *src.add(i) } * 32767.0f32;
            let q = v.round_ties_even();
            let ci = if q >= 32767.0 {
                32767i16
            } else if q <= -32768.0 {
                -32768i16
            } else if q.is_nan() {
                i16::MIN
            } else {
                q as i32 as i16
            };
            unsafe { *dst.add(i) = ci };
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn quantize_256_avx2(src: *const f32, dst: *mut i16) {
        use std::arch::x86_64::*;
        let scale = _mm256_set1_ps(32767.0);
        for i in (0..256usize).step_by(16) {
            unsafe {
                let a = _mm256_cvtps_epi32(_mm256_mul_ps(_mm256_loadu_ps(src.add(i)), scale));
                let b = _mm256_cvtps_epi32(_mm256_mul_ps(_mm256_loadu_ps(src.add(i + 8)), scale));
                let packed = _mm256_permute4x64_epi64::<0xD8>(_mm256_packs_epi32(a, b));
                _mm256_storeu_si256(dst.add(i).cast::<__m256i>(), packed);
            }
        }
    }

    pub(super) extern "win64" fn delay_tap_quantize(obj: *mut u8, samples: *const [f32; 256]) {
        let base = GAME_BASE.load(std::sync::atomic::Ordering::Acquire);
        if base == 0 {
            return;
        }
        let tap_ptrs = (base + 0x09ae_b580) as *mut [*mut i16; 22];
        unsafe { delay_tap_quantize_with_global(obj, samples, tap_ptrs) };
    }

    // ---- GO 0x04dcd580: 1-Pole IIR Filter (AVX2 Kogge-Stone) ----

    pub(super) fn onepole_iir_scalar(
        samples: &mut [f32; 256],
        b0: f32,
        a1: f32,
        state: &mut [f32; 4],
    ) {
        let mut prev = state[0];
        for s in samples.iter_mut() {
            let y = b0 * (*s) - a1 * prev;
            *s = y;
            prev = y;
        }
        *state = [prev; 4];
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    pub(super) unsafe fn onepole_iir_avx2(
        samples: *mut [f32; 256],
        b0: f32,
        a1: f32,
        state: *mut [f32; 4],
    ) {
        use std::arch::x86_64::*;

        let p = -a1;
        let p2 = p * p;
        let p3 = p2 * p;
        let p4 = p2 * p2;
        let p5 = p4 * p;
        let p6 = p4 * p2;
        let p7 = p6 * p;
        let p8 = p4 * p4;
        let ppow = [p, p2, p3, p4, p5, p6, p7, p8];
        let ppow_v = unsafe { _mm256_loadu_ps(ppow.as_ptr()) };

        let b0_v = _mm256_set1_ps(b0);
        let p_v = _mm256_set1_ps(p);
        let p2_v = _mm256_set1_ps(p2);
        let p4_v = _mm256_set1_ps(p4);
        let idx_s1 = _mm256_set_epi32(6, 5, 4, 3, 2, 1, 0, 0);
        let idx_s2 = _mm256_set_epi32(5, 4, 3, 2, 1, 0, 0, 0);
        let idx_s4 = _mm256_set_epi32(3, 2, 1, 0, 0, 0, 0, 0);
        let mask_s1 = _mm256_castsi256_ps(_mm256_set_epi32(-1, -1, -1, -1, -1, -1, -1, 0));
        let mask_s2 = _mm256_castsi256_ps(_mm256_set_epi32(-1, -1, -1, -1, -1, -1, 0, 0));
        let mask_s4 = _mm256_castsi256_ps(_mm256_set_epi32(-1, -1, -1, -1, 0, 0, 0, 0));

        let mut prev = unsafe { (*state)[0] };
        let base_ptr = samples as *mut f32;
        for blk in 0..32usize {
            let ptr = unsafe { base_ptr.add(blk * 8) };
            let x_v = unsafe { _mm256_loadu_ps(ptr) };
            let s0 = _mm256_mul_ps(x_v, b0_v);
            let s1 = _mm256_fmadd_ps(p_v, _mm256_and_ps(_mm256_permutevar8x32_ps(s0, idx_s1), mask_s1), s0);
            let s2 = _mm256_fmadd_ps(p2_v, _mm256_and_ps(_mm256_permutevar8x32_ps(s1, idx_s2), mask_s2), s1);
            let s3 = _mm256_fmadd_ps(p4_v, _mm256_and_ps(_mm256_permutevar8x32_ps(s2, idx_s4), mask_s4), s2);
            let y_v = _mm256_fmadd_ps(ppow_v, _mm256_set1_ps(prev), s3);
            unsafe { _mm256_storeu_ps(ptr, y_v) };
            let hi = _mm256_extractf128_ps::<1>(y_v);
            prev = _mm_cvtss_f32(_mm_shuffle_ps::<0xFF>(hi, hi));
        }
        unsafe { *state = [prev; 4] };
    }

    pub(super) extern "win64" fn onepole_iir(
        samples: *mut [f32; 256],
        b0: f32,
        a1: f32,
        state: *mut [f32; 4],
    ) {
        if samples.is_null() || state.is_null() {
            return;
        }
        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
            unsafe { onepole_iir_avx2(samples, b0, a1, state) };
            return;
        }
        unsafe { onepole_iir_scalar(&mut *samples, b0, a1, &mut *state) };
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe extern "win64" fn biquad_df1_avx2_entry(
        samples: *mut [f32; 256],
        b0: f32,
        b1: f32,
        b2: f32,
        a1: f32,
        a2: f32,
        state: *mut [f32; 4],
    ) {
        if samples.is_null() || state.is_null() {
            return;
        }
        unsafe { biquad_df1_avx2(samples, b0, b1, b2, a1, a2, state) };
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe extern "win64" fn biquad_tdf2_2x_avx2_entry(
        samples: *mut [f32; 256],
        b0: f32,
        b1: f32,
        b2: f32,
        a1: f32,
        a2: f32,
        state: *mut [f32; 4],
    ) {
        if samples.is_null() || state.is_null() {
            return;
        }
        unsafe { biquad_tdf2_2x_avx2(samples, b0, b1, b2, a1, a2, state) };
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe extern "win64" fn env_follower_avx2_entry(
        samples: *mut [f32; 256],
        attack_time: f32,
        release_time: f32,
        state: *mut [f32; 4],
    ) {
        if samples.is_null() || state.is_null() {
            return;
        }
        unsafe { env_follower_avx2(samples, attack_time, release_time, state) };
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe extern "win64" fn bezier_curve_avx2_entry(curve: *const u8, x: f32) -> f32 {
        unsafe { bezier_curve_avx2(curve, x) }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe extern "win64" fn delay_tap_quantize_avx2_entry(obj: *mut u8, samples: *const [f32; 256]) {
        let base = GAME_BASE.load(std::sync::atomic::Ordering::Acquire);
        if base == 0 || obj.is_null() || samples.is_null() {
            return;
        }
        let tap_ptrs = (base + 0x09ae_b580) as *mut [*mut i16; 22];
        unsafe {
            let buf = obj.add(0x5e0).cast::<*mut i16>().read();
            let write_pos = obj.add(0x5e8).cast::<u32>().read();
            let delays = obj.add(0x5b4).cast::<u16>();
            for k in 0..22usize {
                let d = delays.add(k).read() as u32;
                let ptr = if d == 0xffff {
                    std::ptr::null_mut()
                } else {
                    let idx = write_pos.wrapping_sub(d).wrapping_add(0x1200) % 0x1200;
                    if idx >= 0x1101 {
                        std::ptr::null_mut()
                    } else {
                        buf.add(idx as usize)
                    }
                };
                (*tap_ptrs)[k] = ptr;
            }
            obj.add(0x0a6).write(0u8);
            let next = if write_pos.wrapping_add(0x100) <= 0x1200 {
                let dst = buf.add(write_pos as usize);
                quantize_256_avx2(samples.cast::<f32>(), dst);
                obj.add(0x5e8).cast::<u32>().read().wrapping_add(0x100)
            } else {
                write_pos.wrapping_add(0x100)
            };
            obj.add(0x5e8).cast::<u32>().write(if next < 0x1200 { next } else { 0 });
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe extern "win64" fn onepole_iir_avx2_entry(
        samples: *mut [f32; 256],
        b0: f32,
        a1: f32,
        state: *mut [f32; 4],
    ) {
        if samples.is_null() || state.is_null() {
            return;
        }
        unsafe { onepole_iir_avx2(samples, b0, a1, state) };
    }

    pub fn install(blake3_hex: &str, base: usize) {
        let Some(w) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.w13) else {
            return;
        };
        GAME_BASE.store(base, std::sync::atomic::Ordering::Release);

        if super::opt_game_hook_enabled("VIVIVI_W13_PATCHES") {
            let mut nt_ok = 0usize;
            for &rva in w.mix_zero_vmovntps_rvas {
                let p = vivivi_game::hooks::Patch {
                    rva: rva - 2,
                    old: &[0xC5, 0xFC, 0x2B],
                    new: &[0xC5, 0xFC, 0x29],
                };
                // SAFETY: exact verified bytes checked inside `vivivi_loader::patch`.
                if unsafe { vivivi_loader::patch(base + p.rva, p.old, p.new) }.is_ok() {
                    nt_ok += 1;
                } else {
                    tracing::warn!("hook: w13 mix_zero vmovntps at title+{:#x} skipped (mismatch)", rva);
                }
            }
            tracing::info!("hook: w13 mix_zero vmovntps->vmovaps {nt_ok}/{} applied", w.mix_zero_vmovntps_rvas.len());
            super::apply_w13_patch(base, "mix_zero_sfence", &w.mix_zero_sfence);
            super::apply_w13_patch(base, "resampler_vmovntps", &w.resampler_vmovntps);
        }

        if !super::opt_game_hook_enabled("VIVIVI_W13_AUDIO_HOOKS") {
            return;
        }
        #[cfg(target_arch = "x86_64")]
        let has_avx2_fma = is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma");
        #[cfg(not(target_arch = "x86_64"))]
        let has_avx2_fma = false;
        #[cfg(target_arch = "x86_64")]
        let (f_df1, f_tdf2, f_env, f_bez, f_delay, f_1p) = if has_avx2_fma {
            (
                biquad_df1_avx2_entry as *const () as usize,
                biquad_tdf2_2x_avx2_entry as *const () as usize,
                env_follower_avx2_entry as *const () as usize,
                bezier_curve_avx2_entry as *const () as usize,
                delay_tap_quantize_avx2_entry as *const () as usize,
                onepole_iir_avx2_entry as *const () as usize,
            )
        } else {
            (
                biquad_df1 as *const () as usize,
                biquad_tdf2_2x as *const () as usize,
                env_follower as *const () as usize,
                bezier_curve as *const () as usize,
                delay_tap_quantize as *const () as usize,
                onepole_iir as *const () as usize,
            )
        };
        #[cfg(not(target_arch = "x86_64"))]
        let (f_df1, f_tdf2, f_env, f_bez, f_delay, f_1p) = (
            biquad_df1 as *const () as usize,
            biquad_tdf2_2x as *const () as usize,
            env_follower as *const () as usize,
            bezier_curve as *const () as usize,
            delay_tap_quantize as *const () as usize,
            onepole_iir as *const () as usize,
        );
        let detours: [(&str, vivivi_game::hooks::Function, usize, &AtomicUsize); 7] = [
            ("biquad_df1", w.biquad_df1, f_df1, &ORIG_BIQUAD_DF1),
            ("biquad_tdf2_2x", w.biquad_tdf2_2x, f_tdf2, &ORIG_BIQUAD_TDF2_2X),
            ("env_follower", w.env_follower, f_env, &ORIG_ENV_FOLLOWER),
            ("bezier_curve", w.bezier_curve, f_bez, &ORIG_BEZIER_CURVE),
            ("u32_table_bsearch", w.u32_table_bsearch, u32_table_bsearch as *const () as usize, &ORIG_U32_BSEARCH),
            ("delay_tap_quantize", w.delay_tap_quantize, f_delay, &ORIG_DELAY_TAP),
            ("onepole_iir", w.onepole_iir, f_1p, &ORIG_ONEPOLE_IIR),
        ];
        for (name, f, hook, slot) in detours {
            match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, slot) } {
                Ok(()) => tracing::info!("hook: w13 {name} at title+{:#x} placed (VIVIVI_W13_AUDIO_HOOKS)", f.rva),
                Err(e) => tracing::warn!("hook: w13 {name} at title+{:#x} not placed: {e}", f.rva),
            }
        }
    }
}

pub fn wave13_audio(blake3_hex: &str, base: usize) {
    wave13_audio_hook::install(blake3_hex, base);
}

// ---------------------------------------------------------------------------
// Wave 13A Batch B — Multi-Thread Job/Core (3 detours + 2 patches = 5 functions)
// ---------------------------------------------------------------------------

mod wave13_jobs_hook {
    use std::sync::atomic::{AtomicUsize, Ordering};

    static ORIG_SCHED_PICK: AtomicUsize = AtomicUsize::new(0);
    static ORIG_TRACKER_INSERT: AtomicUsize = AtomicUsize::new(0);
    static ORIG_SWISSTABLE: AtomicUsize = AtomicUsize::new(0);
    static GAME_BASE: AtomicUsize = AtomicUsize::new(0);

    // ---- GO 0x04e53ef0: Job Scheduler Ready-Bit Pick & Ripple-Carry Decrement ----

    const PLANE_OFFSETS: [usize; 7] = [0x310, 0x530, 0x750, 0x970, 0xb90, 0xdb0, 0xfd0];
    const PLANE_BYTES: usize = 0x220; // 17 × 32B (16B-aligned only -> unaligned AVX2!)

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn merge_blocked_avx2(graph: *mut u8) {
        use std::arch::x86_64::*;
        unsafe {
            let base_p = graph.add(0x11f0);
            let merged_p = graph.add(0x1410);
            let extra_p = graph.add(0x1630);
            for off in (0..PLANE_BYTES).step_by(32) {
                let b = _mm256_loadu_si256(base_p.add(off).cast::<__m256i>());
                let e = _mm256_loadu_si256(extra_p.add(off).cast::<__m256i>());
                _mm256_storeu_si256(merged_p.add(off).cast::<__m256i>(), _mm256_or_si256(b, e));
            }
            graph.add(0x1850).write(0u8);
        }
    }

    #[inline]
    pub(super) unsafe fn merge_blocked_avx2_or_scalar(graph: *mut u8) {
        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("avx2") {
            unsafe { merge_blocked_avx2(graph) };
            return;
        }
        unsafe {
            let base_p = graph.add(0x11f0);
            let merged_p = graph.add(0x1410);
            let extra_p = graph.add(0x1630);
            for off in (0..PLANE_BYTES).step_by(8) {
                let b = base_p.add(off).cast::<u64>().read();
                let e = extra_p.add(off).cast::<u64>().read();
                merged_p.add(off).cast::<u64>().write(b | e);
            }
            graph.add(0x1850).write(0u8);
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn ripple_update_planes_avx2(graph: *mut u8, row: *const u8) {
        use std::arch::x86_64::*;
        unsafe {
            for off in (0..PLANE_BYTES).step_by(32) {
                let r = _mm256_loadu_si256(row.add(off).cast::<__m256i>());
                if _mm256_testz_si256(r, r) != 0 {
                    continue;
                }
                let p0_ptr = graph.add(PLANE_OFFSETS[0] + off).cast::<__m256i>();
                let p0 = _mm256_loadu_si256(p0_ptr);
                let mut d = _mm256_xor_si256(p0, r);
                let mut carry = _mm256_and_si256(p0, r);
                _mm256_storeu_si256(p0_ptr, d);
                let mut acc = d;
                for k in 1..6usize {
                    let pk_ptr = graph.add(PLANE_OFFSETS[k] + off).cast::<__m256i>();
                    let pk = _mm256_loadu_si256(pk_ptr);
                    d = _mm256_xor_si256(pk, carry);
                    carry = _mm256_and_si256(pk, carry);
                    _mm256_storeu_si256(pk_ptr, d);
                    acc = _mm256_or_si256(acc, d);
                }
                let p6_ptr = graph.add(PLANE_OFFSETS[6] + off).cast::<__m256i>();
                let p6_new = _mm256_xor_si256(_mm256_loadu_si256(p6_ptr), carry);
                _mm256_storeu_si256(p6_ptr, p6_new);
                acc = _mm256_or_si256(acc, p6_new);
                _mm256_storeu_si256(graph.add(0x11f0 + off).cast::<__m256i>(), acc);
            }
        }
    }

    #[inline]
    pub(super) unsafe fn ripple_update_planes(graph: *mut u8, row: *const u8) {
        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("avx2") {
            unsafe { ripple_update_planes_avx2(graph, row) };
            return;
        }
        unsafe {
            for off in (0..PLANE_BYTES).step_by(8) {
                let r = row.add(off).cast::<u64>().read();
                if r == 0 {
                    continue;
                }
                let p0_ptr = graph.add(PLANE_OFFSETS[0] + off).cast::<u64>();
                let p0 = p0_ptr.read();
                let mut d = p0 ^ r;
                let mut carry = p0 & r;
                p0_ptr.write(d);
                let mut acc = d;
                for k in 1..6usize {
                    let pk_ptr = graph.add(PLANE_OFFSETS[k] + off).cast::<u64>();
                    let pk = pk_ptr.read();
                    d = pk ^ carry;
                    carry &= pk;
                    pk_ptr.write(d);
                    acc |= d;
                }
                let p6_ptr = graph.add(PLANE_OFFSETS[6] + off).cast::<u64>();
                let p6_new = p6_ptr.read() ^ carry;
                p6_ptr.write(p6_new);
                acc |= p6_new;
                graph.add(0x11f0 + off).cast::<u64>().write(acc);
            }
        }
    }

    #[inline]
    pub(super) unsafe fn init_sched_tmp(tmp: &mut [u8; 0xaa0], graph: *mut u8) {
        let p = tmp.as_mut_ptr();
        unsafe {
            p.add(0x000).cast::<u64>().write(0x78);
            p.add(0x008).cast::<*mut u8>().write(p.add(0x010));
            p.add(0x3d0).cast::<u64>().write(0x78);
            p.add(0x3d8).cast::<*mut u8>().write(p.add(0x3e0));
            p.add(0x458).cast::<u64>().write(0x40);
            p.add(0x460).cast::<*mut u8>().write(p.add(0x468));
            p.add(0x668).cast::<u64>().write(0x40);
            p.add(0x670).cast::<*mut u8>().write(p.add(0x678));
            p.add(0x878).cast::<u64>().write(0x40);
            p.add(0x880).cast::<*mut u8>().write(p.add(0x888));
            p.add(0xa88).cast::<u64>().write(0);
            p.add(0xa90).cast::<*mut u8>().write(graph);
            p.add(0xa98).write(0u8);
        }
    }

    pub(super) unsafe fn job_scheduler_pick_with_cbs(
        graph: *mut u8,
        out_list: *mut u8,
        opt_inline: *mut *mut u8,
        min_prio: i32,
        target_queue: u32,
        cb_f890: unsafe extern "system" fn(*mut u8, *mut u8),
        cb_3760: unsafe extern "system" fn(*mut u8, *mut u8, usize),
        cb_60b0: unsafe extern "system" fn(*mut u8, u32, u32, u32),
        cb_47d0: unsafe extern "system" fn(*mut u8),
    ) {
        if graph.is_null() {
            return;
        }
        unsafe {
            if !opt_inline.is_null() {
                *opt_inline = std::ptr::null_mut();
            }
            loop {
                let use_extra = graph.add(0x1851).read() == 1;
                let blocked_ptr = if use_extra {
                    if graph.add(0x1850).read() == 1 {
                        merge_blocked_avx2_or_scalar(graph);
                    }
                    graph.add(0x1410)
                } else {
                    graph.add(0x11f0)
                };
                let queued_count = graph.add(0x1a94).cast::<u16>().read();
                let idx = if queued_count >= 2 {
                    let min_i = graph.add(0x1a90).cast::<u16>().read() as usize;
                    let max_i = graph.add(0x1a92).cast::<u16>().read() as usize;
                    let w0 = min_i >> 6;
                    let w1 = max_i >> 6;
                    if w0 > w1 {
                        return;
                    }
                    let mut found: Option<usize> = None;
                    for w in w0..=w1 {
                        let q = graph.add(0x1870 + w * 8).cast::<u64>().read();
                        let b = blocked_ptr.add(w * 8).cast::<u64>().read();
                        let ready = q & !b;
                        if ready != 0 {
                            found = Some((w << 6) | (ready.leading_zeros() as usize));
                            break;
                        }
                    }
                    let Some(i) = found else { return };
                    i
                } else if queued_count == 1 {
                    let min_i = graph.add(0x1a90).cast::<u16>().read() as usize;
                    let max_i = graph.add(0x1a92).cast::<u16>().read() as usize;
                    if min_i != max_i {
                        let w0 = min_i >> 6;
                        let w1 = max_i >> 6;
                        if w0 > w1 {
                            return;
                        }
                        let mut found: Option<usize> = None;
                        for w in w0..=w1 {
                            let q = graph.add(0x1870 + w * 8).cast::<u64>().read();
                            let b = blocked_ptr.add(w * 8).cast::<u64>().read();
                            let ready = q & !b;
                            if ready != 0 {
                                found = Some((w << 6) | (ready.leading_zeros() as usize));
                                break;
                            }
                        }
                        let Some(i) = found else { return };
                        i
                    } else {
                        let w = min_i >> 6;
                        let bit = 63 - (min_i & 63);
                        let b = blocked_ptr.add(w * 8).cast::<u64>().read();
                        if ((b >> bit) & 1) != 0 {
                            return;
                        }
                        min_i
                    }
                } else {
                    return;
                };

                let nodes = graph.add(0x1ab0).cast::<*const *mut u8>().read();
                let node = *nodes.add(idx);
                let prio_ovr = graph.add(0x1b38).cast::<i8>().read();
                let prio = if prio_ovr >= 0 {
                    prio_ovr as u8
                } else {
                    node.add(0xc8).read()
                };
                node.add(0x74).write(prio);

                if !opt_inline.is_null()
                    && (*opt_inline).is_null()
                    && (prio as i32) >= min_prio
                    && (node.add(0x73).read() as u32) == target_queue
                {
                    *opt_inline = node;
                } else if !out_list.is_null() {
                    let count = out_list.add(4).cast::<u32>().read();
                    out_list.add(4).cast::<u32>().write(count + 1);
                    out_list.add(8 + (count as usize) * 8).cast::<*mut u8>().write(node.add(0x68));
                }

                let adj = graph.add(0x1aa0).cast::<*const u8>().read();
                ripple_update_planes(graph, adj.add(idx * PLANE_BYTES));

                graph.add(0x1850).write(1u8);
                let qw = idx >> 6;
                let qbit = 63 - (idx & 63);
                let qp = graph.add(0x1870 + qw * 8).cast::<u64>();
                let qval = qp.read();
                if ((qval >> qbit) & 1) != 0 {
                    qp.write(qval & !(1u64 << qbit));
                    let qc = graph.add(0x1a94).cast::<u16>();
                    qc.write(qc.read().wrapping_sub(1));
                }

                if node.add(0xf8).read() == 1 {
                    cb_f890(graph, node);
                }
                if (node.add(0xd8).cast::<u32>().read() & 6) == 2 {
                    let mut tmp = [0u8; 0xaa0];
                    init_sched_tmp(&mut tmp, graph);
                    let tp = tmp.as_mut_ptr();
                    cb_3760(tp, node, 0);
                    cb_60b0(tp, 0, 7, 4);
                    cb_47d0(tp);
                }
            }
        }
    }

    extern "system" fn job_scheduler_pick(
        graph: *mut u8,
        out_list: *mut u8,
        opt_inline: *mut *mut u8,
        min_prio: i32,
        target_queue: u32,
    ) {
        let base = GAME_BASE.load(Ordering::Acquire);
        if base == 0 {
            return;
        }
        unsafe {
            let cb_f890 = std::mem::transmute(base + 0x0003_f890);
            let cb_3760 = std::mem::transmute(base + 0x04e5_3760);
            let cb_60b0 = std::mem::transmute(base + 0x0005_60b0);
            let cb_47d0 = std::mem::transmute(base + 0x04e5_47d0);
            job_scheduler_pick_with_cbs(
                graph, out_list, opt_inline, min_prio, target_queue,
                cb_f890, cb_3760, cb_60b0, cb_47d0,
            );
        }
    }

    // ---- GO 0x04f87700: Fast-Mod Hash Tracker Insert ----

    pub(super) unsafe fn tracker_insert_with_globals(
        tracker: *mut u8,
        delta: i64,
        g_buckets: *mut *mut *mut u8,
        g_cap: *mut u32,
        g_count: *mut u32,
        g_pool: *mut *mut u8,
        g_grow: *const u8,
        orig_fn: Option<unsafe extern "system" fn(*mut u8, i64)>,
    ) {
        unsafe {
            let key = tracker.add(8).cast::<u64>().read();
            if key == 0 {
                let p = tracker.cast::<*mut i64>().read();
                *p = (*p).wrapping_add(delta);
                return;
            }
            let cap = g_cap.read();
            if cap == 0 {
                if let Some(orig) = orig_fn {
                    orig(tracker, delta);
                }
                return;
            }
            let buckets = g_buckets.read();
            let idx = super::hash_fastmod_hook::fast_mod_u64(key, cap);
            let mut node = *buckets.add(idx);
            let mut found = std::ptr::null_mut();
            while !node.is_null() {
                if node.cast::<u64>().read() == key {
                    found = node;
                    break;
                }
                node = node.add(0x10).cast::<*mut u8>().read();
            }
            if found.is_null() {
                let new_cnt = g_count.read().wrapping_add(1);
                if new_cnt == cap && g_grow.read() != 0 {
                    if let Some(orig) = orig_fn {
                        orig(tracker, delta);
                    }
                    return;
                }
                let pool = g_pool.read();
                if pool.is_null() {
                    if let Some(orig) = orig_fn {
                        orig(tracker, delta);
                    }
                    return;
                }
                let head = pool.add(0x10).cast::<*mut u8>().read();
                if head.is_null() {
                    if let Some(orig) = orig_fn {
                        orig(tracker, delta);
                    }
                    return;
                }
                let next_free = head.cast::<*mut u8>().read();
                let old_bucket = *buckets.add(idx);
                pool.add(0x10).cast::<*mut u8>().write(next_free);
                let pool_used = pool.add(8).cast::<u32>();
                pool_used.write(pool_used.read().wrapping_add(1));
                g_count.write(new_cnt);

                head.cast::<u64>().write(key);
                head.add(8).cast::<*mut u8>().write(std::ptr::null_mut());
                head.add(0x10).cast::<*mut u8>().write(old_bucket);
                *buckets.add(idx) = head;
                found = head;
            }
            found.add(8).cast::<*mut u8>().write(tracker);
            let root = tracker.cast::<*mut u8>().read();
            if !root.is_null() {
                root.add(8).cast::<*mut u8>().write(tracker);
            }
            let mut cur = tracker.cast::<*mut u8>().read();
            while !cur.is_null() {
                let val_p = cur.cast::<i64>();
                val_p.write(val_p.read().wrapping_add(delta));
                cur = cur.add(0x10).cast::<*mut u8>().read();
            }
        }
    }

    extern "system" fn tracker_insert(tracker: *mut u8, delta: i64) {
        let base = GAME_BASE.load(Ordering::Acquire);
        let orig = ORIG_TRACKER_INSERT.load(Ordering::Acquire);
        let orig_fn = if orig != 0 {
            Some(unsafe { std::mem::transmute(orig) })
        } else {
            None
        };
        unsafe {
            tracker_insert_with_globals(
                tracker,
                delta,
                (base + 0x09e4_ea28) as *mut *mut *mut u8,
                (base + 0x09e4_ea30) as *mut u32,
                (base + 0x09e4_ea38) as *mut u32,
                (base + 0x09e4_ea40) as *mut *mut u8,
                (base + 0x09e4_ea48) as *const u8,
                orig_fn,
            );
        }
    }

    // ---- GO 0x0404d400: SSE SwissTable Lookup (Miss Fast Path) ----

    #[inline(always)]
    fn murmur3_fmix32(mut h: u32) -> u32 {
        h ^= h >> 16;
        h = h.wrapping_mul(0x85eb_ca6b);
        h ^= h >> 13;
        h = h.wrapping_mul(0xc2b2_ae35);
        h ^ (h >> 16)
    }

    /// Returns `Some(false)` on guaranteed SwissTable miss, `Some(true)` on key hit
    /// (caller delegates hit to `ORIG` or handles directly in tests).
    #[inline]
    pub(super) unsafe fn swisstable_probe(
        entity: *const u8,
        pool: *const u8,
        cap: u32,
        grps: *const u8,
    ) -> Option<u32> {
        if pool.is_null() || cap == 0 || grps.is_null() {
            return None;
        }
        unsafe {
            let pool_base = pool.cast::<u64>().read();
            let stride = pool.add(8).cast::<u32>().read();
            if stride == 0 {
                return None;
            }
            let delta = (entity as u64).wrapping_sub(pool_base);
            let slot_idx = if stride.is_power_of_two() {
                delta >> stride.trailing_zeros()
            } else {
                delta / (stride as u64)
            };
            let slot = (slot_idx as u32) & 0x1ffff;
            let gen_arr = pool.add(0x28).cast::<*const u32>().read();
            let key = (*gen_arr.add(slot as usize) & 0xfffe_0000) | slot;
            let h = murmur3_fmix32(key);
            let h2 = (h & 0x7f) as i8;
            let mask = cap.wrapping_sub(1);
            let mut g = h >> 7;

            #[cfg(target_arch = "x86_64")]
            {
                use std::arch::x86_64::*;
                let needle = _mm_set1_epi8(h2);
                let empty = _mm_set1_epi8(-128i8); // 0x80 ONLY!
                loop {
                    g &= mask;
                    let grp_ptr = grps.add((g as usize) * 0x110);
                    let ctrl = _mm_load_si128(grp_ptr.cast::<__m128i>());
                    let mut hit_mask = _mm_movemask_epi8(_mm_cmpeq_epi8(ctrl, needle)) as u32;
                    while hit_mask != 0 {
                        let lane = hit_mask.trailing_zeros() as usize;
                        hit_mask &= hit_mask - 1;
                        let cand = grp_ptr.add(0x10 + lane * 16).cast::<u32>().read();
                        if cand == key {
                            return Some(key);
                        }
                    }
                    let empty_mask = _mm_movemask_epi8(_mm_cmpeq_epi8(ctrl, empty)) as u32;
                    if empty_mask != 0 {
                        return None;
                    }
                    g = g.wrapping_add(1);
                }
            }
            #[cfg(not(target_arch = "x86_64"))]
            {
                loop {
                    g &= mask;
                    let grp_ptr = grps.add((g as usize) * 0x110);
                    let mut saw_empty = false;
                    for lane in 0..16usize {
                        let cb = grp_ptr.add(lane).cast::<i8>().read();
                        if cb == h2 && grp_ptr.add(0x10 + lane * 16).cast::<u32>().read() == key {
                            return Some(key);
                        }
                        if cb == -128i8 {
                            saw_empty = true;
                        }
                    }
                    if saw_empty {
                        return None;
                    }
                    g = g.wrapping_add(1);
                }
            }
        }
    }

    extern "system" fn swisstable_lookup(entity: *const u8, out_arr: *mut u8) -> u8 {
        let base = GAME_BASE.load(Ordering::Acquire);
        unsafe {
            let pool = ((base + 0x0a9e_c948) as *const *const u8).read();
            let cap = ((base + 0x0999_e580) as *const u32).read();
            let grps = ((base + 0x0999_e588) as *const *const u8).read();
            if swisstable_probe(entity, pool, cap, grps).is_none() {
                return 0;
            }
            let orig: extern "system" fn(*const u8, *mut u8) -> u8 =
                std::mem::transmute(ORIG_SWISSTABLE.load(Ordering::Acquire));
            orig(entity, out_arr)
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe extern "system" fn job_scheduler_pick_avx2_entry(
        graph: *mut u8,
        out_list: *mut u8,
        opt_inline: *mut *mut u8,
        min_prio: i32,
        target_queue: u32,
    ) {
        let base = GAME_BASE.load(Ordering::Acquire);
        if base == 0 || graph.is_null() {
            return;
        }
        unsafe {
            let cb_f890: unsafe extern "system" fn(*mut u8, *mut u8) =
                std::mem::transmute(base + 0x0003_f890);
            let cb_3760: unsafe extern "system" fn(*mut u8, *mut u8, usize) =
                std::mem::transmute(base + 0x04e5_3760);
            let cb_60b0: unsafe extern "system" fn(*mut u8, u32, u32, u32) =
                std::mem::transmute(base + 0x0005_60b0);
            let cb_47d0: unsafe extern "system" fn(*mut u8) =
                std::mem::transmute(base + 0x04e5_47d0);
            if !opt_inline.is_null() {
                *opt_inline = std::ptr::null_mut();
            }
            loop {
                let use_extra = graph.add(0x1851).read() == 1;
                let blocked_ptr = if use_extra {
                    if graph.add(0x1850).read() == 1 {
                        merge_blocked_avx2(graph);
                    }
                    graph.add(0x1410)
                } else {
                    graph.add(0x11f0)
                };
                let queued_count = graph.add(0x1a94).cast::<u16>().read();
                let idx = if queued_count >= 2 {
                    let min_i = graph.add(0x1a90).cast::<u16>().read() as usize;
                    let max_i = graph.add(0x1a92).cast::<u16>().read() as usize;
                    let w0 = min_i >> 6;
                    let w1 = max_i >> 6;
                    if w0 > w1 {
                        return;
                    }
                    let mut found: Option<usize> = None;
                    for w in w0..=w1 {
                        let q = graph.add(0x1870 + w * 8).cast::<u64>().read();
                        let b = blocked_ptr.add(w * 8).cast::<u64>().read();
                        let ready = q & !b;
                        if ready != 0 {
                            found = Some((w << 6) | (ready.leading_zeros() as usize));
                            break;
                        }
                    }
                    let Some(i) = found else { return };
                    i
                } else if queued_count == 1 {
                    let min_i = graph.add(0x1a90).cast::<u16>().read() as usize;
                    let max_i = graph.add(0x1a92).cast::<u16>().read() as usize;
                    if min_i != max_i {
                        let w0 = min_i >> 6;
                        let w1 = max_i >> 6;
                        if w0 > w1 {
                            return;
                        }
                        let mut found: Option<usize> = None;
                        for w in w0..=w1 {
                            let q = graph.add(0x1870 + w * 8).cast::<u64>().read();
                            let b = blocked_ptr.add(w * 8).cast::<u64>().read();
                            let ready = q & !b;
                            if ready != 0 {
                                found = Some((w << 6) | (ready.leading_zeros() as usize));
                                break;
                            }
                        }
                        let Some(i) = found else { return };
                        i
                    } else {
                        let w = min_i >> 6;
                        let bit = 63 - (min_i & 63);
                        let b = blocked_ptr.add(w * 8).cast::<u64>().read();
                        if ((b >> bit) & 1) != 0 {
                            return;
                        }
                        min_i
                    }
                } else {
                    return;
                };

                let nodes = graph.add(0x1ab0).cast::<*const *mut u8>().read();
                let node = *nodes.add(idx);
                let prio_ovr = graph.add(0x1b38).cast::<i8>().read();
                let prio = if prio_ovr >= 0 {
                    prio_ovr as u8
                } else {
                    node.add(0xc8).read()
                };
                node.add(0x74).write(prio);

                if !opt_inline.is_null()
                    && (*opt_inline).is_null()
                    && (prio as i32) >= min_prio
                    && (node.add(0x73).read() as u32) == target_queue
                {
                    *opt_inline = node;
                } else if !out_list.is_null() {
                    let count = out_list.add(4).cast::<u32>().read();
                    out_list.add(4).cast::<u32>().write(count + 1);
                    out_list.add(8 + (count as usize) * 8).cast::<*mut u8>().write(node.add(0x68));
                }

                let adj = graph.add(0x1aa0).cast::<*const u8>().read();
                ripple_update_planes_avx2(graph, adj.add(idx * PLANE_BYTES));

                graph.add(0x1850).write(1u8);
                let qw = idx >> 6;
                let qbit = 63 - (idx & 63);
                let qp = graph.add(0x1870 + qw * 8).cast::<u64>();
                let qval = qp.read();
                if ((qval >> qbit) & 1) != 0 {
                    qp.write(qval & !(1u64 << qbit));
                    let qc = graph.add(0x1a94).cast::<u16>();
                    qc.write(qc.read().wrapping_sub(1));
                }

                if node.add(0xf8).read() == 1 {
                    cb_f890(graph, node);
                }
                if (node.add(0xd8).cast::<u32>().read() & 6) == 2 {
                    let mut tmp = [0u8; 0xaa0];
                    init_sched_tmp(&mut tmp, graph);
                    let tp = tmp.as_mut_ptr();
                    cb_3760(tp, node, 0);
                    cb_60b0(tp, 0, 7, 4);
                    cb_47d0(tp);
                }
            }
        }
    }

    pub fn install(blake3_hex: &str, base: usize) {
        let Some(w) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.w13) else {
            return;
        };
        GAME_BASE.store(base, Ordering::Release);

        if super::opt_game_hook_enabled("VIVIVI_W13_PATCHES") {
            super::apply_w13_patch(base, "spinlock_ttas", &w.spinlock_ttas);
            super::apply_w13_patch(base, "prefetch_guard_skip", &w.prefetch_guard_skip);
            super::apply_w13_patch(base, "prefetch_nta_to_t0", &w.prefetch_nta_to_t0);
        }

        if !super::opt_game_hook_enabled("VIVIVI_W13_JOB_HOOKS") {
            return;
        }
        #[cfg(target_arch = "x86_64")]
        let sched_fn = if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
            job_scheduler_pick_avx2_entry as *const () as usize
        } else {
            job_scheduler_pick as *const () as usize
        };
        #[cfg(not(target_arch = "x86_64"))]
        let sched_fn = job_scheduler_pick as *const () as usize;
        let detours: [(&str, vivivi_game::hooks::Function, usize, &AtomicUsize); 3] = [
            ("job_scheduler_pick", w.job_scheduler_pick, sched_fn, &ORIG_SCHED_PICK),
            ("tracker_insert", w.tracker_insert, tracker_insert as *const () as usize, &ORIG_TRACKER_INSERT),
            ("swisstable_lookup", w.swisstable_lookup, swisstable_lookup as *const () as usize, &ORIG_SWISSTABLE),
        ];
        for (name, f, hook, slot) in detours {
            match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, slot) } {
                Ok(()) => tracing::info!("hook: w13 {name} at title+{:#x} placed (VIVIVI_W13_JOB_HOOKS)", f.rva),
                Err(e) => tracing::warn!("hook: w13 {name} at title+{:#x} not placed: {e}", f.rva),
            }
        }
    }
}

pub fn wave13_jobs(blake3_hex: &str, base: usize) {
    wave13_jobs_hook::install(blake3_hex, base);
}

// ---------------------------------------------------------------------------
// Wave 13A Batch C — Draw-prep & Small Helpers (4 detours + 1 patch = 5 functions)
// ---------------------------------------------------------------------------

mod wave13_helpers_hook {
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

    static ORIG_POOL_ALLOC: AtomicUsize = AtomicUsize::new(0);
    static ORIG_PAGE_SWEEP: AtomicUsize = AtomicUsize::new(0);
    static ORIG_SPARSE_CLEAR: AtomicUsize = AtomicUsize::new(0);
    static ORIG_PTR_FILTER: AtomicUsize = AtomicUsize::new(0);
    static GAME_BASE: AtomicUsize = AtomicUsize::new(0);

    // ---- GO 0x00031e30: Power-of-2 LCM & Aligned Atomic Pool Allocator ----

    #[inline]
    pub(super) fn lcm_u64(a: u64, b: u64) -> Option<u64> {
        if a == 0 || b == 0 {
            return None;
        }
        if a.is_power_of_two() && b.is_power_of_two() {
            return Some(a.max(b));
        }
        let mut x = a;
        let mut y = b;
        let shift = (x | y).trailing_zeros();
        x >>= x.trailing_zeros();
        loop {
            y >>= y.trailing_zeros();
            if x > y {
                std::mem::swap(&mut x, &mut y);
            }
            y -= x;
            if y == 0 {
                break;
            }
        }
        let gcd = x << shift;
        Some((a / gcd).wrapping_mul(b))
    }

    #[inline]
    fn align_down_top(cur: u64, bias: u64, align: u64) -> u64 {
        let sum = cur.wrapping_add(bias);
        let rem = if align.is_power_of_two() {
            sum & (align - 1)
        } else {
            sum % align
        };
        cur.wrapping_sub(rem)
    }

    #[inline]
    fn align_up_bot(cur: u64, bias: u64, align: u64) -> u64 {
        let sum = cur.wrapping_add(bias);
        let rem = if align.is_power_of_two() {
            sum & (align - 1)
        } else {
            sum % align
        };
        if rem == 0 {
            return cur;
        }
        let am1 = align - 1;
        let num = sum.wrapping_add(am1);
        let rem2 = if align.is_power_of_two() {
            num & am1
        } else {
            num % align
        };
        cur.wrapping_add(am1).wrapping_sub(rem2)
    }

    pub(super) unsafe fn pool_alloc_aligned_inner(
        size: u32,
        from_top: u8,
        align: u64,
        bias: u64,
        base_ptr: u64,
        cursor: &AtomicU64,
    ) -> Option<u64> {
        let mut old = cursor.load(Ordering::Acquire);
        if from_top != 0 {
            loop {
                let top = (old >> 32) as u32;
                let bot = old as i32;
                let cand = top.wrapping_sub(size) & !0x7fu32;
                let new_top = align_down_top(cand as u64, bias, align) as u32;
                if bot > (new_top as i32) {
                    return None;
                }
                let next = ((new_top as u64) << 32) | ((bot as i64) as u64);
                match cursor.compare_exchange_weak(old, next, Ordering::AcqRel, Ordering::Acquire) {
                    Ok(_) => return Some(base_ptr.wrapping_add(new_top as u64)),
                    Err(cur) => old = cur,
                }
            }
        } else {
            loop {
                let bot = old as u32;
                let top = (old >> 32) as i32;
                let aligned_bot = align_up_bot(bot as u64, bias, align) as u32;
                let new_bot = aligned_bot.wrapping_add(size);
                if top < (new_bot as i32) {
                    return None;
                }
                let next = (old & 0xffff_ffff_0000_0000) | (((new_bot as i32) as i64) as u64);
                match cursor.compare_exchange_weak(old, next, Ordering::AcqRel, Ordering::Acquire) {
                    Ok(_) => return Some(base_ptr.wrapping_add(aligned_bot as u64)),
                    Err(cur) => old = cur,
                }
            }
        }
    }

    extern "system" fn pool_alloc_aligned(
        size: u32,
        from_top: u8,
        align_kind: u32,
        req_align: u64,
        pool_idx: u32,
    ) -> u64 {
        let base = GAME_BASE.load(Ordering::Acquire);
        let orig: extern "system" fn(u32, u8, u32, u64, u32) -> u64 =
            unsafe { std::mem::transmute(ORIG_POOL_ALLOC.load(Ordering::Acquire)) };
        unsafe {
            let tbl_align = ((base + 0x0620_85c0) as *const u64).add(align_kind as usize).read();
            let Some(lcm) = lcm_u64(req_align, tbl_align) else {
                return orig(size, from_top, align_kind, req_align, pool_idx);
            };
            let idx = pool_idx as usize;
            let bias_u32 = ((base + 0x077a_e2a0) as *const u32).add(idx).read() as u64;
            let base_ptr = ((base + 0x077a_e310) as *const u64).add(idx).read();
            let sub_ptr = ((base + 0x077a_e1d0) as *const u64).add(idx * 3).read();
            let bias = bias_u32.wrapping_add(base_ptr).wrapping_sub(sub_ptr);
            let cursor = &*((base + 0x077a_e340) as *const AtomicU64).add(idx);
            if let Some(addr) = pool_alloc_aligned_inner(size, from_top, lcm, bias, base_ptr, cursor) {
                addr
            } else {
                orig(size, from_top, align_kind, req_align, pool_idx)
            }
        }
    }

    // ---- GO 0x04da9ec0: AVX2 64B/iter Page Sweep & Release ----

    pub(super) unsafe fn page_sweep_release_with_globals(
        ctx: *mut u8,
        page_base: u64,
        page_meta: *mut u8,
        page_size: u32,
        cb_aa10: Option<unsafe extern "system" fn(*mut u8)>,
    ) {
        if let Some(cb) = cb_aa10 {
            unsafe { cb(ctx) };
        }
        if page_size == 0 || page_meta.is_null() {
            return;
        }
        let is_pow2 = page_size.is_power_of_two();
        let shift = page_size.trailing_zeros();
        // Range: ctx + 0xDB40 .. 0x12180 (0x4640 bytes = 281 × 64B, exact multiple!).
        const START: usize = 0xdb40;
        const END: usize = 0x12180;
        unsafe {
            let mut off = START;
            #[cfg(target_arch = "x86_64")]
            if is_x86_feature_detected!("avx2") {
                use std::arch::x86_64::*;
                while off < END {
                    let p0 = ctx.add(off).cast::<__m256i>();
                    let p1 = ctx.add(off + 32).cast::<__m256i>();
                    let v0 = _mm256_loadu_si256(p0);
                    let v1 = _mm256_loadu_si256(p1);
                    let any = _mm256_or_si256(v0, v1);
                    if _mm256_testz_si256(any, any) == 0 {
                        for k in 0..8usize {
                            let slot = ctx.add(off + k * 8).cast::<u64>();
                            let ptr = slot.read();
                            if ptr != 0 {
                                let delta = ptr.wrapping_sub(page_base);
                                let pg = if is_pow2 {
                                    delta >> shift
                                } else {
                                    delta / (page_size as u64)
                                } as u32;
                                let meta = page_meta.add((pg as usize) * 0x58);
                                let rc_p = meta.add(0x20).cast::<u32>();
                                let rc = rc_p.read().wrapping_sub(1);
                                rc_p.write(rc);
                                if rc == 0 {
                                    meta.add(0x40).cast::<u64>().write(0);
                                    let tail_p = ctx.add(0x12200).cast::<*mut *mut u8>();
                                    let tail = tail_p.read();
                                    tail.write(meta);
                                    tail_p.write(meta.add(0x38).cast::<*mut u8>());
                                    let cnt_p = ctx.add(0x12208).cast::<u32>();
                                    cnt_p.write(cnt_p.read().wrapping_add(1));
                                }
                                slot.write(0);
                            }
                        }
                    }
                    off += 64;
                }
                return;
            }
            while off < END {
                let slot = ctx.add(off).cast::<u64>();
                let ptr = slot.read();
                if ptr != 0 {
                    let delta = ptr.wrapping_sub(page_base);
                    let pg = if is_pow2 {
                        delta >> shift
                    } else {
                        delta / (page_size as u64)
                    } as u32;
                    let meta = page_meta.add((pg as usize) * 0x58);
                    let rc_p = meta.add(0x20).cast::<u32>();
                    let rc = rc_p.read().wrapping_sub(1);
                    rc_p.write(rc);
                    if rc == 0 {
                        meta.add(0x40).cast::<u64>().write(0);
                        let tail_p = ctx.add(0x12200).cast::<*mut *mut u8>();
                        let tail = tail_p.read();
                        tail.write(meta);
                        tail_p.write(meta.add(0x38).cast::<*mut u8>());
                        let cnt_p = ctx.add(0x12208).cast::<u32>();
                        cnt_p.write(cnt_p.read().wrapping_add(1));
                    }
                    slot.write(0);
                }
                off += 8;
            }
        }
    }

    extern "system" fn page_sweep_release(ctx: *mut u8) {
        let base = GAME_BASE.load(Ordering::Acquire);
        unsafe {
            let page_base = ((base + 0x075d_f1b8) as *const u64).read();
            let page_meta = ((base + 0x075d_f1c0) as *const *mut u8).read();
            let page_size = ((base + 0x075d_f1cc) as *const u32).read();
            let cb_aa10: unsafe extern "system" fn(*mut u8) = std::mem::transmute(base + 0x04e8_aa10);
            page_sweep_release_with_globals(ctx, page_base, page_meta, page_size, Some(cb_aa10));
        }
    }

    // ---- GO 0x055ae100: AVX2 Sparse Chained Hash-Table Clear ----

    pub(super) extern "system" fn sparse_hash_clear(obj: *mut u8) {
        unsafe {
            let table = obj.add(0x0f0010).cast::<*mut u8>().read();
            let cap = table.add(8).cast::<u32>().read() as usize;
            let mut live = table.add(0x10).cast::<u32>().read();
            if cap != 0 && live != 0 {
                let buckets = table.cast::<*mut *mut u8>().read();
                let free_p = table.add(0x28).cast::<*mut u8>();
                let mut i = 0usize;

                #[cfg(target_arch = "x86_64")]
                if is_x86_feature_detected!("avx2") {
                    use std::arch::x86_64::*;
                    while i + 8 <= cap && live != 0 {
                        let p0 = buckets.add(i).cast::<__m256i>();
                        let p1 = buckets.add(i + 4).cast::<__m256i>();
                        let v0 = _mm256_loadu_si256(p0);
                        let v1 = _mm256_loadu_si256(p1);
                        let any = _mm256_or_si256(v0, v1);
                        if _mm256_testz_si256(any, any) == 0 {
                            for k in 0..8usize {
                                let slot = buckets.add(i + k);
                                let mut node = slot.read();
                                if !node.is_null() {
                                    while !node.is_null() {
                                        let next = node.add(0x20).cast::<*mut u8>().read();
                                        node.cast::<*mut u8>().write(free_p.read());
                                        free_p.write(node);
                                        live = live.wrapping_sub(1);
                                        node = next;
                                    }
                                    slot.write(std::ptr::null_mut());
                                }
                            }
                        }
                        i += 8;
                    }
                }
                while i < cap && live != 0 {
                    let slot = buckets.add(i);
                    let mut node = slot.read();
                    if !node.is_null() {
                        while !node.is_null() {
                            let next = node.add(0x20).cast::<*mut u8>().read();
                            node.cast::<*mut u8>().write(free_p.read());
                            free_p.write(node);
                            live = live.wrapping_sub(1);
                            node = next;
                        }
                        slot.write(std::ptr::null_mut());
                    }
                    i += 1;
                }
            }
            table.add(0x10).cast::<u32>().write(0);
            obj.add(0x0f001c).cast::<u32>().write(0x3000);
        }
    }

    // ---- GO 0x04f50610: AVX2 Tagged-Pointer Range Filter ----

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn tagged_ptr_filter_avx2(
        target: *mut u8,
        mut cur: *const u64,
        end: *const u64,
        lo: u64,
        range: u64,
        stop_on_null: u8,
        cb: unsafe extern "system" fn(*mut u8, u64),
    ) -> (*const u64, bool) {
        use std::arch::x86_64::*;
        let mask_ptr = _mm256_set1_epi64x(!7i64);
        let lo_v = _mm256_set1_epi64x(lo as i64);
        let sign_v = _mm256_set1_epi64x(i64::MIN);
        let range_b = _mm256_set1_epi64x((range ^ (i64::MIN as u64)) as i64);
        let zero_v = _mm256_setzero_si256();

        if stop_on_null == 0 {
            unsafe {
                while cur.add(4) <= end {
                    let v = _mm256_loadu_si256(cur.cast::<__m256i>());
                    let addr = _mm256_and_si256(v, mask_ptr);
                    let diff_b = _mm256_xor_si256(_mm256_sub_epi64(addr, lo_v), sign_v);
                    let hit = _mm256_cmpgt_epi64(range_b, diff_b);
                    let mut m = _mm256_movemask_pd(_mm256_castsi256_pd(hit)) as u32;
                    while m != 0 {
                        let lane = m.trailing_zeros() as usize;
                        m &= m - 1;
                        cb(target, cur.add(lane).read() & !7u64);
                    }
                    cur = cur.add(4);
                }
            }
        } else {
            unsafe {
                while cur.add(4) <= end {
                    let v = _mm256_loadu_si256(cur.cast::<__m256i>());
                    let is_null = _mm256_cmpeq_epi64(v, zero_v);
                    let null_mask = _mm256_movemask_pd(_mm256_castsi256_pd(is_null)) as u32;
                    let addr = _mm256_and_si256(v, mask_ptr);
                    let diff_b = _mm256_xor_si256(_mm256_sub_epi64(addr, lo_v), sign_v);
                    let hit = _mm256_cmpgt_epi64(range_b, diff_b);
                    let mut m = _mm256_movemask_pd(_mm256_castsi256_pd(hit)) as u32;
                    if null_mask != 0 {
                        let stop_lane = null_mask.trailing_zeros();
                        m &= (1u32 << stop_lane) - 1;
                        while m != 0 {
                            let lane = m.trailing_zeros() as usize;
                            m &= m - 1;
                            cb(target, cur.add(lane).read() & !7u64);
                        }
                        return (cur, true);
                    }
                    while m != 0 {
                        let lane = m.trailing_zeros() as usize;
                        m &= m - 1;
                        cb(target, cur.add(lane).read() & !7u64);
                    }
                    cur = cur.add(4);
                }
            }
        }
        (cur, false)
    }

    pub(super) unsafe fn tagged_ptr_filter_with_cb(
        ctx: *mut u8,
        mut cur: *const u64,
        end: *const u64,
        lo: u64,
        hi: u64,
        stop_on_null: u8,
        cb: unsafe extern "system" fn(*mut u8, u64),
    ) {
        if lo >= hi || cur >= end {
            return;
        }
        let target = unsafe { ctx.add(0x1940) };
        let range = hi.wrapping_sub(lo);

        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("avx2") {
            let (next_cur, stopped) = unsafe {
                tagged_ptr_filter_avx2(target, cur, end, lo, range, stop_on_null, cb)
            };
            if stopped {
                return;
            }
            cur = next_cur;
        }

        // Scalar tail
        unsafe {
            if stop_on_null == 0 {
                while cur < end {
                    let a = cur.read() & !7u64;
                    if a >= lo && a < hi {
                        cb(target, a);
                    }
                    cur = cur.add(1);
                }
            } else {
                while cur < end {
                    let raw = cur.read();
                    if raw == 0 {
                        return;
                    }
                    let a = raw & !7u64;
                    if a >= lo && a < hi {
                        cb(target, a);
                    }
                    cur = cur.add(1);
                }
            }
        }
    }

    extern "system" fn tagged_ptr_filter(
        ctx: *mut u8,
        start: *const u64,
        end: *const u64,
        lo: u64,
        hi: u64,
        stop_on_null: u8,
    ) {
        let base = GAME_BASE.load(Ordering::Acquire);
        unsafe {
            let cb: unsafe extern "system" fn(*mut u8, u64) = std::mem::transmute(base + 0x04f5_06c0);
            tagged_ptr_filter_with_cb(ctx, start, end, lo, hi, stop_on_null, cb);
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe extern "system" fn page_sweep_release_avx2_entry(ctx: *mut u8) {
        use std::arch::x86_64::*;
        let base = GAME_BASE.load(Ordering::Acquire);
        unsafe {
            let page_base = ((base + 0x075d_f1b8) as *const u64).read();
            let page_meta = ((base + 0x075d_f1c0) as *const *mut u8).read();
            let page_size = ((base + 0x075d_f1cc) as *const u32).read();
            let cb_aa10: unsafe extern "system" fn(*mut u8) = std::mem::transmute(base + 0x04e8_aa10);
            cb_aa10(ctx);
            if page_size == 0 || page_meta.is_null() {
                return;
            }
            let is_pow2 = page_size.is_power_of_two();
            let shift = page_size.trailing_zeros();
            // Range: ctx + 0xDB40 .. 0x12180 = 17,984 B = 140 * 128 B + 64 B.
            const START: usize = 0xdb40;
            const END: usize = 0x12180;
            const END128: usize = START + 140 * 128;
            let release_slot = |off: usize| {
                let slot = ctx.add(off).cast::<u64>();
                let ptr = slot.read();
                if ptr != 0 {
                    let delta = ptr.wrapping_sub(page_base);
                    let pg = if is_pow2 {
                        delta >> shift
                    } else {
                        delta / (page_size as u64)
                    } as u32;
                    let meta = page_meta.add((pg as usize) * 0x58);
                    let rc_p = meta.add(0x20).cast::<u32>();
                    let rc = rc_p.read().wrapping_sub(1);
                    rc_p.write(rc);
                    if rc == 0 {
                        meta.add(0x40).cast::<u64>().write(0);
                        let tail_p = ctx.add(0x12200).cast::<*mut *mut u8>();
                        let tail = tail_p.read();
                        tail.write(meta);
                        tail_p.write(meta.add(0x38).cast::<*mut u8>());
                        let cnt_p = ctx.add(0x12208).cast::<u32>();
                        cnt_p.write(cnt_p.read().wrapping_add(1));
                    }
                    slot.write(0);
                }
            };
            static SCAN_128: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            let use_128 = *SCAN_128.get_or_init(|| {
                !matches!(
                    std::env::var("VIVIVI_FAST_SCAN_4DA9EC0").ok().as_deref().map(str::trim),
                    Some("0" | "false" | "off" | "no")
                )
            });
            let mut off = START;
            if use_128 {
                while off < END128 {
                    let v0 = _mm256_loadu_si256(ctx.add(off).cast::<__m256i>());
                    let v1 = _mm256_loadu_si256(ctx.add(off + 32).cast::<__m256i>());
                    let v2 = _mm256_loadu_si256(ctx.add(off + 64).cast::<__m256i>());
                    let v3 = _mm256_loadu_si256(ctx.add(off + 96).cast::<__m256i>());
                    let any = _mm256_or_si256(_mm256_or_si256(v0, v1), _mm256_or_si256(v2, v3));
                    if _mm256_testz_si256(any, any) == 0 {
                        for k in 0..16usize {
                            release_slot(off + k * 8);
                        }
                    }
                    off += 128;
                }
            }
            while off < END {
                let v0 = _mm256_loadu_si256(ctx.add(off).cast::<__m256i>());
                let v1 = _mm256_loadu_si256(ctx.add(off + 32).cast::<__m256i>());
                let any = _mm256_or_si256(v0, v1);
                if _mm256_testz_si256(any, any) == 0 {
                    for k in 0..8usize {
                        release_slot(off + k * 8);
                    }
                }
                off += 64;
            }
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe extern "system" fn sparse_hash_clear_avx2_entry(obj: *mut u8) {
        use std::arch::x86_64::*;
        unsafe {
            let table = obj.add(0x0f0010).cast::<*mut u8>().read();
            let cap = table.add(8).cast::<u32>().read() as usize;
            let mut live = table.add(0x10).cast::<u32>().read();
            if cap != 0 && live != 0 {
                let buckets = table.cast::<*mut *mut u8>().read();
                let free_p = table.add(0x28).cast::<*mut u8>();
                let mut i = 0usize;
                while i + 8 <= cap && live != 0 {
                    let v0 = _mm256_loadu_si256(buckets.add(i).cast::<__m256i>());
                    let v1 = _mm256_loadu_si256(buckets.add(i + 4).cast::<__m256i>());
                    let any = _mm256_or_si256(v0, v1);
                    if _mm256_testz_si256(any, any) == 0 {
                        for k in 0..8usize {
                            let slot = buckets.add(i + k);
                            let mut node = slot.read();
                            if !node.is_null() {
                                while !node.is_null() {
                                    let next = node.add(0x20).cast::<*mut u8>().read();
                                    node.cast::<*mut u8>().write(free_p.read());
                                    free_p.write(node);
                                    live = live.wrapping_sub(1);
                                    node = next;
                                }
                                slot.write(std::ptr::null_mut());
                            }
                        }
                    }
                    i += 8;
                }
                while i < cap && live != 0 {
                    let slot = buckets.add(i);
                    let mut node = slot.read();
                    if !node.is_null() {
                        while !node.is_null() {
                            let next = node.add(0x20).cast::<*mut u8>().read();
                            node.cast::<*mut u8>().write(free_p.read());
                            free_p.write(node);
                            live = live.wrapping_sub(1);
                            node = next;
                        }
                        slot.write(std::ptr::null_mut());
                    }
                    i += 1;
                }
                table.add(0x10).cast::<u32>().write(live);
            }
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe extern "system" fn tagged_ptr_filter_avx2_entry(
        ctx: *mut u8,
        start: *const u64,
        end: *const u64,
        lo: u64,
        hi: u64,
        stop_on_null: u8,
    ) {
        if lo >= hi || start >= end {
            return;
        }
        let base = GAME_BASE.load(Ordering::Acquire);
        unsafe {
            let cb: unsafe extern "system" fn(*mut u8, u64) = std::mem::transmute(base + 0x04f5_06c0);
            let target = ctx.add(0x1940);
            let range = hi.wrapping_sub(lo);
            let (mut cur, stopped) =
                tagged_ptr_filter_avx2(target, start, end, lo, range, stop_on_null, cb);
            if stopped {
                return;
            }
            if stop_on_null == 0 {
                while cur < end {
                    let a = cur.read() & !7u64;
                    if a >= lo && a < hi {
                        cb(target, a);
                    }
                    cur = cur.add(1);
                }
            } else {
                while cur < end {
                    let raw = cur.read();
                    if raw == 0 {
                        return;
                    }
                    let a = raw & !7u64;
                    if a >= lo && a < hi {
                        cb(target, a);
                    }
                    cur = cur.add(1);
                }
            }
        }
    }

    pub fn install(blake3_hex: &str, base: usize) {
        let Some(w) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.w13) else {
            return;
        };
        GAME_BASE.store(base, Ordering::Release);

        if super::opt_game_hook_enabled("VIVIVI_W13_PATCHES") {
            super::apply_w13_patch(base, "f32_exp_patch", &w.f32_exp_patch);
        }

        if !super::opt_game_hook_enabled("VIVIVI_W13_HELPER_HOOKS") {
            return;
        }
        #[cfg(target_arch = "x86_64")]
        let (f_sweep, f_clear, f_filter) = if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
            (
                page_sweep_release_avx2_entry as *const () as usize,
                sparse_hash_clear_avx2_entry as *const () as usize,
                tagged_ptr_filter_avx2_entry as *const () as usize,
            )
        } else {
            (
                page_sweep_release as *const () as usize,
                sparse_hash_clear as *const () as usize,
                tagged_ptr_filter as *const () as usize,
            )
        };
        #[cfg(not(target_arch = "x86_64"))]
        let (f_sweep, f_clear, f_filter) = (
            page_sweep_release as *const () as usize,
            sparse_hash_clear as *const () as usize,
            tagged_ptr_filter as *const () as usize,
        );
        let detours: [(&str, vivivi_game::hooks::Function, usize, &AtomicUsize); 4] = [
            ("pool_alloc_aligned", w.pool_alloc_aligned, pool_alloc_aligned as *const () as usize, &ORIG_POOL_ALLOC),
            ("page_sweep_release", w.page_sweep_release, f_sweep, &ORIG_PAGE_SWEEP),
            ("sparse_hash_clear", w.sparse_hash_clear, f_clear, &ORIG_SPARSE_CLEAR),
            ("tagged_ptr_filter", w.tagged_ptr_filter, f_filter, &ORIG_PTR_FILTER),
        ];
        for (name, f, hook, slot) in detours {
            match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, slot) } {
                Ok(()) => tracing::info!("hook: w13 {name} at title+{:#x} placed (VIVIVI_W13_HELPER_HOOKS)", f.rva),
                Err(e) => tracing::warn!("hook: w13 {name} at title+{:#x} not placed: {e}", f.rva),
            }
        }
    }
}

pub fn wave13_helpers(blake3_hex: &str, base: usize) {
    wave13_helpers_hook::install(blake3_hex, base);
}

#[cfg(test)]
mod wave13_tests {
    use super::vbap_avx2_hook::{
        VbapMesh, cache_len_and_chunk_aligned, vbap_accum, vbap_find_tri, vbap_find_tri_scalar,
    };
    use super::wave13_audio_hook::{
        bezier_curve, bezier_curve_scalar, biquad_df1, biquad_df1_scalar, biquad_tdf2_2x,
        biquad_tdf2_2x_scalar, delay_tap_quantize_with_global, env_follower, env_follower_scalar,
        onepole_iir, onepole_iir_scalar, u32_table_bsearch,
    };
    use super::wave13_helpers_hook::{
        lcm_u64, page_sweep_release_with_globals, pool_alloc_aligned_inner, sparse_hash_clear,
        tagged_ptr_filter_with_cb,
    };
    use super::wave13_jobs_hook::{
        job_scheduler_pick_with_cbs, swisstable_probe, tracker_insert_with_globals,
    };
    use std::sync::atomic::AtomicU64;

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

    fn approx(a: f32, b: f32, tol: f32) -> bool {
        (a - b).abs() <= tol * (1.0 + a.abs().max(b.abs()))
    }

    #[test]
    fn wave15c_vbap_mode0_branchless_and_fallback_10k() {
        let mut rng = Rng(0x2026_1219_15c0_cafe);
        let counts = [1usize, 2, 7, 8, 9, 15, 16, 17, 23, 32, 33, 64];
        let mut tested = 0usize;

        while tested < 9_800 {
            let n = counts[tested % counts.len()];
            let all_neg = (tested % 5) == 0;
            let mats: Vec<[[f32; 4]; 3]> = (0..n)
                .map(|_| {
                    if all_neg {
                        [
                            [-1.0 - rng.next_f32(0.5).abs(), rng.next_f32(0.2), rng.next_f32(0.2), 0.0],
                            [rng.next_f32(0.2), -1.0 - rng.next_f32(0.5).abs(), rng.next_f32(0.2), 0.0],
                            [rng.next_f32(0.2), rng.next_f32(0.2), -1.0 - rng.next_f32(0.5).abs(), 0.0],
                        ]
                    } else {
                        [
                            [rng.next_f32(1.0), rng.next_f32(1.0), rng.next_f32(1.0), 0.0],
                            [rng.next_f32(1.0), rng.next_f32(1.0), rng.next_f32(1.0), 0.0],
                            [rng.next_f32(1.0), rng.next_f32(1.0), rng.next_f32(1.0), 0.0],
                        ]
                    }
                })
                .collect();
            let dir = if all_neg {
                [1.0, 0.0, 0.0, 0.0]
            } else {
                [rng.next_f32(1.0), rng.next_f32(1.0), rng.next_f32(1.0), 0.0]
            };
            let mesh = VbapMesh { _pad0: 0, count: n as i32, matrices: mats.as_ptr() };
            let mut w_got = [0.0f32; 4];
            let mut w_ref = [0.0f32; 4];
            let i_got = vbap_find_tri(0, &dir, &mesh, &mut w_got);
            let i_ref = unsafe { vbap_find_tri_scalar(0, &dir, &mesh, &mut w_ref) };
            assert_eq!(i_got, i_ref, "trial={tested} n={n} all_neg={all_neg}");
            for c in 0..4 {
                assert_eq!(w_got[c].to_bits(), w_ref[c].to_bits(), "trial={tested} c={c}");
            }
            tested += 1;
        }

        while tested < 10_000 {
            let n = counts[tested % counts.len()];
            let kind = (tested - 9_800) % 5;
            let mut mats = vec![
                [
                    [-2.0 - (tested as f32) * 1e-4, 0.0, 0.0, 0.0],
                    [-2.0, 0.0, 0.0, 0.0],
                    [-2.0, 0.0, 0.0, 0.0],
                ];
                n
            ];
            match kind {
                0 => {
                    let a = (tested % n).min(n - 1);
                    let b = ((tested * 7) % n).min(n - 1);
                    for &idx in &[a, b] {
                        mats[idx] = [
                            [0.5, 0.0, 0.0, 0.0],
                            [0.5, 0.0, 0.0, 0.0],
                            [0.5, 0.0, 0.0, 0.0],
                        ];
                    }
                }
                1 => {
                    for (idx, m) in mats.iter_mut().enumerate() {
                        let z = if idx % 2 == 0 { -0.0 } else { 0.0 };
                        *m = [[z, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]];
                    }
                }
                2 => {
                    for (idx, m) in mats.iter_mut().enumerate() {
                        let v = -0.25 - (idx % 3) as f32 * 0.1;
                        *m = [[v, 0.0, 0.0, 0.0], [0.5, 0.0, 0.0, 0.0], [0.5, 0.0, 0.0, 0.0]];
                    }
                }
                3 => {
                    mats[n - 1] = [[0.1, 0.0, 0.0, 0.0], [0.2, 0.0, 0.0, 0.0], [0.3, 0.0, 0.0, 0.0]];
                }
                _ => {
                    mats.fill([[-0.5, 0.0, 0.0, 0.0], [-0.5, 0.0, 0.0, 0.0], [-0.5, 0.0, 0.0, 0.0]]);
                }
            }
            let dir = [1.0, 0.0, 0.0, 0.0];
            let mesh = VbapMesh { _pad0: 0, count: n as i32, matrices: mats.as_ptr() };
            let mut w_got = [0.0f32; 4];
            let mut w_ref = [0.0f32; 4];
            let i_got = vbap_find_tri(0, &dir, &mesh, &mut w_got);
            let i_ref = unsafe { vbap_find_tri_scalar(0, &dir, &mesh, &mut w_ref) };
            assert_eq!(i_got, i_ref, "edge trial={tested} kind={kind} n={n}");
            for c in 0..4 {
                assert_eq!(w_got[c].to_bits(), w_ref[c].to_bits(), "edge trial={tested} kind={kind} c={c}");
            }
            tested += 1;
        }
    }

    #[test]
    fn wave13_vbap_v2_cache_alignment_and_batching() {
        let mut rng = Rng(0x2026_1219_abcd_0001);
        // Test > 8 meshes (up to 32) stay aligned and cache hits work.
        let meshes: Vec<Vec<[[f32; 4]; 3]>> = (0..32)
            .map(|k| {
                let n = 1 + (k % 23);
                (0..n)
                    .map(|_| {
                        [
                            [rng.next_f32(1.0), rng.next_f32(1.0), rng.next_f32(1.0), 0.0],
                            [rng.next_f32(1.0), rng.next_f32(1.0), rng.next_f32(1.0), 0.0],
                            [rng.next_f32(1.0), rng.next_f32(1.0), rng.next_f32(1.0), 0.0],
                        ]
                    })
                    .collect()
            })
            .collect();

        for mats in &meshes {
            let mesh = VbapMesh { _pad0: 0, count: mats.len() as i32, matrices: mats.as_ptr() };
            let dir = [rng.next_f32(1.0), rng.next_f32(1.0), rng.next_f32(1.0), 0.0];
            for mode in [0, 1] {
                let mut w_got = [0.0f32; 4];
                let mut w_ref = [0.0f32; 4];
                let i_got = vbap_find_tri(mode, &dir, &mesh, &mut w_got);
                let i_ref = unsafe { vbap_find_tri_scalar(mode, &dir, &mesh, &mut w_ref) };
                assert_eq!(i_got, i_ref, "n={} mode={mode}", mats.len());
                for c in 0..4 {
                    assert!(approx(w_got[c], w_ref[c], 1e-6));
                }
            }
        }
        let (len, aligned) = cache_len_and_chunk_aligned();
        assert!(len >= 32, "expected cache capacity 32, got {len}");
        assert!(aligned, "VbapChunk storage must be 32-byte aligned");

        // Test vbap_accum batch-4 + batch-2 + tail (7 points) in both mode 0 and mode 1.
        let mats = &meshes[20];
        let tri_idx: Vec<u16> = (0..mats.len() * 3).map(|i| (i % 16) as u16).collect();
        let mut layout = vec![0u8; 0x30];
        unsafe {
            layout.as_mut_ptr().add(8).cast::<*const u16>().write(tri_idx.as_ptr());
            layout.as_mut_ptr().add(0x20).cast::<VbapMesh>().write(VbapMesh {
                _pad0: 0,
                count: mats.len() as i32,
                matrices: mats.as_ptr(),
            });
        }
        let dirs: Vec<[f32; 4]> = (0..7)
            .map(|_| [rng.next_f32(1.0), rng.next_f32(1.0), rng.next_f32(1.0), 0.0])
            .collect();
        let gains: Vec<f32> = (0..7).map(|_| rng.next_f32(2.0).abs() + 0.1).collect();
        for mode in [0, 1] {
            let mut out_got = [0.0f32; 16];
            let mut out_ref = [0.0f32; 16];
            vbap_accum(
                mode,
                dirs.as_ptr(),
                gains.as_ptr(),
                dirs.len() as u32,
                layout.as_ptr(),
                out_got.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
            );
            let inv_n = 1.0f32 / (dirs.len() as f32);
            let mesh = VbapMesh { _pad0: 0, count: mats.len() as i32, matrices: mats.as_ptr() };
            for i in 0..dirs.len() {
                let mut w = [0.0f32; 4];
                let idx = unsafe { vbap_find_tri_scalar(mode, &dirs[i], &mesh, &mut w) };
                if idx != -1 {
                    let dot = w[0] * w[0] + w[1] * w[1] + w[2] * w[2];
                    if dot >= f32::MIN_POSITIVE {
                        let s = (1.0f32 / dot.sqrt()) * inv_n * gains[i];
                        let b = idx as usize;
                        out_ref[tri_idx[b] as usize] += w[0] * s;
                        out_ref[tri_idx[b + 1] as usize] += w[1] * s;
                        out_ref[tri_idx[b + 2] as usize] += w[2] * s;
                    }
                }
            }
            for s in 0..16 {
                assert!(approx(out_got[s], out_ref[s], 1e-5), "mode={mode} spk={s}: {} vs {}", out_got[s], out_ref[s]);
            }
        }
    }

    #[test]
    fn wave13_biquad_df1_and_tdf2_2x_match_scalar() {
        let mut rng = Rng(0xb100_d1f1_0000_0001);
        // Normal + high-Q resonant lowpass cases.
        let coeffs = [
            (0.067455f32, 0.134911, 0.067455, -1.14298, 0.412802),
            (0.000944, 0.001889, 0.000944, -1.911197, 0.914976),
            (0.000024, 0.000048, 0.000024, -1.9885, 0.9886), // extreme Q
        ];
        for (b0, b1, b2, a1, a2) in coeffs {
            let mut input = [0.0f32; 256];
            for x in &mut input {
                *x = rng.next_f32(1.0);
            }
            let init_st = [rng.next_f32(0.2), rng.next_f32(0.2), rng.next_f32(0.2), rng.next_f32(0.2)];

            let mut got = input;
            let mut ref_buf = input;
            let mut st_got = init_st;
            let mut st_ref = init_st;
            biquad_df1(&mut got, b0, b1, b2, a1, a2, &mut st_got);
            biquad_df1_scalar(&mut ref_buf, b0, b1, b2, a1, a2, &mut st_ref);
            for i in 0..256 {
                assert!(approx(got[i], ref_buf[i], 1e-4), "df1 i={i}: {} vs {}", got[i], ref_buf[i]);
            }
            for i in 0..4 {
                assert!(approx(st_got[i], st_ref[i], 1e-4));
            }

            let mut got2 = input;
            let mut ref2 = input;
            let mut st2_got = init_st;
            let mut st2_ref = init_st;
            biquad_tdf2_2x(&mut got2, b0, b1, b2, a1, a2, &mut st2_got);
            biquad_tdf2_2x_scalar(&mut ref2, b0, b1, b2, a1, a2, &mut st2_ref);
            for i in 0..256 {
                assert!(approx(got2[i], ref2[i], 1e-5), "tdf2_2x i={i}: {} vs {}", got2[i], ref2[i]);
            }
            for i in 0..4 {
                assert!(approx(st2_got[i], st2_ref[i], 1e-5), "tdf2_2x st[{i}]: {} vs {}", st2_got[i], st2_ref[i]);
            }
        }
    }

    #[test]
    fn wave13_env_follower_and_onepole_match_scalar() {
        let mut rng = Rng(0xe0f0_1100_1234_5678);
        let mut x_buf = [0.0f32; 256];
        // Leading silence, bursts, transitions, denormals.
        for i in 32..200 {
            x_buf[i] = if (i / 13) % 2 == 0 { rng.next_f32(1.0).abs() } else { 0.0 };
        }
        x_buf[210] = 1e-30;
        let mut got = x_buf;
        let mut ref_buf = x_buf;
        let mut st_got = [0.0f32; 4];
        let mut st_ref = [0.0f32; 4];
        env_follower(&mut got, 0.005, 0.05, &mut st_got);
        env_follower_scalar(&mut ref_buf, 0.005, 0.05, &mut st_ref);
        for i in 0..256 {
            assert!(approx(got[i], ref_buf[i], 1e-5), "env i={i}: {} vs {}", got[i], ref_buf[i]);
        }
        assert!(approx(st_got[0], st_ref[0], 1e-5));

        // 1-pole IIR
        let mut got1 = x_buf;
        let mut ref1 = x_buf;
        let mut s1_got = [0.3f32; 4];
        let mut s1_ref = [0.3f32; 4];
        onepole_iir(&mut got1, 0.25, -0.75, &mut s1_got);
        onepole_iir_scalar(&mut ref1, 0.25, -0.75, &mut s1_ref);
        for i in 0..256 {
            assert!(approx(got1[i], ref1[i], 1e-5), "1p i={i}: {} vs {}", got1[i], ref1[i]);
        }
        assert_eq!(s1_got[0].to_bits() & 0xffff_f000, s1_ref[0].to_bits() & 0xffff_f000);
    }

    #[test]
    fn wave13_bezier_curve_bsearch_and_delay_tap() {
        // Bezier curve with N = 10 knots (exercises AVX2 4-knot scan + scalar tail + clamps + NaN).
        let n = 10usize;
        let mut curve = vec![0u8; 0x18 + n * 8 + (n - 1) * 8];
        unsafe {
            curve.as_mut_ptr().add(0x10).cast::<u32>().write(n as u32);
            let knots = curve.as_mut_ptr().add(0x14).cast::<[f32; 2]>();
            let ctrls = curve.as_mut_ptr().add(0x18 + n * 8).cast::<[f32; 2]>();
            for i in 0..n {
                let x = i as f32 * 0.5;
                knots.add(i).write([x, (x * 0.7).sin()]);
                if i + 1 < n {
                    ctrls.add(i).write([x + 0.25, (x * 0.7 + 0.3).sin() + 0.1]);
                }
            }
        }
        assert_eq!(bezier_curve(std::ptr::null(), 1.0), 0.0);
        for &x in &[-1.0f32, 0.0, 0.12, 0.5, 1.37, 2.71, 4.49, 4.5, 9.0] {
            let g = bezier_curve(curve.as_ptr(), x);
            let r = bezier_curve_scalar(curve.as_ptr(), x);
            assert!(approx(g, r, 1e-6), "bezier x={x}: {g} vs {r}");
        }
        assert!(bezier_curve(curve.as_ptr(), f32::NAN).is_nan());

        // u32 table bsearch
        let mut tbl = vec![0u8; 0x0c + 9 * 8];
        unsafe {
            tbl.as_mut_ptr().add(0x08).cast::<i32>().write(9);
            let entries = tbl.as_mut_ptr().add(0x0c).cast::<[u32; 2]>();
            let keys = [3u32, 7, 15, 100, 1000, 0x7fff_ffff, 0x8000_0000, 0xffff_fffe, 0xffff_ffff];
            for (i, &k) in keys.iter().enumerate() {
                entries.add(i).write([k, i as u32]);
            }
            for (i, &k) in keys.iter().enumerate() {
                assert_eq!(u32_table_bsearch(tbl.as_ptr(), k), i as i32);
            }
            assert_eq!(u32_table_bsearch(tbl.as_ptr(), 0), -1);
            assert_eq!(u32_table_bsearch(tbl.as_ptr(), 50), -1);
            assert_eq!(u32_table_bsearch(std::ptr::null(), 3), -1);
        }

        // Delay tap + quantize
        let mut ring = vec![0i16; 0x1200];
        let mut obj = vec![0u8; 0x600];
        let mut taps = [std::ptr::null_mut::<i16>(); 22];
        let samples = [0.5f32; 256];
        unsafe {
            obj.as_mut_ptr().add(0x5e0).cast::<*mut i16>().write(ring.as_mut_ptr());
            obj.as_mut_ptr().add(0x5e8).cast::<u32>().write(0x100);
            obj.as_mut_ptr().add(0x0a6).write(1u8);
            let delays = obj.as_mut_ptr().add(0x5b4).cast::<u16>();
            delays.add(0).write(0x10);
            delays.add(1).write(0xffff); // null
            delays.add(2).write(0x200); // wraps to 0x1100 -> < 0x1101 -> valid
            delay_tap_quantize_with_global(obj.as_mut_ptr(), &samples, &mut taps);
            assert_eq!(taps[0], ring.as_mut_ptr().add(0xf0));
            assert!(taps[1].is_null());
            assert_eq!(taps[2], ring.as_mut_ptr().add(0x1100));
            assert_eq!(obj.as_ptr().add(0x0a6).read(), 0);
            assert_eq!(obj.as_ptr().add(0x5e8).cast::<u32>().read(), 0x200);
            assert_eq!(ring[0x100], 16384);
        }
    }

    #[test]
    fn wave13_jobs_batch_b() {
        // 1. Job scheduler pick (merged dirty OR + ready bit + ripple-carry update).
        unsafe {
            let mut graph = vec![0u8; 0x1c00];
            let mut adj = vec![0u8; 0x220 * 2];
            let mut node0 = vec![0u8; 0x100];
            let mut node1 = vec![0u8; 0x100];
            node0[0xc8] = 5;
            node0[0x73] = 2;
            node1[0xc8] = 3;
            let nodes: [*mut u8; 2] = [node0.as_mut_ptr(), node1.as_mut_ptr()];
            // Node 0's adj row adds 1 to the 7-plane ripple counter for MSB-first bit 1.
            // With all 7 planes set (0x7F = -1 mod 128), adding 1 wraps all planes and blocked_base to 0.
            adj[7] = 0x40; // MSB-first bit 1 in little-endian u64
            for &poff in &[0x310usize, 0x530, 0x750, 0x970, 0xb90, 0xdb0, 0xfd0] {
                graph[poff + 7] = 0x40;
            }
            graph[0x11f0 + 7] = 0x40; // blocked_base
            graph[0x1630 + 7] = 0x40; // extra_blocked keeps bit 1 blocked after merge
            graph[0x1850] = 1; // merged_dirty
            graph[0x1851] = 1; // use_extra
            graph.as_mut_ptr().add(0x1870).cast::<u64>().write(0xC000_0000_0000_0000); // MSB-first bits 0 and 1
            graph.as_mut_ptr().add(0x1a90).cast::<u16>().write(0);
            graph.as_mut_ptr().add(0x1a92).cast::<u16>().write(1);
            graph.as_mut_ptr().add(0x1a94).cast::<u16>().write(2);
            graph.as_mut_ptr().add(0x1aa0).cast::<*const u8>().write(adj.as_ptr());
            graph.as_mut_ptr().add(0x1ab0).cast::<*const *mut u8>().write(nodes.as_ptr());
            graph.as_mut_ptr().add(0x1b38).cast::<i8>().write(-1);
            let mut out_list = vec![0u8; 0x40];
            let mut inline_node = std::ptr::null_mut::<u8>();
            extern "system" fn noop2(_: *mut u8, _: *mut u8) {}
            extern "system" fn noop3(_: *mut u8, _: *mut u8, _: usize) {}
            extern "system" fn noop4(_: *mut u8, _: u32, _: u32, _: u32) {}
            extern "system" fn noop1(_: *mut u8) {}
            job_scheduler_pick_with_cbs(
                graph.as_mut_ptr(),
                out_list.as_mut_ptr(),
                &mut inline_node,
                4,
                2,
                noop2, noop3, noop4, noop1,
            );
            assert_eq!(inline_node, node0.as_mut_ptr());
            assert_eq!(node0[0x74], 5);
            assert_eq!(graph[0x310 + 7], 0x00, "p0 XORed by adj row");
            assert_eq!(graph[0x11f0 + 7], 0x00, "blocked_base updated by ripple-carry");
            assert_eq!(graph.as_ptr().add(0x1a94).cast::<u16>().read(), 1);
            assert_eq!(out_list.as_ptr().add(4).cast::<u32>().read(), 0);
        }

        // 2. Tracker insert (free-list O(1) insert + delta walk).
        unsafe {
            let mut buckets = vec![std::ptr::null_mut::<u8>(); 7]; // non-pow2 cap=7
            let mut g_buckets = buckets.as_mut_ptr();
            let mut g_cap = 7u32;
            let mut g_count = 0u32;
            let mut node_mem = [0u8; 0x18];
            let mut pool = [0u8; 0x20];
            pool.as_mut_ptr().add(0x10).cast::<*mut u8>().write(node_mem.as_mut_ptr());
            let mut g_pool = pool.as_mut_ptr();
            let g_grow = 0u8;
            let mut val_node = [0u8; 0x18];
            val_node.as_mut_ptr().cast::<i64>().write(10);
            let mut tracker = [0u8; 0x10];
            tracker.as_mut_ptr().cast::<*mut u8>().write(val_node.as_mut_ptr());
            tracker.as_mut_ptr().add(8).cast::<u64>().write(42);
            tracker_insert_with_globals(
                tracker.as_mut_ptr(), 5, &mut g_buckets, &mut g_cap, &mut g_count, &mut g_pool, &g_grow, None,
            );
            assert_eq!(g_count, 1);
            assert_eq!(val_node.as_ptr().cast::<i64>().read(), 15);
            assert_eq!(pool.as_ptr().add(8).cast::<u32>().read(), 1);
        }

        // 3. SwissTable miss vs hit (empty byte 0x80 ONLY, tombstone 0xFE continues probing).
        unsafe {
            let mut pool = vec![0u8; 0x40];
            let gens = [0u32; 4];
            let base_addr = 0x1000_0000u64;
            pool.as_mut_ptr().cast::<u64>().write(base_addr);
            pool.as_mut_ptr().add(8).cast::<u32>().write(16);
            pool.as_mut_ptr().add(0x28).cast::<*const u32>().write(gens.as_ptr());
            #[repr(align(16))]
            struct AlignedGrps([u8; 0x110 * 2]);
            let mut grps = AlignedGrps([0x80u8; 0x110 * 2]);
            // Empty table -> guaranteed miss.
            assert_eq!(swisstable_probe((base_addr + 16) as *const u8, pool.as_ptr(), 2, grps.0.as_ptr()), None);
            // Put matching h2 + key for slot 1 inside group 0 or 1.
            let key = 1u32;
            let mut h = key ^ (key >> 16);
            h = h.wrapping_mul(0x85eb_ca6b);
            h ^= h >> 13;
            h = h.wrapping_mul(0xc2b2_ae35);
            h ^= h >> 16;
            let h2 = (h & 0x7f) as u8;
            let g0 = ((h >> 7) & 1) as usize;
            grps.0[g0 * 0x110 + 3] = h2;
            grps.0.as_mut_ptr().add(g0 * 0x110 + 0x10 + 3 * 16).cast::<u32>().write(key);
            assert_eq!(swisstable_probe((base_addr + 16) as *const u8, pool.as_ptr(), 2, grps.0.as_ptr()), Some(key));
            // Tombstone (0xFE) must NOT trigger early miss when key lives in next group!
            grps.0[g0 * 0x110..g0 * 0x110 + 16].fill(0xFE);
            let g1 = g0 ^ 1;
            grps.0[g1 * 0x110 + 5] = h2;
            grps.0.as_mut_ptr().add(g1 * 0x110 + 0x10 + 5 * 16).cast::<u32>().write(key);
            assert_eq!(swisstable_probe((base_addr + 16) as *const u8, pool.as_ptr(), 2, grps.0.as_ptr()), Some(key));
        }
    }

    #[test]
    fn wave13_helpers_batch_c() {
        // 1. LCM & aligned atomic pool allocator (pow2 + non-pow2 + OOM).
        assert_eq!(lcm_u64(0, 64), None);
        assert_eq!(lcm_u64(16, 256), Some(256));
        assert_eq!(lcm_u64(12, 18), Some(36));
        let cursor = AtomicU64::new(0x0000_1000_0000_0000);
        let a = unsafe { pool_alloc_aligned_inner(0x80, 0, 0x100, 0, 0x5000_0000, &cursor) };
        assert_eq!(a, Some(0x5000_0000));
        let b = unsafe { pool_alloc_aligned_inner(0x80, 0, 0x100, 0, 0x5000_0000, &cursor) };
        assert_eq!(b, Some(0x5000_0100));
        let t = unsafe { pool_alloc_aligned_inner(0x100, 1, 0x100, 0, 0x5000_0000, &cursor) };
        assert_eq!(t, Some(0x5000_0f00));
        let oom = unsafe { pool_alloc_aligned_inner(0x2000, 0, 0x100, 0, 0x5000_0000, &cursor) };
        assert_eq!(oom, None);

        // 2. Page sweep release (281 × 64B).
        unsafe {
            let mut ctx = vec![0u8; 0x12300];
            let mut metas = vec![0u8; 0x58 * 2];
            let mut tail_slot = std::ptr::null_mut::<u8>();
            metas.as_mut_ptr().add(0x58 + 0x20).cast::<u32>().write(1);
            metas.as_mut_ptr().add(0x58 + 0x40).cast::<u64>().write(0xdead);
            ctx.as_mut_ptr().add(0x12200).cast::<*mut *mut u8>().write(&mut tail_slot);
            ctx.as_mut_ptr().add(0xdb40 + 0x40 * 3).cast::<u64>().write(0x2000_1000);
            page_sweep_release_with_globals(ctx.as_mut_ptr(), 0x2000_0000, metas.as_mut_ptr(), 0x1000, None);
            assert_eq!(ctx.as_ptr().add(0xdb40 + 0x40 * 3).cast::<u64>().read(), 0);
            assert_eq!(metas.as_ptr().add(0x58 + 0x20).cast::<u32>().read(), 0);
            assert_eq!(metas.as_ptr().add(0x58 + 0x40).cast::<u64>().read(), 0);
            assert_eq!(tail_slot, metas.as_mut_ptr().add(0x58));
            assert_eq!(ctx.as_ptr().add(0x12208).cast::<u32>().read(), 1);
        }

        // 3. Sparse hash clear.
        unsafe {
            let mut n0 = [0u8; 0x28];
            let mut n1 = [0u8; 0x28];
            n0.as_mut_ptr().add(0x20).cast::<*mut u8>().write(n1.as_mut_ptr());
            let mut buckets = vec![std::ptr::null_mut::<u8>(); 16];
            buckets[11] = n0.as_mut_ptr();
            let mut table = vec![0u8; 0x30];
            table.as_mut_ptr().cast::<*mut *mut u8>().write(buckets.as_mut_ptr());
            table.as_mut_ptr().add(8).cast::<u32>().write(16);
            table.as_mut_ptr().add(0x10).cast::<u32>().write(2);
            let mut obj = vec![0u8; 0x0f0024];
            obj.as_mut_ptr().add(0x0f0010).cast::<*mut u8>().write(table.as_mut_ptr());
            sparse_hash_clear(obj.as_mut_ptr());
            assert_eq!(table.as_ptr().add(0x10).cast::<u32>().read(), 0);
            assert_eq!(obj.as_ptr().add(0x0f001c).cast::<u32>().read(), 0x3000);
            assert!(buckets[11].is_null());
            assert_eq!(table.as_ptr().add(0x28).cast::<*mut u8>().read(), n1.as_mut_ptr());
        }

        // 4. Tagged pointer range filter (stop_on_null=0 and stop_on_null=1).
        static mut HITS: [u64; 16] = [0; 16];
        static mut NHITS: usize = 0;
        extern "system" fn record_hit(_target: *mut u8, addr: u64) {
            unsafe {
                HITS[NHITS] = addr;
                NHITS += 1;
            }
        }
        let mut ctx = vec![0u8; 0x1a00];
        let ptrs: [u64; 6] = [
            0x1003, // masked 0x1000 -> hit
            0x0500, // below lo
            0x2007, // masked 0x2000 -> >= hi (miss)
            0x1805, // masked 0x1800 -> hit
            0x0000, // null stop!
            0x1400, // after null
        ];
        unsafe {
            NHITS = 0;
            tagged_ptr_filter_with_cb(
                ctx.as_mut_ptr(), ptrs.as_ptr(), ptrs.as_ptr().add(6), 0x1000, 0x2000, 0, record_hit,
            );
            assert_eq!(&HITS[..NHITS], &[0x1000, 0x1800, 0x1400]);

            NHITS = 0;
            tagged_ptr_filter_with_cb(
                ctx.as_mut_ptr(), ptrs.as_ptr(), ptrs.as_ptr().add(6), 0x1000, 0x2000, 1, record_hit,
            );
            assert_eq!(&HITS[..NHITS], &[0x1000, 0x1800]);
        }
    }

    #[test]
    fn wave13_verify_all_entries_and_patches_against_image() {
        let dll_path = r"E:\victory-agents\larp\cache\images\vivivi-image-b99f876b74d4a77f.dll";
        let Ok(img) = std::fs::read(dll_path) else {
            return; // gracefully skip when cached image is absent
        };
        let hash = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";
        let w = vivivi_game::hooks::hooks(hash).and_then(|h| h.w13).expect("w13 table");

        // Minimal PE RVA -> file offset lookup.
        let pe_off = u32::from_le_bytes(img[0x3c..0x40].try_into().unwrap()) as usize;
        let num_sec = u16::from_le_bytes(img[pe_off + 6..pe_off + 8].try_into().unwrap()) as usize;
        let opt_sz = u16::from_le_bytes(img[pe_off + 20..pe_off + 22].try_into().unwrap()) as usize;
        let sec_off = pe_off + 24 + opt_sz;
        let rva_slice = |rva: usize, len: usize| -> &[u8] {
            for i in 0..num_sec {
                let s = sec_off + i * 40;
                let vaddr = u32::from_le_bytes(img[s + 12..s + 16].try_into().unwrap()) as usize;
                let vsize = u32::from_le_bytes(img[s + 8..s + 12].try_into().unwrap()) as usize;
                let raw_ptr = u32::from_le_bytes(img[s + 20..s + 24].try_into().unwrap()) as usize;
                if rva >= vaddr && rva + len <= vaddr + vsize {
                    let off = raw_ptr + (rva - vaddr);
                    return &img[off..off + len];
                }
            }
            panic!("RVA {rva:#x} (len {len}) not found in PE sections");
        };

        // All 14 GO entry signatures.
        let fns: [(&str, vivivi_game::hooks::Function); 14] = [
            ("biquad_df1", w.biquad_df1),
            ("biquad_tdf2_2x", w.biquad_tdf2_2x),
            ("env_follower", w.env_follower),
            ("bezier_curve", w.bezier_curve),
            ("u32_table_bsearch", w.u32_table_bsearch),
            ("delay_tap_quantize", w.delay_tap_quantize),
            ("onepole_iir", w.onepole_iir),
            ("job_scheduler_pick", w.job_scheduler_pick),
            ("tracker_insert", w.tracker_insert),
            ("swisstable_lookup", w.swisstable_lookup),
            ("pool_alloc_aligned", w.pool_alloc_aligned),
            ("page_sweep_release", w.page_sweep_release),
            ("sparse_hash_clear", w.sparse_hash_clear),
            ("tagged_ptr_filter", w.tagged_ptr_filter),
        ];
        for (name, f) in fns {
            assert_eq!(rva_slice(f.rva, f.entry.len()), f.entry, "entry mismatch: {name} @ {:#x}", f.rva);
        }

        // All 5 patches (32 vmovntps + sfence, resampler, spinlock_ttas 43B, prefetch 2B+5B, f32_exp 15B).
        assert_eq!(w.mix_zero_vmovntps_rvas.len(), 32);
        for &rva in w.mix_zero_vmovntps_rvas {
            assert_eq!(rva_slice(rva - 2, 3), &[0xC5, 0xFC, 0x2B], "vmovntps @ {rva:#x}");
        }
        let patches: [(&str, vivivi_game::hooks::Patch); 6] = [
            ("mix_zero_sfence", w.mix_zero_sfence),
            ("resampler_vmovntps", w.resampler_vmovntps),
            ("spinlock_ttas", w.spinlock_ttas),
            ("prefetch_guard_skip", w.prefetch_guard_skip),
            ("prefetch_nta_to_t0", w.prefetch_nta_to_t0),
            ("f32_exp_patch", w.f32_exp_patch),
        ];
        for (name, p) in patches {
            assert_eq!(p.old.len(), p.new.len(), "length mismatch: {name}");
            assert_eq!(rva_slice(p.rva, p.old.len()), p.old, "patch old mismatch: {name} @ {:#x}", p.rva);
        }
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
    vivivi_hle::modules::audio::set_no_audio_output(on);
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
    if crate::subrender::lpt_dynamic_pop_installed() {
        tracing::info!(
            "hook: VIVIVI_PHASE_ORDER deferred (subrender dynamic LPT pop active; set VIVIVI_LPT_DYNAMIC_POP=0 to use static VIVIVI_PHASE_ORDER)"
        );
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

// ---------------------------------------------------------------------------
// Wave 16D: 7 native game CPU detours (`VIVIVI_W16_HOOKS`, default ON)
//   - Master gate: `VIVIVI_OPT_GAME_HOOKS` AND `VIVIVI_W16_HOOKS`
//   - Per-hook toggles: `VIVIVI_W16_H1`..`VIVIVI_W16_H7` (default ON)
// ---------------------------------------------------------------------------

#[allow(unsafe_op_in_unsafe_fn)]
mod wave16_hooks {
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering};

    static BASE: AtomicUsize = AtomicUsize::new(0);
    static H4_INSTALLED: AtomicBool = AtomicBool::new(false);

    static ORIG_H1: AtomicUsize = AtomicUsize::new(0);
    static ORIG_H2: AtomicUsize = AtomicUsize::new(0);
    static ORIG_H3: AtomicUsize = AtomicUsize::new(0);
    static ORIG_H4: AtomicUsize = AtomicUsize::new(0);
    static ORIG_H5: AtomicUsize = AtomicUsize::new(0);
    static ORIG_H6: AtomicUsize = AtomicUsize::new(0);
    static ORIG_H7: AtomicUsize = AtomicUsize::new(0);

    #[inline]
    fn env_enabled(name: &str) -> bool {
        !std::env::var(name)
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"))
    }

    // =======================================================================
    // H4: Entity/resource readiness predicate (`0x0008_6D80`)
    //   - 256-entry lock-free Granlund-Montgomery 64-bit div cache indexed by pool_type: u8
    //   - Inlined & deduplicated ECS lookups `0x4e681d0` + `0x4e34680`, `0x5162130` + `0x4e2a2d0`
    // =======================================================================

    #[repr(align(32))]
    struct GmSlot {
        seq: AtomicU64,
        stride: AtomicU64,
        magic: AtomicU64,
        params: AtomicU64,
    }

    impl GmSlot {
        const fn new() -> Self {
            Self {
                seq: AtomicU64::new(0),
                stride: AtomicU64::new(0),
                magic: AtomicU64::new(0),
                params: AtomicU64::new(0),
            }
        }
    }

    static GM_CACHE: [GmSlot; 256] = [const { GmSlot::new() }; 256];

    /// Computes exact Granlund-Montgomery magic multiplier for dividing any `u64`
    /// dividend by a `u32` divisor `d >= 1`.
    /// Returns `(magic, params)` where `params = (kind << 56) | shift`:
    /// - `kind == 0`: power of 2 (incl. 1) -> `n >> shift`
    /// - `kind == 1`: simple high-mul -> `((n * m) >> 64) >> shift`
    /// - `kind == 2`: add high-mul -> `(((n - t) >> 1) + t) >> shift`
    #[inline]
    pub(super) fn compute_gm_magic_u32(d: u32) -> (u64, u64) {
        debug_assert!(d >= 1);
        if d.is_power_of_two() {
            return (0, d.trailing_zeros() as u64);
        }
        let d128 = d as u128;
        let l = 32 - (d - 1).leading_zeros();
        let s_simple = l - 1;
        let two_p_simple = 1u128 << (64 + s_simple);
        let q_s = two_p_simple / d128;
        let r_s = two_p_simple % d128;
        let e_s = d128 - r_s;
        if e_s <= (1u128 << s_simple) && q_s + 1 <= u64::MAX as u128 {
            return ((q_s + 1) as u64, (1u64 << 56) | (s_simple as u64));
        }
        let two_p = 1u128 << (64 + l);
        let m_full = (two_p / d128) + 1;
        let m_prime = (m_full - (1u128 << 64)) as u64;
        (m_prime, (2u64 << 56) | ((l - 1) as u64))
    }

    #[inline(always)]
    pub(super) fn gm_eval_u64(n: u64, magic: u64, params: u64) -> u64 {
        let kind = params >> 56;
        let shift = (params & 0xff) as u32;
        match kind {
            0 => n >> shift,
            1 => (((n as u128).wrapping_mul(magic as u128)) >> 64) as u64 >> shift,
            _ => {
                let t = (((n as u128).wrapping_mul(magic as u128)) >> 64) as u64;
                (((n - t) >> 1) + t) >> shift
            }
        }
    }

    #[inline]
    fn fast_div_pool(pool_type: u8, diff: u64, stride: u64) -> u64 {
        if stride == 0 {
            return 0;
        }
        if stride > u32::MAX as u64 {
            return diff / stride;
        }
        let slot = &GM_CACHE[pool_type as usize];
        let s1 = slot.seq.load(Ordering::Acquire);
        if (s1 & 1) == 0 {
            let cached_d = slot.stride.load(Ordering::Relaxed);
            let magic = slot.magic.load(Ordering::Relaxed);
            let params = slot.params.load(Ordering::Relaxed);
            std::sync::atomic::fence(Ordering::Acquire);
            if slot.seq.load(Ordering::Relaxed) == s1 && cached_d == stride {
                return gm_eval_u64(diff, magic, params);
            }
        }
        let (magic, params) = compute_gm_magic_u32(stride as u32);
        // Best-effort lock-free seqlock publish; on contention we still return exact result.
        let cur = slot.seq.load(Ordering::Relaxed);
        if (cur & 1) == 0
            && slot
                .seq
                .compare_exchange(cur, cur.wrapping_add(1), Ordering::AcqRel, Ordering::Relaxed)
                .is_ok()
        {
            slot.stride.store(stride, Ordering::Relaxed);
            slot.magic.store(magic, Ordering::Relaxed);
            slot.params.store(params, Ordering::Relaxed);
            slot.seq.store(cur.wrapping_add(2), Ordering::Release);
        }
        gm_eval_u64(diff, magic, params)
    }

    /// Shared ECS archetype lookup used by `0x4e681d0` (+0x78), `0x4e34680` (+0x44),
    /// and `0x5162130` (+0x60).
    #[inline(always)]
    unsafe fn ecs_arch_header(base: usize, handle: u32) -> Option<(*const u8, u32, u32)> {
        let arch_idx = ((handle >> 17) & 0x1f) as usize;
        let arch = ((base + 0x0abb_f3b0) as *const u8).add(arch_idx * 0x238);
        let stride = arch.add(0x14).cast::<u32>().read();
        if stride == 0 {
            return None;
        }
        Some((arch, stride, handle & 0x1ffff))
    }

    #[inline(always)]
    unsafe fn ecs_comp_from_arch(arch: *const u8, stride: u32, idx: u32, slot_off: usize) -> *const u8 {
        let comp_slot = arch.add(slot_off).cast::<u8>().read() as u32;
        if comp_slot == 0xff {
            return std::ptr::null();
        }
        let lookup = arch.add(0x20).cast::<*const u16>().read();
        let row = stride.wrapping_mul(idx).wrapping_add(comp_slot) as usize;
        let slot_idx = lookup.add(row).read() as u64;
        if slot_idx == 0xffff {
            return std::ptr::null();
        }
        let pools = arch.add(0x30).cast::<*const u8>().read();
        let entry = pools.add((comp_slot as usize) << 4);
        let elem_stride = entry.add(8).cast::<u64>().read();
        let pool_base = entry.cast::<usize>().read();
        pool_base.wrapping_add(slot_idx.wrapping_mul(elem_stride) as usize) as *const u8
    }

    #[inline(always)]
    unsafe fn ecs_lookup_4e2a2d0(base: usize, handle: u32) -> *const u8 {
        if (handle & 0x3e_0000) != 0x04_0000 {
            return std::ptr::null();
        }
        let idx = handle & 0x1ffff;
        let stride = ((base + 0x0abb_dfe4) as *const u32).read();
        let lookup = ((base + 0x0abb_dff0) as *const *const u16).read();
        let row = idx.wrapping_mul(stride).wrapping_add(8) as usize;
        let slot_idx = lookup.add(row).read() as u64;
        if slot_idx == 0xffff {
            return std::ptr::null();
        }
        let pools = ((base + 0x0abb_e000) as *const *const u8).read();
        let elem_stride = pools.add(0x88).cast::<u64>().read();
        let pool_base = pools.add(0x80).cast::<usize>().read();
        pool_base.wrapping_add(slot_idx.wrapping_mul(elem_stride) as usize) as *const u8
    }

    #[inline]
    unsafe fn h4_entity_ready_impl(entity: *const u8, flag: u8) -> u8 {
        let base = BASE.load(Ordering::Relaxed);
        let comp28 = entity.add(0x28).cast::<*const u8>().read();
        if comp28.is_null() {
            return 0;
        }
        let kind = entity.add(0x30).read();
        let check_0x86f36 = |entity: *const u8| -> u8 {
            // SAFETY: valid entity pointer matching `0x0008_6F36`.
            unsafe {
                let p20 = entity.add(0x20).cast::<*const u8>().read();
                let arg = p20.add(0x2a0).cast::<usize>().read();
                let fn_452090: extern "win64" fn(usize) -> u8 = std::mem::transmute(base + 0x0045_2090);
                if fn_452090(arg) == 0 {
                    return 1;
                }
                let handle = entity.add(0x9c).cast::<u32>().read();
                let obj = ecs_lookup_4e2a2d0(base, handle);
                if obj.is_null() {
                    return 0;
                }
                let sub = obj.add(0x30).cast::<*const u8>().read();
                if sub.is_null() {
                    return 0;
                }
                if sub.add(0x408).cast::<u32>().read() == 0 {
                    return 0;
                }
                (sub.add(0x40c).cast::<u32>().read() != 0) as u8
            }
        };

        if kind == 2 {
            let handle = entity.add(0x9c).cast::<u32>().read();
            let Some((arch, stride, idx)) = ecs_arch_header(base, handle) else {
                return 0;
            };
            // Inlined `0x4e681d0` (+0x78)
            let c1 = ecs_comp_from_arch(arch, stride, idx, 0x78);
            if c1.is_null()
                || c1.add(0x304).cast::<u32>().read() == 0
                || c1.add(0x169).read() != 1
            {
                return 0;
            }
            // Deduplicated `0x4e34680` (+0x44) — reuses `arch`, `stride`, `idx`!
            let c2 = ecs_comp_from_arch(arch, stride, idx, 0x44);
            if c2.is_null() {
                return 0;
            }
            let inner = c2.add(0x10).cast::<*const u8>().read();
            if inner.is_null() {
                return 0;
            }
            let fn_50385b0: extern "win64" fn(*const u8) -> u8 = std::mem::transmute(base + 0x0503_85b0);
            if fn_50385b0(inner) != 0 {
                return if flag != 0 { 1 } else { check_0x86f36(entity) };
            }
            let a = comp28.add(0x854).cast::<u32>().read();
            let b = comp28.add(0xb14).cast::<u16>().read();
            let fn_52f8e30: extern "win64" fn(u32, u16, u8) -> u32 = std::mem::transmute(base + 0x052f_8e30);
            let r = fn_52f8e30(a, b, 1);
            if flag == 0 && r == 0 {
                return check_0x86f36(entity);
            }
            return (r != 0) as u8;
        }

        if kind == 4 {
            if comp28.add(0x138).read() == 0x11 && comp28.add(0xa60).read() != 0 {
                return 0;
            }
            let flags_a4 = entity.add(0xa4).cast::<u32>().read();
            if ((!flags_a4) & 0x7ffe) == 0 {
                return 1;
            }
            let a0 = entity.add(0xa0).cast::<u32>().read();
            let fn_4d9d7a0: extern "win64" fn(u32, u32) -> u8 = std::mem::transmute(base + 0x04d9_d7a0);
            if fn_4d9d7a0(a0, a0 >> 16) != 0 {
                return 1;
            }
            if entity.add(0x80).cast::<usize>().read() == 0 {
                return 1;
            }
            let handle = entity.add(0x9c).cast::<u32>().read();
            let c3 = match ecs_arch_header(base, handle) {
                Some((arch, stride, idx)) => ecs_comp_from_arch(arch, stride, idx, 0x60),
                None => std::ptr::null(),
            };
            if c3.is_null() {
                return 1;
            }
            if (c3.add(0x59).read() & 4) == 0 {
                return 0;
            }
            let any_ptr = c3.add(0x18).cast::<u64>().read()
                | c3.add(0x10).cast::<u64>().read()
                | c3.add(0x20).cast::<u64>().read();
            if any_ptr == 0 || (c3.add(0x58).read() & 1) != 0 {
                return 1;
            }
            let count = c3.add(0x3c).cast::<u32>().read() as usize;
            if count == 0 {
                return 1;
            }
            let items = c3.add(0x40).cast::<*const *const u8>().read();
            let pool_descs = (base + 0x0abb_e7c0) as *const *const u8;
            let pool_bitmaps = (base + 0x0ab7_5fb0) as *const u8;
            for i in 0..count {
                let item = items.add(i).read();
                if item.add(0x28).cast::<u64>().read() != 0 {
                    continue;
                }
                let pool_type = item.add(0x30).read();
                let desc = pool_descs.add(pool_type as usize).read();
                let pool_base = desc.cast::<u64>().read();
                let stride = desc.add(8).cast::<u32>().read() as u64;
                let diff = (item as u64).wrapping_sub(pool_base);
                let q = fast_div_pool(pool_type, diff, stride);
                let bm = pool_bitmaps.add((pool_type as usize) << 4).cast::<*const u32>().read();
                let bit_idx = (q as u32) << 2;
                let word = bm.add((bit_idx >> 5) as usize).read();
                if ((word >> (bit_idx & 31)) & 1) != 0 {
                    // Original `0x86ef3: jb 0x86e71` with `ecx == 0` -> returns 0!
                    return 0;
                }
            }
            return 1;
        }

        1
    }

    extern "win64" fn h4_entity_ready_detour(entity: *const u8, flag: u8) -> u8 {
        // SAFETY: title passes valid entity pointer matching `0x0008_6D80`.
        unsafe { h4_entity_ready_impl(entity, flag) }
    }

    // =======================================================================
    // H1: Scene/LOD tree update (`0x0262_8250`)
    //   - Test-Before-Lock on all 4 unguarded lock RMWs
    //   - Inline small (<= 64B) bitset zeroing
    // =======================================================================

    #[inline]
    unsafe fn zero_bitset(dst: *mut u8, bytes: usize) {
        if bytes == 0 || dst.is_null() {
            return;
        }
        if bytes <= 64 {
            let mut off = 0usize;
            while off + 8 <= bytes {
                dst.add(off).cast::<u64>().write_unaligned(0);
                off += 8;
            }
            if off + 4 <= bytes {
                dst.add(off).cast::<u32>().write_unaligned(0);
                off += 4;
            }
            while off < bytes {
                dst.add(off).write(0);
                off += 1;
            }
        } else {
            std::ptr::write_bytes(dst, 0, bytes);
        }
    }

    #[inline(always)]
    unsafe fn call_readiness(base: usize, node: *mut u8, flag: u8) -> u8 {
        if H4_INSTALLED.load(Ordering::Relaxed) {
            h4_entity_ready_impl(node, flag)
        } else {
            let f: extern "win64" fn(*const u8, u8) -> u8 = std::mem::transmute(base + 0x0008_6d80);
            f(node, flag)
        }
    }

    extern "win64" fn h1_lod_tree_update_detour(
        node: *mut u8,
        ctx: *const u8,
        mask_a: u64,
        mask_b: u64,
        arg5: u8,
        arg6: u8,
        arg7: u8,
    ) {
        let base = BASE.load(Ordering::Relaxed);
        // SAFETY: exact mirror of `0x0262_8250..0x0262_8668`.
        unsafe {
            let ctx_q0 = ctx.cast::<u64>().read();
            let ctx_q8 = ctx.add(8).cast::<u64>().read();
            let shift_idx = (ctx_q8 >> 33) & 0xf;
            let cond = (((0x7d1eu32 >> shift_idx) & 1) != 0) && ((ctx_q8 & 4) == 0);
            let r11b = call_readiness(base, node, 0) & 1;
            let dl_94 = node.add(0x94).read();
            if cond {
                let p20 = node.add(0x20).cast::<*const u8>().read();
                let b84 = p20.add(0x84).read();
                let r2 = call_readiness(base, node, 1);
                if r2 == 0 && (b84 & 7) != 4 {
                    let bits_to_clear = ctx.cast::<u64>().read() >> 8;
                    let g = &*((base + 0x08d7_aa70) as *const AtomicU64);
                    // Test-Before-Lock #1: skip atomic bus lock when target bits are already clear.
                    if (g.load(Ordering::Relaxed) & bits_to_clear) != 0 {
                        g.fetch_and(!bits_to_clear, Ordering::AcqRel);
                    }
                }
            }
            let r12 = ctx_q0 >> 8;
            let al_94: u8;
            if arg5 != 0 {
                let dl95 = node.add(0x95).read();
                al_94 = node.add(0x94).read();
                let bit3 = if (r12 & mask_a) != 0 { 8u8 } else { 0u8 };
                node.add(0x95).write((dl95 & 0xf6) | bit3 | r11b);
                let edx = (node.add(0x96).read() & 0xf) as u32;
                let glob = ((base + 0x09df_7358) as *const u32).read();
                node.add(0x90).write(if ((glob >> edx) & 1) != 0 { 0xff } else { 0x00 });
            } else {
                node.add(0x91).write(0);
                let w8e = node.add(0x8e).cast::<u16>().read();
                let w8c = node.add(0x8c).cast::<u16>().read();
                let b94 = &*(node.add(0x94) as *const AtomicU8);
                if w8e == w8c {
                    // Test-Before-Lock #2: `lock or [rsi+0x94], 0x20`
                    if (b94.load(Ordering::Relaxed) & 0x20) == 0 {
                        b94.fetch_or(0x20, Ordering::AcqRel);
                    }
                } else {
                    // Test-Before-Lock #3: `lock and [rsi+0x94], 0xdf`
                    if (b94.load(Ordering::Relaxed) & 0x20) != 0 {
                        b94.fetch_and(0xdf, Ordering::AcqRel);
                    }
                }
                let ecx = if (r12 & mask_a) != 0 && (dl_94 & 0xc0) == 0x40 && arg6 != 0 {
                    node.add(0x90).write(0);
                    0u32
                } else {
                    node.add(0x90).read() as u32
                };
                let mut al95 = node.add(0x95).read();
                let r8b = node.add(0x94).read();
                let combined = mask_a | mask_b;
                let bit3 = if (r12 & combined) != 0 { 8u8 } else { 0u8 };
                al95 = (al95 & 0xf6) | r11b | bit3;
                node.add(0x95).write(al95);
                node.add(0x94).write(r8b & 0xbf);
                let edx = if (r8b & 0x10) != 0 {
                    ecx.max(0x33) - 0x33
                } else {
                    let mut d = ctx.read() as u32;
                    let flag_g = ((base + 0x09df_7334) as *const u8).read();
                    if d > ecx && (flag_g & 1) != 0 && (r12 & combined) != 0 {
                        let w96 = node.add(0x96).cast::<u16>().read();
                        let mask_g = ((base + 0x09df_7330) as *const u32).read();
                        let r9_low = (w96 & 0xf) as u32;
                        let clamp = ((mask_g >> r9_low) & 1) != 0
                            || (node.add(0x80).cast::<usize>().read() == 0 && r9_low != 5 && r9_low != 0)
                            || (w96 & 0x70) == 0x60
                            || (w96 & 0x7f) == 0x15;
                        if clamp {
                            let c33 = ecx.wrapping_add(0x33);
                            if c33 < d {
                                d = c33;
                            }
                        }
                    }
                    d
                };
                al95 &= 0xfb;
                node.add(0x90).write(edx as u8);
                node.add(0x95).write(al95);
                let r8_ptr = node.add(0x80).cast::<*mut u8>().read();
                if !r8_ptr.is_null() && (ctx_q8 & 0x1e_0000_0000) != 0x0c_0000_0000 {
                    let target = edx as u8;
                    let p91 = &*(r8_ptr.add(0x91) as *const AtomicU8);
                    let mut cur = p91.load(Ordering::Relaxed);
                    while cur < target {
                        match p91.compare_exchange_weak(
                            cur,
                            target,
                            Ordering::AcqRel,
                            Ordering::Relaxed,
                        ) {
                            Ok(_) => break,
                            Err(v) => cur = v,
                        }
                    }
                    if node.add(0x90).read() == 0xff {
                        let b95 = node.add(0x95).read();
                        if (b95 & 8) != 0 && ((b95 | arg7) & 1) == 0 {
                            let p94 = &*(r8_ptr.add(0x94) as *const AtomicU8);
                            // Test-Before-Lock #4: `lock and [r8+0x94], 0xdf`
                            if (p94.load(Ordering::Relaxed) & 0x20) != 0 {
                                p94.fetch_and(0xdf, Ordering::AcqRel);
                            }
                        }
                    }
                }
                let mut cur94 = node.add(0x94).read();
                if r11b != 0 {
                    cur94 &= 0x7f;
                    node.add(0x94).write(cur94);
                }
                al_94 = cur94;
            }
            if (al_94 & 3) != 0 {
                let w8e = node.add(0x8e).cast::<u16>().read();
                let c95 = node.add(0x95).read();
                node.add(0x95).write((c95 & 0xbf) | if w8e != 0 { 0x40 } else { 0 });
                let limit = node.add(0x13c).cast::<i32>().read();
                if limit != 0 {
                    let bytes = (node.add(0x138).cast::<u32>().read() as usize) << 2;
                    let dst = node.add(0x130).cast::<*mut u8>().read();
                    zero_bitset(dst, bytes);
                }
                if (node.add(0xb4).cast::<u32>().read() & 0x3e) == 8 {
                    #[repr(C, align(16))]
                    struct LookupRes {
                        _f0: u32,
                        len: u32,
                        ptr: *mut u32,
                    }
                    let mut res = LookupRes { _f0: 0, len: 0, ptr: std::ptr::null_mut() };
                    let fn_404d400: extern "win64" fn(*mut u8, *mut LookupRes) -> u8 =
                        std::mem::transmute(base + 0x0404_d400);
                    let ok = fn_404d400(node, &mut res);
                    if ok != 0 {
                        node.add(0x95).write(node.add(0x95).read() | 0x40);
                        if res.len != 0 && !res.ptr.is_null() {
                            let cur_limit = node.add(0x13c).cast::<i32>().read();
                            let bitset = node.add(0x130).cast::<*mut u32>().read();
                            for i in 0..res.len as usize {
                                let v = res.ptr.add(i).read();
                                if (v as i32) < cur_limit {
                                    let word = bitset.add((v >> 5) as usize);
                                    word.write(word.read() | (1u32 << (v & 31)));
                                }
                            }
                        }
                    }
                    if !res.ptr.is_null() {
                        let fn_4d9c130: extern "win64" fn(*mut u32) =
                            std::mem::transmute(base + 0x04d9_c130);
                        fn_4d9c130(res.ptr);
                    }
                }
            } else if (node.add(0x97).read() & 2) != 0 && node.add(0x13c).cast::<i32>().read() != 0 {
                let bytes = (node.add(0x138).cast::<u32>().read() as usize) << 2;
                let dst = node.add(0x130).cast::<*mut u8>().read();
                zero_bitset(dst, bytes);
            }
            if arg7 != 0 {
                let fn_2283440: extern "win64" fn(*mut u8) =
                    std::mem::transmute(base + 0x0228_3440);
                fn_2283440(node);
            }
        }
    }

    // =======================================================================
    // H2: LOD distances + blend widths (`0x0557_9CE0`)
    //   - Single gs:[0x58] + _tls_index read fast path of `0x04e656e0`
    //   - Branchless 4-lane SSE `vminps` preserving exact IEEE NaN operand order
    // =======================================================================

    #[cfg(target_arch = "x86_64")]
    #[inline(always)]
    unsafe fn read_tls_array() -> *const *const u8 {
        let ptr: *const *const u8;
        std::arch::asm!(
            "mov {}, gs:[0x58]",
            out(reg) ptr,
            options(nostack, readonly, preserves_flags),
        );
        ptr
    }

    #[inline]
    pub(super) fn lod_blend_widths_simd(d_scaled: [f32; 4], count: u32) -> [f32; 4] {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            use std::arch::x86_64::*;
            let d = _mm_loadu_ps(d_scaled.as_ptr());
            let d_prev = _mm_castsi128_ps(_mm_slli_si128(_mm_castps_si128(d), 4));
            let diffs = _mm_sub_ps(d, d_prev);
            let widths = _mm_mul_ps(diffs, _mm_set1_ps(0.5));
            let c0 = if count == 1 { 20.0f32 } else { 5.0f32 };
            let c1 = if count == 2 { 20.0f32 } else { 5.0f32 };
            let c2 = if count == 3 { 20.0f32 } else { 5.0f32 };
            // `minps(caps, widths)` returns `widths` if either operand is NaN — exact `vminss` order!
            let caps = _mm_set_ps(-1.0f32, c2, c1, c0);
            let res = _mm_min_ps(caps, widths);
            let mut out = [0.0f32; 4];
            _mm_storeu_ps(out.as_mut_ptr(), res);
            out[3] = -1.0f32;
            out
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            lod_blend_widths_scalar(d_scaled, count)
        }
    }

    #[cfg(test)]
    pub(super) fn lod_blend_widths_scalar(d_scaled: [f32; 4], count: u32) -> [f32; 4] {
        // Exact x86 `vminss(a, b)` semantics: `if a < b { a } else { b }` (returns `b` on NaN).
        let vminss = |a: f32, b: f32| if a < b { a } else { b };
        let c0 = if count == 1 { 20.0f32 } else { 5.0f32 };
        let c1 = if count == 2 { 20.0f32 } else { 5.0f32 };
        let c2 = if count == 3 { 20.0f32 } else { 5.0f32 };
        [
            vminss(c0, 0.5f32 * d_scaled[0]),
            vminss(c1, (d_scaled[1] - d_scaled[0]) * 0.5f32),
            vminss(c2, (d_scaled[2] - d_scaled[1]) * 0.5f32),
            -1.0f32,
        ]
    }

    extern "win64" fn h2_lod_distances_detour(
        obj: *const u8,
        out_dist: *mut [f32; 4],
        out_blend: *mut [f32; 4],
    ) -> u32 {
        let base = BASE.load(Ordering::Relaxed);
        // SAFETY: exact mirror of `0x0557_9CE0..0x0557_9E1F` and fast path of `0x04E6_56E0`.
        unsafe {
            let mut d = [0.0f32; 4];
            let mut count = 0u32;
            let data = obj.add(8).cast::<*const u8>().read();
            if data.add(0x50).cast::<u64>().read() != 0 {
                d[0] = data.add(0x70).cast::<f32>().read();
                if data.add(0x58).cast::<u64>().read() != 0 {
                    d[1] = data.add(0x74).cast::<f32>().read();
                    if data.add(0x60).cast::<u64>().read() != 0 {
                        d[2] = data.add(0x78).cast::<f32>().read();
                        if data.add(0x68).cast::<u64>().read() != 0 {
                            d[3] = data.add(0x7c).cast::<f32>().read();
                            count = 3;
                        } else {
                            count = 2;
                        }
                    } else {
                        count = 1;
                    }
                }
            }

            let vtbl = obj.cast::<*const usize>().read();
            let vfn_addr = vtbl.add(0x180 / 8).read();
            let scale: f32 = if vfn_addr == base + 0x04e6_56e0 {
                #[cfg(target_arch = "x86_64")]
                {
                    let tls_idx = ((base + 0x06e0_8b2c) as *const u32).read() as usize;
                    let tls_array = read_tls_array();
                    let tls_slot = tls_array.add(tls_idx).read();
                    if tls_slot.add(8).read() != 0 {
                        let tls0 = tls_array.read();
                        let flags = tls0.add(0x12d8).cast::<u32>().read();
                        let kind = obj.add(0x33c).read();
                        let tbl = (base + 0x0a15_e080) as *const u8;
                        let sh = (((flags & 0x20) >> 5) << 7) as usize;
                        if (kind & 0x1a) == 2 {
                            let (off_a, off_b) = if (flags & 6) != 0 {
                                (0x12cusize, 0x108usize)
                            } else {
                                (sh + 0xac, sh + 0x88)
                            };
                            tbl.add(off_a + 4).cast::<f32>().read()
                                * tbl.add(off_b).cast::<f32>().read()
                        } else if (kind & 4) != 0 {
                            let (off_a, off_b) = if (flags & 6) != 0 {
                                (0x12cusize, 0x10cusize)
                            } else {
                                (sh + 0xac, sh + 0x8c)
                            };
                            tbl.add(off_a + 8).cast::<f32>().read()
                                * tbl.add(off_b).cast::<f32>().read()
                        } else {
                            let off = if (flags & 6) != 0 { 0x100usize } else { sh + 0x80 };
                            tbl.add(off).cast::<f32>().read()
                        }
                    } else {
                        let f: extern "win64" fn(*const u8) -> f32 = std::mem::transmute(vfn_addr);
                        f(obj)
                    }
                }
                #[cfg(not(target_arch = "x86_64"))]
                {
                    let f: extern "win64" fn(*const u8) -> f32 = std::mem::transmute(vfn_addr);
                    f(obj)
                }
            } else {
                let f: extern "win64" fn(*const u8) -> f32 = std::mem::transmute(vfn_addr);
                f(obj)
            };

            let d_scaled = [scale * d[0], scale * d[1], scale * d[2], scale * d[3]];
            out_dist.write(d_scaled);
            out_blend.write(lod_blend_widths_simd(d_scaled, count));
            count
        }
    }

    // =======================================================================
    // H3: 2-stage ITU-R BS.1770 K-weighting biquad + energy sum (`0x04E5_F5E0`)
    //   - Pure 0-global function; both `0x04e5f640` stages inlined in XMM regs
    // =======================================================================

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx,fma")]
    unsafe fn kweight_stage_fma(s: *mut u8, x: std::arch::x86_64::__m128) -> std::arch::x86_64::__m128 {
        use std::arch::x86_64::*;
        let x0 = _mm_permute_ps::<0x00>(x);
        let x1 = _mm_permute_ps::<0x55>(x);
        let x2 = _mm_permute_ps::<0xaa>(x);
        let x3 = _mm_permute_ps::<0xff>(x);
        let mut y = _mm_mul_ps(x3, _mm_load_ps(s.add(0x50).cast::<f32>()));
        y = _mm_fmadd_ps(x2, _mm_load_ps(s.add(0x60).cast::<f32>()), y);
        y = _mm_fmadd_ps(x1, _mm_load_ps(s.add(0x70).cast::<f32>()), y);
        let s1 = _mm_load_ps(s.add(0x10).cast::<f32>());
        y = _mm_fmadd_ps(x0, _mm_load_ps(s.add(0x80).cast::<f32>()), y);
        let s0 = _mm_load_ps(s.cast::<f32>());
        y = _mm_fmadd_ps(s0, _mm_load_ps(s.add(0x90).cast::<f32>()), y);
        y = _mm_fmadd_ps(s1, _mm_load_ps(s.add(0xa0).cast::<f32>()), y);
        let t2 = _mm_shuffle_ps::<0x98>(_mm_movelh_ps(s0, y), y);
        let t1 = _mm_shuffle_ps::<0x48>(_mm_movelh_ps(s1, s0), y);
        let mut out = _mm_mul_ps(t2, _mm_load_ps(s.add(0x30).cast::<f32>()));
        out = _mm_fmadd_ps(t1, _mm_load_ps(s.add(0x40).cast::<f32>()), out);
        out = _mm_fmadd_ps(y, _mm_load_ps(s.add(0x20).cast::<f32>()), out);
        _mm_store_ps(s.add(0x10).cast::<f32>(), _mm_permute_ps::<0xaa>(y));
        _mm_store_ps(s.cast::<f32>(), _mm_permute_ps::<0xff>(y));
        out
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx,fma")]
    pub(super) unsafe fn kweight_biquad_fma(state: *mut u8, input: *const [f32; 4], ch: u32) -> f32 {
        use std::arch::x86_64::*;
        let off = (ch as usize).wrapping_mul(0xb0);
        let x = _mm_loadu_ps(input.cast::<f32>());
        let mid = kweight_stage_fma(state.add(off + 0x8d90), x);
        let out = kweight_stage_fma(state.add(off + 0x98a0), mid);
        let sq = _mm_mul_ps(out, out);
        let h1 = _mm_hadd_ps(sq, sq);
        let h2 = _mm_hadd_ps(h1, h1);
        _mm_cvtss_f32(h2)
    }

    pub(super) unsafe fn kweight_biquad_scalar(state: *mut u8, input: *const [f32; 4], ch: u32) -> f32 {
        let stage = |s: *mut u8, x: [f32; 4]| -> [f32; 4] {
            // SAFETY: valid 16-byte aligned biquad stage matching `0x04E5_F640`.
            unsafe {
                let ld = |off: usize| -> [f32; 4] { s.add(off).cast::<[f32; 4]>().read() };
                let s0 = ld(0x00);
                let s1 = ld(0x10);
                let c20 = ld(0x20);
                let c30 = ld(0x30);
                let c40 = ld(0x40);
                let c50 = ld(0x50);
                let c60 = ld(0x60);
                let c70 = ld(0x70);
                let c80 = ld(0x80);
                let c90 = ld(0x90);
                let ca0 = ld(0xa0);
                let mut y = [0.0f32; 4];
                for i in 0..4 {
                    let mut v = x[3] * c50[i];
                    v = x[2].mul_add(c60[i], v);
                    v = x[1].mul_add(c70[i], v);
                    v = x[0].mul_add(c80[i], v);
                    v = s0[i].mul_add(c90[i], v);
                    v = s1[i].mul_add(ca0[i], v);
                    y[i] = v;
                }
                let t2 = [s0[0], y[0], y[1], y[2]];
                let t1 = [s1[0], s0[0], y[0], y[1]];
                let mut out = [0.0f32; 4];
                for i in 0..4 {
                    let mut v = t2[i] * c30[i];
                    v = t1[i].mul_add(c40[i], v);
                    v = y[i].mul_add(c20[i], v);
                    out[i] = v;
                }
                s.add(0x10).cast::<[f32; 4]>().write([y[2]; 4]);
                s.cast::<[f32; 4]>().write([y[3]; 4]);
                out
            }
        };
        let off = (ch as usize).wrapping_mul(0xb0);
        let mid = stage(state.add(off + 0x8d90), input.read());
        let out = stage(state.add(off + 0x98a0), mid);
        let sq = [out[0] * out[0], out[1] * out[1], out[2] * out[2], out[3] * out[3]];
        (sq[0] + sq[1]) + (sq[2] + sq[3])
    }

    extern "win64" fn h3_kweight_biquad_detour(
        state: *mut u8,
        input: *const [f32; 4],
        ch: u32,
    ) -> f32 {
        #[cfg(target_arch = "x86_64")]
        if std::is_x86_feature_detected!("avx") && std::is_x86_feature_detected!("fma") {
            // SAFETY: feature-detected AVX+FMA; valid aligned filter state and input.
            return unsafe { kweight_biquad_fma(state, input, ch) };
        }
        // SAFETY: valid filter state and input.
        unsafe { kweight_biquad_scalar(state, input, ch) }
    }

    // =======================================================================
    // H5: Fused 4-fn read-only predicate (`0x04EC_80C0`)
    //   - Combines `0x04ec80c0` + `0x04ec8110` + `0x04ec8180` + `0x04ec8200`
    // =======================================================================

    #[inline(always)]
    fn cvttss_i64_exact(v: f32) -> i64 {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            std::arch::x86_64::_mm_cvttss_si64(std::arch::x86_64::_mm_set_ss(v))
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            if v.is_nan() || v < i64::MIN as f32 || v >= 9223372036854775808.0f32 {
                i64::MIN
            } else {
                v as i64
            }
        }
    }

    #[inline]
    pub(super) unsafe fn h5_fused_pred_impl(
        obj: *const u8,
        flags: u8,
        tbl_global: *const u8,
        g1_idx: u8,
        g2_idx: u8,
    ) -> u8 {
        if (flags & 1) == 0 {
            return 0;
        }
        let p0 = obj.cast::<*const u8>().read();
        let idx14 = p0.add(0xd14).cast::<u16>().read() as usize;
        let tbl_off = idx14 * 48;
        if (tbl_global.add(tbl_off).cast::<u32>().read() & 0x1c) != 0x10 {
            return 0;
        }
        let type_id = p0.add(0xd10).cast::<u32>().read();
        if type_id != 0x7f3a_6aa9 {
            // `0x4ec8110` returns 0 (needs 0x7f3a6aa9); `0x4ec8180` returns 0 -> `0 ^ 1 = 1`.
            return 1;
        }
        // Share intermediate pointers across both `0x4ec8110` and `0x4ec8180`!
        let p0_vtbl = p0.cast::<*const u8>().read();
        let r8 = p0_vtbl.add(0x50).cast::<*const u8>().read();
        let p0_c88 = p0.add(0xc88).cast::<*const u8>().read();
        let p1 = obj.add(8).cast::<*const *const u8>().read();
        let base_slot = p0_c88.cast::<u16>().read() as usize;

        if g1_idx != 0 {
            let entry = r8.add((g1_idx as usize) << 4);
            let w_m8 = entry.sub(8).cast::<u16>().read() as usize;
            let w_m6 = entry.sub(6).cast::<u16>().read() as usize;
            let field_off = p0_c88.add((base_slot + w_m6) * 24 + 0xc).cast::<u16>().read() as usize;
            let target = p1.add(w_m8).read();
            let fval = target.add(field_off).cast::<f32>().read();
            if (cvttss_i64_exact(fval) & 1) != 0 {
                return 0;
            }
        }
        if g2_idx == 0 {
            return 1;
        }
        let entry = r8.add((g2_idx as usize) << 4);
        let w_m8 = entry.sub(8).cast::<u16>().read() as usize;
        let w_m6 = entry.sub(6).cast::<u16>().read() as usize;
        let field_off = p0_c88.add((base_slot + w_m6) * 24 + 0xc).cast::<u16>().read() as usize;
        let target = p1.add(w_m8).read();
        let val = target.add(field_off).cast::<u32>().read();
        (val == 0) as u8
    }

    extern "win64" fn h5_fused_pred_detour(obj: *const u8, flags: u8) -> u8 {
        let base = BASE.load(Ordering::Relaxed);
        // SAFETY: exact mirror of `0x04EC_80C0` fused with `0x04EC_8110`/`8180`/`8200`.
        unsafe {
            let tbl_global = ((base + 0x0842_0a48) as *const *const u8).read();
            let g1 = ((base + 0x07b9_a44f) as *const u8).read();
            let g2 = ((base + 0x07b9_a445) as *const u8).read();
            h5_fused_pred_impl(obj, flags, tbl_global, g1, g2)
        }
    }

    // =======================================================================
    // H6: Audio `f32 -> i16` PCM conversion (`0x04E6_4B10`)
    //   - TLS aligned scratch buffer (eliminates `_chkstk`)
    //   - 256-bit AVX2 YMM loop (16 floats/iter) + exact bulk/tail semantics
    // =======================================================================

    const PCM_SCALE: f32 = 32767.0;

    #[repr(align(32))]
    struct AlignedScratch(Vec<i16>);

    thread_local! {
        static H6_SCRATCH: RefCell<AlignedScratch> = const { RefCell::new(AlignedScratch(Vec::new())) };
    }

    /// Exact match of `vcvtps2dq(x * 32767.0)` + `vpackssdw` (round-to-nearest-even, NaN/+-inf -> -32768).
    #[inline]
    pub(super) fn f32_to_i16_bulk_scalar_sample(x: f32) -> i16 {
        let scaled = x * PCM_SCALE;
        let i = if scaled.is_nan() || scaled < (i32::MIN as f32) || scaled >= 2147483648.0f32 {
            i32::MIN
        } else {
            scaled.round_ties_even() as i32
        };
        i.clamp(i16::MIN as i32, i16::MAX as i32) as i16
    }

    /// Exact match of the original tail loop: `vfmadd231ps(0.5, x, 32767.0)` -> `vroundps(_, 9)` (floor)
    /// -> `vcvttps2dq` -> `vpackssdw`.
    #[inline]
    pub(super) fn f32_to_i16_tail_scalar_sample(x: f32) -> i16 {
        let v = x.mul_add(PCM_SCALE, 0.5f32).floor();
        let i = if v.is_nan() || v < (i32::MIN as f32) || v >= 2147483648.0f32 {
            i32::MIN
        } else {
            v as i32
        };
        i.clamp(i16::MIN as i32, i16::MAX as i32) as i16
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe fn convert_f32_to_i16_avx2(src: *const f32, dst: *mut i16, count: usize) {
        use std::arch::x86_64::*;
        let scale = _mm256_set1_ps(PCM_SCALE);
        let bulk = count & !7;
        let mut i = 0usize;
        // 16 floats -> 16 i16 per iteration (YMM AVX2).
        while i + 16 <= bulk {
            let a = _mm256_mul_ps(_mm256_loadu_ps(src.add(i)), scale);
            let b = _mm256_mul_ps(_mm256_loadu_ps(src.add(i + 8)), scale);
            let ia = _mm256_cvtps_epi32(a);
            let ib = _mm256_cvtps_epi32(b);
            let packed = _mm256_packs_epi32(ia, ib);
            // Fix per-128-bit-lane interleaving: [ia0..3, ia4..7, ib0..3, ib4..7].
            let ordered = _mm256_permute4x64_epi64::<0xD8>(packed);
            _mm256_storeu_si256(dst.add(i).cast::<__m256i>(), ordered);
            i += 16;
        }
        // Remaining 8 floats (if `bulk` wasn't a multiple of 16).
        if i + 8 <= bulk {
            let s128 = _mm_set1_ps(PCM_SCALE);
            let lo = _mm_mul_ps(_mm_loadu_ps(src.add(i)), s128);
            let hi = _mm_mul_ps(_mm_loadu_ps(src.add(i + 4)), s128);
            let ilo = _mm_cvtps_epi32(lo);
            let ihi = _mm_cvtps_epi32(hi);
            let packed = _mm_packs_epi32(ilo, ihi);
            _mm_storeu_si128(dst.add(i).cast::<__m128i>(), packed);
            i += 8;
        }
        // Exact tail (0..7 samples): `floor(fma(x, 32767.0, 0.5)) -> cvttps2dq -> packssdw`.
        while i < count {
            dst.add(i).write(f32_to_i16_tail_scalar_sample(src.add(i).read()));
            i += 1;
        }
    }

    pub(super) unsafe fn convert_f32_to_i16_scalar(src: *const f32, dst: *mut i16, count: usize) {
        let bulk = count & !7;
        for i in 0..bulk {
            dst.add(i).write(f32_to_i16_bulk_scalar_sample(src.add(i).read()));
        }
        for i in bulk..count {
            dst.add(i).write(f32_to_i16_tail_scalar_sample(src.add(i).read()));
        }
    }

    #[inline]
    pub(super) unsafe fn convert_f32_to_i16(src: *const f32, dst: *mut i16, count: usize) {
        #[cfg(target_arch = "x86_64")]
        if std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma") {
            convert_f32_to_i16_avx2(src, dst, count);
            return;
        }
        convert_f32_to_i16_scalar(src, dst, count);
    }

    extern "win64" fn h6_audio_f32_to_i16_detour(stream: *mut u8) -> u32 {
        let base = BASE.load(Ordering::Relaxed);
        // SAFETY: exact mirror of `0x04E6_4B10..0x04E6_4EAE`.
        unsafe {
            let idx = stream.add(0x5b58).cast::<i32>().read();
            let tbl = (base + 0x09ae_8960) as *const u8;
            let row_off = (idx as isize) * 12;
            let slot = tbl.offset(row_off + 0x338).cast::<i32>().read();
            let fn_4eaa940: extern "win64" fn(i32, u32) = std::mem::transmute(base + 0x04ea_a940);
            let fn_4e64eb0: extern "win64" fn(i32) = std::mem::transmute(base + 0x04e6_4eb0);
            if slot < 0 {
                fn_4eaa940(idx, 4);
                fn_4e64eb0(idx);
                return 0;
            }
            let byte_len = tbl.offset(row_off + 0x334).cast::<i32>().read();
            let samples = byte_len >> 2;
            if samples <= 0 {
                fn_4eaa940(idx, 4);
                fn_4e64eb0(idx);
                return (samples.wrapping_add(samples)) as u32;
            }
            let src_base = ((base + 0x09ae_98a8) as *const *const u8).read();
            let src = src_base
                .add((slot.wrapping_mul(0x1e00) as usize) + 0x14000)
                .cast::<f32>();
            let count = samples as usize;
            let fn_4e64f00: extern "win64" fn(*mut u8, *const i16, u32, u32, u8) =
                std::mem::transmute(base + 0x04e6_4f00);

            H6_SCRATCH.with(|cell| {
                let mut scratch = cell.borrow_mut();
                if scratch.0.len() < count {
                    scratch.0.resize(count, 0);
                }
                let dst = scratch.0.as_mut_ptr();
                // SAFETY: `src` holds `count` floats, `dst` has len >= `count`, `stream+0x100` valid.
                unsafe {
                    convert_f32_to_i16(src, dst, count);
                    fn_4e64f00(stream.add(0x100), dst, (samples.wrapping_add(samples)) as u32, 0, 0);
                }
            });

            let cur_idx = stream.add(0x5b58).cast::<i32>().read();
            fn_4eaa940(cur_idx, 4);
            fn_4e64eb0(stream.add(0x5b58).cast::<i32>().read());
            (samples.wrapping_add(samples)) as u32
        }
    }

    // =======================================================================
    // H7: Vyukov MPMC priority-queue pop (`0x04D9_D9F0`)
    //   - Inlines `0x04d9da50` + `0x04d9da60`, hoists queue array base,
    //     adds `spin_loop()` on CAS/jns retry.
    // =======================================================================

    #[inline]
    pub(super) unsafe fn mpmc_queue_pop(q: *mut u8) -> *mut u8 {
        let tail_atomic = &*(q.add(4) as *const AtomicU32);
        let mut tail = tail_atomic.load(Ordering::Relaxed);
        loop {
            let slot = (tail & 0x7ff) as usize;
            let seq_atomic = &*(q.add(8 + slot * 4) as *const AtomicU32);
            let seq = seq_atomic.load(Ordering::Acquire);
            let next_tail = tail.wrapping_add(1);
            let diff = seq.wrapping_sub(next_tail) as i32;
            if diff == 0 {
                match tail_atomic.compare_exchange_weak(
                    tail,
                    next_tail,
                    Ordering::AcqRel,
                    Ordering::Relaxed,
                ) {
                    Ok(_) => {
                        let item = q.add(0x2008 + slot * 8).cast::<*mut u8>().read();
                        seq_atomic.store(tail.wrapping_add(0x800), Ordering::Release);
                        return item;
                    }
                    Err(actual) => {
                        tail = actual;
                        core::hint::spin_loop();
                    }
                }
            } else if diff < 0 {
                return std::ptr::null_mut();
            } else {
                core::hint::spin_loop();
                tail = tail_atomic.load(Ordering::Relaxed);
            }
        }
    }

    extern "win64" fn h7_mpmc_pop_detour(pq: *mut u8) -> *mut u8 {
        // SAFETY: exact mirror of `0x04D9_D9F0` + `0x04D9_DA50` + `0x04D9_DA60`.
        unsafe {
            let mut prio = pq.add(0x18).cast::<i32>().read();
            if prio < 0 {
                return std::ptr::null_mut();
            }
            let arr_base = pq.add(8).cast::<*mut u8>().read();
            while prio >= 0 {
                let q = arr_base.add((prio as usize) * 0x6008);
                let head = (*(q as *const AtomicU32)).load(Ordering::Relaxed);
                let tail = (*(q.add(4) as *const AtomicU32)).load(Ordering::Relaxed);
                if head != tail {
                    let item = mpmc_queue_pop(q);
                    if !item.is_null() {
                        return item;
                    }
                }
                prio -= 1;
            }
            std::ptr::null_mut()
        }
    }

    // =======================================================================
    // Installer
    // =======================================================================

    pub fn install(blake3_hex: &str, base: usize) {
        if !env_enabled("VIVIVI_OPT_GAME_HOOKS") || !env_enabled("VIVIVI_W16_HOOKS") {
            return;
        }
        let Some(w16) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.w16) else {
            return;
        };
        BASE.store(base, Ordering::Release);

        let mut installed: Vec<&'static str> = Vec::with_capacity(7);
        let try_detour = |label: &'static str,
                          env_flag: &'static str,
                          f: &vivivi_game::hooks::Function,
                          hook: usize,
                          orig: &AtomicUsize,
                          installed: &mut Vec<&'static str>| {
            if !env_enabled(env_flag) {
                return false;
            }
            // SAFETY: verified exact build hash & entry bytes; no title threads running yet.
            match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, orig) } {
                Ok(()) => {
                    installed.push(label);
                    true
                }
                Err(e) => {
                    tracing::warn!("hook: wave16 {label} at title+{:#x} not placed: {e}", f.rva);
                    false
                }
            }
        };

        // Install H4 first so H1 can observe `H4_INSTALLED`.
        if try_detour(
            "H4(0x00086d80)",
            "VIVIVI_W16_H4",
            &w16.h4_entity_ready,
            h4_entity_ready_detour as *const () as usize,
            &ORIG_H4,
            &mut installed,
        ) {
            H4_INSTALLED.store(true, Ordering::Release);
        }
        try_detour(
            "H1(0x02628250)",
            "VIVIVI_W16_H1",
            &w16.h1_lod_tree_update,
            h1_lod_tree_update_detour as *const () as usize,
            &ORIG_H1,
            &mut installed,
        );
        try_detour(
            "H2(0x05579ce0)",
            "VIVIVI_W16_H2",
            &w16.h2_lod_distances,
            h2_lod_distances_detour as *const () as usize,
            &ORIG_H2,
            &mut installed,
        );
        try_detour(
            "H3(0x04e5f5e0)",
            "VIVIVI_W16_H3",
            &w16.h3_kweight_biquad,
            h3_kweight_biquad_detour as *const () as usize,
            &ORIG_H3,
            &mut installed,
        );
        try_detour(
            "H5(0x04ec80c0)",
            "VIVIVI_W16_H5",
            &w16.h5_fused_pred,
            h5_fused_pred_detour as *const () as usize,
            &ORIG_H5,
            &mut installed,
        );
        try_detour(
            "H6(0x04e64b10)",
            "VIVIVI_W16_H6",
            &w16.h6_audio_f32_to_i16,
            h6_audio_f32_to_i16_detour as *const () as usize,
            &ORIG_H6,
            &mut installed,
        );
        try_detour(
            "H7(0x04d9d9f0)",
            "VIVIVI_W16_H7",
            &w16.h7_mpmc_pop,
            h7_mpmc_pop_detour as *const () as usize,
            &ORIG_H7,
            &mut installed,
        );

        if !installed.is_empty() {
            tracing::info!(
                "hook: Wave 16D installed {}/7 detours: {} (VIVIVI_W16_HOOKS)",
                installed.len(),
                installed.join(", ")
            );
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn wave16_gm_div_exactness() {
            let strides: [u32; 13] = [1, 2, 3, 7, 16, 24, 48, 56, 64, 96, 128, 1000, u32::MAX];
            let mut rng = 0x9E37_79B9_7F4A_7C15u64;
            let mut next_u64 = || {
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                rng
            };
            for &d in &strides {
                let (m, p) = compute_gm_magic_u32(d);
                let d64 = d as u64;
                let edges = [
                    0u64,
                    1,
                    u64::MAX,
                    d64.wrapping_sub(1),
                    d64,
                    d64.saturating_add(1),
                    u64::MAX - 1,
                    (1u64 << 32) - 1,
                    1u64 << 32,
                ];
                for &n in &edges {
                    assert_eq!(gm_eval_u64(n, m, p), n / d64, "edge n={n} d={d}");
                }
                for _ in 0..500 {
                    let n = next_u64();
                    assert_eq!(gm_eval_u64(n, m, p), n / d64, "rand n={n} d={d}");
                }
            }
        }

        #[test]
        fn wave16_kweight_biquad_parity() {
            #[repr(align(16))]
            struct Buf([u8; 0x98a0 + 0xb0]);
            let mut buf_fma = Box::new(Buf([0u8; 0x98a0 + 0xb0]));
            let mut buf_ref = Box::new(Buf([0u8; 0x98a0 + 0xb0]));

            let mut rng = 0x1234_5678_9abc_def1u64;
            let mut next_f32 = || {
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                ((rng as i64 % 2001) as f32) * 0.001
            };
            for stage_off in [0x8d90usize, 0x98a0usize] {
                for slot in 0..11usize {
                    let vals = [next_f32() * 0.25; 4];
                    unsafe {
                        buf_fma.0.as_mut_ptr().add(stage_off + slot * 16).cast::<[f32; 4]>().write(vals);
                        buf_ref.0.as_mut_ptr().add(stage_off + slot * 16).cast::<[f32; 4]>().write(vals);
                    }
                }
            }
            for _ in 0..1000 {
                let x = [next_f32(), next_f32(), next_f32(), next_f32()];
                let r_ref = unsafe { kweight_biquad_scalar(buf_ref.0.as_mut_ptr(), &x, 0) };
                #[cfg(target_arch = "x86_64")]
                if std::is_x86_feature_detected!("avx") && std::is_x86_feature_detected!("fma") {
                    let r_fma = unsafe { kweight_biquad_fma(buf_fma.0.as_mut_ptr(), &x, 0) };
                    assert!(
                        (r_fma - r_ref).abs() <= 1e-7 * r_ref.abs().max(1.0),
                        "fma={r_fma} ref={r_ref}"
                    );
                }
            }
        }

        #[test]
        fn wave16_lod_blend_nan_order_and_simd() {
            let cases: &[[f32; 4]] = &[
                [10.0, 30.0, 80.0, 200.0],
                [f32::NAN, 30.0, 80.0, 200.0],
                [10.0, f32::NAN, 80.0, 200.0],
                [10.0, 30.0, f32::NAN, 200.0],
                [-0.0, 0.0, 10.0, 100.0],
                [f32::INFINITY, f32::NEG_INFINITY, 5.0, 10.0],
                [0.5, 1.5, 100.0, 150.0],
            ];
            for count in 0..=3u32 {
                for &d in cases {
                    let got = lod_blend_widths_simd(d, count);
                    let want = lod_blend_widths_scalar(d, count);
                    for lane in 0..4 {
                        assert_eq!(
                            got[lane].to_bits(),
                            want[lane].to_bits(),
                            "count={count} d={d:?} lane={lane}: got={} want={}",
                            got[lane],
                            want[lane]
                        );
                    }
                }
            }
        }

        #[test]
        fn wave16_f32_to_i16_avx2_and_tails() {
            let base_vals = [
                -2.0f32,
                -1.0,
                -0.5,
                -0.0,
                0.0,
                0.5,
                1.0,
                2.0,
                f32::NAN,
                f32::INFINITY,
                f32::NEG_INFINITY,
            ];
            for len in 0..=35usize {
                let mut src = Vec::with_capacity(len);
                for i in 0..len {
                    src.push(base_vals[i % base_vals.len()]);
                }
                let mut out_scalar = vec![0i16; len];
                let mut out_fast = vec![0i16; len];
                unsafe {
                    convert_f32_to_i16_scalar(src.as_ptr(), out_scalar.as_mut_ptr(), len);
                    convert_f32_to_i16(src.as_ptr(), out_fast.as_mut_ptr(), len);
                }
                assert_eq!(out_fast, out_scalar, "mismatch at len={len}");
            }
        }

        #[test]
        fn wave16_mpmc_wraparound_and_empty() {
            #[repr(align(16))]
            struct Q([u8; 0x6008]);
            let mut q = Box::new(Q([0u8; 0x6008]));
            let ptr = q.0.as_mut_ptr();
            unsafe {
                // Empty when seq = u32::MAX, tail = u32::MAX (diff = -1).
                let slot = (u32::MAX & 0x7ff) as usize;
                ptr.add(4).cast::<u32>().write(u32::MAX);
                ptr.add(8 + slot * 4).cast::<u32>().write(u32::MAX);
                assert!(mpmc_queue_pop(ptr).is_null());

                // Ready wraparound: seq = 0, tail = u32::MAX (next_tail = 0, diff = 0).
                let sentinel = 0xdead_beefusize as *mut u8;
                ptr.add(8 + slot * 4).cast::<u32>().write(0);
                ptr.add(0x2008 + slot * 8).cast::<*mut u8>().write(sentinel);
                assert_eq!(mpmc_queue_pop(ptr), sentinel);
                assert_eq!(ptr.add(4).cast::<u32>().read(), 0);
                assert_eq!(ptr.add(8 + slot * 4).cast::<u32>().read(), u32::MAX.wrapping_add(0x800));
            }
        }

        #[test]
        fn wave16_h5_fused_pred_edge_cases() {
            let mut tbl = [0u8; 96];
            tbl[0..4].copy_from_slice(&0x10u32.to_le_bytes());

            let mut target_f = [0u8; 16];
            target_f[0..4].copy_from_slice(&f32::NAN.to_le_bytes());
            let mut p1 = [0usize; 2];
            p1[0] = target_f.as_ptr() as usize;

            let mut p0_vtbl = [0u8; 0x60];
            let mut r8 = [0u8; 32];
            r8[8..10].copy_from_slice(&0u16.to_le_bytes()); // w_m8 = 0
            r8[10..12].copy_from_slice(&0u16.to_le_bytes()); // w_m6 = 0
            p0_vtbl[0x50..0x58].copy_from_slice(&(r8.as_ptr() as usize).to_le_bytes());

            let mut c88 = [0u8; 0x20];
            c88[0..2].copy_from_slice(&0u16.to_le_bytes()); // base_slot = 0
            c88[0xc..0xe].copy_from_slice(&0u16.to_le_bytes()); // field_off = 0

            let mut p0 = vec![0u8; 0xd20];
            p0[0..8].copy_from_slice(&(p0_vtbl.as_ptr() as usize).to_le_bytes());
            p0[0xc88..0xc90].copy_from_slice(&(c88.as_ptr() as usize).to_le_bytes());
            p0[0xd10..0xd14].copy_from_slice(&0x7f3a_6aa9u32.to_le_bytes());
            p0[0xd14..0xd16].copy_from_slice(&0u16.to_le_bytes());

            let mut obj = [0usize; 2];
            obj[0] = p0.as_ptr() as usize;
            obj[1] = p1.as_ptr() as usize;

            unsafe {
                // flag & 1 == 0 -> 0
                assert_eq!(h5_fused_pred_impl(obj.as_ptr().cast(), 0, tbl.as_ptr(), 1, 1), 0);
                // NaN -> cvttss2si64 = i64::MIN (low bit 0), so with g2=0 returns 1;
                // with g2=1 second val = f32::NAN.to_bits() != 0 -> returns 0.
                assert_eq!(h5_fused_pred_impl(obj.as_ptr().cast(), 1, tbl.as_ptr(), 1, 0), 1);
                assert_eq!(h5_fused_pred_impl(obj.as_ptr().cast(), 1, tbl.as_ptr(), 1, 1), 0);
                // Zero val with g1=1, g2=1 -> cvttss2si64(0.0) & 1 == 0, val == 0 -> 1
                target_f[0..4].copy_from_slice(&0.0f32.to_le_bytes());
                assert_eq!(h5_fused_pred_impl(obj.as_ptr().cast(), 1, tbl.as_ptr(), 1, 1), 1);
                // Odd int 3.9 -> cvttss2si64 = 3 (low bit 1) -> 0
                target_f[0..4].copy_from_slice(&3.9f32.to_le_bytes());
                assert_eq!(h5_fused_pred_impl(obj.as_ptr().cast(), 1, tbl.as_ptr(), 1, 0), 0);
            }
        }
    }
}

pub fn wave16(blake3_hex: &str, base: usize) {
    wave16_hooks::install(blake3_hex, base);
}

// ---------------------------------------------------------------------------
// Wave 17D: 10 PE-verified native game CPU detours & 2 byte patches
//   - Master gate: `VIVIVI_OPT_GAME_HOOKS` AND `VIVIVI_W17_HOOKS` (default ON)
//   - Per-hook toggles: `VIVIVI_W17_G1`, `VIVIVI_W17_G2A`, `VIVIVI_W17_G2B`,
//     `VIVIVI_W17_G2C`, `VIVIVI_W17_G3`, `VIVIVI_W17_G4`, `VIVIVI_W17_G5`,
//     `VIVIVI_W17_G6`, `VIVIVI_W17_G7`, `VIVIVI_W17_G8`, `VIVIVI_W17_G9`
// ---------------------------------------------------------------------------

#[allow(unsafe_op_in_unsafe_fn)]
mod wave17_hooks {
    use std::sync::atomic::{AtomicUsize, Ordering};

    static BASE: AtomicUsize = AtomicUsize::new(0);

    static ORIG_G1: AtomicUsize = AtomicUsize::new(0);
    static ORIG_G2A: AtomicUsize = AtomicUsize::new(0);
    static ORIG_G2B: AtomicUsize = AtomicUsize::new(0);
    static ORIG_G2C: AtomicUsize = AtomicUsize::new(0);
    static ORIG_G3: AtomicUsize = AtomicUsize::new(0);
    static ORIG_G4: AtomicUsize = AtomicUsize::new(0);
    static ORIG_G5: AtomicUsize = AtomicUsize::new(0);
    static ORIG_G6: AtomicUsize = AtomicUsize::new(0);
    static ORIG_G7: AtomicUsize = AtomicUsize::new(0);
    static ORIG_G9: AtomicUsize = AtomicUsize::new(0);

    #[inline]
    fn env_enabled(name: &str) -> bool {
        !std::env::var(name)
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"))
    }

    // =======================================================================
    // G1: EBU R128 loudness meter (`0x04E5_EB50`)
    //   - `mode == 1`: fuse 256-sample K-weight biquad (64x4) + zero-div AVX2
    //     ring-buffer sum.
    //   - `mode != 1`: delegate to `ORIG_G1` trampoline.
    // =======================================================================

    #[inline]
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx")]
    unsafe fn sum_slice_avx(ptr: *const f32, len: usize) -> f32 {
        use std::arch::x86_64::*;
        let mut acc = _mm256_setzero_ps();
        let mut i = 0usize;
        while i + 8 <= len {
            acc = _mm256_add_ps(acc, _mm256_loadu_ps(ptr.add(i)));
            i += 8;
        }
        let lo = _mm256_castps256_ps128(acc);
        let hi = _mm256_extractf128_ps::<1>(acc);
        let s4 = _mm_add_ps(lo, hi);
        let s2 = _mm_add_ps(s4, _mm_movehl_ps(s4, s4));
        let mut total = _mm_cvtss_f32(_mm_add_ss(s2, _mm_shuffle_ps::<1>(s2, s2)));
        while i < len {
            total += ptr.add(i).read();
            i += 1;
        }
        total
    }

    #[inline]
    unsafe fn sum_slice_auto(ptr: *const f32, len: usize) -> f32 {
        #[cfg(target_arch = "x86_64")]
        if len >= 8 && std::is_x86_feature_detected!("avx") {
            return sum_slice_avx(ptr, len);
        }
        let mut total = 0.0f32;
        for i in 0..len {
            total += ptr.add(i).read();
        }
        total
    }

    /// Zero-division ring-buffer sum matching `0x04E5_EC96..0x04E5_F110`:
    /// sums `buf[(next_wr + ring_cap - k) % ring_cap]` for `k = 0..win`.
    pub(super) unsafe fn ring_sum_divfree(
        buf: *const f32,
        next_wr: u32,
        ring_cap: u32,
        win: u32,
    ) -> f32 {
        if win == 0 || ring_cap == 0 {
            return 0.0f32;
        }
        let cap = ring_cap as usize;
        let mut pos = if next_wr < ring_cap {
            next_wr as usize
        } else {
            (next_wr % ring_cap) as usize
        };
        let mut rem = win as usize;
        let mut total = 0.0f32;
        while rem > 0 {
            let avail = pos + 1; // elements in buf[0..=pos]
            let take = rem.min(avail);
            let start = avail - take;
            total += sum_slice_auto(buf.add(start), take);
            rem -= take;
            pos = cap - 1;
        }
        total
    }

    unsafe fn g1_weighted_sum_and_gate(
        state: *mut u8,
        num_ch: i32,
        weights: *const f32,
        log10_fn: extern "win64" fn(f32) -> f32,
        full_fn: extern "win64" fn(*mut u8),
    ) {
        if num_ch <= 0 {
            return;
        }
        let ch_means = state.add(0x8d40).cast::<f32>();
        let mut acc = 0.0f32;
        for b in 0..num_ch as usize {
            acc = ch_means.add(b).read().mul_add(weights.add(b).read(), acc);
        }
        let l10 = log10_fn(acc);
        // Exact constant `0x0618_3CDC` (`0xbf30_e560` = -0.691f32).
        let bias = f32::from_bits(0xbf30_e560);
        let raw_lufs = 10.0f32.mul_add(l10, bias);
        // Exact x86 `vmaxss(-100.0, raw_lufs)` semantics (returns `raw_lufs` on NaN).
        let lufs = if -100.0f32 > raw_lufs {
            -100.0f32
        } else {
            raw_lufs
        };
        state.add(0xa3a4).cast::<f32>().write(lufs);
        // Exact `cmp byte [state+0xa3b8], 1; vucomiss lufs, -70.0; ja` (not taken on NaN).
        if state.add(0xa3b8).read() == 1 && lufs > -70.0f32 {
            let idx = state.add(0xadb8).cast::<i32>().read();
            if idx == 0x4b {
                full_fn(state);
            } else {
                state.add(0xadb8).cast::<i32>().write(idx + 1);
                state.add(0xac8c).cast::<f32>().offset(idx as isize).write(lufs);
            }
        }
    }

    pub(super) unsafe fn g1_mode1_core(
        state: *mut u8,
        ch_ptrs: *const *const f32,
        num_ch: i32,
        weights: *const f32,
        log10_fn: extern "win64" fn(f32) -> f32,
        full_fn: extern "win64" fn(*mut u8),
    ) {
        if num_ch <= 0 {
            return;
        }
        let active = state.add(0x9894).cast::<u32>().read() != 0
            && state.add(0x8d84).cast::<u32>().read() != 0;
        if active {
            let use_fma = {
                #[cfg(target_arch = "x86_64")]
                {
                    std::is_x86_feature_detected!("avx") && std::is_x86_feature_detected!("fma")
                }
                #[cfg(not(target_arch = "x86_64"))]
                {
                    false
                }
            };
            let ch_means = state.add(0x8d40).cast::<f32>();
            for b in 0..num_ch as usize {
                let src = ch_ptrs.add(b).read();
                if src.is_null() {
                    continue;
                }
                let mut energy = 0.0f32;
                if use_fma {
                    #[cfg(target_arch = "x86_64")]
                    for j in 0..64usize {
                        let e = super::wave16_hooks::kweight_biquad_fma(
                            state,
                            src.add(j * 4).cast::<[f32; 4]>(),
                            b as u32,
                        );
                        energy = e + energy;
                    }
                } else {
                    for j in 0..64usize {
                        let e = super::wave16_hooks::kweight_biquad_scalar(
                            state,
                            src.add(j * 4).cast::<[f32; 4]>(),
                            b as u32,
                        );
                        energy = e + energy;
                    }
                }
                let ch_base = state.add(b * 0x8d4);
                let wr = ch_base.add(0x8cc).cast::<u32>().read();
                ch_base.cast::<f32>().add(wr as usize).write(energy);
                let mut next_wr = wr.wrapping_add(1);
                let ring_cap = ch_base.add(0x8d0).cast::<u32>().read();
                if next_wr >= ring_cap {
                    next_wr = 0;
                }
                ch_base.add(0x8cc).cast::<u32>().write(next_wr);
                let win = state.add(0xa3a0).cast::<i32>().read();
                let avg = if win <= 0 {
                    0.0f32
                } else {
                    let sum = ring_sum_divfree(ch_base.cast::<f32>(), next_wr, ring_cap, win as u32);
                    sum / (((win as u32) << 8) as f32)
                };
                ch_means.add(b).write(avg);
            }
        }
        g1_weighted_sum_and_gate(state, num_ch, weights, log10_fn, full_fn);
    }

    extern "win64" fn g1_ebu_r128_detour(
        state: *mut u8,
        ch_ptrs: *const *const f32,
        mode: u32,
        num_ch: i32,
    ) {
        unsafe {
            let active = state.add(0x9894).cast::<u32>().read() != 0
                && state.add(0x8d84).cast::<u32>().read() != 0;
            if active && num_ch > 0 && mode != 1 {
                let orig = ORIG_G1.load(Ordering::Acquire);
                let f: extern "win64" fn(*mut u8, *const *const f32, u32, i32) =
                    std::mem::transmute(orig);
                f(state, ch_ptrs, mode, num_ch);
                return;
            }
            let base = BASE.load(Ordering::Relaxed);
            let weights = (base + 0x066d_0aa0) as *const f32;
            let log10_fn: extern "win64" fn(f32) -> f32 = std::mem::transmute(base + 0x05f4_08a0);
            let full_fn: extern "win64" fn(*mut u8) = std::mem::transmute(base + 0x04ac_f6e0);
            g1_mode1_core(state, ch_ptrs, num_ch, weights, log10_fn, full_fn);
        }
    }

    // =======================================================================
    // G2a/b/c: CRT math thunks (`sinf`, `exp2f`, `log2f`)
    //   - `<= 1 ULP` SSE2 f64 minimax fast paths with exact `orig` fallback
    //     for NaN, ±Inf, subnormals, ±0.0, overflow/underflow, log2f(<=0),
    //     and |sinf x| >= 2048.
    // =======================================================================

    /// Branchless IEEE-754 round-to-nearest-even for `|x| < 2^51` (2 SSE2 ops).
    #[inline(always)]
    fn round_even_f64(x: f64) -> f64 {
        const MAGIC: f64 = 6_755_399_441_055_744.0; // 1.5 * 2^52
        (x + MAGIC) - MAGIC
    }

    #[inline(always)]
    pub(super) fn sinf_fast_path(x: f32) -> Option<f32> {
        let bits = x.to_bits();
        let exp = bits & 0x7f80_0000;
        // Fallback for ±0.0, subnormals, NaN, ±Inf, and |x| >= 2048.0.
        if exp == 0 || exp == 0x7f80_0000 || x.abs() >= 2048.0 {
            return None;
        }
        // Two-part Cody-Waite PI/2 in f64 (> 42 bits left even at |x| = 2048).
        const PI_2_HI: f64 = f64::from_bits(0x3ff9_21fb_5444_2d18);
        const PI_2_LO: f64 = f64::from_bits(0x3c91_a626_3314_5c07);
        let xd = x as f64;
        let qf = round_even_f64(xd * std::f64::consts::FRAC_2_PI);
        let q = qf as i64;
        let r = (xd - qf * PI_2_HI) - qf * PI_2_LO;
        let r2 = r * r;
        let mut val = if (q & 1) == 0 {
            let mut p = 1.0 / 6_227_020_800.0;
            p = p * r2 - 1.0 / 39_916_800.0;
            p = p * r2 + 1.0 / 362_880.0;
            p = p * r2 - 1.0 / 5_040.0;
            p = p * r2 + 1.0 / 120.0;
            p = p * r2 - 1.0 / 6.0;
            r * (1.0 + r2 * p)
        } else {
            let mut p = 1.0 / 479_001_600.0;
            p = p * r2 - 1.0 / 3_628_800.0;
            p = p * r2 + 1.0 / 40_320.0;
            p = p * r2 - 1.0 / 720.0;
            p = p * r2 + 1.0 / 24.0;
            p = p * r2 - 0.5;
            1.0 + r2 * p
        };
        if (q & 2) != 0 {
            val = -val;
        }
        Some(val as f32)
    }

    #[inline(always)]
    pub(super) fn exp2f_fast_path(x: f32) -> Option<f32> {
        let bits = x.to_bits();
        let exp = bits & 0x7f80_0000;
        // Fallback for ±0.0, subnormals, NaN, ±Inf, underflow/subnormal & overflow bounds.
        if exp == 0 || exp == 0x7f80_0000 || x >= 127.9999 || x <= -126.0 {
            return None;
        }
        let xd = x as f64;
        let kf = round_even_f64(xd);
        let k = kf as i64;
        let u = (xd - kf) * std::f64::consts::LN_2;
        let mut p = 1.0 / 3_628_800.0;
        p = p * u + 1.0 / 362_880.0;
        p = p * u + 1.0 / 40_320.0;
        p = p * u + 1.0 / 5_040.0;
        p = p * u + 1.0 / 720.0;
        p = p * u + 1.0 / 120.0;
        p = p * u + 1.0 / 24.0;
        p = p * u + 1.0 / 6.0;
        p = p * u + 0.5;
        p = p * u + 1.0;
        p = p * u + 1.0;
        let scale = f64::from_bits(((k + 1023) << 52) as u64);
        Some((p * scale) as f32)
    }

    #[inline(always)]
    pub(super) fn log2f_fast_path(x: f32) -> Option<f32> {
        let bits = x.to_bits();
        let exp = bits & 0x7f80_0000;
        // Fallback for negative, ±0.0, subnormals, NaN, +Inf.
        if (bits & 0x8000_0000) != 0 || exp == 0 || exp == 0x7f80_0000 {
            return None;
        }
        let mut e = ((bits >> 23) as i32) - 127;
        let mut m = f32::from_bits((bits & 0x007f_ffff) | 0x3f80_0000) as f64;
        if m > std::f64::consts::SQRT_2 {
            m *= 0.5;
            e += 1;
        }
        let z = (m - 1.0) / (m + 1.0);
        let z2 = z * z;
        let mut p = 1.0 / 13.0;
        p = p * z2 + 1.0 / 11.0;
        p = p * z2 + 1.0 / 9.0;
        p = p * z2 + 1.0 / 7.0;
        p = p * z2 + 1.0 / 5.0;
        p = p * z2 + 1.0 / 3.0;
        p = p * z2 + 1.0;
        let ln_m = 2.0 * z * p;
        Some((e as f64 + ln_m * std::f64::consts::LOG2_E) as f32)
    }

    extern "win64" fn g2a_sinf_detour(x: f32) -> f32 {
        if let Some(y) = sinf_fast_path(x) {
            return y;
        }
        unsafe {
            let f: extern "win64" fn(f32) -> f32 =
                std::mem::transmute(ORIG_G2A.load(Ordering::Acquire));
            f(x)
        }
    }

    extern "win64" fn g2b_exp2f_detour(x: f32) -> f32 {
        if let Some(y) = exp2f_fast_path(x) {
            return y;
        }
        unsafe {
            let f: extern "win64" fn(f32) -> f32 =
                std::mem::transmute(ORIG_G2B.load(Ordering::Acquire));
            f(x)
        }
    }

    extern "win64" fn g2c_log2f_detour(x: f32) -> f32 {
        if let Some(y) = log2f_fast_path(x) {
            return y;
        }
        unsafe {
            let f: extern "win64" fn(f32) -> f32 =
                std::mem::transmute(ORIG_G2C.load(Ordering::Acquire));
            f(x)
        }
    }

    // =======================================================================
    // G3: Job-graph bitset scanner (`0x04E5_3760`)
    //   - `tzcnt` word-level scan + inlined `0x04E5_3880` non-zero decrement.
    //   - Reloads bitset word from `node + 0xa0 + w_idx * 8` after any real
    //     `0x04E5_3880` call.
    // =======================================================================

    pub(super) unsafe fn g3_bitset_scan_core(
        graph: *mut u8,
        node: *mut u8,
        force: u8,
        slow_dec: extern "win64" fn(*mut u8, *mut u8, u8) -> u8,
        finalize_fn: extern "win64" fn(*mut u8, *mut u8),
    ) -> u8 {
        let count = node.add(0x98).cast::<u16>().read() as usize;
        let flag_f4 = node.add(0xf4).read();
        let mut res = 0u8;
        if count > 0 {
            let r8_arg = u8::from(flag_f4 == 0);
            let num_words = (count + 63) >> 6;
            let bitset_base = node.add(0xa0).cast::<u64>();
            for w_idx in 0..num_words {
                let rem = count - (w_idx << 6);
                let valid_mask = if rem >= 64 {
                    u64::MAX
                } else {
                    (1u64 << rem) - 1
                };
                let mut word = bitset_base.add(w_idx).read();
                let mut pending = (!word) & valid_mask;
                while pending != 0 {
                    let bit = pending.trailing_zeros() as usize;
                    let idx = (w_idx << 6) + bit;
                    if force == 0 {
                        let skip_ptr = node.add(0xc0).cast::<*const u8>().read();
                        if skip_ptr.add(idx).read() != 0 {
                            pending &= pending - 1;
                            continue;
                        }
                    }
                    word |= 1u64 << bit;
                    bitset_base.add(w_idx).write(word);
                    let deps_ptr = node.add(0x90).cast::<*const *mut u8>().read();
                    let target = deps_ptr.add(idx).read();
                    // Inlined `0x04E5_3880` non-zero decrement fast path.
                    let prev_c = target.add(0xcb).read();
                    if prev_c.wrapping_sub(1) != 0 {
                        target.add(0xcb).write(prev_c.wrapping_sub(1));
                        if r8_arg == 0 {
                            let cc = target.add(0xcc).read();
                            target.add(0xcc).write(cc.wrapping_sub(1));
                        }
                        pending &= pending - 1;
                    } else {
                        res |= slow_dec(graph, target, r8_arg);
                        // Reload word from `node + 0xa0 + w_idx*8` after real call.
                        word = bitset_base.add(w_idx).read();
                        let higher_mask = if bit >= 63 { 0u64 } else { u64::MAX << (bit + 1) };
                        pending = (!word) & valid_mask & higher_mask;
                    }
                }
            }
        }
        if flag_f4 == 0 {
            let mgr = graph.add(0xa90).cast::<*mut u8>().read();
            finalize_fn(mgr, node);
        }
        res & 1
    }

    extern "win64" fn g3_bitset_scan_detour(graph: *mut u8, node: *mut u8, force: u8) -> u8 {
        let base = BASE.load(Ordering::Relaxed);
        unsafe {
            let slow_dec: extern "win64" fn(*mut u8, *mut u8, u8) -> u8 =
                std::mem::transmute(base + 0x04e5_3880);
            let finalize_fn: extern "win64" fn(*mut u8, *mut u8) =
                std::mem::transmute(base + 0x04e5_46d0);
            g3_bitset_scan_core(graph, node, force, slow_dec, finalize_fn)
        }
    }

    // =======================================================================
    // G4: AVX2 8-plane AABB frustum culler (`0x054A_48E0`)
    //   - 9 args (4 reg + 5 stack: use_frustum, planes_a, planes_b, alt_mode,
    //     allow_3892).
    //   - Exact `vblendvps` polarity and `_CMP_LT_OS` semantics matching
    //     `0x054A_4C11..0x054A_4E7C`.
    // =======================================================================

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx,fma")]
    unsafe fn load_8planes_avx(
        planes_a: *const u8,
        planes_b: *const u8,
    ) -> (
        std::arch::x86_64::__m256, // nx
        std::arch::x86_64::__m256, // ny
        std::arch::x86_64::__m256, // nz
        std::arch::x86_64::__m256, // d
        std::arch::x86_64::__m256, // mask_x (nx < 0)
        std::arch::x86_64::__m256, // mask_y (ny < 0)
        std::arch::x86_64::__m256, // mask_z (nz < 0)
    ) {
        use std::arch::x86_64::*;
        let zero = _mm256_setzero_ps();
        let nx = _mm256_insertf128_ps::<1>(
            _mm256_castps128_ps256(_mm_loadu_ps(planes_a.cast::<f32>())),
            _mm_loadu_ps(planes_b.cast::<f32>()),
        );
        let ny = _mm256_insertf128_ps::<1>(
            _mm256_castps128_ps256(_mm_loadu_ps(planes_a.add(0x10).cast::<f32>())),
            _mm_loadu_ps(planes_b.add(0x10).cast::<f32>()),
        );
        let nz = _mm256_insertf128_ps::<1>(
            _mm256_castps128_ps256(_mm_loadu_ps(planes_a.add(0x20).cast::<f32>())),
            _mm_loadu_ps(planes_b.add(0x20).cast::<f32>()),
        );
        let d = _mm256_insertf128_ps::<1>(
            _mm256_castps128_ps256(_mm_loadu_ps(planes_a.add(0x30).cast::<f32>())),
            _mm_loadu_ps(planes_b.add(0x30).cast::<f32>()),
        );
        let mask_x = _mm256_cmp_ps::<_CMP_LT_OS>(nx, zero);
        let mask_y = _mm256_cmp_ps::<_CMP_LT_OS>(ny, zero);
        let mask_z = _mm256_cmp_ps::<_CMP_LT_OS>(nz, zero);
        (nx, ny, nz, d, mask_x, mask_y, mask_z)
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx,fma")]
    pub(super) unsafe fn frustum_test_8planes_avx(
        wmin: [f32; 4],
        wmax: [f32; 4],
        planes_a: *const u8,
        planes_b: *const u8,
    ) -> bool {
        use std::arch::x86_64::*;
        let (nx, ny, nz, d, mx, my, mz) = load_8planes_avx(planes_a, planes_b);
        frustum_test_8planes_preloaded(wmin, wmax, nx, ny, nz, d, mx, my, mz)
    }

    #[cfg(target_arch = "x86_64")]
    #[inline]
    #[target_feature(enable = "avx,fma")]
    unsafe fn frustum_test_8planes_preloaded(
        wmin: [f32; 4],
        wmax: [f32; 4],
        nx: std::arch::x86_64::__m256,
        ny: std::arch::x86_64::__m256,
        nz: std::arch::x86_64::__m256,
        d: std::arch::x86_64::__m256,
        mx: std::arch::x86_64::__m256,
        my: std::arch::x86_64::__m256,
        mz: std::arch::x86_64::__m256,
    ) -> bool {
        use std::arch::x86_64::*;
        let zero = _mm256_setzero_ps();
        let min_x = _mm256_set1_ps(wmin[0]);
        let min_y = _mm256_set1_ps(wmin[1]);
        let min_z = _mm256_set1_ps(wmin[2]);
        let max_x = _mm256_set1_ps(wmax[0]);
        let max_y = _mm256_set1_ps(wmax[1]);
        let max_z = _mm256_set1_ps(wmax[2]);

        // p-vertex (`0x054A_4C50..0x054A_4D13`): pick min where n < 0, else max.
        let pz = _mm256_blendv_ps(max_z, min_z, mz);
        let py = _mm256_blendv_ps(max_y, min_y, my);
        let px = _mm256_blendv_ps(max_x, min_x, mx);
        let mut pdot = _mm256_fmadd_ps(pz, nz, d);
        pdot = _mm256_fmadd_ps(py, ny, pdot);
        pdot = _mm256_fmadd_ps(px, nx, pdot);
        let plt = _mm256_cmp_ps::<_CMP_LT_OS>(pdot, zero);
        if _mm256_movemask_ps(plt) == 0 {
            return true;
        }

        // Exact fallback secondary check (`0x054A_4DA5..0x054A_4E82`): pick max where n < 0, else min.
        let qz = _mm256_blendv_ps(min_z, max_z, mz);
        let qy = _mm256_blendv_ps(min_y, max_y, my);
        let qx = _mm256_blendv_ps(min_x, max_x, mx);
        let mut qdot = _mm256_fmadd_ps(qz, nz, d);
        qdot = _mm256_fmadd_ps(qy, ny, qdot);
        qdot = _mm256_fmadd_ps(qx, nx, qdot);
        let qlt = _mm256_cmp_ps::<_CMP_LT_OS>(qdot, zero);
        _mm256_movemask_ps(qlt) == 0
    }

    #[allow(dead_code)]
    pub(super) unsafe fn frustum_test_8planes_scalar(
        wmin: [f32; 4],
        wmax: [f32; 4],
        planes_a: *const u8,
        planes_b: *const u8,
    ) -> bool {
        let mut p_fail = false;
        let mut q_fail = false;
        for base_p in [planes_a, planes_b] {
            for lane in 0..4usize {
                let nx = base_p.add(lane * 4).cast::<f32>().read();
                let ny = base_p.add(0x10 + lane * 4).cast::<f32>().read();
                let nz = base_p.add(0x20 + lane * 4).cast::<f32>().read();
                let d = base_p.add(0x30 + lane * 4).cast::<f32>().read();
                let (px, qx) = if nx < 0.0 { (wmin[0], wmax[0]) } else { (wmax[0], wmin[0]) };
                let (py, qy) = if ny < 0.0 { (wmin[1], wmax[1]) } else { (wmax[1], wmin[1]) };
                let (pz, qz) = if nz < 0.0 { (wmin[2], wmax[2]) } else { (wmax[2], wmin[2]) };
                let pdot = px.mul_add(nx, py.mul_add(ny, pz.mul_add(nz, d)));
                if pdot < 0.0 {
                    p_fail = true;
                }
                let qdot = qx.mul_add(nx, qy.mul_add(ny, qz.mul_add(nz, d)));
                if qdot < 0.0 {
                    q_fail = true;
                }
            }
        }
        if !p_fail {
            true
        } else {
            !q_fail
        }
    }

    #[inline]
    unsafe fn transform_aabb(
        bmin: [f32; 4],
        bmax: [f32; 4],
        xform: *const u8,
    ) -> ([f32; 4], [f32; 4]) {
        let r0 = xform.cast::<[f32; 4]>().read();
        let r1 = xform.add(0x10).cast::<[f32; 4]>().read();
        let r2 = xform.add(0x20).cast::<[f32; 4]>().read();
        let mut r3 = xform.add(0x30).cast::<[f32; 4]>().read();
        // Exact match for `0x054A_4ABA..0x054A_4ACC`: add i16 sectors at +0x3c/+0x3e scaled by 32.0.
        let sec_x = xform.add(0x3c).cast::<i16>().read() as f32;
        let sec_y = xform.add(0x3e).cast::<i16>().read() as f32;
        r3[0] = sec_x.mul_add(32.0f32, r3[0]);
        r3[1] = sec_y.mul_add(32.0f32, r3[1]);

        let mut c = [0.0f32; 4];
        let mut e = [0.0f32; 4];
        for i in 0..4 {
            c[i] = 0.5f32 * (bmax[i] + bmin[i]);
            e[i] = 0.5f32 * (bmax[i] - bmin[i]);
        }
        let mut wc = [0.0f32; 4];
        let mut we = [0.0f32; 4];
        for i in 0..4 {
            let mut v = c[0].mul_add(r0[i], r3[i]);
            v = r1[i].mul_add(c[1], v);
            v = r2[i].mul_add(c[2], v);
            wc[i] = v;
            let ar0 = f32::from_bits(r0[i].to_bits() & 0x7fff_ffff);
            let ar1 = f32::from_bits(r1[i].to_bits() & 0x7fff_ffff);
            let ar2 = f32::from_bits(r2[i].to_bits() & 0x7fff_ffff);
            let mut ex = e[0] * ar0;
            ex = e[1].mul_add(ar1, ex);
            ex = e[2].mul_add(ar2, ex);
            we[i] = ex;
        }
        (
            [wc[0] - we[0], wc[1] - we[1], wc[2] - we[2], wc[3] - we[3]],
            [wc[0] + we[0], wc[1] + we[1], wc[2] + we[2], wc[3] + we[3]],
        )
    }

    #[inline]
    unsafe fn pred_04ec8110_inlined(rdi: *const u8, g_byte: u8) -> bool {
        if g_byte == 0 {
            return false;
        }
        let p0 = rdi.cast::<*const u8>().read();
        if p0.add(0xd10).cast::<u32>().read() != 0x7f3a_6aa9 {
            return false;
        }
        let r8 = p0.cast::<*const u8>().read().add(0x50).cast::<*const u8>().read();
        let rdx = p0.add(0xc88).cast::<*const u8>().read();
        let rcx = rdi.add(8).cast::<*const u8>().read();
        let sh = (g_byte as usize) << 4;
        let r10 = rdx.cast::<u16>().read() as usize;
        let r9 = r8.add(sh - 6).cast::<u16>().read() as usize;
        let idx_a = r8.add(sh - 8).cast::<u16>().read() as usize;
        let field_off = rdx
            .add(r10 * 24 + r9 * 24 + 0xc)
            .cast::<u16>()
            .read() as usize;
        let obj_ptr = rcx.add(idx_a * 8).cast::<*const u8>().read();
        let fval = obj_ptr.add(field_off).cast::<f32>().read();
        #[cfg(target_arch = "x86_64")]
        let ival = std::arch::x86_64::_mm_cvttss_si64(std::arch::x86_64::_mm_set_ss(fval));
        #[cfg(not(target_arch = "x86_64"))]
        let ival = fval as i64;
        (ival & 1) != 0
    }

    extern "win64" fn g4_frustum_cull_detour(
        out_buf: *mut u8,
        scene: *mut u8,
        list_idx: u32,
        xform: *const u8,
        use_frustum: u8,
        planes_a: *const u8,
        planes_b: *const u8,
        alt_mode: u8,
        allow_3892: u8,
    ) {
        let base = BASE.load(Ordering::Relaxed);
        unsafe {
            let mask: u32 = if alt_mode != 0 { 0x102 } else { 0x140 };
            let scene_sub = scene.add(0x10).cast::<*const u8>().read();
            let query_fn: extern "win64" fn(*mut u8, u32) -> u32 =
                std::mem::transmute(base + 0x04e6_5310);
            let flags = query_fn(scene.add(0x20), list_idx);
            if (flags & 0x100) == 0 || ((flags & mask) & 0x42) == 0 {
                return;
            }
            let list = scene
                .add(0x50 + (list_idx as usize) * 8)
                .cast::<*const u8>()
                .read();
            let outer_count = list.add(8).cast::<u16>().read() as usize;
            if outer_count == 0 {
                return;
            }
            let g_byte = ((base + 0x07b9_a44f) as *const u8).read();
            let scene_arr = scene_sub.add(0x10).cast::<*const *const u8>().read();
            let outer_arr = list.cast::<*const *const u8>().read();

            #[cfg(target_arch = "x86_64")]
            let use_avx = use_frustum != 0
                && std::is_x86_feature_detected!("avx")
                && std::is_x86_feature_detected!("fma");
            #[cfg(target_arch = "x86_64")]
            let planes_avx = if use_avx {
                Some(load_8planes_avx(planes_a, planes_b))
            } else {
                None
            };

            for oi in 0..outer_count {
                let node = outer_arr.add(oi).read();
                if node.is_null() || (node.add(0x34).read() & 1) == 0 {
                    continue;
                }
                let inner_count = node.add(0x36).cast::<u16>().read() as usize;
                if inner_count == 0 {
                    continue;
                }
                let box_off = if inner_count >= 2 { 0x30usize } else { 0x10usize };
                let mut box_ptr = node.add(0x18).cast::<*const u8>().read().add(box_off);
                let flag_35 = node.add(0x35).read();
                let has_14 = node.add(0x14).cast::<u16>().read() != 0;
                let items_ptr = node.add(0x08).cast::<*const *const u8>().read();
                let indices_ptr = node.add(0x20).cast::<*const u16>().read();

                for ii in 0..inner_count {
                    let r8_item = items_ptr.add(ii).read();
                    let idx = indices_ptr.add(ii).read() as usize;
                    let rdi = scene_arr.add(idx).read();
                    if alt_mode == 0 {
                        if pred_04ec8110_inlined(rdi, g_byte) {
                            box_ptr = box_ptr.add(0x20);
                            continue;
                        }
                    } else {
                        let tag = rdi.cast::<*const u8>().read().add(0xd10).cast::<u32>().read();
                        if tag != 0xfa9c_c069 && !(tag == 0x3892_06d1 && allow_3892 != 0) {
                            box_ptr = box_ptr.add(0x20);
                            continue;
                        }
                    }
                    let f3c = rdi.add(0x3c).cast::<u32>().read() & mask;
                    if f3c < 0x100 || (f3c & 0x42) == 0 || (r8_item.add(0x30).read() & 0x80) != 0 {
                        box_ptr = box_ptr.add(0x20);
                        continue;
                    }
                    let bmin = box_ptr.sub(0x10).cast::<[f32; 4]>().read();
                    let bmax = box_ptr.cast::<[f32; 4]>().read();
                    let (wmin, wmax) = transform_aabb(bmin, bmax, xform);
                    if use_frustum != 0 {
                        let keep = {
                            #[cfg(target_arch = "x86_64")]
                            {
                                if let Some((nx, ny, nz, d, mx, my, mz)) = planes_avx {
                                    frustum_test_8planes_preloaded(
                                        wmin, wmax, nx, ny, nz, d, mx, my, mz,
                                    )
                                } else {
                                    frustum_test_8planes_scalar(wmin, wmax, planes_a, planes_b)
                                }
                            }
                            #[cfg(not(target_arch = "x86_64"))]
                            {
                                frustum_test_8planes_scalar(wmin, wmax, planes_a, planes_b)
                            }
                        };
                        if !keep {
                            box_ptr = box_ptr.add(0x20);
                            continue;
                        }
                    }
                    let flag = (u8::from(has_14) | flag_35) & 1;
                    let slot = out_buf.add(0x4000).cast::<i32>().read() as isize;
                    out_buf.add(0x4000).cast::<i32>().write((slot + 1) as i32);
                    let entry = out_buf.offset(slot << 6);
                    entry.cast::<*const u8>().write(rdi);
                    entry.add(0x08).cast::<*const u8>().write(r8_item);
                    entry.add(0x10).cast::<[f32; 4]>().write(wmin);
                    entry.add(0x20).cast::<[f32; 4]>().write(wmax);
                    entry.add(0x30).write(flag);
                    box_ptr = box_ptr.add(0x20);
                }
            }
        }
    }

    // =======================================================================
    // G5: SSE2 `pmovmskb` locked SwissTable sparse sweep (`0x052D_DB60`)
    //   - Exact `0x80` empty check (`cmp 0, ctrl; jo` <=> `ctrl == -128i8`).
    //   - Zero `imul`; preserves lock/unlock and exact callback ordering.
    // =======================================================================

    #[inline]
    pub(super) unsafe fn swisstable_occupied_mask(ctrl: *const u8) -> u16 {
        #[cfg(target_arch = "x86_64")]
        {
            use std::arch::x86_64::*;
            let v = _mm_loadu_si128(ctrl.cast::<__m128i>());
            let empty = _mm_cmpeq_epi8(v, _mm_set1_epi8(-128i8));
            let empty_mask = _mm_movemask_epi8(empty) as u16;
            !empty_mask
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            let mut mask = 0u16;
            for i in 0..16usize {
                if ctrl.add(i).read() != 0x80 {
                    mask |= 1u16 << i;
                }
            }
            mask
        }
    }

    extern "win64" fn g5_swisstable_sweep_detour() {
        let base = BASE.load(Ordering::Relaxed);
        unsafe {
            if ((base + 0x0764_b4d0) as *const u32).read() == 0 {
                return;
            }
            let lock_ptr = (base + 0x0764_b4a0) as *mut u8;
            let lock_fn: extern "win64" fn(*mut u8) = std::mem::transmute(base + 0x0000_4b40);
            let unlock_fn: extern "win64" fn(*mut u8) = std::mem::transmute(base + 0x04d9_dab0);
            let cb_fn: extern "win64" fn(*mut u8) = std::mem::transmute(base + 0x004f_a5e0);

            lock_fn(lock_ptr);
            let num_groups = ((base + 0x0764_b4c0) as *const u32).read() & 0x0fff_ffff;
            let mut group_ptr = ((base + 0x0764_b4c8) as *const *const u8).read();
            for _ in 0..num_groups {
                let mut occ = swisstable_occupied_mask(group_ptr);
                while occ != 0 {
                    let s = occ.trailing_zeros() as usize;
                    let entry = group_ptr.add(0x10 + s * 0x50);
                    let len = entry.add(0x48).cast::<i32>().read();
                    if len != 0 {
                        let arr = entry.add(0x08).cast::<*mut u8>();
                        for k in 0..len as usize {
                            let item = arr.add(k).read();
                            if !item.is_null() && item.add(0x0d).read() == 1 {
                                cb_fn(item);
                            }
                        }
                    }
                    occ &= occ - 1;
                }
                group_ptr = group_ptr.add(0x510);
            }
            unlock_fn(lock_ptr);
        }
    }

    // =======================================================================
    // G6: 256-bit AVX2 unaligned 7-plane bit-sliced 4352-counter updater
    //     (`0x04E5_3AD0`) — planes at +0x310, stride 0x220 (16B-aligned, NOT 32B!)
    // =======================================================================

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn bitsliced_step_avx2(state: *mut u8, src_row: *const u8) {
        use std::arch::x86_64::*;
        const PLANES: [usize; 7] = [0x310, 0x530, 0x750, 0x970, 0xb90, 0xdb0, 0xfd0];
        let mut off = 0usize;
        // 0x220 = 544 = 17 * 32 bytes (exact).
        while off < 0x220 {
            let m = _mm256_loadu_si256(src_row.add(off).cast::<__m256i>());
            if _mm256_testz_si256(m, m) != 0 {
                // Zero-mask fast path: planes are unchanged; only refresh summary OR plane.
                let mut any = _mm256_loadu_si256(state.add(PLANES[0] + off).cast::<__m256i>());
                any = _mm256_or_si256(any, _mm256_loadu_si256(state.add(PLANES[1] + off).cast::<__m256i>()));
                any = _mm256_or_si256(any, _mm256_loadu_si256(state.add(PLANES[2] + off).cast::<__m256i>()));
                any = _mm256_or_si256(any, _mm256_loadu_si256(state.add(PLANES[3] + off).cast::<__m256i>()));
                any = _mm256_or_si256(any, _mm256_loadu_si256(state.add(PLANES[4] + off).cast::<__m256i>()));
                any = _mm256_or_si256(any, _mm256_loadu_si256(state.add(PLANES[5] + off).cast::<__m256i>()));
                any = _mm256_or_si256(any, _mm256_loadu_si256(state.add(PLANES[6] + off).cast::<__m256i>()));
                _mm256_storeu_si256(state.add(0x11f0 + off).cast::<__m256i>(), any);
            } else {
                let p0 = _mm256_loadu_si256(state.add(PLANES[0] + off).cast::<__m256i>());
                let t0 = _mm256_xor_si256(p0, m);
                let mut carry = _mm256_and_si256(p0, m);
                _mm256_storeu_si256(state.add(PLANES[0] + off).cast::<__m256i>(), t0);
                let mut any = t0;

                for &poff in &PLANES[1..6] {
                    let p = _mm256_loadu_si256(state.add(poff + off).cast::<__m256i>());
                    let x = _mm256_xor_si256(p, m);
                    let y = _mm256_and_si256(p, m);
                    let np = _mm256_xor_si256(x, carry);
                    carry = _mm256_or_si256(_mm256_and_si256(x, carry), y);
                    _mm256_storeu_si256(state.add(poff + off).cast::<__m256i>(), np);
                    any = _mm256_or_si256(any, np);
                }

                let p6 = _mm256_loadu_si256(state.add(PLANES[6] + off).cast::<__m256i>());
                let np6 = _mm256_xor_si256(_mm256_xor_si256(p6, carry), m);
                _mm256_storeu_si256(state.add(PLANES[6] + off).cast::<__m256i>(), np6);
                any = _mm256_or_si256(any, np6);
                _mm256_storeu_si256(state.add(0x11f0 + off).cast::<__m256i>(), any);
            }
            off += 32;
        }
        state.add(0x1850).write(1);
    }

    pub(super) unsafe fn bitsliced_step_scalar(state: *mut u8, src_row: *const u8) {
        const PLANES: [usize; 7] = [0x310, 0x530, 0x750, 0x970, 0xb90, 0xdb0, 0xfd0];
        for off in 0..0x220usize {
            let m = src_row.add(off).read();
            let p0 = state.add(PLANES[0] + off).read();
            let t0 = p0 ^ m;
            let mut carry = p0 & m;
            state.add(PLANES[0] + off).write(t0);
            let mut any = t0;
            for &poff in &PLANES[1..6] {
                let p = state.add(poff + off).read();
                let x = p ^ m;
                let y = p & m;
                let np = x ^ carry;
                carry = (x & carry) | y;
                state.add(poff + off).write(np);
                any |= np;
            }
            let p6 = state.add(PLANES[6] + off).read();
            let np6 = (p6 ^ carry) ^ m;
            state.add(PLANES[6] + off).write(np6);
            any |= np6;
            state.add(0x11f0 + off).write(any);
        }
        state.add(0x1850).write(1);
    }

    extern "win64" fn g6_bitsliced_dec_detour(state: *mut u8, row_idx: i16) {
        unsafe {
            // Match `movsx rax, dx; mov eax, eax` zero-extension of i32.
            let idx = (row_idx as i32) as u32 as usize;
            let src_row = state.add(0x1aa0).cast::<*const u8>().read().add(idx * 0x220);
            #[cfg(target_arch = "x86_64")]
            if std::is_x86_feature_detected!("avx2") {
                bitsliced_step_avx2(state, src_row);
                return;
            }
            bitsliced_step_scalar(state, src_row);
        }
    }

    // =======================================================================
    // G7: Register-resident 8-sample fractional-delay comb/allpass IIR
    //     (`0x055D_7930`) — 4-wide SSE FMA for `k_mod <= 3`, 8x unrolled
    //     scalar FMA for `k_mod >= 4`, exact `vcvtps2ph imm=3` truncation.
    // =======================================================================

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx,fma,f16c")]
    pub(super) unsafe fn frac_comb_fast_avx(
        samples: *mut f32,
        delay: f32,
        feedback: f32,
        ring_f16: *mut u16,
    ) {
        use std::arch::x86_64::*;
        let h8 = _mm_loadu_si128(ring_f16.cast::<__m128i>());
        let r_ymm = _mm256_cvtph_ps(h8);
        let mut ring = [0.0f32; 8];
        _mm256_storeu_ps(ring.as_mut_ptr(), r_ymm);

        let d = if 0.0f32 > delay {
            f32::from_bits(delay.to_bits() ^ 0x8000_0000)
        } else {
            delay
        };
        let d_floor = _mm_cvtss_f32(_mm_round_ss::<0x09>(_mm_set_ss(d), _mm_set_ss(d)));
        let k = _mm_cvttss_si32(_mm_set_ss(d));
        let frac = d - d_floor;
        let k_mod = (k & 7) as usize;

        if k_mod <= 3 {
            // 4-wide SSE FMA: zero RAW hazard because every read index >= write index `j`.
            let vfrac = _mm_set1_ps(frac);
            let vfb = _mm_set1_ps(feedback);
            let mut base = 0usize;
            while base < 256 {
                let half = base & 4;
                let s0 = _mm_set_ps(
                    ring[(half + k_mod + 3) & 7],
                    ring[(half + k_mod + 2) & 7],
                    ring[(half + k_mod + 1) & 7],
                    ring[(half + k_mod) & 7],
                );
                let s1 = _mm_set_ps(
                    ring[(half + k_mod + 4) & 7],
                    ring[(half + k_mod + 3) & 7],
                    ring[(half + k_mod + 2) & 7],
                    ring[(half + k_mod + 1) & 7],
                );
                let inp = _mm_loadu_ps(samples.add(base));
                let interp = _mm_fmadd_ps(_mm_sub_ps(s1, s0), vfrac, s0);
                let new_r = _mm_fmadd_ps(interp, vfb, inp);
                _mm_storeu_ps(samples.add(base), interp);
                _mm_storeu_ps(ring.as_mut_ptr().add(half), new_r);
                base += 4;
            }
        } else {
            // 8x unrolled scalar FMA to preserve exact RAW dependency order.
            let mut base = 0usize;
            while base < 256 {
                macro_rules! step {
                    ($off:expr) => {{
                        let i0 = (k_mod + $off) & 7;
                        let i1 = (k_mod + $off + 1) & 7;
                        let s0 = ring[i0];
                        let s1 = ring[i1];
                        let inp = samples.add(base + $off).read();
                        let interp = (s1 - s0).mul_add(frac, s0);
                        let new_r = interp.mul_add(feedback, inp);
                        samples.add(base + $off).write(interp);
                        ring[$off] = new_r;
                    }};
                }
                step!(0);
                step!(1);
                step!(2);
                step!(3);
                step!(4);
                step!(5);
                step!(6);
                step!(7);
                base += 8;
            }
        }

        let out_ymm = _mm256_loadu_ps(ring.as_ptr());
        let out_h8 = _mm256_cvtps_ph::<0x03>(out_ymm); // exact truncation toward zero
        _mm_storeu_si128(ring_f16.cast::<__m128i>(), out_h8);
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx,fma,f16c")]
    pub(super) unsafe fn frac_comb_scalar_ref(
        samples: *mut f32,
        delay: f32,
        feedback: f32,
        ring_f16: *mut u16,
    ) {
        use std::arch::x86_64::*;
        let h8 = _mm_loadu_si128(ring_f16.cast::<__m128i>());
        let r_ymm = _mm256_cvtph_ps(h8);
        let mut ring = [0.0f32; 8];
        _mm256_storeu_ps(ring.as_mut_ptr(), r_ymm);

        let d = if 0.0f32 > delay {
            f32::from_bits(delay.to_bits() ^ 0x8000_0000)
        } else {
            delay
        };
        let d_floor = _mm_cvtss_f32(_mm_round_ss::<0x09>(_mm_set_ss(d), _mm_set_ss(d)));
        let k = _mm_cvttss_si32(_mm_set_ss(d));
        let frac = d - d_floor;
        for i in 0..256usize {
            let i0 = (k.wrapping_add(i as i32) & 7) as usize;
            let i1 = (k.wrapping_add(1).wrapping_add(i as i32) & 7) as usize;
            let s0 = ring[i0];
            let s1 = ring[i1];
            let inp = samples.add(i).read();
            let interp = (s1 - s0).mul_add(frac, s0);
            let new_r = interp.mul_add(feedback, inp);
            samples.add(i).write(interp);
            ring[i & 7] = new_r;
        }
        let out_ymm = _mm256_loadu_ps(ring.as_ptr());
        let out_h8 = _mm256_cvtps_ph::<0x03>(out_ymm);
        _mm_storeu_si128(ring_f16.cast::<__m128i>(), out_h8);
    }

    extern "win64" fn g7_frac_comb_detour(
        samples: *mut f32,
        delay: f32,
        feedback: f32,
        ring_f16: *mut u16,
    ) {
        #[cfg(target_arch = "x86_64")]
        if std::is_x86_feature_detected!("avx")
            && std::is_x86_feature_detected!("fma")
            && std::is_x86_feature_detected!("f16c")
        {
            unsafe { frac_comb_fast_avx(samples, delay, feedback, ring_f16) };
            return;
        }
        unsafe {
            let f: extern "win64" fn(*mut f32, f32, f32, *mut u16) =
                std::mem::transmute(ORIG_G7.load(Ordering::Acquire));
            f(samples, delay, feedback, ring_f16);
        }
    }

    // =======================================================================
    // G9: Open-addressing power-of-2 `u32 -> u32` hash lookup (`0x0004_7DC0`)
    //   - Inline mode (`count == 0`), 1st-slot fast path, AVX2 4-way probe
    //     with wraparound and `empty_tz < match_tz` guard.
    // =======================================================================

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn hash_lookup_avx2_probe(
        table: *const u32,
        key: u32,
        cap_usize: usize,
        mask: usize,
        mut idx: usize,
        mut probed: usize,
        out_val: *mut u32,
    ) -> u8 {
        use std::arch::x86_64::*;
        let vkey = _mm256_set1_epi32(key as i32);
        let vempty = _mm256_set1_epi32(-1i32);
        while probed < cap_usize {
            if idx + 4 <= cap_usize {
                let chunk = _mm256_loadu_si256(table.add(idx * 2).cast::<__m256i>());
                let cmp_k = _mm256_cmpeq_epi32(chunk, vkey);
                let cmp_e = _mm256_cmpeq_epi32(chunk, vempty);
                let match_bits = _mm256_movemask_ps(_mm256_castsi256_ps(cmp_k)) & 0x55;
                let empty_bits = _mm256_movemask_ps(_mm256_castsi256_ps(cmp_e)) & 0x55;
                if (match_bits | empty_bits) != 0 {
                    let match_tz = match_bits.trailing_zeros();
                    let empty_tz = empty_bits.trailing_zeros();
                    if empty_tz < match_tz {
                        return 0;
                    }
                    let off = (match_tz >> 1) as usize;
                    if probed + off >= cap_usize {
                        return 0;
                    }
                    out_val.write(table.add((idx + off) * 2 + 1).read());
                    return 1;
                }
                idx = (idx + 4) & mask;
                probed += 4;
            } else {
                let k = table.add(idx * 2).read();
                if k == key {
                    out_val.write(table.add(idx * 2 + 1).read());
                    return 1;
                }
                if k == u32::MAX {
                    return 0;
                }
                idx = (idx + 1) & mask;
                probed += 1;
            }
        }
        0
    }

    pub(super) unsafe fn hash_lookup_core(map: *const u8, key: u32, out_val: *mut u32) -> u8 {
        let count = map.add(0x1c).cast::<u32>().read();
        if count == 0 {
            let tag = map.add(0x6c).cast::<u16>().read() as u32;
            if tag == 1 {
                if key == 0 {
                    out_val.write(0);
                    return 1;
                }
                let inner = map.add(0x28).cast::<*const u8>().read();
                if inner.add(0x1c).cast::<u32>().read() == key {
                    out_val.write(0);
                    return 1;
                }
                return 0;
            }
            if tag > key {
                out_val.write(key);
                return 1;
            }
            return 0;
        }
        if key == u32::MAX {
            return 0;
        }
        let cap = map.add(0x18).cast::<u32>().read();
        if cap == 0 {
            return 0;
        }
        let table = map.add(0x20).cast::<*const u32>().read();
        let mask = (cap - 1) as usize;
        let mut idx = (key as usize) & mask;

        // 1st-slot fast path.
        let k0 = table.add(idx * 2).read();
        if k0 == key {
            out_val.write(table.add(idx * 2 + 1).read());
            return 1;
        }
        if k0 == u32::MAX {
            return 0;
        }

        idx = (idx + 1) & mask;
        let mut probed = 1usize;
        let cap_usize = cap as usize;

        #[cfg(target_arch = "x86_64")]
        if cap_usize >= 4 && std::is_x86_feature_detected!("avx2") {
            return hash_lookup_avx2_probe(table, key, cap_usize, mask, idx, probed, out_val);
        }

        while probed < cap_usize {
            let k = table.add(idx * 2).read();
            if k == key {
                out_val.write(table.add(idx * 2 + 1).read());
                return 1;
            }
            if k == u32::MAX {
                return 0;
            }
            idx = (idx + 1) & mask;
            probed += 1;
        }
        0
    }

    extern "win64" fn g9_hash_lookup_detour(map: *const u8, key: u32, out_val: *mut u32) -> u8 {
        unsafe { hash_lookup_core(map, key, out_val) }
    }

    // =======================================================================
    // Installer
    // =======================================================================

    pub fn install(blake3_hex: &str, base: usize) {
        if !env_enabled("VIVIVI_OPT_GAME_HOOKS") || !env_enabled("VIVIVI_W17_HOOKS") {
            return;
        }
        let Some(w17) = vivivi_game::hooks::hooks(blake3_hex).and_then(|h| h.w17) else {
            return;
        };
        BASE.store(base, Ordering::Release);

        let mut installed: Vec<&'static str> = Vec::with_capacity(12);
        let try_detour = |label: &'static str,
                          env_flag: &'static str,
                          f: &vivivi_game::hooks::Function,
                          hook: usize,
                          orig: &AtomicUsize,
                          installed: &mut Vec<&'static str>| {
            if !env_enabled(env_flag) {
                return;
            }
            // SAFETY: exact build hash & verified entry bytes; no title threads running yet.
            match unsafe { vivivi_loader::detour(base + f.rva, f.entry, f.rip_relative, hook, orig) } {
                Ok(()) => installed.push(label),
                Err(e) => {
                    tracing::warn!("hook: wave17 {label} at title+{:#x} not placed: {e}", f.rva);
                }
            }
        };

        try_detour("G1(0x04e5eb50)", "VIVIVI_W17_G1", &w17.g1_ebu_r128, g1_ebu_r128_detour as *const () as usize, &ORIG_G1, &mut installed);
        try_detour("G2a(0x05f407b0)", "VIVIVI_W17_G2A", &w17.g2a_sinf, g2a_sinf_detour as *const () as usize, &ORIG_G2A, &mut installed);
        try_detour("G2b(0x05f40830)", "VIVIVI_W17_G2B", &w17.g2b_exp2f, g2b_exp2f_detour as *const () as usize, &ORIG_G2B, &mut installed);
        try_detour("G2c(0x05f408c0)", "VIVIVI_W17_G2C", &w17.g2c_log2f, g2c_log2f_detour as *const () as usize, &ORIG_G2C, &mut installed);
        try_detour("G3(0x04e53760)", "VIVIVI_W17_G3", &w17.g3_bitset_scan, g3_bitset_scan_detour as *const () as usize, &ORIG_G3, &mut installed);
        try_detour("G4(0x054a48e0)", "VIVIVI_W17_G4", &w17.g4_frustum_cull, g4_frustum_cull_detour as *const () as usize, &ORIG_G4, &mut installed);
        try_detour("G5(0x052ddb60)", "VIVIVI_W17_G5", &w17.g5_swisstable_sweep, g5_swisstable_sweep_detour as *const () as usize, &ORIG_G5, &mut installed);
        try_detour("G6(0x04e53ad0)", "VIVIVI_W17_G6", &w17.g6_bitsliced_dec, g6_bitsliced_dec_detour as *const () as usize, &ORIG_G6, &mut installed);
        try_detour("G7(0x055d7930)", "VIVIVI_W17_G7", &w17.g7_frac_comb, g7_frac_comb_detour as *const () as usize, &ORIG_G7, &mut installed);
        if env_enabled("VIVIVI_W17_G8") {
            for (label, p) in [
                ("G8a(0x04e59e4f)", &w17.g8a_mpmc_store),
                ("G8b(0x04e59ebe)", &w17.g8b_mpmc_store),
            ] {
                match unsafe { vivivi_loader::patch(base + p.rva, p.old, p.new) } {
                    Ok(()) => installed.push(label),
                    Err(e) => tracing::warn!("hook: wave17 {label} at title+{:#x} not placed: {e}", p.rva),
                }
            }
        }
        try_detour("G9(0x00047dc0)", "VIVIVI_W17_G9", &w17.g9_hash_lookup, g9_hash_lookup_detour as *const () as usize, &ORIG_G9, &mut installed);

        if !installed.is_empty() {
            tracing::info!(
                "hook: Wave 17D installed {}/12 hooks/patches: {} (VIVIVI_W17_HOOKS)",
                installed.len(),
                installed.join(", ")
            );
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::sync::atomic::AtomicU32;

        #[inline]
        fn ulp_diff_f32(a: f32, b: f32) -> u32 {
            if a.is_nan() && b.is_nan() {
                return 0;
            }
            if a == b {
                return 0;
            }
            let ai = a.to_bits() as i32;
            let bi = b.to_bits() as i32;
            let ao = if ai < 0 { 0x8000_0000u32.wrapping_sub(ai as u32) } else { ai as u32 };
            let bo = if bi < 0 { 0x8000_0000u32.wrapping_sub(bi as u32) } else { bi as u32 };
            ao.abs_diff(bo)
        }

        #[test]
        fn wave17_math_thunks_1ulp_and_edges() {
            // Edges must return None (delegate to exact orig CRT trampoline).
            for &edge in &[f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0f32, -0.0f32, f32::from_bits(1)] {
                assert!(sinf_fast_path(edge).is_none(), "sinf edge {edge:?}");
                assert!(exp2f_fast_path(edge).is_none(), "exp2f edge {edge:?}");
                assert!(log2f_fast_path(edge).is_none(), "log2f edge {edge:?}");
            }
            assert!(sinf_fast_path(2048.0).is_none());
            assert!(sinf_fast_path(-2048.0).is_none());
            assert!(exp2f_fast_path(128.0).is_none());
            assert!(exp2f_fast_path(-126.0).is_none());
            assert!(log2f_fast_path(-1.0).is_none());
            assert!(log2f_fast_path(-1e-10).is_none());

            // >100k floats per function verifying <= 1 ULP.
            let mut max_sin_ulp = 0u32;
            let mut max_exp_ulp = 0u32;
            let mut max_log_ulp = 0u32;
            let n = 105_000usize;
            for i in 0..n {
                let t = (i as f32) / (n as f32);
                // sinf across (-2047.5, 2047.5)
                let sx = (t * 2.0 - 1.0) * 2047.5;
                if let Some(got) = sinf_fast_path(sx) {
                    let want = sx.sin();
                    let u = ulp_diff_f32(got, want);
                    max_sin_ulp = max_sin_ulp.max(u);
                    assert!(u <= 1, "sinf({sx}): got={got} want={want} ulp={u}");
                }
                // exp2f across (-125.9, 127.9)
                let ex = -125.9 + t * 253.8;
                if let Some(got) = exp2f_fast_path(ex) {
                    let want = ex.exp2();
                    let u = ulp_diff_f32(got, want);
                    max_exp_ulp = max_exp_ulp.max(u);
                    assert!(u <= 1, "exp2f({ex}): got={got} want={want} ulp={u}");
                }
                // log2f spanning many decades from tiny normal to near f32::MAX
                let lx = 2.0f32.powf(-125.0 + t * 250.0);
                if let Some(got) = log2f_fast_path(lx) {
                    let want = lx.log2();
                    let u = ulp_diff_f32(got, want);
                    max_log_ulp = max_log_ulp.max(u);
                    assert!(u <= 1, "log2f({lx}): got={got} want={want} ulp={u}");
                }
            }
            assert!(max_sin_ulp <= 1 && max_exp_ulp <= 1 && max_log_ulp <= 1);
        }

        #[test]
        fn wave17_g1_loudness_ring_and_biquad_parity() {
            // Test zero-div ring_sum_divfree against exact modulo reference.
            let mut ring = [0.0f32; 128];
            for (i, v) in ring.iter_mut().enumerate() {
                *v = (i as f32 + 1.0) * 0.25;
            }
            for &cap in &[1u32, 7, 32, 63, 64, 128] {
                for &next_wr in &[0u32, 1, cap / 2, cap - 1] {
                    for &win in &[1u32, 3, 8, 17, 33, cap, cap + 5] {
                        let got = unsafe { ring_sum_divfree(ring.as_ptr(), next_wr, cap, win) };
                        let mut want = 0.0f32;
                        let r8 = next_wr + cap;
                        for k in 0..win {
                            want += ring[((r8 - (k % cap)) % cap) as usize];
                        }
                        assert!(
                            (got - want).abs() <= 1e-4 * want.abs().max(1.0),
                            "cap={cap} next_wr={next_wr} win={win}: got={got} want={want}"
                        );
                    }
                }
            }
            // Test full mode1 core on 2 channels with identity-like biquad state.
            #[repr(align(16))]
            struct State([u8; 0xb000]);
            let mut st = Box::new(State([0u8; 0xb000]));
            let ptr = st.0.as_mut_ptr();
            let weights = [1.0f32, 1.0f32, 1.41f32, 1.41f32];
            extern "win64" fn mock_log10(x: f32) -> f32 {
                x.log10()
            }
            extern "win64" fn mock_full(_: *mut u8) {}
            unsafe {
                ptr.add(0x9894).cast::<u32>().write(1);
                ptr.add(0x8d84).cast::<u32>().write(1);
                ptr.add(0xa3a0).cast::<i32>().write(4);
                ptr.add(0xa3b8).write(1);
                for ch in 0..2usize {
                    let ch_base = ptr.add(ch * 0x8d4);
                    ch_base.add(0x8d0).cast::<u32>().write(8);
                    ch_base.add(0x8cc).cast::<u32>().write(0);
                    // Configure pass-through biquad stages: c20 = 1, c80 = 1 (rest 0).
                    for stage_off in [0x8d90usize, 0x98a0usize] {
                        let s = ptr.add(stage_off + ch * 0xb0);
                        s.add(0x20).cast::<[f32; 4]>().write([1.0; 4]);
                        s.add(0x80).cast::<[f32; 4]>().write([1.0; 4]);
                    }
                }
                let ch0 = [0.5f32; 256];
                let ch1 = [0.25f32; 256];
                let chs = [ch0.as_ptr(), ch1.as_ptr()];
                g1_mode1_core(ptr, chs.as_ptr(), 2, weights.as_ptr(), mock_log10, mock_full);
                let lufs = ptr.add(0xa3a4).cast::<f32>().read();
                assert!(lufs.is_finite() && lufs >= -100.0);
                // Write pointer advanced by 1 for both channels.
                assert_eq!(ptr.add(0x8cc).cast::<u32>().read(), 1);
                assert_eq!(ptr.add(0x8d4 + 0x8cc).cast::<u32>().read(), 1);
            }
        }

        #[test]
        fn wave17_g3_bitset_tzcnt_and_fastpath() {
            static SLOW_CALLS: AtomicU32 = AtomicU32::new(0);
            static FINALIZE_CALLS: AtomicU32 = AtomicU32::new(0);
            extern "win64" fn mock_slow(_graph: *mut u8, target: *mut u8, r8_arg: u8) -> u8 {
                SLOW_CALLS.fetch_add(1, Ordering::Relaxed);
                unsafe {
                    let c = target.add(0xcb).read().wrapping_sub(1);
                    target.add(0xcb).write(c);
                    if r8_arg == 0 {
                        let cc = target.add(0xcc).read().wrapping_sub(1);
                        target.add(0xcc).write(cc);
                    }
                }
                1
            }
            extern "win64" fn mock_fin(_mgr: *mut u8, _node: *mut u8) {
                FINALIZE_CALLS.fetch_add(1, Ordering::Relaxed);
            }
            SLOW_CALLS.store(0, Ordering::Relaxed);
            FINALIZE_CALLS.store(0, Ordering::Relaxed);

            let mut graph = vec![0u8; 0xb00];
            let mut node = vec![0u8; 0x100];
            let mut targets = vec![[0u8; 0x100]; 68];
            let mut target_ptrs = vec![std::ptr::null_mut::<u8>(); 68];
            for i in 0..68usize {
                targets[i][0xcb] = if i == 63 || i == 67 { 1 } else { 3 };
                targets[i][0xcc] = 5;
                target_ptrs[i] = targets[i].as_mut_ptr();
            }
            let mut skip = vec![0u8; 68];
            skip[5] = 1;
            unsafe {
                node.as_mut_ptr().add(0x98).cast::<u16>().write(68);
                node.as_mut_ptr().add(0xf4).write(0);
                node.as_mut_ptr().add(0x90).cast::<*const *mut u8>().write(target_ptrs.as_ptr());
                node.as_mut_ptr().add(0xc0).cast::<*const u8>().write(skip.as_ptr());
                // Pre-mark bit 2 as already visited.
                node.as_mut_ptr().add(0xa0).cast::<u64>().write(1u64 << 2);

                let ret = g3_bitset_scan_core(
                    graph.as_mut_ptr(),
                    node.as_mut_ptr(),
                    0,
                    mock_slow,
                    mock_fin,
                );
                assert_eq!(ret, 1);
                assert_eq!(SLOW_CALLS.load(Ordering::Relaxed), 2);
                assert_eq!(FINALIZE_CALLS.load(Ordering::Relaxed), 1);
                // Skipped bit 5 must remain unset in bitset and undecremented.
                assert_eq!(node.as_ptr().add(0xa0).cast::<u64>().read() & (1 << 5), 0);
                assert_eq!(targets[5][0xcb], 3);
                // Pre-set bit 2 untouched.
                assert_eq!(targets[2][0xcb], 3);
                // Fast-path decremented target 0 from 3 -> 2 (r8_arg = 1, so 0xcc unchanged).
                assert_eq!(targets[0][0xcb], 2);
                assert_eq!(targets[0][0xcc], 5);
                // Slow-path decremented 63 and 67 from 1 -> 0.
                assert_eq!(targets[63][0xcb], 0);
                assert_eq!(targets[67][0xcb], 0);
            }
        }

        #[test]
        fn wave17_g4_avx2_frustum_cull_parity() {
            let mut pa = [0.0f32; 16];
            let mut pb = [0.0f32; 16];
            // Unit box planes around origin: +/-x, +/-y, +/-z <= 10.
            let defs: [(f32, f32, f32, f32); 8] = [
                (1.0, 0.0, 0.0, 10.0),
                (-1.0, 0.0, 0.0, 10.0),
                (0.0, 1.0, 0.0, 10.0),
                (0.0, -1.0, 0.0, 10.0),
                (0.0, 0.0, 1.0, 10.0),
                (0.0, 0.0, -1.0, 10.0),
                (0.707, 0.707, 0.0, 12.0),
                (-0.707, -0.707, 0.0, 12.0),
            ];
            for (i, &(nx, ny, nz, d)) in defs.iter().enumerate() {
                let dst = if i < 4 { &mut pa } else { &mut pb };
                let l = i & 3;
                dst[l] = nx;
                dst[4 + l] = ny;
                dst[8 + l] = nz;
                dst[12 + l] = d;
            }
            let boxes: &[([f32; 4], [f32; 4])] = &[
                ([-1.0, -1.0, -1.0, 0.0], [1.0, 1.0, 1.0, 0.0]),
                ([11.0, -1.0, -1.0, 0.0], [15.0, 1.0, 1.0, 0.0]),
                ([-15.0, 9.0, 9.0, 0.0], [-9.0, 11.0, 11.0, 0.0]),
                ([0.0, 0.0, -20.0, 0.0], [2.0, 2.0, -11.0, 0.0]),
                ([-5.0, -5.0, -5.0, 0.0], [5.0, 5.0, 5.0, 0.0]),
                ([f32::NAN, 0.0, 0.0, 0.0], [1.0, 1.0, 1.0, 0.0]),
            ];
            for &(bmin, bmax) in boxes {
                let want = unsafe {
                    frustum_test_8planes_scalar(
                        bmin,
                        bmax,
                        pa.as_ptr().cast(),
                        pb.as_ptr().cast(),
                    )
                };
                #[cfg(target_arch = "x86_64")]
                if std::is_x86_feature_detected!("avx") && std::is_x86_feature_detected!("fma") {
                    let got = unsafe {
                        frustum_test_8planes_avx(
                            bmin,
                            bmax,
                            pa.as_ptr().cast(),
                            pb.as_ptr().cast(),
                        )
                    };
                    assert_eq!(got, want, "box {bmin:?}..{bmax:?}");
                }
            }
        }

        #[test]
        fn wave17_g5_swisstable_ctrl_0x80_mask() {
            let ctrl: [u8; 16] = [
                0x80, 0x00, 0x7f, 0x81, 0xff, 0x80, 0x01, 0x80,
                0x40, 0x80, 0xfe, 0x02, 0x80, 0x80, 0x7e, 0x80,
            ];
            let got = unsafe { swisstable_occupied_mask(ctrl.as_ptr()) };
            let mut want = 0u16;
            for (i, &b) in ctrl.iter().enumerate() {
                if b != 0x80 {
                    want |= 1u16 << i;
                }
            }
            assert_eq!(got, want);
        }

        #[test]
        fn wave17_g6_bitsliced_7plane_avx2_vs_scalar() {
            #[repr(align(16))]
            struct Buf([u8; 0x1900]);
            let mut s_ref = Box::new(Buf([0u8; 0x1900]));
            let mut s_avx = Box::new(Buf([0u8; 0x1900]));
            let mut mask = [0u8; 0x220];
            // Include zero-mask 32B blocks (vptest path) AND non-zero blocks.
            for i in 0..0x220usize {
                let v = (i.wrapping_mul(37).wrapping_add(13)) as u8;
                for poff in [0x310usize, 0x530, 0x750, 0x970, 0xb90, 0xdb0, 0xfd0] {
                    s_ref.0[poff + i] = v ^ (poff as u8);
                    s_avx.0[poff + i] = v ^ (poff as u8);
                }
                mask[i] = if (i / 32) % 2 == 0 { 0 } else { v | 1 };
            }
            unsafe {
                bitsliced_step_scalar(s_ref.0.as_mut_ptr(), mask.as_ptr());
                #[cfg(target_arch = "x86_64")]
                if std::is_x86_feature_detected!("avx2") {
                    bitsliced_step_avx2(s_avx.0.as_mut_ptr(), mask.as_ptr());
                    assert_eq!(&s_avx.0[..], &s_ref.0[..]);
                }
            }
        }

        #[test]
        fn wave17_g7_frac_comb_f16_trunc_parity() {
            #[cfg(target_arch = "x86_64")]
            if std::is_x86_feature_detected!("avx")
                && std::is_x86_feature_detected!("fma")
                && std::is_x86_feature_detected!("f16c")
            {
                let init_ring: [u16; 8] = [
                    0x3800, 0x3c00, 0x4000, 0xb800, 0x3400, 0xbc00, 0x3e00, 0x0000,
                ];
                for &delay in &[0.0f32, 0.35, 1.7, 2.5, 3.9, 4.25, 5.8, 6.1, 7.75, -2.3] {
                    let mut smp_fast: Vec<f32> = (0..256).map(|i| (i as f32 * 0.03).sin()).collect();
                    let mut smp_ref = smp_fast.clone();
                    let mut r_fast = init_ring;
                    let mut r_ref = init_ring;
                    unsafe {
                        frac_comb_fast_avx(smp_fast.as_mut_ptr(), delay, 0.55, r_fast.as_mut_ptr());
                        frac_comb_scalar_ref(smp_ref.as_mut_ptr(), delay, 0.55, r_ref.as_mut_ptr());
                    }
                    assert_eq!(r_fast, r_ref, "ring mismatch at delay={delay}");
                    for i in 0..256 {
                        assert_eq!(
                            smp_fast[i].to_bits(),
                            smp_ref[i].to_bits(),
                            "sample mismatch at delay={delay} i={i}"
                        );
                    }
                }
            }
        }

        #[test]
        fn wave17_g9_hash_lookup_avx2_wraparound() {
            // Power-of-2 table of 8 slots with wraparound from slot 7 -> 0 -> 1.
            let mut tbl: [u32; 16] = [u32::MAX; 16];
            let entries: &[(usize, u32, u32)] = &[
                (6, 6, 106),
                (7, 14, 114), // collides at 6 -> 7
                (0, 22, 122), // collides at 6 -> wraps to 0
                (1, 30, 130), // collides at 6 -> wraps to 1
                (3, 3, 103),
            ];
            for &(slot, k, v) in entries {
                tbl[slot * 2] = k;
                tbl[slot * 2 + 1] = v;
            }
            let mut map = vec![0u8; 0x80];
            unsafe {
                map.as_mut_ptr().add(0x18).cast::<u32>().write(8);
                map.as_mut_ptr().add(0x1c).cast::<u32>().write(5);
                map.as_mut_ptr().add(0x20).cast::<*const u32>().write(tbl.as_ptr());

                let mut out = 0u32;
                for &(_, k, v) in entries {
                    out = 999;
                    assert_eq!(hash_lookup_core(map.as_ptr(), k, &mut out), 1, "key={k}");
                    assert_eq!(out, v, "key={k}");
                }
                // Missing key stops at empty slot 2.
                assert_eq!(hash_lookup_core(map.as_ptr(), 38, &mut out), 0);
                // Sentinel key.
                assert_eq!(hash_lookup_core(map.as_ptr(), u32::MAX, &mut out), 0);
                // Inline mode (count == 0, tag == 5).
                map.as_mut_ptr().add(0x1c).cast::<u32>().write(0);
                map.as_mut_ptr().add(0x6c).cast::<u16>().write(5);
                assert_eq!(hash_lookup_core(map.as_ptr(), 3, &mut out), 1);
                assert_eq!(out, 3);
                assert_eq!(hash_lookup_core(map.as_ptr(), 5, &mut out), 0);
            }
        }
    }
}

pub fn wave17(blake3_hex: &str, base: usize) {
    wave17_hooks::install(blake3_hex, base);
}

/// Wave 22 lossless native CPU detours for build 1.0.2.1 (`VIVIVI_W22_HOOKS`, default ON):
/// - `NeedsTransition` (`0x4dbe690`, `VIVIVI_W22_NEEDS_TRANSITION`): eliminates 11 per-call
///   MSVC thread-safe static-local TLS guards (`gs:[0x58]`) on render worker critical paths.
/// - `NavMesh_IsPointInPolygon2D` (`0x4f0dea0`, `VIVIVI_W22_NAVMESH_PIP`): #1 steady-state
///   city game function; eliminates 9-XMM save/restore, hoists border/scale/origin, uses single
///   32-bit loads for compressed XY and exact `_mm_rsqrt_ss`.
pub fn wave22(blake3_hex: &str, base: usize) {
    wave22_hooks::install(blake3_hex, base);
}

mod wave22_hooks {
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    const RETAIL_BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

    // 1. engine:NeedsTransition (0x4dbe690)
    // Verified 16-byte position-independent prologue:
    //   push rsi; push rdi; push rbp; push rbx; sub rsp, 0x28; mov esi, r9d; mov eax, 0x21c
    const RVA_NEEDS_TRANSITION: usize = 0x4db_e690;
    const RVA_NEEDS_TRANSITION_TABLE: usize = 0x61e_0760;
    const PROLOGUE_NEEDS_TRANSITION: [u8; 16] = [
        0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x28,
        0x44, 0x89, 0xce, 0xb8, 0x1c, 0x02, 0x00, 0x00,
    ];
    static ORIG_NEEDS_TRANSITION: AtomicUsize = AtomicUsize::new(0);
    static NEEDS_TRANSITION_TABLE: AtomicUsize = AtomicUsize::new(0);

    // 2. NavMesh_IsPointInPolygon2D (0x4f0dea0)
    // Verified 19-byte position-independent prologue:
    //   push r15; push r14; push r13; push r12; push rsi; push rdi; push rbp; push rbx; sub rsp, 0x98
    const RVA_NAVMESH_PIP: usize = 0x4f0_dea0;
    const PROLOGUE_NAVMESH_PIP: [u8; 19] = [
        0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54,
        0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0x98,
        0x00, 0x00, 0x00,
    ];
    static ORIG_NAVMESH_PIP: AtomicUsize = AtomicUsize::new(0);

    fn env_on(name: &str) -> bool {
        !std::env::var(name).is_ok_and(|v| {
            matches!(
                v.trim().to_ascii_lowercase().as_str(),
                "0" | "off" | "false" | "no"
            )
        })
    }

    #[inline(always)]
    unsafe fn needs_transition_core(
        p1: u8,
        p2: i32,
        p3: u32,
        p4: u32,
        table: *const u32,
    ) -> u8 {
        let top = (p3 >> 28) & 3;
        // Early-return true conditions verified from 0x4dbe6a0..0x4dbe6f8 and 0x4dbe97b..0x4dbe9b4:
        //  - (p3 & 0x1000_0000) != 0 && (p4 & 0x40) != 0
        //  - (p4 & 0x100) != 0 && (top == 0 || top == 3)
        //  - (p4 & 0x80) != 0 && top != 3
        if ((p3 & 0x1000_0000) != 0 && (p4 & 0x40) != 0)
            || ((p4 & 0x100) != 0 && (top == 0 || top == 3))
            || ((p4 & 0x80) != 0 && top != 3)
        {
            return 1;
        }
        let u = p3 & 0xcfff_ffff;
        let kind = p4 & 0x3f;
        let is_1_or_2 = p1.wrapping_sub(1) <= 1;
        let no_transition = match kind {
            3 => {
                if is_1_or_2 {
                    matches!(u, 1 | 0xa | 0xb | 0x13)
                        || (p2 == 1 && u == 0x14)
                        || (p2 == 2 && u == 0x15)
                } else {
                    matches!(u, 1 | 2 | 0xa | 0xb)
                }
            }
            4 => {
                if is_1_or_2 {
                    matches!(u, 1 | 2 | 0xa | 0xb | 0x13)
                        || (p2 == 1 && u == 0x14)
                        || (p2 == 2 && u == 0x15)
                } else {
                    matches!(u, 1 | 2 | 0xa | 0xb)
                }
            }
            0xc => u == 8 || u == 0xa,
            0xd => u == 9 || u == 0xb,
            0x1f => u == 0x1f || u == 5,
            _ => {
                // In .rdata at 0x61e0760, entries 0..=34 are identity (table[k] == k).
                // For any out-of-range kind (35..=63), read the exact game table word.
                let expected = if kind <= 34 {
                    kind
                } else {
                    unsafe { *table.add(kind as usize) }
                };
                u == expected
            }
        };
        u8::from(!no_transition)
    }

    unsafe extern "system" fn needs_transition_detour(p1: u8, p2: i32, p3: u32, p4: u32) -> u8 {
        let table = NEEDS_TRANSITION_TABLE.load(Relaxed) as *const u32;
        unsafe { needs_transition_core(p1, p2, p3, p4, table) }
    }

    #[inline(always)]
    fn rsqrt_approx_f32(x: f32) -> f32 {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            use std::arch::x86_64::{_mm_cvtss_f32, _mm_rsqrt_ss, _mm_set_ss};
            _mm_cvtss_f32(_mm_rsqrt_ss(_mm_set_ss(x)))
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            1.0 / x.sqrt()
        }
    }

    #[inline(always)]
    unsafe fn load_nav_vertex_xy(
        v_idx: u32,
        compressed: bool,
        v_chunks: *const *const u8,
        uncompressed_verts: *const [f32; 4],
        scale_x: f32,
        scale_y: f32,
        origin_x: f32,
        origin_y: f32,
    ) -> (f32, f32) {
        if compressed {
            let block = (((v_idx >> 1).wrapping_mul(0xc00d)) >> 26) as usize;
            let ptr = unsafe { *v_chunks.add(block << 1) };
            if !ptr.is_null() {
                let local = v_idx.wrapping_add((block as u32).wrapping_mul(0xffff_f556)) as usize;
                let xy = unsafe { ptr.add(local * 6).cast::<u32>().read_unaligned() };
                let x = ((xy & 0xffff) as f32).mul_add(scale_x, origin_x);
                let y = ((xy >> 16) as f32).mul_add(scale_y, origin_y);
                return (x, y);
            }
        }
        let v = unsafe { *uncompressed_verts.add(v_idx as usize) };
        (v[0], v[1])
    }

    #[inline(always)]
    fn snap_border_xy(
        mut vx: f32,
        mut vy: f32,
        has_border: bool,
        bx0: f32,
        bx1: f32,
        by0: f32,
        by1: f32,
    ) -> (f32, f32) {
        const SNAP_EPS: f32 = 0.1;
        if has_border {
            if (vx - bx0).abs() <= SNAP_EPS {
                vx = bx0;
            } else if (vx - bx1).abs() <= SNAP_EPS {
                vx = bx1;
            }
            if (vy - by0).abs() <= SNAP_EPS {
                vy = by0;
            } else if (vy - by1).abs() <= SNAP_EPS {
                vy = by1;
            }
        }
        (vx, vy)
    }

    #[inline(always)]
    unsafe fn navmesh_is_point_in_polygon_2d_core(
        nav_mesh: *const u8,
        point: *const [f32; 4],
        poly_edge_word: u32,
        tolerance: f32,
    ) -> u8 {
        const INV_65536: f32 = 1.0 / 65536.0;
        const LEN2_EPS: f32 = 1e-6;

        let count = poly_edge_word & 0xf;
        if count == 0 {
            return 1;
        }
        let first_edge = (poly_edge_word >> 4) & 0xf_ffff;

        let edge_pool = unsafe { *nav_mesh.add(0x80).cast::<*const u8>() };
        // Each chunk slot is 16 bytes (`shl edi, 4` -> `*const *const u16` indexed by `(idx >> 13) * 2`).
        let edge_chunks = unsafe { *edge_pool.add(0x10).cast::<*const *const u16>() };

        let flags = unsafe { *nav_mesh.add(0x10).cast::<u32>() };
        let compressed = (flags & 1) != 0;

        let (v_chunks, scale_x, scale_y, origin_x, origin_y) = if compressed {
            let v_pool = unsafe { *nav_mesh.add(0x70).cast::<*const u8>() };
            let v_chunks = unsafe { *v_pool.add(0x10).cast::<*const *const u8>() };
            let scale = unsafe { *nav_mesh.add(0x60).cast::<[f32; 4]>() };
            let origin_ptr = unsafe { *nav_mesh.add(0xe0).cast::<*const [f32; 4]>() };
            let (ox, oy) = if !origin_ptr.is_null() {
                let o = unsafe { *origin_ptr };
                (o[0], o[1])
            } else {
                (0.0, 0.0)
            };
            (v_chunks, scale[0] * INV_65536, scale[1] * INV_65536, ox, oy)
        } else {
            (std::ptr::null(), 0.0, 0.0, 0.0, 0.0)
        };
        let uncompressed_verts = unsafe { *nav_mesh.add(0x78).cast::<*const [f32; 4]>() };

        let border_ptr = unsafe { *nav_mesh.add(0xa0).cast::<*const f32>() };
        let (has_border, bx0, bx1, by0, by1) = if !border_ptr.is_null() {
            unsafe {
                (
                    true,
                    *border_ptr,
                    *border_ptr.add(4),
                    *border_ptr.add(1),
                    *border_ptr.add(5),
                )
            }
        } else {
            (false, 0.0, 0.0, 0.0, 0.0)
        };

        let pt = unsafe { *point };
        let pt_x = pt[0];
        let pt_y = pt[1];

        // Load closing vertex (edge index `first_edge + count - 1`).
        let last_idx = first_edge.wrapping_add(count).wrapping_sub(1);
        let last_chunk = unsafe { *edge_chunks.add(((last_idx >> 13) as usize) << 1) };
        let last_v = unsafe { *last_chunk.add((last_idx & 0x1fff) as usize) } as u32;
        let (mut prev_x, mut prev_y) = unsafe {
            load_nav_vertex_xy(
                last_v,
                compressed,
                v_chunks,
                uncompressed_verts,
                scale_x,
                scale_y,
                origin_x,
                origin_y,
            )
        };
        (prev_x, prev_y) = snap_border_xy(prev_x, prev_y, has_border, bx0, bx1, by0, by1);

        let zero_tol = tolerance == 0.0;
        let neg_tol = -tolerance;

        for i in 0..count {
            let idx = first_edge.wrapping_add(i);
            let chunk = unsafe { *edge_chunks.add(((idx >> 13) as usize) << 1) };
            let v_idx = unsafe { *chunk.add((idx & 0x1fff) as usize) } as u32;
            let (raw_x, raw_y) = unsafe {
                load_nav_vertex_xy(
                    v_idx,
                    compressed,
                    v_chunks,
                    uncompressed_verts,
                    scale_x,
                    scale_y,
                    origin_x,
                    origin_y,
                )
            };
            let (curr_x, curr_y) = snap_border_xy(raw_x, raw_y, has_border, bx0, bx1, by0, by1);

            let ex = curr_x - prev_x;
            let ey = curr_y - prev_y;

            if zero_tol {
                // Exact match to 0x4f0e2b1..0x4f0e2d5:
                // lane0 = (pt_y - prev_y) * ex, lane1 = (pt_x - prev_x) * ey; fail if lane1 > lane0.
                let lhs = (pt_x - prev_x) * ey;
                let rhs = (pt_y - prev_y) * ex;
                if lhs > rhs {
                    return 0;
                }
            } else {
                // Exact match to 0x4f0e1c9..0x4f0e234:
                // normal = (-ey, ex), len2 = (-ey)^2 + ex^2, inv = rsqrt_approx(len2),
                // dist = (nx*pt_x + ny*pt_y) - (nx*curr_x + ny*curr_y); fail if -tol > dist.
                let nx0 = -ey;
                let ny0 = ex;
                let len2 = nx0 * nx0 + ny0 * ny0;
                if len2 > LEN2_EPS {
                    let inv = rsqrt_approx_f32(len2);
                    let nx = nx0 * inv;
                    let ny = ny0 * inv;
                    let d_pt = nx * pt_x + ny * pt_y;
                    let d_curr = nx * curr_x + ny * curr_y;
                    let dist = d_pt - d_curr;
                    if neg_tol > dist {
                        return 0;
                    }
                }
            }

            prev_x = curr_x;
            prev_y = curr_y;
        }
        1
    }

    unsafe extern "system" fn navmesh_pip_detour(
        nav_mesh: *const u8,
        point: *const [f32; 4],
        poly_edge_word: u32,
        tolerance: f32,
    ) -> u8 {
        unsafe { navmesh_is_point_in_polygon_2d_core(nav_mesh, point, poly_edge_word, tolerance) }
    }

    pub(super) fn install(blake3_hex: &str, base: usize) {
        if !blake3_hex.eq_ignore_ascii_case(RETAIL_BUILD) {
            return;
        }
        if !env_on("VIVIVI_OPT_GAME_HOOKS") || !env_on("VIVIVI_W22_HOOKS") {
            tracing::info!("wave22: disabled via VIVIVI_OPT_GAME_HOOKS / VIVIVI_W22_HOOKS");
            return;
        }

        let mut placed = 0u32;

        if env_on("VIVIVI_W22_NEEDS_TRANSITION") {
            NEEDS_TRANSITION_TABLE.store(base + RVA_NEEDS_TRANSITION_TABLE, Relaxed);
            let target = base + RVA_NEEDS_TRANSITION;
            match unsafe {
                vivivi_loader::detour(
                    target,
                    &PROLOGUE_NEEDS_TRANSITION,
                    &[],
                    needs_transition_detour as *const () as usize,
                    &ORIG_NEEDS_TRANSITION,
                )
            } {
                Ok(()) => {
                    placed += 1;
                    tracing::info!(
                        "wave22: NeedsTransition detour active at title+{RVA_NEEDS_TRANSITION:#x} (VIVIVI_W22_NEEDS_TRANSITION)"
                    );
                }
                Err(e) => {
                    tracing::warn!(
                        "wave22: NeedsTransition at title+{RVA_NEEDS_TRANSITION:#x} not placed: {e}"
                    );
                }
            }
        }

        if env_on("VIVIVI_W22_NAVMESH_PIP") {
            let target = base + RVA_NAVMESH_PIP;
            match unsafe {
                vivivi_loader::detour(
                    target,
                    &PROLOGUE_NAVMESH_PIP,
                    &[],
                    navmesh_pip_detour as *const () as usize,
                    &ORIG_NAVMESH_PIP,
                )
            } {
                Ok(()) => {
                    placed += 1;
                    tracing::info!(
                        "wave22: NavMesh_IsPointInPolygon2D detour active at title+{RVA_NAVMESH_PIP:#x} (VIVIVI_W22_NAVMESH_PIP)"
                    );
                }
                Err(e) => {
                    tracing::warn!(
                        "wave22: NavMesh_IsPointInPolygon2D at title+{RVA_NAVMESH_PIP:#x} not placed: {e}"
                    );
                }
            }
        }

        if placed > 0 {
            tracing::info!(placed, "wave22: lossless native CPU detours installed");
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// Literal instruction-by-instruction reference translation of `NeedsTransition` (0x4dbe690).
        fn ref_needs_transition(p1: u8, p2: i32, p3: u32, p4: u32, table: &[u32; 64]) -> u8 {
            let esi = p4;
            let mut r8d = p3;
            let r9d = (r8d >> 28) & 3;
            let al_6 = u8::from((esi & 0x40) == 0);
            let r11d = r9d.wrapping_sub(1);
            let r10b = u8::from((r8d & 0x1000_0000) == 0) | al_6;
            let al_8 = u8::from((esi & 0x100) == 0);
            let bl = u8::from(r11d < 2) | al_8;
            let al_7 = u8::from((esi as i8) >= 0);
            let r11b = u8::from(r9d == 3);
            if bl != 1 || (al_7 | r11b) == 0 {
                // 0x4dbe97b
                if r10b == 0 {
                    return 1;
                }
                let r10b2 = (esi >> 8) as u8;
                let r11b2 = u8::from(r9d.wrapping_sub(3) < 0xffff_fffe);
                if (r10b2 & r11b2) != 0 {
                    return 1;
                }
                let r10b3 = u8::from((esi as i8) < 0);
                let r9b3 = u8::from(r9d != 3);
                if (r10b3 & r9b3) != 0 {
                    return 1;
                }
            } else if r10b == 0 {
                return 1;
            }
            let kind = esi & 0x3f;
            r8d &= 0xcfff_ffff;
            let cl = p1.wrapping_sub(1);
            match kind {
                3 => {
                    if cl <= 1 {
                        if r8d == 1 || r8d == 0xa || r8d == 0xb || r8d == 0x13 {
                            return 0;
                        }
                        if p2 == 1 && r8d == 0x14 {
                            return 0;
                        }
                        u8::from(((r8d ^ 0x15) | ((p2 as u32) ^ 2)) != 0)
                    } else {
                        if r8d == 1 || r8d == 2 || r8d == 0xa {
                            return 0;
                        }
                        u8::from(r8d != 0xb)
                    }
                }
                4 => {
                    let hit = (r8d == 1) || (r8d == 2) || (r8d == 0xa);
                    if cl <= 1 {
                        if hit || r8d == 0xb || r8d == 0x13 {
                            return 0;
                        }
                        if p2 == 1 && r8d == 0x14 {
                            return 0;
                        }
                        u8::from(((r8d ^ 0x15) | ((p2 as u32) ^ 2)) != 0)
                    } else {
                        if hit {
                            return 0;
                        }
                        u8::from(r8d != 0xb)
                    }
                }
                0xc => u8::from(r8d != 8 && r8d != 0xa),
                0xd => u8::from(r8d != 9 && r8d != 0xb),
                0x1f => u8::from(r8d != 0x1f && r8d != 5),
                _ => u8::from(r8d != table[kind as usize]),
            }
        }

        #[test]
        fn needs_transition_matches_disassembly_reference() {
            let mut table = [0u32; 64];
            for i in 0..=34 {
                table[i] = i as u32;
            }
            table[35] = 0;
            for i in 36..64 {
                table[i] = 0x4200_0000 + (i as u32) * 17;
            }
            let u_vals = [
                0u32, 1, 2, 3, 4, 5, 8, 9, 0xa, 0xb, 0xc, 0xd, 0x13, 0x14, 0x15, 0x1f, 0x22,
                0x23, 0x4200_0000 + 36 * 17, 0x1234_5678,
            ];
            let p4_flags = [0u32, 0x40, 0x80, 0x100, 0xc0, 0x140, 0x180, 0x1c0, 0x200];
            for p1 in 0u8..=4 {
                for p2 in 0i32..=3 {
                    for top in 0u32..4 {
                        for &u in &u_vals {
                            let p3 = u | (top << 28);
                            for &fl in &p4_flags {
                                for kind in [0u32, 1, 3, 4, 5, 0xc, 0xd, 0x1e, 0x1f, 0x22, 0x23, 0x24, 0x3f] {
                                    let p4 = fl | kind;
                                    let expected = ref_needs_transition(p1, p2, p3, p4, &table);
                                    let actual = unsafe {
                                        needs_transition_core(p1, p2, p3, p4, table.as_ptr())
                                    };
                                    assert_eq!(
                                        actual, expected,
                                        "mismatch p1={p1} p2={p2} p3={p3:#x} p4={p4:#x}"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }

        /// Literal reference translation of `NavMesh_IsPointInPolygon2D` (0x4f0dea0).
        fn ref_navmesh_pip(
            verts_uncomp: &[[f32; 4]],
            verts_comp: Option<(&[Option<Vec<[u16; 3]>>], [f32; 4], [f32; 4])>,
            edges: &[u16],
            border: Option<[f32; 8]>,
            first_edge: u32,
            count: u32,
            pt: [f32; 4],
            tolerance: f32,
        ) -> u8 {
            let load_v = |v_idx: u32| -> [f32; 4] {
                let mut v = if let Some((blocks, scale, origin)) = verts_comp {
                    let block = (((v_idx >> 1).wrapping_mul(0xc00d)) >> 26) as usize;
                    if let Some(Some(b)) = blocks.get(block) {
                        let local = v_idx.wrapping_add((block as u32).wrapping_mul(0xffff_f556)) as usize;
                        let raw = b[local];
                        let k = 1.0f32 / 65536.0f32;
                        [
                            (raw[0] as f32).mul_add(scale[0] * k, origin[0]),
                            (raw[1] as f32).mul_add(scale[1] * k, origin[1]),
                            (raw[2] as f32).mul_add(scale[2] * k, origin[2]),
                            (raw[0] as f32).mul_add(scale[3] * k, origin[3]),
                        ]
                    } else {
                        verts_uncomp[v_idx as usize]
                    }
                } else {
                    verts_uncomp[v_idx as usize]
                };
                if let Some(b) = border {
                    let d0 = v[0] - b[0];
                    let a0 = if (-d0) > d0 { -d0 } else { d0 };
                    if 0.1f32 >= a0 {
                        v[0] = b[0];
                    } else {
                        let d1 = v[0] - b[4];
                        let a1 = if (-d1) > d1 { -d1 } else { d1 };
                        if 0.1f32 >= a1 {
                            v[0] = b[4];
                        }
                    }
                    let dy0 = v[1] - b[1];
                    let ay0 = if (-dy0) > dy0 { -dy0 } else { dy0 };
                    if 0.1f32 >= ay0 {
                        v[1] = b[1];
                    } else {
                        let dy1 = v[1] - b[5];
                        let ay1 = if (-dy1) > dy1 { -dy1 } else { dy1 };
                        if 0.1f32 >= ay1 {
                            v[1] = b[5];
                        }
                    }
                }
                v
            };

            if count == 0 {
                return 1;
            }
            let mut prev = load_v(edges[(first_edge + count - 1) as usize] as u32);
            for i in 0..count {
                let curr = load_v(edges[(first_edge + i) as usize] as u32);
                let ex = curr[0] - prev[0];
                let ey = curr[1] - prev[1];
                if tolerance == 0.0 {
                    let lane0 = (pt[1] - prev[1]) * ex;
                    let lane1 = (pt[0] - prev[0]) * ey;
                    if lane1 > lane0 {
                        return 0;
                    }
                } else {
                    let nx = -ey;
                    let ny = ex;
                    let len2 = nx * nx + ny * ny;
                    if len2 > 1e-6f32 {
                        let inv = rsqrt_approx_f32(len2);
                        let nnx = nx * inv;
                        let nny = ny * inv;
                        let d_curr = nnx * curr[0] + nny * curr[1];
                        let d_pt = nnx * pt[0] + nny * pt[1];
                        let dist = d_pt - d_curr;
                        if (-tolerance) > dist {
                            return 0;
                        }
                    }
                }
                prev = curr;
            }
            1
        }

        #[test]
        fn navmesh_pip_matches_disassembly_reference() {
            struct Rng(u64);
            impl Rng {
                fn next_u32(&mut self) -> u32 {
                    self.0 ^= self.0 << 13;
                    self.0 ^= self.0 >> 7;
                    self.0 ^= self.0 << 17;
                    (self.0 >> 16) as u32
                }
                fn next_f32(&mut self, lo: f32, hi: f32) -> f32 {
                    let t = (self.next_u32() as f32) / (u32::MAX as f32);
                    lo + t * (hi - lo)
                }
            }
            let mut rng = Rng(0x9e37_79b9_7f4a_7c15);

            // Build uncompressed + multi-block compressed vertex tables (including > 2730 index and null block fallback).
            let mut uncomp = vec![[0.0f32; 4]; 3000];
            for v in &mut uncomp {
                *v = [rng.next_f32(-50.0, 50.0), rng.next_f32(-50.0, 50.0), rng.next_f32(-5.0, 5.0), 1.0];
            }
            let scale = [100.0f32, 100.0, 20.0, 1.0];
            let origin = [-50.0f32, -50.0, -5.0, 0.0];
            let mut block0 = vec![[0u16; 3]; 2730];
            let mut block1 = vec![[0u16; 3]; 270];
            for b in block0.iter_mut().chain(block1.iter_mut()) {
                *b = [
                    (rng.next_u32() & 0xffff) as u16,
                    (rng.next_u32() & 0xffff) as u16,
                    (rng.next_u32() & 0xffff) as u16,
                ];
            }
            // Add a degenerate duplicate vertex pair for zero-length edge coverage.
            uncomp[2735] = uncomp[2734];
            block1[5] = block1[4];

            // Build chunk tables with 16-byte stride (ptr + 8B pad).
            let mut edge_buf: Vec<u16> = Vec::with_capacity(9000);
            for i in 0..9000u32 {
                edge_buf.push((i % 2990) as u16);
            }
            let edge_chunk_ptrs: [*const u16; 4] = [
                edge_buf.as_ptr(),
                std::ptr::null(),
                unsafe { edge_buf.as_ptr().add(8192) },
                std::ptr::null(),
            ];
            let mut edge_pool = [0u8; 0x20];
            unsafe {
                edge_pool
                    .as_mut_ptr()
                    .add(0x10)
                    .cast::<*const *const u16>()
                    .write(edge_chunk_ptrs.as_ptr());
            }

            // Compressed vertex chunks: block 0 valid, block 1 valid, block 2 null (tests fallback).
            let v_chunk_ptrs: [*const u8; 6] = [
                block0.as_ptr().cast(),
                std::ptr::null(),
                block1.as_ptr().cast(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
            ];
            let mut v_pool = [0u8; 0x20];
            unsafe {
                v_pool
                    .as_mut_ptr()
                    .add(0x10)
                    .cast::<*const *const u8>()
                    .write(v_chunk_ptrs.as_ptr());
            }

            let border = [-48.0f32, -48.0, 0.0, 0.0, 48.0, 48.0, 0.0, 0.0];
            // Also force a few vertices right next to border edges (within 0.05 and outside 0.15).
            uncomp[10] = [-48.05, -47.95, 0.0, 1.0];
            uncomp[11] = [47.92, -48.08, 0.0, 1.0];
            uncomp[12] = [48.05, 48.09, 0.0, 1.0];
            uncomp[13] = [-47.91, 47.91, 0.0, 1.0];
            edge_buf[0] = 10;
            edge_buf[1] = 11;
            edge_buf[2] = 12;
            edge_buf[3] = 13;
            // Polygon crossing edge chunk boundary (8190..8194) and using compressed block 1 (>= 2730).
            edge_buf[8190] = 2732;
            edge_buf[8191] = 2734;
            edge_buf[8192] = 2735; // duplicate of 2734 -> zero-length edge
            edge_buf[8193] = 2740;

            let blocks_ref = vec![Some(block0.clone()), Some(block1.clone()), None];

            for &compressed in &[false, true] {
                for &use_border in &[false, true] {
                    let mut nav_mesh = vec![0u8; 0x100];
                    unsafe {
                        nav_mesh.as_mut_ptr().add(0x10).cast::<u32>().write(u32::from(compressed));
                        nav_mesh.as_mut_ptr().add(0x60).cast::<[f32; 4]>().write(scale);
                        nav_mesh.as_mut_ptr().add(0x70).cast::<*const u8>().write(v_pool.as_ptr());
                        nav_mesh.as_mut_ptr().add(0x78).cast::<*const [f32; 4]>().write(uncomp.as_ptr());
                        nav_mesh.as_mut_ptr().add(0x80).cast::<*const u8>().write(edge_pool.as_ptr());
                        nav_mesh.as_mut_ptr().add(0xa0).cast::<*const f32>().write(if use_border {
                            border.as_ptr()
                        } else {
                            std::ptr::null()
                        });
                        nav_mesh.as_mut_ptr().add(0xe0).cast::<*const [f32; 4]>().write(&origin);
                    }

                    // count == 0 always returns 1.
                    let pt0 = [0.0f32, 0.0, 0.0, 1.0];
                    assert_eq!(
                        unsafe { navmesh_is_point_in_polygon_2d_core(nav_mesh.as_ptr(), &pt0, 0, 0.0) },
                        1
                    );

                    let tols = [0.0f32, -0.0, 0.25, -0.25, 1.5, f32::NAN];
                    let test_polys = [
                        (0u32, 4u32),
                        (8190, 4),
                        (5, 3),
                        (20, 6),
                        (100, 8),
                    ];
                    for &(fe, cnt) in &test_polys {
                        let word = (fe << 4) | cnt;
                        for &tol in &tols {
                            for _ in 0..40 {
                                let pt = [rng.next_f32(-55.0, 55.0), rng.next_f32(-55.0, 55.0), 0.0, 1.0];
                                let expected = ref_navmesh_pip(
                                    &uncomp,
                                    compressed.then_some((&blocks_ref, scale, origin)),
                                    &edge_buf,
                                    use_border.then_some(border),
                                    fe,
                                    cnt,
                                    pt,
                                    tol,
                                );
                                let actual = unsafe {
                                    navmesh_is_point_in_polygon_2d_core(
                                        nav_mesh.as_ptr(),
                                        &pt,
                                        word,
                                        tol,
                                    )
                                };
                                assert_eq!(
                                    actual, expected,
                                    "mismatch comp={compressed} border={use_border} fe={fe} cnt={cnt} tol={tol} pt={pt:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Mirror the title's own crash report (`CrashReport_WriteSections`, `0x2228290`, build 1.0.2.1)
/// into `vivivi` logs whenever the title generates one (`VIVIVI_CRASH_REPORT_LOG`, default ON;
/// `=0`/`off` disables). Zero runtime cost during normal gameplay.
pub fn crash_report_log(blake3_hex: &str, base: usize) {
    crash_report_hook::install(blake3_hex, base);
}

mod crash_report_hook {
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    const RETAIL_BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";
    const RVA_WRITE_SECTIONS: usize = 0x222_8290;
    // Verified 16-byte position-independent prologue of CrashReport_WriteSections (0x2228290):
    //   push r15; push r14; push r13; push r12; push rsi; push rdi; push rbp; push rbx; sub rsp, 0x68
    const PROLOGUE: [u8; 16] = [
        0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54,
        0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x68,
    ];
    const MAX_LOG_BYTES: usize = 128 * 1024;

    static ORIG: AtomicUsize = AtomicUsize::new(0);

    #[repr(C)]
    struct TextWriter {
        buf: *const u8,
        cap: usize,
        pos: usize,
    }

    fn extract_appended_bytes<'a>(
        buf: *const u8,
        cap: usize,
        before: usize,
        after: usize,
    ) -> Option<&'a [u8]> {
        if buf.is_null() || after <= before || after > cap || cap > 4 * 1024 * 1024 {
            return None;
        }
        let len = (after - before).min(MAX_LOG_BYTES);
        Some(unsafe { std::slice::from_raw_parts(buf.add(before), len) })
    }

    unsafe extern "system" fn detour(writer: *const TextWriter) {
        let orig = ORIG.load(Relaxed);
        if orig == 0 {
            return;
        }
        let before = if !writer.is_null() {
            unsafe { (*writer).pos }
        } else {
            0
        };
        let f: unsafe extern "system" fn(*const TextWriter) = unsafe { std::mem::transmute(orig) };
        unsafe { f(writer) };
        if writer.is_null() {
            return;
        }
        let w = unsafe { &*writer };
        if let Some(bytes) = extract_appended_bytes(w.buf, w.cap, before, w.pos) {
            let text = String::from_utf8_lossy(bytes);
            tracing::error!(
                bytes = bytes.len(),
                "title crash report (CrashReport_WriteSections 0x2228290):\n{text}"
            );
        }
    }

    pub(super) fn install(blake3_hex: &str, base: usize) {
        let on = !std::env::var("VIVIVI_CRASH_REPORT_LOG")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"));
        if !on || !blake3_hex.eq_ignore_ascii_case(RETAIL_BUILD) {
            return;
        }
        let target = base + RVA_WRITE_SECTIONS;
        match unsafe {
            vivivi_loader::detour(target, &PROLOGUE, &[], detour as *const () as usize, &ORIG)
        } {
            Ok(()) => {
                tracing::info!(
                    "hook: title crash report mirror active at title+{RVA_WRITE_SECTIONS:#x} (VIVIVI_CRASH_REPORT_LOG)"
                );
            }
            Err(e) => {
                tracing::warn!(
                    "hook: crash_report_log at title+{RVA_WRITE_SECTIONS:#x} not placed: {e}"
                );
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn extract_appended_bytes_handles_valid_and_invalid_bounds() {
            let data = b"HEADER\nMISC INFO: ok\nSCRIPT: none\n";
            assert_eq!(
                extract_appended_bytes(data.as_ptr(), data.len(), 7, data.len()),
                Some(&b"MISC INFO: ok\nSCRIPT: none\n"[..])
            );
            assert!(extract_appended_bytes(std::ptr::null(), 64, 0, 10).is_none());
            assert!(extract_appended_bytes(data.as_ptr(), data.len(), 10, 10).is_none());
            assert!(extract_appended_bytes(data.as_ptr(), data.len(), 12, 8).is_none());
            assert!(extract_appended_bytes(data.as_ptr(), data.len(), 0, data.len() + 1).is_none());
        }
    }
}
