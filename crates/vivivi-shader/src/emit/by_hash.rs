//! Rules for single programs, keyed by hash: what the general forms cannot give a program, and
//! what in its console code justifies the exception. The title is never updated, so a program's
//! code never changes and a rule here is for good. A rule belongs here when only that program
//! needs it; what many programs need is a rule of the translation itself.
//!
//! Three kinds of rule, each with the key available where it is consulted:
//!
//! - Replaced code ([`CODE`]): a stretch of the program's GFX10 code is swapped for other
//!   GFX10 code before the program is decoded (a program may have several such stretches),
//!   on a host of 32-lane waves or on every host as the rule says ([`replace_code`],
//!   consulted from [`crate::native::NativeProgram::patched_code`], which every translation
//!   path builds its IR from). What follows – IR, structurisation, lowering – then treats the
//!   program like any other. The key is the length and FNV-1a of the code, the only bytes
//!   that path holds.
//! - Lowering rules ([`Rules`], [`TABLE`]): what the lowering does differently for the
//!   program ([`rules`], entered in `emit` for every form tried). The key is the first 8
//!   bytes of the BLAKE3 hash of the container's `DXIL` part (the console code and its stage
//!   data): the 16 hex digits whose first 8 the `translate` tool prints as `~code` beside a
//!   container's `#hash`.
//!
//! - Rules by the program's own hash ([`Rule`], [`WHOLE`], [`IDLE_LDS_READS`], and the
//!   lowering lists [`ALIKE`], [`HALF_WAVE_LDS`], [`BATCHED_LANE_READS`], [`COUNTED_VIEWS`],
//!   [`CHOSEN_SAMPLERS`], [`OWN_BARRIERS`], [`ORDERED_VIEWS`], [`EXCHANGED_ADDS`],
//!   [`STRIPPED_GONE`]): a
//!   form chosen for the program in `emit`, or a lowering detail ([`rule`], [`idle_lds_reads`],
//!   [`lowering`], [`stripped_gone`]: the lists' analyses are general, the lists say for which
//!   programs they are on). The key is the hash a program is known by ([`hash`]): the first 16 hex digits of the BLAKE3 of
//!   its container, which the saved shaders, the logs and the crash reports name it with.
//!
//! Containers that differ only around the code share either of the first two keys, so such a
//! rule holds for each of them; a rule of the third kind is for the one container.

use crate::dxbc::{Container, FourCC};
use crate::ir::Reg;

/// A stretch of one program's code replaced by other code.
pub(crate) struct Code {
    /// The key: the length in bytes and the FNV-1a (64-bit) of the program's GFX10 code as
    /// stored, which is what is replaced. (Containers that differ only around the code share a
    /// rule.)
    pub len: usize,
    pub fnv: u64,
    /// The bytes replaced, `from..to`: `words`, then `s_nop` up to `to`.
    pub from: usize,
    pub to: usize,
    pub words: &'static [u32],
    /// Whether the rule holds on every host, or only on one of 32-lane waves (code that has
    /// no form there; a host with the console's waves runs the title's code as it is).
    pub every_host: bool,
}

/// The table.
pub(crate) const CODE: &[Code] = include!("by_hash/code.rs");

/// The replacement of CS_DefragHeap_ComputeRelocations' scan (0xcc..0x5dc), for the two builds
/// of the program in [`CODE`]: see the comment of the first.
const DEFRAG_SCAN: &[u32] = include!("by_hash/defrag_scan.rs");

const S_NOP: u32 = 0xBF80_0000;

/// The rules of [`CODE`] for a program's GFX10 code as stored, on this host, in the table's
/// order: a program may have several, each a stretch of its own.
fn code_rules(code: &[u8]) -> impl Iterator<Item = &'static Code> {
    let (len, fnv) = (code.len(), code_key(code));
    let atlas_on = shadow_atlas_layout_on();
    CODE.iter()
        .filter(|r| r.every_host || super::host_uses_wave32())
        .filter(move |r| {
            atlas_on
                || !matches!(
                    r.fnv,
                    0x40c3_10aa_bce1_82f4 | 0x342a_9848_c7dc_1377
                )
        })
        .filter(move |r| r.len == len && r.fnv == fnv)
}

/// `code` (a program's GFX10 code as stored) with what [`CODE`] replaces in that program on
/// this host.
pub(crate) fn replace_code(code: &mut [u8]) {
    let rules: Vec<&Code> = code_rules(code).collect();
    for rule in rules {
        let words = rule.words.iter().copied().chain(std::iter::repeat(S_NOP));
        for (at, word) in (rule.from..rule.to).step_by(4).zip(words) {
            code[at..at + 4].copy_from_slice(&word.to_le_bytes());
        }
    }
}

/// The FNV-1a (64-bit) of a program's code as stored: with the code's length, the key of a
/// [`Code`] rule.
pub fn code_key(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// Compute programs that get more LDS than their header allocates
/// (`native::ComputeIo::lds_bytes`): (length, FNV-1a of code as stored, bytes of LDS).
const LDS_BYTES: &[(usize, u64, u32)] = include!("by_hash/lds_bytes.rs");

/// [`LDS_BYTES`]' entry for a program's code as stored.
fn lds_rule(code: &[u8]) -> Option<u32> {
    let len = code.len();
    if !LDS_BYTES.iter().any(|e| e.0 == len) {
        return None;
    }
    lds_rule_for_key(len, code_key(code))
}

/// [`lds_rule`] of a program whose code has `len` bytes and [`code_key`] `fnv`.
fn lds_rule_for_key(len: usize, fnv: u64) -> Option<u32> {
    LDS_BYTES.iter().find(|e| e.0 == len && e.1 == fnv).map(|e| e.2)
}

/// The LDS of a compute program, in bytes: [`LDS_BYTES`]' for its code (as stored), or what
/// its header allocates.
pub(super) fn lds_bytes(code: &[u8], cs: &crate::native::ComputeIo) -> u32 {
    lds_rule(code).unwrap_or_else(|| cs.lds_bytes())
}

/// What is overridden for one program. The default overrides nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Rules {
    /// `ds_swizzle_b32` gives 0 for a source lane outside EXEC, as the ISA has it (the
    /// instruction reads `thread_valid[j] ? data[j] : 0`), where every lane of the wave walks
    /// the code and EXEC is each lane's guard. Without the rule a swizzle reads whatever the
    /// source lane's register holds.
    pub swizzle_exec: bool,
    /// Registers whose values coming into a join over one of its edges the console never
    /// reads ([`Unread`]): the lowering takes those edges for dead (`Lower::live_edges`), so a
    /// value without a host form there stops nothing. The entry's comment says why no lane
    /// that comes that way reads them.
    pub unread: &'static [Unread],
}

