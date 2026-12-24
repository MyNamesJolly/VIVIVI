//! Reads of title memory in place, without a call into the system (x86_64
//! builds), where we know the pages are readable before touching them.
//!
//! A refresh reads title memory through the kernel
//! (`crate::host::copy_mapped`, `ReadProcessMemory` of our own process) so
//! that a page that is not there (the runtime remapping it, a streamed
//! texture's missing mips) makes the read fail instead of faulting. That is
//! a system call per range: 19,592 a frame in the refresh phase of one run,
//! 75.9 ms with their bytes, and under Wine each one also takes the lock
//! over the process's memory map.
//!
//! Here the bytes are copied by one `rep movsb`, only where the source is
//! known readable from our own notes, decided before the copy
//! (`crate::watch::read_only_why`): every 64 KiB block of the range is
//! view memory we made read-only ourselves and the runtime has not remapped
//! since, and the copy runs while the runtime cannot remap it
//! (`crate::watch::title_memory_reading_now`). Only into memory of ours
//! (`crate::host::read_to`). Anything else (write-watched heaps, whose
//! protection is the title's; blocks open for writing; memory that is no
//! title memory, such as the thread stack beside title memory that one run
//! read through its guard page) goes through the kernel, as before.
//!
//! Two kinds of memory are read in place with the guards not asked:
//! - a range that lies whole in one of the title's heaps committed at their
//!   reservation, the write-combined heap and the coherent heaps
//!   (`crate::regions::in_committed_heap`), with nothing asked at all: the
//!   title makes each with one call that reserves and commits it readable
//!   and writable, the runtime answers the call with plain committed memory
//!   and maps no view into it (`vivivi_hle`, `XMemVirtualAlloc`), the
//!   title has no call that changes a protection, and it frees them only as
//!   it ends. Buffer objects' and taken buffers' bytes are read from them
//!   at every close of a lock;
//! - a range that views the runtime mapped show whole
//!   (`crate::titleviews::shown`), asked while the mapping holds still, for
//!   every reader ([`read`] says why such a view is readable).
//!
//! A vectored handler stays as a backstop: an access violation or in-page
//! error at the routine's one copy instruction sends the thread to the
//! failure return, and the kernel then reads the range. The reads above
//! expect none; one reader relies on it ([`copy_known`] of memory that
//! may be gone). Guard pages and stack overflows are not taken.

