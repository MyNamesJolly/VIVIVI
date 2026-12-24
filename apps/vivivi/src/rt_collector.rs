//! Bounded record + entity-pointer cache-line prefetch for Scarlett's serial RT
//! scene collector (`RayTracing_GatherInstances`, `0x0326_25EB..0x0326_28FB`).
//!
//! At RVA `0x0326_2703`, inserts a `call_stub` that:
//! - Prefetches the 24-byte record 4 entries ahead (`+96 B`) when strictly within
//!   the active segment.
//! - Loads the in-bounds entity pointer 2 records ahead (`+48 B`) and prefetches
//!   its 3 hot cache lines (`+0x00` vtable/gen, `+0xc0` validity/flags, `+0x120`
//!   flags/type byte) when non-null.
//!
//! Controlled by `VIVIVI_RT_COLLECTOR_ENTITY_PREFETCH` (default ON; `0`/`off`
//! disables; `record` uses record-only prefetch for direct A/B comparison).
//! All 5 loop guard spans and `.pdata` unwind boundaries are verified before
//! patching; any mismatch fails closed with a warning.

const SELECT_RVA: usize = 0x0326_26dd;
const INDEX_RVA: usize = 0x0326_26fb;
const SITE: usize = 0x0326_2703;
const INDEX_LOAD: [u8; 8] = [
    0x4c, 0x8d, 0x34, 0x52, // lea r14, [rdx + rdx*2]
    0x4a, 0x8b, 0x0c, 0xf7, // mov rcx, [rdi + r14*8]
];
const RECORD_LOOKAHEAD: usize = 4;
const ENTITY_LOOKAHEAD: usize = 2;
const RECORD_BYTES: usize = 24;

const COUNTS: [u8; 16] = [
    0x8b, 0xae, 0xac, 0, 0, 0, // mov ebp, [rsi + 0xac]
    0x44, 0x8b, 0xbe, 0x9c, 0, 0, 0, // mov r15d, [rsi + 0x9c]
    0x41, 0x01, 0xef, // add r15d, ebp
];
const SELECT: [u8; 30] = [
    0x31, 0xc0, 0x41, 0x39, 0xed, 0x89, 0xe9, 0x44, 0x89, 0xea, 0x0f, 0x92, 0xc0, 0x41, 0x0f, 0x42,
    0xca, 0xc1, 0xe0, 0x04, 0x29, 0xca, 0x48, 0x8b, 0xbc, 0x06, 0xa0, 0, 0, 0,
];
const ADVANCE: [u8; 12] = [
    0x41, 0xff, 0xc5, // inc r13d
    0x45, 0x39, 0xfd, // cmp r13d, r15d
    0x0f, 0x85, 0xd6, 0xfd, 0xff, 0xff, // jne 0x32626dd
];
const ORIGINAL: [u8; 11] = [
    0x48, 0x89, 0x8c, 0x24, 0xa0, 0, 0, 0, // mov [rsp + 0xa0], rcx
    0x48, 0x85, 0xc9, // test rcx, rcx
];