/// Registers no lane carries to a read over one edge into a join: the join's and the
/// predecessor's block, each by the offset of its first instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Unread {
    pub join: usize,
    pub from: usize,
    pub regs: &'static [Reg],
}

/// (code hash, the saved container and the program's name, what is overridden).
const TABLE: &[(u64, &str, Rules)] = include!("by_hash/rules.rs");

/// The key of the program in `c`: see the module notes. None without a `DXIL` part.
fn key(c: &Container) -> Option<u64> {
    let code = c.part(FourCC::DXIL)?.data;
    let hash = blake3::hash(code);
    let mut first = [0u8; 8];
    first.copy_from_slice(&hash.as_bytes()[..8]);
    Some(u64::from_be_bytes(first))
}

/// The rules of the program in `c`.
pub(super) fn rules(c: &Container) -> Rules {
    let Some(key) = key(c) else {
        return Rules::default();
    };
    let Some(row) = TABLE.iter().find(|row| row.0 == key) else {
        return Rules::default();
    };
    row.2
}

thread_local! {
    /// The rules of the program being emitted on this thread ([`enter`]).
    static CURRENT: std::cell::Cell<Rules> =
        const { std::cell::Cell::new(Rules { swizzle_exec: false, unread: &[] }) };
}

/// Restores the rules that held before [`enter`] when dropped.
pub(super) struct Entered(Rules);

impl Drop for Entered {
    fn drop(&mut self) {
        CURRENT.set(self.0);
    }
}

/// Makes `rules` the current ones on this thread until the result is dropped: the lowering
/// reads them ([`current`]) for every form of the program it tries.
pub(super) fn enter(rules: Rules) -> Entered {
    Entered(CURRENT.replace(rules))
}

/// The rules of the program being emitted on this thread; none outside [`enter`].
pub(super) fn current() -> Rules {
    CURRENT.get()
}

thread_local! {
    /// The hash of the program being emitted on this thread ([`enter_hash`]).
    static HASH: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Restores the hash that held before [`enter_hash`] when dropped.
pub(super) struct EnteredHash(u64);

impl Drop for EnteredHash {
    fn drop(&mut self) {
        HASH.set(self.0);
    }
}

/// Makes `hash` ([`hash`]) the current program's on this thread until the result is dropped.
pub(super) fn enter_hash(hash: u64) -> EnteredHash {
    EnteredHash(HASH.replace(hash))
}

/// The hash of the program being emitted on this thread; 0 outside [`enter_hash`].
pub(super) fn current_hash() -> u64 {
    HASH.get()
}

/// What is done differently for a program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Rule {
    /// A console wave64 compute program whose thread group is one console wave, on a host of
    /// 32-lane waves: the program as it is, with the per-lane branches around its cross-lane
    /// code taken by the whole console wave (`widen` in the parent module) and the two host
    /// waves exchanging through group memory – before the forms that leave skips out and
    /// before any approximate form. For a program whose wave is its unit of work (a tile, a probe):
    /// each half-wave on its own would compute half-tile results.
    WaveWide,
    /// A console wave64 compute program on a host of 32-lane waves: before any other form
    /// for such a host, the program as the console runs it with every thread carrying two
    /// console lanes (`lane_pairs` in the parent module). A host wave then is a whole console
    /// wave and gives the wave-wide values itself: no group barrier, no group memory but the
    /// dword the host waves count themselves with. The entry's comment names the wave-wide
    /// values and why each half-wave's own would be wrong.
    LanePairs,
    /// A console wave64 compute program whose thread group is one console wave, on a host of
    /// 32-lane waves: before any approximate form, the program as the console runs it. The
    /// per-lane branches around its wave-wide values are taken by the whole console wave
    /// (`widen` in the parent module, on the program with every skip left in), and the two
    /// host waves exchange those values through group memory. The entry's comment names the
    /// wave-wide values and why each half-wave's own would be wrong.
    ///
    /// Unlike [`Rule::WaveWide`] it is tried after the exact forms, with the resources
    /// (waterfall proofs) tracked on the per-lane form of the program and with the lowering's
    /// rules for console branches (`lower::with_console_branches`: lane loops kept whole in
    /// their regions, values made of scalars read without an exchange).
    ConsoleBranches,
    /// A console wave64 compute program whose thread group is one console wave, on a host of
    /// 32-lane waves: the program as it is, with the per-lane branches around its cross-lane
    /// code taken by the whole console wave (`widen` in the parent module) and the two host
    /// waves exchanging through group memory – before the forms that leave skips out and
    /// before any approximate form – and its first-lane reads of values made of scalars alone
    /// given as what each thread's scalars make (`lower::with_made`, `made`), with no
    /// exchange. For a program whose wave is its unit of work: each half-wave on its own would
    /// compute half-wave results.
    ///
    /// Not `emit`'s own wave-wide form, which starts from the program with its skips left
    /// out: there a wave with no lane in EXEC walks into loops the console never enters with
    /// EXEC empty, and a loop left by a VCC test (`s_cbranch_vccz` back while no lane's compare
    /// holds) never ends, since no lane's compare can hold. It runs to the iteration limit
    /// with every group barrier inside it, which is what stood on the card in four runs
    /// (`ptfx_CS_lightAtlas_Sprite`, 0x3898..0x612c, entered with the skip at 0x377c gone).
    WaveWideMade,
    /// A console wave64 compute program on a host of 32-lane waves whose only wave-wide values
    /// are the allocation idiom's (`lower::wave_local` proves it, or the rule does nothing):
    /// before any other form, each host wave as a wave of its own (`lower::with_local_waves`).
    /// Each host wave counts its own lanes and reserves its own slots with its own atomic add:
    /// no group barrier and no group memory but the dword the host waves count themselves with.
    /// For a program whose first form translates, with the two host waves exchanging lane masks
    /// and the reservation's base through group memory, and loses one host wave's slots on a
    /// host: the entry's comment says what was seen.
    LocalWaves,
}