#[cfg(target_arch = "x86_64")]
std::arch::global_asm!(
    ".section .text,\"xr\"",
    ".p2align 4",
    ".globl vivivi_read_in_place",
    ".def vivivi_read_in_place; .scl 2; .type 32; .endef",
    ".seh_proc vivivi_read_in_place",
    "vivivi_read_in_place:",
    "push rdi",
    ".seh_pushreg rdi",
    "push rsi",
    ".seh_pushreg rsi",
    ".seh_endprologue",
    "mov rdi, rcx",
    "mov rsi, rdx",
    "mov rcx, r8",
    ".globl vivivi_read_in_place_at",
    "vivivi_read_in_place_at:",
    "rep movsb",
    "xor eax, eax",
    "pop rsi",
    "pop rdi",
    "ret",
    ".globl vivivi_read_in_place_fault",
    "vivivi_read_in_place_fault:",
    "mov eax, 1",
    "pop rsi",
    "pop rdi",
    "ret",
    ".seh_endproc",
    ".p2align 4",
    ".globl vivivi_read_in_place_avx2",
    ".def vivivi_read_in_place_avx2; .scl 2; .type 32; .endef",
    ".seh_proc vivivi_read_in_place_avx2",
    "vivivi_read_in_place_avx2:",
    ".seh_endprologue",
    ".globl vivivi_read_in_place_avx2_start",
    "vivivi_read_in_place_avx2_start:",
    // < 32 bytes: overlapping XMM/GPR load-all-then-store-all; never touches upper YMM (no vzeroupper).
    "cmp r8, 32",
    "jae 1f",
    "cmp r8, 16",
    "jb 2f",
    "vmovdqu xmm0, xmmword ptr [rdx]",
    "vmovdqu xmm1, xmmword ptr [rdx + r8 - 16]",
    "vmovdqu xmmword ptr [rcx], xmm0",
    "vmovdqu xmmword ptr [rcx + r8 - 16], xmm1",
    "xor eax, eax",
    "ret",
    "2:",
    "cmp r8, 8",
    "jb 3f",
    "mov rax, qword ptr [rdx]",
    "mov r9, qword ptr [rdx + r8 - 8]",
    "mov qword ptr [rcx], rax",
    "mov qword ptr [rcx + r8 - 8], r9",
    "xor eax, eax",
    "ret",
    "3:",
    "cmp r8, 4",
    "jb 4f",
    "mov eax, dword ptr [rdx]",
    "mov r9d, dword ptr [rdx + r8 - 4]",
    "mov dword ptr [rcx], eax",
    "mov dword ptr [rcx + r8 - 4], r9d",
    "xor eax, eax",
    "ret",
    "4:",
    "cmp r8, 2",
    "jb 5f",
    "movzx eax, word ptr [rdx]",
    "movzx r9d, word ptr [rdx + r8 - 2]",
    "mov word ptr [rcx], ax",
    "mov word ptr [rcx + r8 - 2], r9w",
    "xor eax, eax",
    "ret",
    "5:",
    "test r8, r8",
    "jz 6f",
    "movzx eax, byte ptr [rdx]",
    "mov byte ptr [rcx], al",
    "6:",
    "xor eax, eax",
    "ret",
    // 32..=64 bytes: branchless 2x overlapping YMM load-all-then-store-all.
    "1:",
    "cmp r8, 64",
    "ja 7f",
    "vmovdqu ymm0, ymmword ptr [rdx]",
    "vmovdqu ymm1, ymmword ptr [rdx + r8 - 32]",
    "vmovdqu ymmword ptr [rcx], ymm0",
    "vmovdqu ymmword ptr [rcx + r8 - 32], ymm1",
    "vzeroupper",
    "xor eax, eax",
    "ret",
    // 65..=128 bytes: branchless 4x overlapping YMM load-all-then-store-all.
    "7:",
    "cmp r8, 128",
    "ja 8f",
    "vmovdqu ymm0, ymmword ptr [rdx]",
    "vmovdqu ymm1, ymmword ptr [rdx + 32]",
    "vmovdqu ymm2, ymmword ptr [rdx + r8 - 64]",
    "vmovdqu ymm3, ymmword ptr [rdx + r8 - 32]",
    "vmovdqu ymmword ptr [rcx], ymm0",
    "vmovdqu ymmword ptr [rcx + 32], ymm1",
    "vmovdqu ymmword ptr [rcx + r8 - 64], ymm2",
    "vmovdqu ymmword ptr [rcx + r8 - 32], ymm3",
    "vzeroupper",
    "xor eax, eax",
    "ret",
    // 129..=255 bytes: branchless 2x 128B overlapping load-all-then-store-all.
    "8:",
    "cmp r8, 256",
    "jae 15f",
    "vmovdqu ymm0, ymmword ptr [rdx]",
    "vmovdqu ymm1, ymmword ptr [rdx + 32]",
    "vmovdqu ymm2, ymmword ptr [rdx + 64]",
    "vmovdqu ymm3, ymmword ptr [rdx + 96]",
    "vmovdqu ymmword ptr [rcx], ymm0",
    "vmovdqu ymmword ptr [rcx + 32], ymm1",
    "vmovdqu ymmword ptr [rcx + 64], ymm2",
    "vmovdqu ymmword ptr [rcx + 96], ymm3",
    "vmovdqu ymm0, ymmword ptr [rdx + r8 - 128]",
    "vmovdqu ymm1, ymmword ptr [rdx + r8 - 96]",
    "vmovdqu ymm2, ymmword ptr [rdx + r8 - 64]",
    "vmovdqu ymm3, ymmword ptr [rdx + r8 - 32]",
    "vmovdqu ymmword ptr [rcx + r8 - 128], ymm0",
    "vmovdqu ymmword ptr [rcx + r8 - 96], ymm1",
    "vmovdqu ymmword ptr [rcx + r8 - 64], ymm2",
    "vmovdqu ymmword ptr [rcx + r8 - 32], ymm3",
    "vzeroupper",
    "xor eax, eax",
    "ret",
    // >= 256 bytes: align dst (rcx) to 64 bytes (Zen 3 WC buffer line), skipping
    // the overlapping head store when rcx is already 64B-aligned, then 256B-unrolled
    // aligned stores (no prefetcht0), remaining 128B/32B aligned chunks, and a single
    // overlapping 32B tail.
    "15:",
    "mov eax, ecx",
    "and eax, 63",
    "jz 9f",
    "mov r11d, 64",
    "sub r11d, eax",
    "vmovdqu ymm0, ymmword ptr [rdx]",
    "vmovdqu ymm1, ymmword ptr [rdx + 32]",
    "vmovdqu ymmword ptr [rcx], ymm0",
    "vmovdqu ymmword ptr [rcx + 32], ymm1",
    "add rcx, r11",
    "add rdx, r11",
    "sub r8, r11",
    "cmp r8, 256",
    "jb 10f",
    "9:",
    "vmovdqu ymm0, ymmword ptr [rdx]",
    "vmovdqu ymm1, ymmword ptr [rdx + 32]",
    "vmovdqu ymm2, ymmword ptr [rdx + 64]",
    "vmovdqu ymm3, ymmword ptr [rdx + 96]",
    "vmovdqa ymmword ptr [rcx], ymm0",
    "vmovdqa ymmword ptr [rcx + 32], ymm1",
    "vmovdqa ymmword ptr [rcx + 64], ymm2",
    "vmovdqa ymmword ptr [rcx + 96], ymm3",
    "vmovdqu ymm0, ymmword ptr [rdx + 128]",
    "vmovdqu ymm1, ymmword ptr [rdx + 160]",
    "vmovdqu ymm2, ymmword ptr [rdx + 192]",
    "vmovdqu ymm3, ymmword ptr [rdx + 224]",
    "vmovdqa ymmword ptr [rcx + 128], ymm0",
    "vmovdqa ymmword ptr [rcx + 160], ymm1",
    "vmovdqa ymmword ptr [rcx + 192], ymm2",
    "vmovdqa ymmword ptr [rcx + 224], ymm3",
    "add rdx, 256",
    "add rcx, 256",
    "sub r8, 256",
    "cmp r8, 256",
    "jae 9b",
    "10:",
    "cmp r8, 128",
    "jb 11f",
    "vmovdqu ymm0, ymmword ptr [rdx]",
    "vmovdqu ymm1, ymmword ptr [rdx + 32]",
    "vmovdqu ymm2, ymmword ptr [rdx + 64]",
    "vmovdqu ymm3, ymmword ptr [rdx + 96]",
    "vmovdqa ymmword ptr [rcx], ymm0",
    "vmovdqa ymmword ptr [rcx + 32], ymm1",
    "vmovdqa ymmword ptr [rcx + 64], ymm2",
    "vmovdqa ymmword ptr [rcx + 96], ymm3",
    "add rdx, 128",
    "add rcx, 128",
    "sub r8, 128",
    "11:",
    "cmp r8, 32",
    "jb 12f",
    "vmovdqu ymm0, ymmword ptr [rdx]",
    "vmovdqa ymmword ptr [rcx], ymm0",
    "add rdx, 32",
    "add rcx, 32",
    "sub r8, 32",
    "jmp 11b",
    "12:",
    "test r8, r8",
    "jz 13f",
    "vmovdqu ymm0, ymmword ptr [rdx + r8 - 32]",
    "vmovdqu ymmword ptr [rcx + r8 - 32], ymm0",
    "13:",
    ".globl vivivi_read_in_place_avx2_end",
    "vivivi_read_in_place_avx2_end:",
    "vzeroupper",
    "xor eax, eax",
    "ret",
    ".globl vivivi_read_in_place_avx2_fault",
    "vivivi_read_in_place_avx2_fault:",
    "vzeroupper",
    "mov eax, 1",
    "ret",
    ".seh_endproc",
    ".p2align 4",
    ".globl vivivi_find_diff_avx2",
    ".def vivivi_find_diff_avx2; .scl 2; .type 32; .endef",
    ".seh_proc vivivi_find_diff_avx2",
    "vivivi_find_diff_avx2:",
    ".seh_endprologue",
    ".globl vivivi_find_diff_avx2_start",
    "vivivi_find_diff_avx2_start:",
    "xor r9d, r9d",
    "cmp r8, 128",
    "jb 2f",
    "1:",
    "vmovdqu ymm0, ymmword ptr [rcx + r9]",
    "vpcmpeqb ymm0, ymm0, ymmword ptr [rdx + r9]",
    "vmovdqu ymm1, ymmword ptr [rcx + r9 + 32]",
    "vpcmpeqb ymm1, ymm1, ymmword ptr [rdx + r9 + 32]",
    "vmovdqu ymm2, ymmword ptr [rcx + r9 + 64]",
    "vpcmpeqb ymm2, ymm2, ymmword ptr [rdx + r9 + 64]",
    "vmovdqu ymm3, ymmword ptr [rcx + r9 + 96]",
    "vpcmpeqb ymm3, ymm3, ymmword ptr [rdx + r9 + 96]",
    "vpand ymm0, ymm0, ymm1",
    "vpand ymm2, ymm2, ymm3",
    "vpand ymm0, ymm0, ymm2",
    "vpmovmskb eax, ymm0",
    "cmp eax, -1",
    "jne 2f",
    "add r9, 128",
    "sub r8, 128",
    "cmp r8, 128",
    "jae 1b",
    "2:",
    "cmp r8, 32",
    "jb 3f",
    "vmovdqu ymm0, ymmword ptr [rcx + r9]",
    "vpcmpeqb ymm0, ymm0, ymmword ptr [rdx + r9]",
    "vpmovmskb eax, ymm0",
    "not eax",
    "test eax, eax",
    "jnz 4f",
    "add r9, 32",
    "sub r8, 32",
    "jmp 2b",
    "4:",
    "bsf eax, eax",
    "add rax, r9",
    "vzeroupper",
    "ret",
    "3:",
    "test r8, r8",
    "jz 5f",
    "movzx eax, byte ptr [rcx + r9]",
    "cmp al, byte ptr [rdx + r9]",
    "jne 5f",
    "inc r9",
    "dec r8",
    "jmp 3b",
    "5:",
    ".globl vivivi_find_diff_avx2_end",
    "vivivi_find_diff_avx2_end:",
    "mov rax, r9",
    "vzeroupper",
    "ret",
    ".globl vivivi_find_diff_avx2_fault",
    "vivivi_find_diff_avx2_fault:",
    "vzeroupper",
    "mov rax, -1",
    "ret",
    ".seh_endproc",
);