#[cfg(target_arch = "x86_64")]
core::arch::global_asm!(
    r"
    .text
    .globl vivivi_rt_collector_entity_prefetch_begin
    .globl vivivi_rt_collector_entity_prefetch_end
vivivi_rt_collector_entity_prefetch_begin:
    mov [rsp + 0xa8], rcx
    mov ecx, r15d
    sub ecx, ebp
    test eax, eax
    cmovne ecx, ebp
    sub ecx, edx
    jbe 2f
    cmp ecx, {rec_lookahead}
    jbe 1f
    prefetcht0 [rdi + r14*8 + {rec_bytes}]
1:
    cmp ecx, {ent_lookahead}
    jbe 2f
    mov rcx, [rdi + r14*8 + {ent_bytes}]
    test rcx, rcx
    jz 2f
    prefetcht0 [rcx]
    prefetcht0 [rcx + 0xc0]
    prefetcht0 [rcx + 0x120]
2:
    mov rcx, [rsp + 0xa8]
    test rcx, rcx
    ret
vivivi_rt_collector_entity_prefetch_end:

    .globl vivivi_rt_collector_rec_prefetch_begin
    .globl vivivi_rt_collector_rec_prefetch_end
vivivi_rt_collector_rec_prefetch_begin:
    mov [rsp + 0xa8], rcx
    mov ecx, r15d
    sub ecx, ebp
    test eax, eax
    cmovne ecx, ebp
    sub ecx, edx
    jbe 3f
    cmp ecx, {rec_lookahead}
    jbe 3f
    prefetcht0 [rdi + r14*8 + {rec_bytes}]
3:
    mov rcx, [rsp + 0xa8]
    test rcx, rcx
    ret
vivivi_rt_collector_rec_prefetch_end:
    ",
    rec_lookahead = const RECORD_LOOKAHEAD,
    rec_bytes = const RECORD_LOOKAHEAD * RECORD_BYTES,
    ent_lookahead = const ENTITY_LOOKAHEAD,
    ent_bytes = const ENTITY_LOOKAHEAD * RECORD_BYTES,
);

#[cfg(target_arch = "x86_64")]
unsafe extern "C" {
    static vivivi_rt_collector_entity_prefetch_begin: u8;
    static vivivi_rt_collector_entity_prefetch_end: u8;
    static vivivi_rt_collector_rec_prefetch_begin: u8;
    static vivivi_rt_collector_rec_prefetch_end: u8;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Off,
    RecordOnly,
    EntityAndRecord,
}

pub(crate) fn mode_from_env() -> Mode {
    match std::env::var("VIVIVI_RT_COLLECTOR_ENTITY_PREFETCH")
        .ok()
        .map(|s| s.trim().to_ascii_lowercase())
        .as_deref()
    {
        Some("0" | "false" | "off" | "no") => Mode::Off,
        Some("record" | "rec") => Mode::RecordOnly,
        _ => Mode::EntityAndRecord,
    }
}

#[cfg(target_arch = "x86_64")]
fn stub(mode: Mode) -> &'static [u8] {
    let (begin, end) = match mode {
        Mode::EntityAndRecord => (
            &raw const vivivi_rt_collector_entity_prefetch_begin,
            &raw const vivivi_rt_collector_entity_prefetch_end,
        ),
        Mode::RecordOnly => (
            &raw const vivivi_rt_collector_rec_prefetch_begin,
            &raw const vivivi_rt_collector_rec_prefetch_end,
        ),
        Mode::Off => return &[],
    };
    // SAFETY: both symbols delimit a single immutable assembly routine above.
    unsafe { std::slice::from_raw_parts(begin, end.addr() - begin.addr()) }
}