const WHOLE: &[(u64, Rule)] = include!("by_hash/whole.rs");

/// Programs whose LDS reads stay inside the group's memory in the lanes outside EXEC
/// (`lower::with_idle_lds_reads`). Each of them runs on a host of 32-lane waves in a form that
/// leaves skips or early-outs out, so that every lane walks to the group barriers its LDS
/// accesses need; the lanes the console keeps out of a region then stand at its `ds_read`s
/// with whatever their address registers last held (the places of each program with its
/// entries).
// The same holds for every program that reads LDS under a guard; the rule is by hash only so
// that the other programs' translations stay as they are.
const IDLE_LDS_READS: &[u64] = include!("by_hash/idle_lds_reads.rs");

/// Whether the program in `c` is one of [`IDLE_LDS_READS`].
pub(super) fn idle_lds_reads(c: &Container) -> bool {
    idle_lds_reads_of(hash(c))
}

fn idle_lds_reads_of(h: u64) -> bool {
    IDLE_LDS_READS.contains(&h)
}

/// Programs that are one console wave per group and keep wave-uniform data in VGPRs: the
/// lowering asks [`super::alike`] what every lane of the console wave holds alike and which
/// blocks the wave reaches together, instead of the plainer `lower::lane_uniform` and
/// `lower::all_lane_blocks`. A first-lane read of a value alike in every lane is then the
/// lane's own value (no exchange), and a branch on such values is one the wave takes
/// together (the two host waves can meet behind it).
const ALIKE: &[u64] = include!("by_hash/alike.rs");

/// Programs whose LDS is read and written in one lane-branch region that only lanes of one
/// half of the console wave enter (`lower::lds_meetings` with the lane's number): one host wave
/// holds all of them, and the halves meet before and after the region.
const HALF_WAVE_LDS: &[u64] = include!("by_hash/half_wave_lds.rs");

/// Programs whose lane reads (`v_readlane_b32` at a lane of the other host wave, in a block
/// every lane runs) that stand together in one block share their two group barriers, one LDS
/// dword each (`Lower::lane_reads`).
const BATCHED_LANE_READS: &[u64] = include!("by_hash/batched_lane_reads.rs");

/// Programs that load a 4-dword buffer view from their table only to read its record count
/// (dword 2) as a number, and use the view for nothing else (`Lower::descriptor_data`): the
/// count is the host view's size over the stride of the program's used-resource entry, as for
/// a view an instruction uses.
const COUNTED_VIEWS: &[u64] = include!("by_hash/counted_views.rs");

/// Programs whose immediate sampler is one of two constants by the branch the wave took
/// (`Lower::chosen_samplers`): each constant gets a static sampler of its own, the sample is made
/// with each at the same place and coordinates, and each channel is taken from the sample of the
/// edge the wave came into the join by. The host has no sampler handle that control flow picks
/// (neither a phi nor a select of handles), so the program does not translate otherwise. What
/// the console code does, and the places of each program: with the entries.
const CHOSEN_SAMPLERS: &[u64] = include!("by_hash/chosen_samplers.rs");

/// Programs of several console waves per group, on a host of 32-lane waves, whose LDS needs no
/// barrier beyond the console's own when each host wave runs as a wave of its own (local waves,
/// `lower::with_local_waves`): between two of the console's `s_barrier`s, every LDS dword that
/// one lane writes and another lane reads is touched only by atomics, or by one lane alone. The
/// two host waves of a console wave then keep every order the program relies on without the
/// group barriers a console wave split in two otherwise gets before its LDS accesses
/// (`lower::lds_meetings`), and the wave-wide values are the allocation idiom's, whose
/// reservation may be an atomic add on a counter in LDS (`lower::wave_local`), shared by the
/// whole group as a buffer counter is by every group. These programs' local waves reserve no
/// exchange dwords. (The host waves' own count, `wave_base`, keeps its barrier in the prologue.)
///
/// The number is the LDS the program's own arrays take, in dwords (the console allocates in
/// 512-byte steps): the dword the host waves count themselves with (`wave_base`) goes after it,
/// inside the 32 KiB a host group may have. Every form of the program gets its LDS cut to that
/// number, so the program must not reach past it: say in the entry what bounds its addresses.
const OWN_BARRIERS: &[(u64, u32)] = include!("by_hash/own_barriers.rs");

/// Pixel programs whose unordered views are all rasterizer ordered on the console (its
/// primitive-ordered section, which waits for the earlier overlapping waves before it reads
/// and writes them): every UAV handle of the program is declared rasterizer ordered
/// (`Shader::heap_handle`). What in the console code shows which views the section orders:
/// with the entries.
const ORDERED_VIEWS: &[u64] = include!("by_hash/ordered_views.rs");

/// Compute programs whose LDS atomic adds (`ds_add_u32`, `ds_add_rtn_u32`) are emitted as a
/// compare-exchange loop on the dword (`lower::Lower::lds_exchanged_add`) instead of an
/// `atomicrmw add`: the same value stored, the same old value returned, for a host driver that
/// refuses the pipeline of the program with the atomic add. What the program adds and what
/// the driver refuses: with the entries.
const EXCHANGED_ADDS: &[u64] = include!("by_hash/exchanged_adds.rs");