#[cfg(target_arch = "x86_64")]
unsafe extern "C" {
    /// Copies `len` bytes from `src` to `dst`; 0 if done, 1 if a page
    /// faulted (part of `dst` may be written).
    fn vivivi_read_in_place(dst: *mut u8, src: *const u8, len: usize) -> u32;
    fn vivivi_read_in_place_avx2(dst: *mut u8, src: *const u8, len: usize) -> u32;
    /// Compares `a[..len]` against `b[..len]`, returning the first differing
    /// byte offset (`0..len`), `len` if equal, or `usize::MAX` if a page faulted.
    fn vivivi_find_diff_avx2(a: *const u8, b: *const u8, len: usize) -> usize;
    /// The copy instructions, and where a fault in them goes on.
    static vivivi_read_in_place_at: u8;
    static vivivi_read_in_place_fault: u8;
    static vivivi_read_in_place_avx2_start: u8;
    static vivivi_read_in_place_avx2_end: u8;
    static vivivi_read_in_place_avx2_fault: u8;
    static vivivi_find_diff_avx2_start: u8;
    static vivivi_find_diff_avx2_end: u8;
    static vivivi_find_diff_avx2_fault: u8;
}

/// Fault-safe in-place copy using 32-byte AVX2 `vmovdqu` bursts when supported
/// (3-5x faster than microcoded `rep movsb` to Write-Combined PCIe ReBAR VRAM
/// on Zen 3), falling back to `rep movsb` otherwise.
#[cfg(target_arch = "x86_64")]
#[inline]
unsafe fn read_in_place_fast(dst: *mut u8, src: *const u8, len: usize) -> u32 {
    #[cfg(target_feature = "avx2")]
    {
        // SAFETY: AVX2 enabled at compile time; VEH covers `[avx2_start, avx2_end)`.
        unsafe { vivivi_read_in_place_avx2(dst, src, len) }
    }
    #[cfg(not(target_feature = "avx2"))]
    {
        static HAS_AVX2: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
        let state = match HAS_AVX2.load(std::sync::atomic::Ordering::Relaxed) {
            0 => {
                let s = if std::arch::is_x86_feature_detected!("avx2") { 2 } else { 1 };
                HAS_AVX2.store(s, std::sync::atomic::Ordering::Relaxed);
                s
            }
            s => s,
        };
        if state == 2 {
            // SAFETY: AVX2 detected at runtime; VEH covers `[avx2_start, avx2_end)`.
            unsafe { vivivi_read_in_place_avx2(dst, src, len) }
        } else {
            // SAFETY: fallback `rep movsb`; VEH covers `vivivi_read_in_place_at`.
            unsafe { vivivi_read_in_place(dst, src, len) }
        }
    }
}