fn verify_pdata_no_split_span(
    base: usize,
    info: &vivivi_pe::ImageInfo,
    span_start: u32,
    span_end: u32,
) -> Result<(), String> {
    const UNW_FLAG_CHAININFO: u8 = 0x04;
    let Some(psec) = info.sections.iter().find(|s| s.name == ".pdata") else {
        return Ok(());
    };
    let mapped_end = info
        .sections
        .iter()
        .map(|s| s.rva as usize + s.virtual_size as usize)
        .max()
        .unwrap_or(0);
    let splits = |target: u32| target > span_start && target < span_end;

    // SAFETY: `.pdata` lies inside the mapped image before any title thread runs.
    let bytes = unsafe {
        std::slice::from_raw_parts(
            (base + psec.rva as usize) as *const u8,
            psec.virtual_size as usize,
        )
    };
    for chunk in bytes.chunks_exact(12) {
        let b = u32::from_le_bytes(chunk[0..4].try_into().unwrap());
        let e = u32::from_le_bytes(chunk[4..8].try_into().unwrap());
        let u = u32::from_le_bytes(chunk[8..12].try_into().unwrap());
        if b == 0 && e == 0 {
            break;
        }
        if e <= b {
            continue;
        }
        if splits(b) {
            return Err(format!(".pdata begin {b:#x} splits [{span_start:#x}, {span_end:#x})"));
        }
        if splits(e) {
            return Err(format!(".pdata end {e:#x} splits [{span_start:#x}, {span_end:#x})"));
        }
        if u != 0 && (u as usize) + 16 <= mapped_end {
            let hdr = unsafe { std::slice::from_raw_parts((base + u as usize) as *const u8, 4) };
            if (hdr[0] >> 3) & UNW_FLAG_CHAININFO != 0 {
                let aligned_codes = (hdr[2] as usize + 1) & !1;
                let off = u as usize + 4 + aligned_codes * 2;
                if off + 12 <= mapped_end {
                    let cb = unsafe { std::slice::from_raw_parts((base + off) as *const u8, 12) };
                    let c0 = u32::from_le_bytes(cb[0..4].try_into().unwrap());
                    let c1 = u32::from_le_bytes(cb[4..8].try_into().unwrap());
                    if c1 > c0 && (splits(c0) || splits(c1)) {
                        return Err(format!(
                            "chained unwind [{c0:#x}, {c1:#x}) splits [{span_start:#x}, {span_end:#x})"
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

fn verify_loop(base: usize, info: &vivivi_pe::ImageInfo) -> Result<(), String> {
    let guards: [(usize, &[u8]); 5] = [
        (0x0326_25eb, &COUNTS),
        (SELECT_RVA, &SELECT),
        (INDEX_RVA, &INDEX_LOAD),
        (SITE, &ORIGINAL),
        (0x0326_28fb, &ADVANCE),
    ];
    for (rva, expected) in guards {
        if !info.sections.iter().any(|section| {
            section.characteristics & 0x2000_0000 != 0
                && rva >= section.rva as usize
                && rva + expected.len() <= section.rva as usize + section.virtual_size as usize
        }) {
            return Err(format!("guard at {rva:#x} outside executable image"));
        }
        // SAFETY: checked executable section of the matching mapped image.
        let actual =
            unsafe { std::slice::from_raw_parts((base + rva) as *const u8, expected.len()) };
        if actual != expected {
            return Err(format!("loop bytes changed at {rva:#x}"));
        }
    }
    verify_pdata_no_split_span(base, info, SELECT_RVA as u32, (SITE + ORIGINAL.len()) as u32)
}

#[cfg(target_arch = "x86_64")]
pub(crate) fn install(base: usize, info: &vivivi_pe::ImageInfo) {
    let mode = mode_from_env();
    if mode == Mode::Off {
        tracing::info!("title_opt: RT collector entity prefetch off (VIVIVI_RT_COLLECTOR_ENTITY_PREFETCH=0)");
        return;
    }
    if let Err(e) = verify_loop(base, info) {
        tracing::warn!("title_opt: RT collector entity prefetch skipped: {e}");
        return;
    }
    let code = stub(mode);
    // SAFETY: retail title hash and all 5 loop guards verified; displaced
    // instructions are checked again by `call_stub` before any title thread runs.
    match unsafe { vivivi_loader::call_stub(base + SITE, &ORIGINAL, code) } {
        Ok(()) => tracing::info!(
            mode = ?mode,
            stub_bytes = code.len(),
            "title_opt: RT collector prefetch active at title+{SITE:#x} (VIVIVI_RT_COLLECTOR_ENTITY_PREFETCH)"
        ),
        Err(e) => tracing::warn!("title_opt: RT collector prefetch skipped: {e}"),
    }
}

#[cfg(not(target_arch = "x86_64"))]
pub(crate) fn install(_base: usize, _info: &vivivi_pe::ImageInfo) {}

#[cfg(all(test, target_arch = "x86_64"))]
mod tests {
    use super::*;
    use std::ffi::c_void;
    use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READ, PAGE_NOACCESS, PAGE_READWRITE,
        VirtualAlloc, VirtualFree, VirtualProtect,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    #[repr(C)]
    struct Inputs {
        records: *const [u64; 3],
        index: u32,
        global: u32,
        first: u32,
        total: u32,
        selector: u32,
        vector: [u8; 32],
        poison: u64,
    }

    #[derive(Default, Debug, PartialEq, Eq)]
    #[repr(C)]
    struct Outputs {
        entity: u64,
        scaled_index: u64,
        stored: u64,
        left: u64,
        right: u64,
        flags: u64,
        selector: u32,
        local_index: u32,
        vector0: [u8; 32],
        vector6: [u8; 32],
    }

    core::arch::global_asm!(
        r"
        .text
        .globl vivivi_rt_collector_run_excerpt
        .seh_proc vivivi_rt_collector_run_excerpt
vivivi_rt_collector_run_excerpt:
        push rbp
        .seh_pushreg rbp
        push rdi
        .seh_pushreg rdi
        push r13
        .seh_pushreg r13
        push r14
        .seh_pushreg r14
        push r15
        .seh_pushreg r15
        sub rsp, 0xc0
        .seh_stackalloc 0xc0
        vmovaps [rsp + 0xb0], xmm6
        .seh_savexmm xmm6, 0xb0
        .seh_endprologue
        mov r10, rcx
        mov r11, r8
        mov rdi, [rdx + {records}]
        mov r13d, [rdx + {global}]
        mov ebp, [rdx + {first}]
        mov r15d, [rdx + {total}]
        mov eax, [rdx + {selector}]
        vmovups ymm0, [rdx + {vector}]
        vpxor ymm6, ymm0, ymm0
        vpcmpeqd ymm6, ymm6, ymm6
        vpxor ymm6, ymm6, ymm0
        mov r8, [rdx + {poison}]
        mov [rsp + 0x90], r8
        mov [rsp + 0x98], r8
        mov [rsp + 0xa0], r8
        mov edx, [rdx + {index}]
        call r10
        pushfq
        pop r10
        mov [r11 + {entity}], rcx
        mov [r11 + {scaled}], r14
        mov rcx, [rsp + 0x98]
        mov [r11 + {stored}], rcx
        mov rcx, [rsp + 0x90]
        mov [r11 + {left}], rcx
        mov rcx, [rsp + 0xa0]
        mov [r11 + {right}], rcx
        mov [r11 + {flags}], r10
        mov [r11 + {selector_out}], eax
        mov [r11 + {index_out}], edx
        vmovups [r11 + {vector0}], ymm0
        vmovups [r11 + {vector6}], ymm6
        vmovaps xmm6, [rsp + 0xb0]
        vzeroupper
        add rsp, 0xc0
        pop r15
        pop r14
        pop r13
        pop rdi
        pop rbp
        ret
        .seh_endproc
        ",
        records = const std::mem::offset_of!(Inputs, records),
        index = const std::mem::offset_of!(Inputs, index),
        global = const std::mem::offset_of!(Inputs, global),
        first = const std::mem::offset_of!(Inputs, first),
        total = const std::mem::offset_of!(Inputs, total),
        selector = const std::mem::offset_of!(Inputs, selector),
        vector = const std::mem::offset_of!(Inputs, vector),
        poison = const std::mem::offset_of!(Inputs, poison),
        entity = const std::mem::offset_of!(Outputs, entity),
        scaled = const std::mem::offset_of!(Outputs, scaled_index),
        stored = const std::mem::offset_of!(Outputs, stored),
        left = const std::mem::offset_of!(Outputs, left),
        right = const std::mem::offset_of!(Outputs, right),
        flags = const std::mem::offset_of!(Outputs, flags),
        selector_out = const std::mem::offset_of!(Outputs, selector),
        index_out = const std::mem::offset_of!(Outputs, local_index),
        vector0 = const std::mem::offset_of!(Outputs, vector0),
        vector6 = const std::mem::offset_of!(Outputs, vector6),
    );

    unsafe extern "system" {
        fn vivivi_rt_collector_run_excerpt(
            entry: *const c_void,
            input: &Inputs,
            output: &mut Outputs,
        );
    }

    struct Excerpt(*mut c_void);

    impl Excerpt {
        fn new(replacement: Option<&[u8]>) -> Self {
            let code: Vec<u8> = INDEX_LOAD.into_iter().chain(ORIGINAL).chain([0xc3]).collect();
            unsafe {
                let page = VirtualAlloc(std::ptr::null(), 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
                assert!(!page.is_null());
                let excerpt = Self(page);
                std::ptr::copy_nonoverlapping(code.as_ptr(), page.cast(), code.len());
                let mut previous = 0;
                assert_ne!(VirtualProtect(page, 4096, PAGE_EXECUTE_READ, &mut previous), 0);
                assert_ne!(FlushInstructionCache(GetCurrentProcess(), page, code.len()), 0);
                if let Some(replacement) = replacement {
                    vivivi_loader::call_stub(page as usize + INDEX_LOAD.len(), &ORIGINAL, replacement).unwrap();
                }
                excerpt
            }
        }

        fn run(&self, input: &Inputs) -> Outputs {
            let mut output = Outputs::default();
            unsafe { vivivi_rt_collector_run_excerpt(self.0, input, &mut output) };
            output.flags &= 0x8c5;
            output
        }
    }

    impl Drop for Excerpt {
        fn drop(&mut self) {
            unsafe { VirtualFree(self.0, 0, MEM_RELEASE) };
        }
    }

    #[test]
    fn rt_collector_entity_prefetch_preserves_win64_walk_and_never_reads_oob() {
        if !std::is_x86_feature_detected!("avx2") {
            return;
        }
        let originals = Excerpt::new(None);
        let entity_cand = Excerpt::new(Some(stub(Mode::EntityAndRecord)));
        let rec_cand = Excerpt::new(Some(stub(Mode::RecordOnly)));

        // Allocate 2 pages: page 0 holds records right up to the end of page 0,
        // page 1 is PAGE_NOACCESS. Any out-of-bounds read on `records[edx + 2]`
        // would immediately AV!
        let two_pages = unsafe { VirtualAlloc(std::ptr::null(), 8192, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) };
        assert!(!two_pages.is_null());
        let mut old_prot = 0u32;
        assert_ne!(unsafe { VirtualProtect(two_pages.add(4096), 4096, PAGE_NOACCESS, &mut old_prot) }, 0);

        let dummy_entity = [0u8; 512];
        let dummy_ptr = dummy_entity.as_ptr() as u64;

        let mut rng = 0x5649_5649_5649_5343u64;
        for first in 0..=16u32 {
            for second in 0..=16u32 {
                let total = first + second;
                for (seg_idx, seg_len, is_first) in [(0u32, first, true), (first, second, false)] {
                    if seg_len == 0 {
                        continue;
                    }
                    // Place `seg_len` 24-byte records so the last byte touches page 0's end.
                    let byte_len = (seg_len as usize) * RECORD_BYTES;
                    let base_ptr = unsafe { two_pages.add(4096 - byte_len).cast::<[u64; 3]>() };
                    for k in 0..seg_len as usize {
                        rng = rng.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(1);
                        let ent = match rng & 3 {
                            0 => 0,
                            1 => dummy_ptr,
                            _ => 0xDEAD_BEEF_CAFE_0000, // unmapped: prefetcht0 must never fault!
                        };
                        unsafe { base_ptr.add(k).write([ent, rng, k as u64]) };
                    }
                    for local in 0..seg_len {
                        let input = Inputs {
                            records: base_ptr,
                            index: local,
                            global: seg_idx + local,
                            first,
                            total,
                            selector: u32::from(is_first) << 4,
                            vector: std::array::from_fn(|l| (rng.rotate_left(l as u32) >> 56) as u8),
                            poison: 0xAAAA_BBBB_CCCC_DDDD,
                        };
                        let o = originals.run(&input);
                        let e = entity_cand.run(&input);
                        let r = rec_cand.run(&input);
                        assert_eq!(o, e, "entity mismatch first={first} second={second} local={local}");
                        assert_eq!(o, r, "record mismatch first={first} second={second} local={local}");
                    }
                }
            }
        }
        unsafe { VirtualFree(two_pages, 0, MEM_RELEASE) };
    }
}