/// Programs whose raw buffer loads guard their offset/index in inactive lanes.
const IDLE_RAW_LOADS: &[u64] = include!("by_hash/idle_raw_loads.rs");

/// Whether the program in `c` is one of [`IDLE_RAW_LOADS`].
pub(super) fn idle_raw_loads(c: &Container) -> bool {
    idle_raw_loads_of(hash(c))
}

fn idle_raw_loads_of(h: u64) -> bool {
    IDLE_RAW_LOADS.contains(&h)
}

/// Programs whose point samples through an immediate sampler that rounds move their
/// coordinates up by +1/512 of a texel (`VIVIVI_ROUNDED_POINT_SAMPLES`, default OFF
/// pending RX 6800 XT visual check).
const ROUNDED_POINT_SAMPLES: &[u64] = include!("by_hash/rounded_point_samples.rs");

/// `VIVIVI_ROUNDED_POINT_SAMPLES=1` enables [`ROUNDED_POINT_SAMPLES`] (default OFF
/// pending visual check on RDNA 2).
fn rounded_point_samples_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("VIVIVI_ROUNDED_POINT_SAMPLES")
            .ok()
            .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true"))
    })
}

pub(super) fn rounded_point_samples_key() -> bool {
    rounded_point_samples_on()
}

/// Programs whose scalar buffer reads of a table's SRV at a computed offset must stop
/// at the title's view bounds (`HostShader::slot_views`).
const BOUNDED_SCALAR_READS: &[u64] = include!("by_hash/bounded_scalar_reads.rs");

/// Programs whose samples of the console's 2D array dimension read a cube array
/// (far street lamps / mist / underwater light profiles).
const CUBE_ARRAYS: &[u64] = include!("by_hash/cube_arrays.rs");

/// `VIVIVI_CUBE_ARRAYS=0` disables [`CUBE_ARRAYS`] (default ON).
fn cube_arrays_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        !std::env::var("VIVIVI_CUBE_ARRAYS")
            .ok()
            .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"))
    })
}

pub(super) fn cube_arrays_key() -> bool {
    cube_arrays_on()
}

/// Local shadow-atlas shaders whose byte layout is rewritten in IR from
/// `class << 6 | value` to `value << 2 | class` to match the two `code.rs`
/// writers (`eb9a057a81d18c42`, `e6ac855a4cddb16d`).
const SHADOW_ATLAS_LAYOUT: &[u64] = &[
    0x002e_93a6_cc2a_a355,
    0x07c9_3bfb_77fe_cebb,
    0x0e64_f14f_ae06_0d04,
    0x96cc_b14e_f981_fd85,
    0xdbdb_f362_9872_7135,
    0xb1eb_5db3_61c1_0621,
    0xc078_2359_1d4c_66c0,
];

/// The seven shadow-atlas hashes rewritten in IR (`value << 2 | class`).
pub fn shadow_atlas_layout_hashes() -> &'static [u64] {
    SHADOW_ATLAS_LAYOUT
}

/// Whether `VIVIVI_SHADOW_ATLAS_LAYOUT` is enabled (default OFF while the 7
/// reader `.dxil` replacements in `bin/shader-replace/` still use the console
/// `class << 6 | value` bit layout — rewriting the 2 native writers alone would
/// mismatch those readers).
pub(super) fn shadow_atlas_layout_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        matches!(
            std::env::var("VIVIVI_SHADOW_ATLAS_LAYOUT")
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase()
                .as_str(),
            "1" | "on" | "true" | "yes"
        )
    })
}

pub(super) fn shadow_atlas_layout_key() -> bool {
    shadow_atlas_layout_on()
}

/// The lowering details switched on for one program. The default switches nothing on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Lowering {
    /// [`ALIKE`].
    pub alike: bool,
    /// [`HALF_WAVE_LDS`].
    pub halves: bool,
    /// [`BATCHED_LANE_READS`].
    pub batch: bool,
    /// [`COUNTED_VIEWS`].
    pub counted: bool,
    /// [`CHOSEN_SAMPLERS`].
    pub chosen_samplers: bool,
    /// [`OWN_BARRIERS`]: the dwords of LDS the program's own arrays take.
    pub own_barriers: Option<u32>,
    /// [`ORDERED_VIEWS`].
    pub ordered_views: bool,
    /// [`EXCHANGED_ADDS`].
    pub exchanged_adds: bool,
    /// [`ROUNDED_POINT_SAMPLES`].
    pub rounded_points: bool,
    /// [`BOUNDED_SCALAR_READS`].
    pub bounded_scalar_reads: bool,
    /// [`CUBE_ARRAYS`].
    pub cube_arrays: bool,
    /// [`SHADOW_ATLAS_LAYOUT`]: rewrite shadow-atlas packing/unpacking to `value << 2 | class`.
    pub shadow_atlas: bool,
    /// Table view containing a scalar unsigned UAV: user-data index and table dword.
    pub uint_buffer: Option<(u8, u32)>,
    /// (ag-shbind) 1: this program keeps today's table lists and with them the 2 GiB clamp under
    /// `VIVIVI_BIND_NOCLAMP` ([`LISTED_TABLES`], `VIVIVI_BIND_LISTED`); 0 otherwise.
    pub table_form: u8,
}

/// (ag-shbind) Programs that keep today's table lists and the clamp under `VIVIVI_BIND_NOCLAMP`. 39f0e9aeb156a61c (256
/// VGPRs, spilling already): without the clamp it grew 75,843 -> 84,907 instructions (RGA gfx1030).
const LISTED_TABLES: &[u64] = &[0x39f0_e9ae_b156_a61c];