#[cfg(target_arch = "x86_64")]
pub(crate) fn install() {
    use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, EXCEPTION_IN_PAGE_ERROR, NTSTATUS};
    use windows_sys::Win32::System::Diagnostics::Debug::{
        AddVectoredExceptionHandler, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS,
    };
    unsafe extern "system" fn on_fault(info: *mut EXCEPTION_POINTERS) -> i32 {
        // SAFETY: the system passes the exception being dispatched and the
        // faulting thread's context.
        unsafe {
            let r = &*(*info).ExceptionRecord;
            let code = r.ExceptionCode;
            if code != EXCEPTION_ACCESS_VIOLATION as NTSTATUS && code != EXCEPTION_IN_PAGE_ERROR as NTSTATUS {
                return EXCEPTION_CONTINUE_SEARCH;
            }
            let context = &mut *(*info).ContextRecord;
            let rip = context.Rip as usize;
            let avx_start = std::ptr::addr_of!(vivivi_read_in_place_avx2_start) as usize;
            let avx_end = std::ptr::addr_of!(vivivi_read_in_place_avx2_end) as usize;
            if rip >= avx_start && rip < avx_end {
                context.Rip = std::ptr::addr_of!(vivivi_read_in_place_avx2_fault) as u64;
                return EXCEPTION_CONTINUE_EXECUTION;
            }
            let diff_start = std::ptr::addr_of!(vivivi_find_diff_avx2_start) as usize;
            let diff_end = std::ptr::addr_of!(vivivi_find_diff_avx2_end) as usize;
            if rip >= diff_start && rip < diff_end {
                context.Rip = std::ptr::addr_of!(vivivi_find_diff_avx2_fault) as u64;
                return EXCEPTION_CONTINUE_EXECUTION;
            }
            if rip == std::ptr::addr_of!(vivivi_read_in_place_at) as usize {
                // Not expected (the source is known readable, the destination
                // is ours): the kernel reads the range, as it would have.
                context.Rip = std::ptr::addr_of!(vivivi_read_in_place_fault) as u64;
                return EXCEPTION_CONTINUE_EXECUTION;
            }
            EXCEPTION_CONTINUE_SEARCH
        }
    }
    static ONCE: std::sync::Once = std::sync::Once::new();
    // SAFETY: the handler reads the exception and moves only a thread that
    // faulted on our copy instruction to that routine's failure return.
    ONCE.call_once(|| unsafe {
        AddVectoredExceptionHandler(1, Some(on_fault));
    });
}

#[cfg(not(target_arch = "x86_64"))]
pub(crate) fn install() {}

/// Since the last frame-rate line, reads of title memory that went through
/// the kernel, by why, as (reads, bytes): 0 into title memory (a title
/// buffer copy), 1 unused, 2 the runtime was changing the
/// range's mapping, 3 the guards' lock was held, 4 view memory the guards
/// know but do not hold read-only now, 5 memory the guards do not keep.
pub(crate) static NOT_IN_PLACE: [[std::sync::atomic::AtomicU64; 2]; 6] =
    [const { [const { std::sync::atomic::AtomicU64::new(0) }; 2] }; 6];