fn table_form_of(h: u64) -> u8 {
    // (only under the switch: without it no program's rules change)
    if !super::lower::bind_noclamp() {
        return 0;
    }
    static LISTED: std::sync::OnceLock<Vec<u64>> = std::sync::OnceLock::new();
    let kept = std::env::var("VIVIVI_BIND_KEEP_DEFAULT_LISTED").map_or(true, |v| v.trim() != "0");
    let listed = LISTED.get_or_init(|| {
        std::env::var("VIVIVI_BIND_LISTED")
            .unwrap_or_default()
            .split(',')
            .filter_map(|s| u64::from_str_radix(s.trim().trim_start_matches("0x"), 16).ok())
            .collect()
    });
    u8::from((kept && LISTED_TABLES.contains(&h)) || listed.contains(&h))
}

/// The lowering details of the program in `c`.
pub(super) fn lowering(c: &Container) -> Lowering {
    lowering_of(hash(c))
}

fn lowering_of(h: u64) -> Lowering {
    Lowering {
        table_form: table_form_of(h),
        alike: ALIKE.contains(&h),
        halves: HALF_WAVE_LDS.contains(&h),
        batch: BATCHED_LANE_READS.contains(&h),
        counted: COUNTED_VIEWS.contains(&h),
        chosen_samplers: CHOSEN_SAMPLERS.contains(&h),
        own_barriers: OWN_BARRIERS.iter().find(|e| e.0 == h).map(|e| e.1),
        ordered_views: ORDERED_VIEWS.contains(&h),
        exchanged_adds: EXCHANGED_ADDS.contains(&h),
        rounded_points: ROUNDED_POINT_SAMPLES.contains(&h) && rounded_point_samples_on(),
        bounded_scalar_reads: BOUNDED_SCALAR_READS.contains(&h),
        cube_arrays: CUBE_ARRAYS.contains(&h) && cube_arrays_on(),
        shadow_atlas: SHADOW_ATLAS_LAYOUT.contains(&h) && shadow_atlas_layout_on(),
        // The shadow and raster classifiers access packed tile flags through R32_UINT.
        uint_buffer: matches!(
            h,
            0x9991e29feaa26e3e
                | 0x67353810417f6c19
                | 0x4e9b58cc637d9272
                | 0xeae3498e6553afa8
                | 0xb8f3f7979d6bbc50
        )
            .then_some((4, 480)),
    }
}

thread_local! {
    /// The lowering details of the program being emitted on this thread ([`enter_lowering`]).
    static LOWERING: std::cell::Cell<Lowering> =
        const { std::cell::Cell::new(Lowering {
            alike: false,
            halves: false,
            batch: false,
            counted: false,
            chosen_samplers: false,
            own_barriers: None,
            ordered_views: false,
            exchanged_adds: false,
            rounded_points: false,
            bounded_scalar_reads: false,
            cube_arrays: false,
            shadow_atlas: false,
            uint_buffer: None,
            table_form: 0,
        }) };
}

/// Restores the details that held before [`enter_lowering`] when dropped.
pub(super) struct EnteredLowering(Lowering);

impl Drop for EnteredLowering {
    fn drop(&mut self) {
        LOWERING.set(self.0);
    }
}

/// Makes `l` the current details on this thread until the result is dropped: the lowering
/// reads them ([`current_lowering`]) for every form of the program it tries.
pub(super) fn enter_lowering(l: Lowering) -> EnteredLowering {
    EnteredLowering(LOWERING.replace(l))
}

/// The lowering details of the program being emitted on this thread; none outside
/// [`enter_lowering`].
pub(super) fn current_lowering() -> Lowering {
    LOWERING.get()
}

/// Programs whose stripped forms (`ir::without_early_outs`, `ir::without_skips`, alone or under
/// the wave-wide branches) keep each `s_cbranch_execz` they leave out as a mark, and keep a wave
/// that has no lane left there from what the console does not run behind it (`ir::gone_on`,
/// `lower::Lower::gone`): at an early-out it ends; behind a skip it loads and stores nothing and
/// leaves every loop at its next test. What in the console code asks for it: with the entries.
///
/// Keyed by hash so that no other program reaches the code: CS_ClusterLightsWorldSpace
/// (d3e5b737ea7cc150), whose APPROXIMATE local-waves form also leaves early-outs out, chose
/// another form with it and stays as it was.
pub(super) const STRIPPED_GONE: &[u64] = include!("by_hash/stripped_gone.rs");

/// Whether the program in `c` is one of [`STRIPPED_GONE`].
pub(super) fn stripped_gone(c: &Container) -> bool {
    stripped_gone_of(hash(c))
}

fn stripped_gone_of(h: u64) -> bool {
    STRIPPED_GONE.contains(&h)
}

/// The hash `c` is known by, as a number (its 16 hex digits).
pub(super) fn hash(c: &Container) -> u64 {
    let h = blake3::hash(c.raw);
    u64::from_be_bytes(h.as_bytes()[..8].try_into().expect("8 bytes"))
}

/// The rule for the program in `c`, if it has one.
pub(super) fn rule(c: &Container) -> Option<Rule> {
    rule_of(hash(c))
}

fn rule_of(h: u64) -> Option<Rule> {
    WHOLE.iter().find(|e| e.0 == h).map(|e| e.1)
}

/// [`rules_for`] of a program no table names.
pub const NO_RULES: [u8; 32] = [0; 32];

/// The rules by hash that apply to the program in `container`, as one digest of their values
/// (not of their source text, so that a comment or the order of a table's entries changes
/// nothing): what each lookup above gives for it, the same lookups [`super::translate`]
/// consults, and the [`super::sites`] entry ([`super::sites::feed`]), each in a canonical
/// encoding behind a tag of its own; [`NO_RULES`] when none applies. The shader cache keys
/// each translation on it (`vivivi-gpu` `shader_cache`), and the tables' data files
/// (`by_hash/`, `sites/`) are not among the translator's sources ([`crate::sources`]): an
/// entry edited, added or removed changes the key of the programs it applies to and of no
/// other. What an entry's fields mean is this file's and the lowering's code, which are.
pub fn rules_for(container: &[u8]) -> [u8; 32] {
    let Ok(c) = Container::parse(container) else {
        return NO_RULES;
    };
    let h = hash(&c);
    let mut f = Feed(blake3::Hasher::new());
    let mut any = false;
    // [`CODE`], by the code of the program `translate` builds from
    // (`NativeProgram::patched_code`), on this host
    let program = super::translated_program(&c).ok();
    for rule in program.iter().flat_map(|p| code_rules(&p.code)) {
        let Code { len, fnv, from, to, words, every_host } = rule;
        f.u64(1);
        f.usize(*len);
        f.u64(*fnv);
        f.usize(*from);
        f.usize(*to);
        f.list(words, |f, &w| f.u32(w));
        f.bool(*every_host);
        any = true;
    }
    if let Some(p) = program.as_ref()
        && let Some(bytes) = lds_rule(&p.code)
    {
        f.u64(17);
        f.u32(bytes);
        any = true;
    }
    // [`TABLE`], by the code's key
    let r = rules(&c);
    if r != Rules::default() {
        let Rules { swizzle_exec, unread } = r;
        f.u64(2);
        f.bool(swizzle_exec);
        f.list(unread, |f, u| {
            let Unread { join, from, regs } = u;
            f.usize(*join);
            f.usize(*from);
            f.list(regs, |f, &r| f.reg(r));
        });
        any = true;
    }
    // [`WHOLE`]
    if let Some(rule) = rule_of(h) {
        f.u64(3);
        f.u64(match rule {
            Rule::WaveWide => 0,
            Rule::LanePairs => 1,
            Rule::ConsoleBranches => 2,
            Rule::WaveWideMade => 3,
            Rule::LocalWaves => 4,
        });
        any = true;
    }
    // the lowering lists
    let l = lowering_of(h);
    if l != Lowering::default() {
        let Lowering {
            alike, halves, batch, counted, chosen_samplers, own_barriers, ordered_views, exchanged_adds,
            rounded_points, bounded_scalar_reads, cube_arrays, shadow_atlas, uint_buffer, table_form,
        } = l;
        if table_form != 0 {
            f.u64(9);
            f.u64(u64::from(table_form));
        }
        f.u64(4);
        for on in [alike, halves, batch, counted, chosen_samplers] {
            f.bool(on);
        }
        match own_barriers {
            None => f.u64(0),
            Some(dwords) => {
                f.u64(1);
                f.u32(dwords);
            }
        }
        f.bool(ordered_views);
        f.bool(exchanged_adds);
        if rounded_points {
            f.u64(18);
        }
        if bounded_scalar_reads {
            f.u64(19);
        }
        if cube_arrays {
            f.u64(20);
        }
        if shadow_atlas {
            f.u64(21);
        }
        if let Some((user_data, dword)) = uint_buffer {
            f.u64(8);
            f.u64(u64::from(user_data));
            f.u32(dword);
        }
        any = true;
    }
    if idle_raw_loads_of(h) {
        f.u64(10);
        any = true;
    }
    if idle_lds_reads_of(h) {
        f.u64(5);
        any = true;
    }
    if stripped_gone_of(h) {
        f.u64(6);
        any = true;
    }
    // (tag 7)
    let has_site = super::sites::feed(h, &mut f);
    any |= has_site;
    // The optional parts of the translator this program's translation may run (tags 11 to
    // 16, [`scoped_parts`]): each one's digest, so a change to one translates again only the
    // programs that may run it (larpcity v1.3.0 scoped keys; `crate::scoped`).
    let parts = scoped_parts(h, program.as_ref(), l.alike, has_site);
    for (bit, digest) in SCOPED_DIGESTS.iter().enumerate() {
        if parts & (1 << bit) != 0 {
            f.u64(11 + bit as u64);
            f.bytes(digest.as_bytes());
            any = true;
        }
    }
    if any { *f.0.finalize().as_bytes() } else { NO_RULES }
}

/// The digests of the scoped parts ([`crate::scoped`]), in the order of [`scoped_parts`]'
/// bits.
const SCOPED_DIGESTS: [&str; 6] = [
    crate::scoped::ALIKE,
    crate::scoped::OWN_BITS,
    crate::scoped::RAYQUERY,
    crate::scoped::PAIRS,
    crate::scoped::INTERSECT,
    crate::scoped::COUNTED,
];

/// Bits of [`scoped_parts`]: which optional part of the translator a program's translation may run.
pub const PART_ALIKE: u8 = 1 << 0;
pub const PART_OWN_BITS: u8 = 1 << 1;
pub const PART_RAYQUERY: u8 = 1 << 2;
pub const PART_PAIRS: u8 = 1 << 3;
pub const PART_INTERSECT: u8 = 1 << 4;
pub const PART_COUNTED: u8 = 1 << 5;

/// The optional parts of the translator ([`crate::scoped`]) the translation of the program
/// with hash `h` may run, on any host and in any of its forms (the 32-lane retry of a host
/// of 64-lane waves included), as bits ([`PART_ALIKE`] ..). Each gate is the condition its
/// part is reached under in the lowering, or wider; `program` is `None` where the program
/// does not decode, and every part that looks at the code is taken then.
/// - `alike.rs`: only under `by_hash::ALIKE` (`current_lowering().alike`).
/// - `own_bits.rs`: a console wave64 compute program in two host waves of 32 that exchange
///   (`exchange`), so of more than 32 threads.
/// - `rayquery.rs`: the synthetic instructions only [`super::sites`] puts in, for a listed program.
/// - `bitcode/pairs.rs`: a wave64 compute program listed [`Rule::LanePairs`].
/// - `intersect.rs`: a BVH instruction in the code.
/// - `counted.rs`: a block entered by a branch back, from the code or from the sites' loops.
fn scoped_parts(h: u64, program: Option<&crate::native::NativeProgram>, alike: bool, has_site: bool) -> u8 {
    use crate::native::{HwStage, StageIo};
    let mut parts = 0;
    if alike {
        parts |= PART_ALIKE;
    }
    let wide_compute = |p: &crate::native::NativeProgram| p.stage == HwStage::Cs && p.wave64;
    if program.is_none_or(|p| {
        wide_compute(p) && matches!(&p.io, StageIo::Cs(cs) if cs.threads.iter().product::<u32>() > 32)
    }) {
        parts |= PART_OWN_BITS;
    }
    if has_site {
        parts |= PART_RAYQUERY;
    }
    if rule_of(h) == Some(Rule::LanePairs) && program.is_none_or(wide_compute) {
        parts |= PART_PAIRS;
    }
    let features = program.map_or(crate::gfx10::CodeFeatures::ALL, |p| crate::gfx10::scan_features(&p.patched_code()));
    if features.bvh {
        parts |= PART_INTERSECT;
    }
    if features.backward_branch || has_site {
        parts |= PART_COUNTED;
    }
    parts
}