/// Reads of the streaming allocator's arena in place that faulted (a page given back): the
/// kernel was asked after. Expected next to none; said with the reads' line.
pub(crate) static ARENA_FAULTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Counts a read the kernel does, `why` as in [`NOT_IN_PLACE`].
pub(crate) fn not_in_place(why: usize, len: usize) {
    NOT_IN_PLACE[why][0].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    NOT_IN_PLACE[why][1].fetch_add(len as u64, std::sync::atomic::Ordering::Relaxed);
}

/// How a copy or fill step's first read of title memory went
/// ([`step`]); the index of a row of [`STEPS`].
pub(crate) mod how {
    /// In place: views the runtime mapped show every byte ([`super::read`]).
    pub(crate) const VIEWS: u8 = 0;
    /// In place by the guards' rule (blocks read-only by our hand).
    pub(crate) const GUARDS: u8 = 1;
    /// Done on the card (`host::copy_late`, `host::fill_late`): no
    /// read on the CPU.
    #[cfg(feature = "diagnostics")]
    pub(crate) const CARD: u8 = 2;
    /// Through the kernel: the destination is title memory (a title buffer
    /// copy on the CPU), which is only written through it.
    pub(crate) const TITLE_DST: u8 = 3;
    /// Through the kernel: views do not show every byte and the guards'
    /// rule says no.
    pub(crate) const NOT_SHOWN: u8 = 4;
    /// Through the kernel: the runtime was changing the range's mapping.
    pub(crate) const CHANGING: u8 = 5;
    /// Through the kernel: the copy in place faulted (expected never).
    pub(crate) const FAULTED: u8 = 6;
    /// In place: the source lies whole in a heap of the title's committed
    /// at its reservation, for the run ([`super::read`]).
    pub(crate) const HEAPS: u8 = 7;
    /// No read of title memory (nothing to copy, or a diagnostics copy
    /// mode).
    #[cfg_attr(not(feature = "diagnostics"), allow(dead_code))]
    pub(crate) const NONE: u8 = 8;
    #[cfg(feature = "diagnostics")]
    pub(crate) const N: usize = 9;
}

/// Outside a step.
#[cfg(feature = "diagnostics")]
const NOT_STEP: u8 = u8::MAX;

#[cfg(feature = "diagnostics")]
thread_local! {
    /// In a copy or fill step: [`how::NONE`] until its first read says how
    /// it went; [`NOT_STEP`] outside one.
    static STEP: std::cell::Cell<u8> = const { std::cell::Cell::new(NOT_STEP) };
}

/// While it lives, reads of title memory on this thread are a copy or
/// fill step's ([`step`]).
pub(crate) struct Step(());

impl Step {
    /// How the step's first read went ([`how`]).
    #[cfg(feature = "diagnostics")]
    pub(crate) fn how(&self) -> u8 {
        STEP.with(|s| s.get())
    }
}

#[cfg(feature = "diagnostics")]
impl Drop for Step {
    fn drop(&mut self) {
        STEP.with(|s| s.set(NOT_STEP));
    }
}

/// Reads of title memory on this thread are a copy or fill step's until
/// what it returns is dropped.
#[inline]
pub(crate) fn step() -> Step {
    #[cfg(feature = "diagnostics")]
    STEP.with(|s| s.set(how::NONE));
    Step(())
}

/// Notes how a read went, if it is a step's first.
#[inline]
pub(crate) fn step_read(how: u8) {
    #[cfg(feature = "diagnostics")]
    STEP.with(|s| {
        if s.get() == how::NONE {
            s.set(how);
        }
    });
    #[cfg(not(feature = "diagnostics"))]
    let _ = how;
}

/// Diagnostics: copy and fill steps since the last line, by producer
/// (`crate::host::StepFrom`) and [`how`] their first read went, as
/// (steps, bytes).
#[cfg(feature = "diagnostics")]
static STEPS: [[[std::sync::atomic::AtomicU64; 2]; how::N]; crate::host::StepFrom::N] =
    [const { [const { [const { std::sync::atomic::AtomicU64::new(0) }; 2] }; how::N] }; crate::host::StepFrom::N];

/// Diagnostics: counts a step of `from` of `len` bytes that went `how`.
#[cfg(feature = "diagnostics")]
pub(crate) fn count_step(from: crate::host::StepFrom, how: u8, len: usize) {
    use std::sync::atomic::Ordering::Relaxed;
    let row = &STEPS[from as usize][usize::from(how).min(how::N - 1)];
    row[0].fetch_add(1, Relaxed);
    row[1].fetch_add(len as u64, Relaxed);
}