/// [`scoped_parts`] of the program in `container`, as [`rules_for`] takes them (the check
/// that no translation runs a part its key does not take, `scoped_gate_tests`).
pub fn scoped_parts_of(container: &[u8]) -> u8 {
    let Ok(c) = Container::parse(container) else { return 0 };
    let h = hash(&c);
    let program = super::translated_program(&c).ok();
    let mut f = Feed(blake3::Hasher::new());
    let has_site = super::sites::feed(h, &mut f);
    scoped_parts(h, program.as_ref(), lowering_of(h).alike, has_site)
}

/// The encoding [`rules_for`] digests: every number as 8 bytes little-endian, a list with its
/// length first, a choice by a number of its own.
pub(super) struct Feed(blake3::Hasher);

impl Feed {
    pub(super) fn u64(&mut self, v: u64) {
        self.0.update(&v.to_le_bytes());
    }

    pub(super) fn usize(&mut self, v: usize) {
        self.u64(v as u64);
    }

    pub(super) fn u32(&mut self, v: u32) {
        self.u64(u64::from(v));
    }

    pub(super) fn u8(&mut self, v: u8) {
        self.u64(u64::from(v));
    }

    pub(super) fn bool(&mut self, v: bool) {
        self.u64(u64::from(v));
    }

    pub(super) fn bytes(&mut self, v: &[u8]) {
        self.usize(v.len());
        self.0.update(v);
    }

    pub(super) fn reg(&mut self, r: Reg) {
        match r {
            Reg::S(n) => {
                self.u64(0);
                self.u8(n);
            }
            Reg::Scc => self.u64(1),
            Reg::V(n) => {
                self.u64(2);
                self.u8(n);
            }
        }
    }

    pub(super) fn list<T>(&mut self, items: &[T], mut each: impl FnMut(&mut Self, &T)) {
        self.usize(items.len());
        for item in items {
            each(self, item);
        }
    }
}

#[cfg(test)]
mod wave18b_tests {
    use super::*;

    #[test]
    fn universal_by_hash_tables_are_populated() {
        assert_eq!(CUBE_ARRAYS.len(), 6);
        for &h in CUBE_ARRAYS {
            assert!(lowering_of(h).cube_arrays, "{h:016x}");
        }
        assert!(!lowering_of(0).cube_arrays);

        assert_eq!(BOUNDED_SCALAR_READS.len(), 2);
        for &h in BOUNDED_SCALAR_READS {
            assert!(lowering_of(h).bounded_scalar_reads, "{h:016x}");
        }
        assert!(!lowering_of(0).bounded_scalar_reads);

        assert_eq!(IDLE_RAW_LOADS.len(), 1);
        assert!(idle_raw_loads_of(0xe07a_678d_3f79_d4cd));
        assert!(!idle_raw_loads_of(0));

        assert_eq!(ROUNDED_POINT_SAMPLES.len(), 1);
        assert_eq!(ROUNDED_POINT_SAMPLES[0], 0x52a8_6f2c_41d1_882b);
        // Default OFF pending RX 6800 XT visual check.
        assert!(!rounded_point_samples_on());

        assert_eq!(SHADOW_ATLAS_LAYOUT.len(), 7);
        // Default OFF while the 7 shadowed reader `.dxil`s use `class << 6 | value`.
        assert!(!shadow_atlas_layout_on());
        for &h in SHADOW_ATLAS_LAYOUT {
            assert!(!lowering_of(h).shadow_atlas, "{h:016x}");
        }
        assert!(!lowering_of(0).shadow_atlas);
    }

    #[test]
    fn lds_bytes_match_every_host_code_rules() {
        assert_eq!(LDS_BYTES.len(), 2);
        for &(len, fnv, bytes) in LDS_BYTES {
            assert_eq!(bytes, 4608);
            assert!(bytes % 512 == 0);
            assert_eq!(LDS_BYTES.iter().filter(|e| e.0 == len && e.1 == fnv).count(), 1);
            assert!(
                CODE.iter().any(|r| r.len == len && r.fnv == fnv && r.every_host),
                "LDS_BYTES entry ({len}, {fnv:#x}) missing every_host CODE rule"
            );
            assert_eq!(lds_rule_for_key(len, fnv), Some(bytes));
        }
    }

    #[test]
    fn code_rules_are_aligned_in_bounds_and_disjoint() {
        for (i, a) in CODE.iter().enumerate() {
            assert!(a.from < a.to && a.to <= a.len, "rule {i} out of bounds");
            assert!(a.from % 4 == 0 && a.to % 4 == 0, "rule {i} unaligned");
            assert!(
                4 * a.words.len() <= a.to - a.from,
                "rule {i} words ({} B) exceed range {}..{}",
                4 * a.words.len(),
                a.from,
                a.to
            );
            for (j, b) in CODE.iter().enumerate().skip(i + 1) {
                if a.len == b.len && a.fnv == b.fnv {
                    assert!(
                        a.to <= b.from || b.to <= a.from,
                        "overlapping CODE rules {i} ({:#x}..{:#x}) and {j} ({:#x}..{:#x}) for fnv {:#x}",
                        a.from,
                        a.to,
                        b.from,
                        b.to,
                        a.fnv
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod shadow_classifier_tests {
    use super::*;

    struct Classifier {
        hash: u64,
        len: usize,
        fnv: u64,
        endpgm: usize,
        wave_end: usize,
        clear_done: usize,
        sums_skip: usize,
        counts: bool,
    }

    const CLASSIFIERS: [Classifier; 4] = [
        Classifier {
            hash: 0xeae3498e6553afa8,
            len: 4864,
            fnv: 0x42c4_d6d2_d42c_eca5,
            endpgm: 0x1240,
            wave_end: 0x138,
            clear_done: 0xf30,
            sums_skip: 0x1240,
            counts: true,
        },
        Classifier {
            hash: 0x67353810417f6c19,
            len: 4800,
            fnv: 0xf674_d57a_15df_1e2c,
            endpgm: 0x1230,
            wave_end: 0x138,
            clear_done: 0xf20,
            sums_skip: 0x1230,
            counts: true,
        },
        Classifier {
            hash: 0xb8f3f7979d6bbc50,
            len: 4544,
            fnv: 0xd906_e19b_df67_973c,
            endpgm: 0x1110,
            wave_end: 0x134,
            clear_done: 0xf2c,
            sums_skip: 0x1054,
            counts: false,
        },
        Classifier {
            hash: 0x4e9b58cc637d9272,
            len: 4544,
            fnv: 0x4fdb_e2f0_c8d3_ea21,
            endpgm: 0x1100,
            wave_end: 0x134,
            clear_done: 0xf1c,
            sums_skip: 0x1044,
            counts: false,
        },
    ];

    fn patched_text(c: &Classifier) -> Vec<(usize, String)> {
        let mut code: Vec<u8> = std::iter::repeat_n(S_NOP.to_le_bytes(), c.len / 4).flatten().collect();
        code[c.endpgm..c.endpgm + 4].copy_from_slice(&0xBF81_0000u32.to_le_bytes());
        let rules: Vec<&Code> = CODE.iter().filter(|r| r.len == c.len && r.fnv == c.fnv).collect();
        assert!(!rules.is_empty(), "{:016x}", c.hash);
        for rule in rules {
            assert!(rule.every_host, "{:016x}", c.hash);
            assert!(rule.to <= c.endpgm && rule.to <= c.len);
            assert!(4 * rule.words.len() <= rule.to - rule.from);
            let words = rule.words.iter().copied().chain(std::iter::repeat(S_NOP));
            for (at, word) in (rule.from..rule.to).step_by(4).zip(words) {
                code[at..at + 4].copy_from_slice(&word.to_le_bytes());
            }
        }
        crate::gfx10::decode(&code).unwrap().iter().map(|i| (i.offset, i.text(true))).collect()
    }

    fn has_run(text: &[(usize, String)], run: &[&str]) -> bool {
        text.windows(run.len()).any(|w| w.iter().zip(run).all(|((_, t), want)| t == want))
    }

    #[test]
    fn shadow_classifiers_read_tile_flags_through_u32_views() {
        for c in &CLASSIFIERS {
            assert_eq!(lowering_of(c.hash).uint_buffer, Some((4, 480)), "{:016x}", c.hash);
        }
        assert_eq!(lowering_of(0x6d7fe7745ab9c6d8).uint_buffer, None);
    }

    #[test]
    fn shadow_classifier_thread_zero_is_chosen_from_every_lane_and_dead_waves_stay() {
        for c in &CLASSIFIERS {
            let text = patched_text(c);
            let at = |o: usize| text.iter().find(|(off, _)| *off == o).map(|(_, t)| t.as_str());
            assert_eq!(at(c.wave_end), Some("s_nop 0x0000"), "{:016x}", c.hash);
            let clear = format!("s_cbranch_execz label_{:04X}", c.clear_done);
            let select = [
                "s_or_saveexec_b64 s[0:1], -1",
                "v_cmp_eq_u32 vcc, 0, v0",
                "s_mov_b64 exec, vcc",
                &clear,
            ];
            assert!(has_run(&text, &select), "{:016x}", c.hash);
            let sums = format!("s_cbranch_execz label_{:04X}", c.sums_skip);
            let saved = if c.counts { "s_mov_b64 s[0:1], exec" } else { "s_mov_b64 s[4:5], exec" };
            assert!(has_run(&text, &[saved, "s_mov_b64 exec, vcc", &sums]), "{:016x}", c.hash);
            let masks = text.iter().filter(|(_, t)| t.contains("_saveexec_b64")).count();
            assert_eq!(masks, 1, "{:016x}", c.hash);
        }
    }

    #[test]
    fn shadow_count_kernels_store_only_for_groups_with_a_live_lane() {
        const FLAG: u32 = 784;
        assert!((0..25u32).all(|c| (0..16u32).all(|w| c * 32 + w != FLAG)) && FLAG < 800);
        assert_eq!((64 + 3072, 96 + 3040), (FLAG * 4, FLAG * 4));
        for c in &CLASSIFIERS {
            let text = patched_text(c);
            let end = format!("s_cbranch_execz label_{:04X}", c.endpgm);
            let mark = text.iter().any(|(_, t)| t == "ds_write_b32 v4, v4 offset:3072")
                && text.iter().any(|(_, t)| t == "v_mov_b32 v4, 64");
            let gate = has_run(
                &text,
                &[
                    "ds_read_b32 v0, v1 offset:3040",
                    "s_waitcnt lgkmcnt(0)",
                    "v_cmpx_ne_u32 exec, 0, v0",
                    &end,
                ],
            );
            assert_eq!((mark, gate), (c.counts, c.counts), "{:016x}", c.hash);
        }
    }
}