/// Diagnostics: the steps' lines, one per producer that made steps, per
/// frame.
#[cfg(feature = "diagnostics")]
pub(crate) fn steps_line(frames: f64) {
    use std::sync::atomic::Ordering::Relaxed;
    for from in crate::host::StepFrom::ALL {
        let r: Vec<[f64; 2]> = STEPS[from as usize]
            .iter()
            .map(|r| [r[0].swap(0, Relaxed) as f64 / frames, r[1].swap(0, Relaxed) as f64 / 1e6 / frames])
            .collect();
        let (steps, mb) = r.iter().fold((0.0, 0.0), |(n, b), r| (n + r[0], b + r[1]));
        if steps == 0.0 {
            continue;
        }
        let kernel: f64 = [how::TITLE_DST, how::NOT_SHOWN, how::CHANGING, how::FAULTED]
            .iter()
            .map(|&h| r[usize::from(h)][0])
            .sum();
        let f = |h: u8| {
            let r = r[usize::from(h)];
            format!("{:.0} ({:.2} MB)", r[0], r[1])
        };
        tracing::debug!(
            "  copy and fill steps per frame, {}: {steps:.0} steps, {mb:.2} MB; in place by the runtime's views {}, \
             by the guards' rule {}, in a heap committed at its reservation {}; on the card {}; through the kernel {kernel:.0}: the destination title memory {}, \
             views not showing every byte {}, the runtime changing the mapping {}, the copy in place faulted {}; \
             no read {}",
            from.name(),
            f(how::VIEWS),
            f(how::GUARDS),
            f(how::HEAPS),
            f(how::CARD),
            f(how::TITLE_DST),
            f(how::NOT_SHOWN),
            f(how::CHANGING),
            f(how::FAULTED),
            f(how::NONE),
        );
    }
}

/// Copies `len` bytes of title memory at `src` to `dst` with the routine's
/// one instruction and nothing asked first: for a source the caller knows
/// committed (the fed heap's memory, `crate::heapfeed`, shown whole by the
/// runtime's views when its card buffer was made, and reserved for the
/// run), or for one that may be gone, where a failed read is the answer
/// (a piece's system copy in the streaming allocator's arena, read by the
/// rectangle expansion at submission: `crate::draw`). False if a page
/// faulted (the vectored handler's backstop; part of `dst` may be
/// written): the caller then reads through the kernel or gives up. `dst`
/// is mapped writable memory of ours of `len` bytes.
/// Like [`copy_known`], but skips the `Once::call_once` check for hot paths
/// where the caller guarantees [`install`] has already been called.
///
/// # Safety
/// - [`install`] must have already returned on some thread.
/// - `dst` must be mapped writable memory of at least `len` bytes.
#[inline]
pub(crate) unsafe fn copy_known_installed(dst: *mut u8, src: *const u8, len: usize) -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        // SAFETY: caller guarantees `install()` was called and `dst` is writable for `len` bytes.
        unsafe { read_in_place_fast(dst, src, len) == 0 }
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let _ = (dst, src, len);
        false
    }
}

pub(crate) fn copy_known(src: *const u8, dst: *mut u8, len: usize) -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        install();
        // SAFETY: `install()` just ran; `dst` is the caller's mapped writable memory of `len` bytes.
        unsafe { copy_known_installed(dst, src, len) }
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let _ = (src, dst, len);
        false
    }
}

/// Fault-safe AVX2 byte comparison between `a[..len]` (title memory) and
/// `b[..len]` (caller-owned buffer). Returns `Some(offset)` of the first
/// differing byte (`len` if all bytes match), or `None` if a page faulted
/// or AVX2 is unavailable.
#[inline]
pub(crate) fn find_diff_known(a: *const u8, b: *const u8, len: usize) -> Option<usize> {
    if len == 0 {
        return Some(0);
    }
    #[cfg(target_arch = "x86_64")]
    {
        install();
        static HAS_AVX2: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
        let ok = match HAS_AVX2.load(std::sync::atomic::Ordering::Relaxed) {
            0 => {
                let s = if std::arch::is_x86_feature_detected!("avx2") { 2 } else { 1 };
                HAS_AVX2.store(s, std::sync::atomic::Ordering::Relaxed);
                s == 2
            }
            s => s == 2,
        };
        if !ok {
            return None;
        }
        // SAFETY: `install()` ran and VEH covers `[vivivi_find_diff_avx2_start, vivivi_find_diff_avx2_end)`.
        let r = unsafe { vivivi_find_diff_avx2(a, b, len) };
        if r == usize::MAX { None } else { Some(r) }
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let _ = (a, b, len);
        None
    }
}

/// Copies `len` bytes of title memory at `src` to `dst` in place; false if
/// it did not (the source is not known readable, the runtime is changing
/// the range's mapping, or reads in place are off): the caller then reads
/// through the kernel. `dst` is mapped writable memory of ours of `len`
/// bytes.
///
/// A source that views the runtime mapped show whole is read in place,
/// whoever reads it. The guards' rule
/// ([`crate::watch::read_only_why`]) knows readable only what they made
/// read-only themselves; memory nothing guards would go to the kernel. A
/// view the runtime mapped and told of (`crate::titleviews::title_memory_view`) is
/// committed (`xmem` commits a reserved section's pages before it tells;
/// under Wine the section is committed whole) and read-write, or read-only
/// by the guards' hand; it stays so until the runtime changes the mapping,
/// which it does only under [`crate::watch::title_memory_remapping`] and
/// after taking the view out of the table
/// ([`crate::watch::title_memory_remapped`]). The read holds
/// [`crate::watch::title_memory_reading_now`] across the question and the
/// copy, so a view found there stays mapped until the bytes are read.
///
/// What it assumes, as the guards do: the title changes view memory's
/// mapping and protection only through the runtime. If not, the copy
/// faults, the vectored handler sends it to the failure return, and the
/// kernel reads the range (counted as "the copy faulted").
pub(crate) fn read(src: *const u8, dst: *mut u8, len: usize) -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        install();
        // A heap the title committed at its reservation: no view of the
        // runtime's, so nothing there is remapped or guarded and neither is
        // asked.
        if crate::regions::in_committed_heap(src as usize, len) {
            // SAFETY: `dst` is the caller's mapped writable memory of `len`
            // bytes; the source is committed readable memory of the
            // title's for the run (a fault goes to the failure return).
            let done = crate::vmcalls::timed(
                || unsafe { read_in_place_fast(dst, src, len) } == 0,
                |_| crate::vmcalls::Vm::ReadInPlace,
            );
            step_read(if done { how::HEAPS } else { how::FAULTED });
            return done;
        }
        // The streaming allocator's arena (`crate::pager`): ordinary memory of the title's
        // that the layer's own allocator commits where it hands a block out and decommits
        // where one comes back, no view of the runtime's and none of the guards' blocks. Read
        // with the copy that fails instead of faulting ([`copy_known`], as the rectangle
        // expansion reads a piece's system copy): a page given back meanwhile sends it to
        // the failure return and the kernel is asked, which answers as it did before. Some
        // 1,500 reads a frame went through the kernel for this (the ray-tracing geometry's
        // packed indices and headers in pieces' system copies, 1.7% of the recording
        // workers' time in a sampled drive, 11 December).
        if crate::pager::in_arena(src as usize, len) {
            // SAFETY: `dst` is the caller's mapped writable memory of `len` bytes; a
            // fault reading the source goes to the failure return.
            let done = crate::vmcalls::timed(
                || unsafe { read_in_place_fast(dst, src, len) } == 0,
                |_| crate::vmcalls::Vm::ReadInPlace,
            );
            if !done {
                ARENA_FAULTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            step_read(if done { how::HEAPS } else { how::FAULTED });
            return done;
        }
        // While the runtime cannot change what the range shows; if it is
        // changing it now, the kernel reads it (and waits for it there).
        let Some(_held) = crate::watch::title_memory_reading_now(src as usize, len) else {
            not_in_place(2, len);
            step_read(how::CHANGING);
            return false;
        };
        // A source that views the runtime mapped show whole, asked while
        // the mapping holds still: a step's or any other reader's.
        let shown = crate::titleviews::shown(src as usize, len);
        let taken = if shown {
            how::VIEWS
        } else {
            // Known readable, asked while the mapping holds still.
            let why = crate::watch::read_only_why(src as usize, len);
            if why != 0 {
                not_in_place(2 + usize::from(why), len);
                step_read(how::NOT_SHOWN);
                return false;
            }
            how::GUARDS
        };
        // SAFETY: `dst` is the caller's mapped writable memory of `len`
        // bytes; the source's pages are committed and read-only by our
        // hand, or shown by views the runtime mapped committed, and stay
        // committed while `_held` is held.
        let done = crate::vmcalls::timed(
            || unsafe { read_in_place_fast(dst, src, len) } == 0,
            |_| crate::vmcalls::Vm::ReadInPlace,
        );
        step_read(if done { taken } else { how::FAULTED });
        done
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let _ = (src, dst, len);
        false
    }
}

#[cfg(all(test, target_arch = "x86_64"))]
mod tests {
    use super::*;

    #[test]
    fn avx2_read_in_place_matches_all_lengths_and_catches_fault() {
        install();
        for len in [0usize, 1, 3, 7, 8, 9, 15, 31, 32, 33, 63, 64, 127, 128, 129, 255, 256, 1025, 4096] {
            let src: Vec<u8> = (0..len).map(|i| (i.wrapping_mul(37).wrapping_add(11)) as u8).collect();
            let mut dst = vec![0xAAu8; len + 16];
            let rc = unsafe { read_in_place_fast(dst.as_mut_ptr().add(3), src.as_ptr(), len) };
            assert_eq!(rc, 0, "copy failed for len={len}");
            assert_eq!(&dst[3..3 + len], &src[..], "data mismatch for len={len}");
            assert!(dst[..3].iter().all(|&b| b == 0xAA));
            assert!(dst[3 + len..].iter().all(|&b| b == 0xAA));
        }
        // Fault recovery check: reading null page returns 1 instead of crashing.
        let mut dst = [0u8; 256];
        let rc = unsafe { read_in_place_fast(dst.as_mut_ptr(), std::ptr::null(), 256) };
        assert_eq!(rc, 1);
    }

    #[test]
    fn copy_known_installed_matches_lengths_and_alignments() {
        install();
        #[repr(align(32))]
        struct AlignedBuf([u8; 16384 + 128]);
        let mut src_buf = AlignedBuf([0u8; 16384 + 128]);
        for (i, b) in src_buf.0.iter_mut().enumerate() {
            *b = (i.wrapping_mul(53).wrapping_add(17)) as u8;
        }
        let mut dst_buf = AlignedBuf([0xCCu8; 16384 + 128]);
        let offsets = [0usize, 1, 7, 15, 16, 17, 31];
        // Exhaustive length sweep 0..=512 across paired mod-32 alignments + large sizes.
        for len in (0..=512usize).chain([1024, 4096, 16384]) {
            for &src_off in &offsets {
                let dst_off = if len <= 128 { offsets[(src_off + len) % offsets.len()] } else { (src_off * 3 + len) % 32 };
                let dst_start = 32 + dst_off;
                dst_buf.0[..dst_start + len + 32].fill(0xCC);
                let src = &src_buf.0[src_off..src_off + len];
                let ok = unsafe { copy_known_installed(dst_buf.0.as_mut_ptr().add(dst_start), src.as_ptr(), len) };
                assert!(ok, "copy_known_installed failed for len={len}, src_off={src_off}, dst_off={dst_off}");
                assert_eq!(
                    &dst_buf.0[dst_start..dst_start + len],
                    src,
                    "data mismatch for len={len}, src_off={src_off}, dst_off={dst_off}"
                );
                assert!(dst_buf.0[..dst_start].iter().all(|&b| b == 0xCC), "underflow for len={len}");
                assert!(dst_buf.0[dst_start + len..dst_start + len + 32].iter().all(|&b| b == 0xCC), "overflow for len={len}");
            }
        }
        // Full cross-product of mod-32 src/dst offsets at path-transition boundaries.
        for len in [0usize, 1, 2, 3, 4, 7, 8, 15, 16, 17, 31, 32, 33, 63, 64, 65, 96, 127, 128, 129, 255, 256, 257, 384, 511, 512, 1024, 4096, 16384] {
            for src_off in [0usize, 1, 15, 16, 31] {
                for dst_off in [0usize, 1, 15, 16, 31] {
                    let dst_start = 32 + dst_off;
                    dst_buf.0[..dst_start + len + 32].fill(0xCC);
                    let src = &src_buf.0[src_off..src_off + len];
                    let ok = unsafe { copy_known_installed(dst_buf.0.as_mut_ptr().add(dst_start), src.as_ptr(), len) };
                    assert!(ok, "cross failed for len={len}, src_off={src_off}, dst_off={dst_off}");
                    assert_eq!(&dst_buf.0[dst_start..dst_start + len], src);
                    assert!(dst_buf.0[..dst_start].iter().all(|&b| b == 0xCC));
                    assert!(dst_buf.0[dst_start + len..dst_start + len + 32].iter().all(|&b| b == 0xCC));
                }
            }
        }
        // Overlap safety for <= 128B (both dst < src and dst > src).
        for len in [1usize, 3, 7, 8, 15, 16, 31, 32, 33, 63, 64, 65, 95, 127, 128] {
            for shift in [1usize, 7, 16, len.saturating_sub(1).max(1)] {
                let base_data: Vec<u8> = (0..len + shift + 32).map(|i| (i.wrapping_mul(29).wrapping_add(5)) as u8).collect();
                // dst > src overlap
                let mut buf = base_data.clone();
                let expected = buf[0..len].to_vec();
                let ok = unsafe { copy_known_installed(buf.as_mut_ptr().add(shift), buf.as_ptr(), len) };
                assert!(ok);
                assert_eq!(&buf[shift..shift + len], &expected[..], "overlap dst>src failed for len={len}, shift={shift}");
                // dst < src overlap
                let mut buf = base_data.clone();
                let expected = buf[shift..shift + len].to_vec();
                let ok = unsafe { copy_known_installed(buf.as_mut_ptr(), buf.as_ptr().add(shift), len) };
                assert!(ok);
                assert_eq!(&buf[0..len], &expected[..], "overlap dst<src failed for len={len}, shift={shift}");
            }
        }
        // Fault recovery check across all length tiers (<32, 32..=64, 65..=128, >128).
        let mut dst = [0u8; 512];
        for fault_len in [1usize, 2, 4, 8, 16, 17, 32, 48, 64, 65, 100, 128, 129, 256, 512] {
            assert!(!unsafe { copy_known_installed(dst.as_mut_ptr(), std::ptr::null(), fault_len) }, "expected fault for len={fault_len}");
        }
    }

    #[test]
    fn find_diff_known_matches_all_lengths_and_catches_fault() {
        install();
        for len in [0usize, 1, 7, 15, 31, 32, 33, 63, 64, 127, 128, 129, 255, 256, 513, 4096] {
            let a: Vec<u8> = (0..len).map(|i| (i.wrapping_mul(41).wrapping_add(3)) as u8).collect();
            let mut b = a.clone();
            assert_eq!(find_diff_known(a.as_ptr(), b.as_ptr(), len), Some(len), "equal len={len}");
            if len > 0 {
                let test_pos = [0, 1, 15, 31, 32, 63, 64, 95, 96, 127, 128, len / 2, len - 1];
                for p in test_pos {
                    if p >= len {
                        continue;
                    }
                    b[p] ^= 0x80;
                    assert_eq!(find_diff_known(a.as_ptr(), b.as_ptr(), len), Some(p), "diff len={len} p={p}");
                    b[p] ^= 0x80;
                }
            }
        }
        let b = [0u8; 256];
        for flen in [1usize, 16, 32, 128, 256] {
            assert_eq!(find_diff_known(std::ptr::null(), b.as_ptr(), flen), None, "fault flen={flen}");
        }
    }
}
