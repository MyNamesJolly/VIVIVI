//! Clean-up of a finished module before it is written: the lowering emits
//! one instruction after another as the console code names them, and
//! nothing stands between it and the driver's compiler. Every pass here is
//! exact: the module computes the same values and has the same effects for
//! every input.
//!
//! - [`DEAD`]: instructions without an effect whose result nothing reads
//!   are left out (the lowering computes every dword of every register a
//!   console instruction writes; a guarded write reads the register's old
//!   value whether anything reads the new one or not).
//! - [`FOLD`]: integer arithmetic on constants is done here, and identities
//!   (`x + 0`, `x & -1`, a select between a value and itself, a cast there
//!   and back, a join of one value) give their operand. Float arithmetic is
//!   left alone: `x + 0.0` and `x * 1.0` are not `x` for every `x`.
//! - [`REUSE`]: an instruction without an effect whose operands are those
//!   of an earlier one that every path to it has run gives that one's
//!   result (a descriptor handle made again in each block, an index clamped
//!   again, a register read as a float again).
//! - [`FACTS`]: in the blocks only one side of a branch leads to, the
//!   branch's condition is that side's constant, and so is what the
//!   condition was made of (both terms of an `and` that held, the opposite
//!   comparison). The lowering branches on a lane's condition and then
//!   guards each instruction behind the branch with the same condition.
//! - [`LOADS`]: within a block, a read of the same place as an earlier read
//!   gives that one's result while no store, atomic, barrier or other call
//!   with an effect stands between them (another thread's unsynchronised
//!   store may fall between any two reads or before both: the title's code
//!   cannot tell which).
//! - [`FIXED`]: a read of a buffer the program cannot change gives the
//!   result of the same read in a block above it (one every path to it has
//!   run), as a value without an effect does: in a program that stores to
//!   no buffer, every buffer read; in any program, the reads of the host's
//!   own tables (the lists of view slots, the views' shifts and strides).
//!   The handles and bounds made from a slot so read are then one value
//!   for [`REUSE`]. A read whose first place is inside a branch or a loop
//!   stays there. Not by the view's kind alone: a program can hold a
//!   writable view of memory its read-only views lie in (one of the whole
//!   graphics heap, where its constants are).
//! - [`BLOCKS`]: a block whose only way in is another block's only way out
//!   is joined to that block, and an empty block with one way out is left
//!   out of the paths through it. No instruction moves past a
//!   branch and none is added, so the same instructions run for the same
//!   lanes in the same order. The lowering opens a block at every console
//!   label and around every guard, and many only pass control on; AMD's
//!   compiler (RX 6800 XT) carries hundreds of values of its own round a
//!   loop made of such blocks (the title's local-lights march,
//!   6697dff15287e544: 22,930 instructions and 3,680 bytes of spill a lane
//!   as lowered, 14,958 and 1,488 with the blocks joined).
//! - [`CALLS`]: a bit reversal or a bit count of an integer constant is
//!   that number (the console code makes a mask as the reversal of a small
//!   constant, `v_bfrev_b32 4` for bit 29, in each place that tests it; the
//!   card's compiler keeps the call and every test of the mask behind it:
//!   86 such calls and 359 tests in the tiled deferred lighting program).
//! - [`CARRIED`] (with [`BLOCKS`]): an empty block is left out of the
//!   paths through it where it has joins too, if only the joins of the
//!   block after read them: those take what each way in brought. As with
//!   [`BLOCKS`], no instruction moves and none is added. The title's tile
//!   classification (39f0e9aeb156a61c, about 1 ms a frame on the RX 6800
//!   XT) is chains of tests whose sides meet in such blocks: 123,534
//!   instructions as joined by [`BLOCKS`] alone, two thirds of them copies
//!   between its blocks; 98,723 with this. (DXC's `-simplifycfg` on top
//!   gets 96,793; it also makes one test of two in a row with a side in
//!   common, which moves the second block's instructions in front of the
//!   first test. Tried here, that took 344 instructions more off this
//!   program and added some to others: left out.)
//!
//! Which passes run is `emit::shader_opt()` (`VIVIVI_SHADER_OPT`), part of
//! the translation and so of the shader cache's key.

use std::collections::HashMap;

use super::{
    Attr, Bin, Cast, Const, Func, MdDef, Module, Op, Term, Ty, TypeDef, V, for_each_operand, pred,
    successors,
};
use crate::emit::shader::{ROOT_CBV_SPACE, SLOT_MEMORY, SLOT_SHIFTS, SLOT_STRIDES, SLOT_TABLES};

/// Dead-code elimination.
pub const DEAD: u32 = 1;
/// Constants folded, identities removed.
pub const FOLD: u32 = 2;
/// One instruction for one value.
pub const REUSE: u32 = 4;
/// What a branch taken says about its condition.
pub const FACTS: u32 = 8;
/// One read for one place within a block, while nothing is stored.
pub const LOADS: u32 = 16;
/// One read for one place of a buffer the program cannot change, over the
/// blocks above it.
pub const FIXED: u32 = 64;
/// Not a pass over the module: the lowering of a first-lane read in a
/// wave64 program run as two host waves skips the exchange that asks which
/// half has a lane where every lane is in EXEC (`lower.rs`,
/// `v_readfirstlane_b32`).
pub const FIRST: u32 = 32;
/// Blocks that only pass control on are joined to their neighbours.
pub const BLOCKS: u32 = 128;
/// With [`BLOCKS`]: empty blocks with joins go too.
pub const CARRIED: u32 = 256;
/// Integer built-ins of constants are done here.
pub const CALLS: u32 = 512;
/// Translator v2's lane bits (`emit::v2`): `x & !x` is false, `x | !x` true, `!!x` is `x`, an integer
/// compared with itself is the comparison's answer. Only for programs v2 translated (not in [`MODULE`]),
/// so every other program's translation stays as it was.
pub const LANES: u32 = 1024;
/// D2-1: barrier necessity and uniform-reachability refinement (compute & mesh).
pub const BARRIER: u32 = 2048;
/// D2-2: proof-based LDS index range analysis and bounds-check elimination.
pub const LDSRANGE: u32 = 4096;
/// D2-3: wave64 split-wave uniform specialization and cross-half exchange elimination.
pub const WAVESPLIT: u32 = 8192;
/// D2-4: occupancy-capped descriptor hoisting and adjacent/out-of-order scalar SRV load merging.
pub const DESCHOIST: u32 = 16384;
/// D2-5: effect-aware memory-barrier coalescing.
pub const MEMFENCE: u32 = 32768;
/// All D2 exact lifting passes (gated by `VIVIVI_SHADER_D2`, default ON; `=0` disables).
pub const D2: u32 = BARRIER | LDSRANGE | WAVESPLIT | DESCHOIST | MEMFENCE;
/// The passes over the module.
pub const MODULE: u32 = DEAD | FOLD | REUSE | FACTS | LOADS | FIXED | BLOCKS | CARRIED | CALLS;
/// Every pass.
pub const ALL: u32 = MODULE | FIRST;

const RAW_RUN_LIMIT: u64 = 0x7FFF_FFB0;

/// Structural metadata supplied by `Shader::finish` to D2 module passes.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct OptContext {
    pub is_compute: bool,
    pub is_mesh: bool,
    pub threads: Option<[u32; 3]>,
    pub wave_size: Option<u32>,
    pub host_wave: u32,
    pub title_lds_dwords: u32,
    pub total_lds_dwords: u32,
}

/// What the instructions a module writes use, of the features a shader
/// declares by flag (the validator's "flags must match usage").
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Usage {
    /// A wave or quad operation.
    pub wave_ops: bool,
    /// A 64-bit integer, as a result or an operand.
    pub int64: bool,
    /// A typed load of several components from a UAV.
    pub typed_uav_loads: bool,
    /// A handle from the view heap.
    pub heap_views: bool,
    /// A handle from the sampler heap.
    pub heap_samplers: bool,
    /// A 64-bit atomic.
    pub atomic64: bool,
}

/// What makes two instructions without an effect the same value.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Key {
    Bin(u8, V, V),
    Cast(u8, Ty, V),
    Cmp(u8, V, V),
    Select(V, V, V),
    Extract(V, u32),
    Call(u32, Vec<V>),
    Gep(Ty, V, Vec<V>),
    Load(V),
}

/// The blocks reached from the entry, each after the blocks that dominate
/// it, and each block's children in the dominator tree.
mod bounded_loops;
mod half_lanes;
mod loop_guard_break;
mod phi_forwarders;

pub(super) struct Tree {
    pub(super) order: Vec<usize>,
    pub(super) rpo: Vec<usize>,
    pub(super) idom: Vec<usize>,
    pub(super) children: Vec<Vec<usize>>,
    /// Per block: the reached blocks that branch to it, once per edge.
    pub(super) preds: Vec<Vec<usize>>,
}

impl Tree {
    pub(super) fn dominates(&self, a: usize, b: usize) -> bool {
        dominates(&self.idom, a, b)
    }
}

/// Whether block `a` dominates block `b` in the dominator tree `idom`.
pub(super) fn dominates(idom: &[usize], a: usize, mut b: usize) -> bool {
    if a == usize::MAX || b == usize::MAX || idom.get(b).copied().unwrap_or(usize::MAX) == usize::MAX {
        return false;
    }
    loop {
        if b == a {
            return true;
        }
        let up = idom[b];
        if up == usize::MAX || up == b {
            return false;
        }
        b = up;
    }
}

/// The comparison that holds exactly when `p` does not (floats 0-15,
/// integers 32-41).
fn opposite(p: u8) -> u8 {
    match p {
        0..=15 => 15 - p,
        pred::EQ => pred::NE,
        pred::NE => pred::EQ,
        pred::IUGT => pred::IULE,
        pred::IULE => pred::IUGT,
        pred::IUGE => pred::IULT,
        pred::IULT => pred::IUGE,
        pred::SGT => pred::SLE,
        pred::SLE => pred::SGT,
        pred::SGE => pred::SLT,
        _ => pred::SGE,
    }
}

/// What holds in the block being walked: values that are a known bit there,
/// and comparisons (by their operands) with a known outcome.
#[derive(Default)]
struct Facts {
    bits: HashMap<V, bool>,
    compares: HashMap<(u8, V, V), bool>,
}

/// The facts a block added, to forget when its part of the tree is done.
#[derive(Default)]
struct Learned {
    bits: Vec<V>,
    compares: Vec<(u8, V, V)>,
}

pub(super) fn mask(bits: u32) -> u64 {
    if bits >= 64 { !0 } else { (1 << bits) - 1 }
}

/// `x` of `bits` bits as a signed number.
fn signed(bits: u32, x: u64) -> i64 {
    if bits < 64 && x >> (bits - 1) & 1 != 0 {
        (x | !mask(bits)) as i64
    } else {
        x as i64
    }
}

/// What `v` stands for after the replacements so far.
pub(super) fn resolve(repl: &[Option<V>], mut v: V) -> V {
    while let V::Inst(i) = v {
        match repl[i as usize] {
            Some(r) => v = r,
            None => break,
        }
    }
    v
}

/// Whether `op` reads a value `f` holds for.
fn reads(op: &Op, mut f: impl FnMut(V) -> bool) -> bool {
    match op {
        Op::Bin(_, a, b) | Op::Cmp(_, a, b) | Op::Store(a, b) | Op::AtomicRmw(_, a, b) => f(*a) || f(*b),
        Op::Cast(_, v) | Op::Extract(v, _) | Op::Load(v) => f(*v),
        Op::Select(a, b, c) | Op::CmpXchg(a, b, c) => f(*a) || f(*b) || f(*c),
        Op::Call(_, args) => args.iter().any(|&v| f(v)),
        Op::Phi(inc) => inc.iter().any(|x| f(x.0)),
        Op::Gep(_, p, idx) => f(*p) || idx.iter().any(|&v| f(v)),
    }
}

/// Replaces every value `op` reads by `f` of it.
pub(super) fn map_operands(op: &mut Op, mut f: impl FnMut(V) -> V) {
    match op {
        Op::Bin(_, a, b) | Op::Cmp(_, a, b) | Op::Store(a, b) | Op::AtomicRmw(_, a, b) => {
            *a = f(*a);
            *b = f(*b);
        }
        Op::Cast(_, v) | Op::Extract(v, _) | Op::Load(v) => *v = f(*v),
        Op::Select(a, b, c) | Op::CmpXchg(a, b, c) => {
            *a = f(*a);
            *b = f(*b);
            *c = f(*c);
        }
        Op::Call(_, args) => args.iter_mut().for_each(|a| *a = f(*a)),
        Op::Phi(inc) => inc.iter_mut().for_each(|x| x.0 = f(x.0)),
        Op::Gep(_, p, idx) => {
            *p = f(*p);
            idx.iter_mut().for_each(|i| *i = f(*i));
        }
    }
}

/// What a call does besides returning its result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Effect {
    /// Nothing, and the result depends on the arguments alone for the whole
    /// run of the shader (arithmetic, handles, inputs, constant buffers,
    /// resource sizes).
    Pure,
    /// Nothing, but the result depends on memory a store may change
    /// (buffer and texture reads).
    Reads,
    /// Nothing, but the result depends on which lanes run the instruction
    /// (wave and quad operations).
    Lanes,
    /// Stores, atomics, barriers, outputs, discards: always kept.
    Writes,
}

pub(super) fn effect(f: &Func) -> Effect {
    let name = f.name.strip_prefix("dx.op.").unwrap_or(&f.name);
    match f.attr {
        Some(Attr::ReadNone) => Effect::Pure,
        // A shader cannot write a constant buffer or resize a resource.
        Some(Attr::ReadOnly)
            if name.starts_with("cbufferLoadLegacy")
                || name.starts_with("getDimensions")
                || name == "waveGetLaneIndex"
                || name == "waveGetLaneCount" =>
        {
            Effect::Pure
        }
        Some(Attr::ReadOnly) if name.starts_with("wave") => Effect::Lanes,
        Some(Attr::ReadOnly) => Effect::Reads,
        // Declared with the attribute of calls that have effects, and have
        // none: they read the other lanes' values.
        _ if name == "waveGetLaneIndex" || name == "waveGetLaneCount" => Effect::Pure,
        _ if name.starts_with("wave") || name.starts_with("quad") => Effect::Lanes,
        _ => Effect::Writes,
    }
}

impl Module {
    /// Runs the clean-up passes named in `passes` ([`ALL`]: every one).
    #[cfg(test)]
    pub(crate) fn optimise(&mut self, passes: u32) {
        self.optimise_with(passes, &OptContext::default());
    }

    /// Runs clean-up passes plus any requested D2 lifting passes (`D2`, enabled
    /// by default via `VIVIVI_SHADER_D2`).
    pub(crate) fn optimise_with(&mut self, passes: u32, ctx: &OptContext) {
        let reuse_on = crate::emit::shader_reuse_on();
        if passes & (FOLD | REUSE | FACTS | LOADS | FIXED | CALLS) != 0 {
            // Values merged in one round can make two joins the same in
            // the next (a loop's registers that only go round), and a
            // branch that goes one way leaves blocks with one way in.
            for _ in 0..4 {
                let mut changed = self.merge(passes);
                if passes & FOLD != 0 {
                    changed |= self.prune();
                }
                if !changed {
                    break;
                }
            }
            if reuse_on && passes & REUSE != 0 && super::reuse::descriptors(self) {
                self.merge(passes);
            }
        }
        if passes & LANES != 0 {
            self.unnegate_branches();
        }
        if passes & (FOLD | DEAD) == (FOLD | DEAD)
            && !self.blocks.is_empty()
            && crate::emit::half_lanes_on()
            && self.split_f16x2_joins()
        {
            self.merge(passes);
        }
        if reuse_on && passes & LOADS != 0 && passes & DEAD != 0 {
            self.drop_dead();
            super::reuse::raw_loads(self);
            if passes & (REUSE | FIXED) != 0 {
                self.merge(passes & (REUSE | FIXED));
            }
        }
        if passes & D2 != 0 {
            let mut d2_changed = false;
            if passes & WAVESPLIT != 0 {
                d2_changed |= self.pass_wavesplit(ctx);
            }
            if passes & LDSRANGE != 0 {
                d2_changed |= self.pass_ldsrange(ctx);
            }
            if passes & DESCHOIST != 0 {
                d2_changed |= self.pass_deschoist(ctx);
            }
            if passes & BARRIER != 0 {
                d2_changed |= self.pass_barrier(ctx);
            }
            if passes & MEMFENCE != 0 {
                d2_changed |= self.pass_memfence(ctx);
            }
            if d2_changed && passes & (FOLD | REUSE | FACTS | LOADS | FIXED | CALLS) != 0 {
                for _ in 0..4 {
                    let mut changed = self.merge(passes);
                    if passes & FOLD != 0 {
                        changed |= self.prune();
                    }
                    if !changed {
                        break;
                    }
                }
            }
        }
        if crate::emit::load_vec_on() {
            self.optimize_raw_loads_and_alignment(passes);
        }
        if passes & DEAD != 0 {
            if passes & D2 != 0 && passes & (FIXED | FOLD) == (FIXED | FOLD) && !self.blocks.is_empty() {
                self.pass_compare_cascade_lut();
                if ctx.is_compute {
                    self.fold_vote_lut();
                }
            }
            self.drop_dead();
        }
        // Last: a branch that goes one way and the instructions nothing
        // reads leave blocks that only pass control on.
        if passes & BLOCKS != 0 && self.join(passes & CARRIED != 0) {
            // Joining sequential blocks exposes new intra-block CSE / folding
            // opportunities and removes single-entry phis.
            let mut post_changed = false;
            if passes & (FOLD | REUSE | FACTS | LOADS | FIXED | CALLS) != 0 {
                post_changed |= self.merge(passes);
            }
            if post_changed {
                if passes & FOLD != 0 {
                    self.prune();
                }
                if passes & LANES != 0 {
                    self.unnegate_branches();
                }
                if passes & (FOLD | DEAD) == (FOLD | DEAD)
                    && !self.blocks.is_empty()
                    && crate::emit::half_lanes_on()
                    && self.split_f16x2_joins()
                {
                    self.merge(passes);
                }
            }
            let lv_changed = if crate::emit::load_vec_on() {
                self.optimize_raw_loads_and_alignment(passes)
            } else {
                false
            };
            if (post_changed || lv_changed) && passes & DEAD != 0 {
                self.drop_dead();
            }
            if post_changed {
                self.join(passes & CARRIED != 0);
            }
        }
        if passes & (FOLD | DEAD) == (FOLD | DEAD)
            && !self.blocks.is_empty()
            && crate::emit::phi_forwarders_on()
        {
            self.fold_phi_forwarders();
        }
    }

    /// [`BLOCKS`]: joins a block to the one block that leads to it when
    /// that block leads nowhere else, and takes an empty block with one way
    /// out from the paths through it. Returns whether a block
    /// went. The blocks that went are left empty and unreached (they are
    /// not written).
    ///
    /// Nothing is computed elsewhere or under another condition: a joined
    /// block ran exactly when the block before it did, and an empty block
    /// ran nothing. A join of the joined block had one value, which stands
    /// for it; the joins of the blocks after name the block that now leads
    /// to them.
    #[cfg(test)]
    pub(super) fn join_blocks(&mut self) -> bool {
        self.join(false)
    }

    /// [`Self::join_blocks`], with [`CARRIED`] where `more`.
    pub(super) fn join(&mut self, more: bool) -> bool {
        let n = self.blocks.len();
        if n == 0 {
            return false;
        }
        let reached = self.reached();
        // Per block: the reached blocks that branch to it, once per edge.
        let mut preds: Vec<Vec<usize>> = vec![Vec::new(); n];
        for b in (0..n).filter(|&b| reached[b]) {
            for &s in successors(self.blocks[b].term).iter() {
                preds[s].push(b);
            }
        }
        let mut gone = vec![false; n];
        let mut repl: Vec<Option<V>> = vec![None; self.insts.len()];
        let mut any = false;
        let mut again = true;
        while again {
            again = false;
            for b in 0..n {
                if !reached[b] || gone[b] {
                    continue;
                }
                // `b` leads only to `s`, and only `b` leads to `s`: one block.
                while let Some(Term::Br(s)) = self.blocks[b].term {
                    if s == b || s == 0 || preds[s].len() != 1 {
                        break;
                    }
                    // A join of `s` has `b`'s value alone.
                    let mut values = Vec::with_capacity(self.blocks[s].phis.len());
                    for &p in &self.blocks[s].phis {
                        match &self.insts[p as usize].op {
                            Op::Phi(incoming) => match incoming[..] {
                                [(v, from)] if from == b => values.push((p, v)),
                                _ => break,
                            },
                            _ => break,
                        }
                    }
                    if values.len() != self.blocks[s].phis.len() {
                        break;
                    }
                    for (p, v) in values {
                        repl[p as usize] = Some(v);
                    }
                    let from = std::mem::take(&mut self.blocks[s]);
                    self.blocks[b].body.extend(from.body);
                    self.blocks[b].term = from.term;
                    self.leads_from(&mut preds, s, b, from.term);
                    preds[s].clear();
                    gone[s] = true;
                    again = true;
                    any = true;
                }
            }
            // Lazily compute natural loops on the current CFG only when `more`
            // (`CARRIED`) encounters an empty phi-carrying candidate whose target
            // has other predecessors.
            let mut loops: Option<Vec<Vec<bool>>> = None;
            for e in 1..n {
                if !reached[e] || gone[e] {
                    continue;
                }
                let blk = &self.blocks[e];
                let joins = !blk.phis.is_empty();
                let (Some(Term::Br(t)), true) = (blk.term, blk.body.is_empty() && (more || !joins)) else {
                    continue;
                };
                // Not where a block before leads to `t` already (its two
                // ways there can carry two values to a join of `t`), nor
                // where one leads here by both its sides.
                let ways = &preds[e];
                if t == e
                    || ways.is_empty()
                    || ways.iter().enumerate().any(|(k, &p)| {
                        p == e || ways[..k].contains(&p) || successors(self.blocks[p].term).contains(&t)
                    })
                {
                    continue;
                }
                // Preserve dedicated loop-exit phi blocks (`e` outside a natural loop
                // with a predecessor inside it) when `t` also has a predecessor outside
                // that loop: folding `e` into `t` destroys LoopSimplify/LCSSA dedicated
                // exit form, which causes AMD's RDNA2 D3D12 compiler (`gfx1030`) to
                // miscompile multi-exit loops (e.g. `CSComputeSkinningPedVelocity`,
                // `dd24ff46af3ae6ee`) down to a no-op `s_endpgm`.
                if joins && preds[t].len() > 1 {
                    let loops_ref = loops.get_or_insert_with(|| {
                        let tree = self.dominator_tree();
                        phi_forwarders::natural_loops(&tree)
                    });
                    if loops_ref.iter().any(|body| {
                        !body[e]
                            && ways.iter().any(|&p| body[p])
                            && preds[t].iter().any(|&q| q != e && !body[q])
                    }) {
                        continue;
                    }
                }
                // Its joins are read by the joins of `t` alone, as what `e`
                // brings.
                if joins && !self.only_carried(e, t, &repl, &reached, &gone) {
                    continue;
                }
                // If we mutate the CFG below, invalidate cached natural loops for
                // subsequent candidates in this pass.
                loops = None;
                let ways = std::mem::take(&mut preds[e]);
                for &p in &ways {
                    self.blocks[p].term = match self.blocks[p].term {
                        Some(Term::Br(_)) => Some(Term::Br(t)),
                        Some(Term::CondBr(c, x, y)) => {
                            Some(Term::CondBr(c, if x == e { t } else { x }, if y == e { t } else { y }))
                        }
                        other => other,
                    };
                }
                // `t` is led to from each of them where it was from `e`,
                // with the value `e` brought to its joins.
                let at = preds[t].iter().position(|&from| from == e).expect("a way in");
                preds[t].splice(at..=at, ways.iter().copied());
                let (blocks, insts) = (&self.blocks, &mut self.insts);
                for &j in &blocks[t].phis {
                    let Op::Phi(incoming) = &insts[j as usize].op else { continue };
                    let Some(k) = incoming.iter().position(|&(_, from)| from == e) else { continue };
                    let v = incoming[k].0;
                    // A join of `e`: what each way in brought to it.
                    let brought: Vec<(V, usize)> = match resolve(&repl, v) {
                        V::Inst(i) if blocks[e].phis.contains(&i) => {
                            let Op::Phi(own) = &insts[i as usize].op else { unreachable!("a join") };
                            ways.iter()
                                .map(|&p| (own.iter().find(|x| x.1 == p).expect("a value a way in").0, p))
                                .collect()
                        }
                        _ => ways.iter().map(|&p| (v, p)).collect(),
                    };
                    if let Op::Phi(incoming) = &mut insts[j as usize].op {
                        incoming.splice(k..=k, brought);
                    }
                }
                self.blocks[e].term = None;
                gone[e] = true;
                again = true;
                any = true;
            }
        }
        if !any {
            return false;
        }
        for blk in &mut self.blocks {
            if let Some(Term::CondBr(c, t, f)) = blk.term {
                blk.term = Some(Term::CondBr(resolve(&repl, c), t, f));
            }
        }
        let (blocks, insts) = (&self.blocks, &mut self.insts);
        for blk in blocks {
            for &i in blk.phis.iter().chain(&blk.body) {
                map_operands(&mut insts[i as usize].op, |v| resolve(&repl, v));
            }
        }
        true
    }

    /// The blocks `term` leads to are led to from `new` where they were from
    /// `old`: in the lists of ways in, and in their joins.
    fn leads_from(&mut self, preds: &mut [Vec<usize>], old: usize, new: usize, term: Option<Term>) {
        let (blocks, insts) = (&self.blocks, &mut self.insts);
        let succs = successors(term);
        for (k, &t) in succs.iter().enumerate() {
            // Both sides one block: its joins are renamed once.
            if succs[..k].contains(&t) {
                continue;
            }
            for from in preds[t].iter_mut().filter(|from| **from == old) {
                *from = new;
            }
            for &p in &blocks[t].phis {
                if let Op::Phi(incoming) = &mut insts[p as usize].op {
                    for (_, from) in incoming.iter_mut().filter(|(_, from)| *from == old) {
                        *from = new;
                    }
                }
            }
        }
    }

    /// Whether the joins of `e` are read only by the joins of `t`, as the
    /// value `e` brings (so not by a join of `e` either).
    fn only_carried(&self, e: usize, t: usize, repl: &[Option<V>], reached: &[bool], gone: &[bool]) -> bool {
        let own = &self.blocks[e].phis;
        let is_own = |v: V| matches!(resolve(repl, v), V::Inst(i) if own.contains(&i));
        for (b, blk) in self.blocks.iter().enumerate() {
            if !reached[b] || gone[b] {
                continue;
            }
            if let Some(Term::CondBr(c, _, _)) = blk.term
                && is_own(c)
            {
                return false;
            }
            if blk.body.iter().any(|&i| reads(&self.insts[i as usize].op, is_own)) {
                return false;
            }
            for &i in &blk.phis {
                let Op::Phi(incoming) = &self.insts[i as usize].op else { continue };
                if incoming.iter().any(|&(v, from)| is_own(v) && !(b == t && from == e)) {
                    return false;
                }
            }
        }
        true
    }

    /// Per function: what a call of it does.
    pub(super) fn effects(&self) -> Vec<Effect> {
        self.funcs.iter().map(effect).collect()
    }

    /// The blocks reached from the entry.
    pub(super) fn reached(&self) -> Vec<bool> {
        let mut seen = vec![false; self.blocks.len()];
        if self.blocks.is_empty() {
            return seen;
        }
        let mut stack = vec![0usize];
        seen[0] = true;
        while let Some(b) = stack.pop() {
            for &s in successors(self.blocks[b].term).iter() {
                if !seen[s] {
                    seen[s] = true;
                    stack.push(s);
                }
            }
        }
        seen
    }

    pub(super) fn dominator_tree(&self) -> Tree {
        let n = self.blocks.len();
        let succs = |b: usize| successors(self.blocks[b].term);
        // Reverse postorder, as `write` lays the blocks out.
        let mut seen = vec![false; n];
        let mut post = Vec::new();
        let mut stack = vec![(0usize, 0usize)];
        seen[0] = true;
        while let Some(top) = stack.last_mut() {
            let (b, k) = *top;
            top.1 += 1;
            match succs(b).get(k) {
                Some(&s) if !seen[s] => {
                    seen[s] = true;
                    stack.push((s, 0));
                }
                Some(_) => {}
                None => {
                    post.push(b);
                    stack.pop();
                }
            }
        }
        post.reverse();
        let order = post;
        let mut number = vec![usize::MAX; n];
        for (k, &b) in order.iter().enumerate() {
            number[b] = k;
        }
        let mut preds = vec![Vec::new(); n];
        for &b in &order {
            for &s in succs(b).iter() {
                preds[s].push(b);
            }
        }
        // Immediate dominators (Cooper, Harvey and Kennedy's iteration).
        let mut idom = vec![usize::MAX; n];
        idom[0] = 0;
        let mut changed = true;
        while changed {
            changed = false;
            for &b in &order[1..] {
                let mut new = usize::MAX;
                for &p in &preds[b] {
                    if idom[p] == usize::MAX {
                        continue;
                    }
                    if new == usize::MAX {
                        new = p;
                        continue;
                    }
                    let (mut x, mut y) = (p, new);
                    while x != y {
                        while number[x] > number[y] {
                            x = idom[x];
                        }
                        while number[y] > number[x] {
                            y = idom[y];
                        }
                    }
                    new = x;
                }
                if idom[b] != new {
                    idom[b] = new;
                    changed = true;
                }
            }
        }
        let mut children = vec![Vec::new(); n];
        for &b in &order[1..] {
            children[idom[b]].push(b);
        }
        Tree {
            order,
            rpo: number,
            idom,
            children,
            preds,
        }
    }

    /// Notes that `v` (an i1) is `holds` in the block being walked, and what
    /// follows from it for the values `v` was made of.
    fn learn(&self, v: V, holds: bool, facts: &mut Facts, learned: &mut Learned, depth: u32) {
        let V::Inst(i) = v else { return };
        if facts.bits.contains_key(&v) {
            return;
        }
        facts.bits.insert(v, holds);
        learned.bits.push(v);
        if depth == 0 {
            return;
        }
        match self.insts[i as usize].op {
            // Both terms of an `and` that holds hold; neither of an `or`
            // that does not.
            Op::Bin(Bin::And, a, b) if holds => {
                self.learn(a, true, facts, learned, depth - 1);
                self.learn(b, true, facts, learned, depth - 1);
            }
            Op::Bin(Bin::Or, a, b) if !holds => {
                self.learn(a, false, facts, learned, depth - 1);
                self.learn(b, false, facts, learned, depth - 1);
            }
            Op::Bin(Bin::Xor, a, b) => {
                let (x, k) = match (self.int_k(a), self.int_k(b)) {
                    (None, Some((1, k))) => (a, k),
                    (Some((1, k)), None) => (b, k),
                    _ => return,
                };
                self.learn(x, holds != (k != 0), facts, learned, depth - 1);
            }
            // The opposite comparison of the same operands.
            Op::Cmp(p, a, b) => {
                let key = (opposite(p), a, b);
                if let std::collections::hash_map::Entry::Vacant(e) = facts.compares.entry(key) {
                    e.insert(!holds);
                    learned.compares.push(key);
                }
            }
            _ => {}
        }
    }

    pub(super) fn int_bits(&self, ty: Ty) -> Option<u32> {
        match self.types[ty.0 as usize] {
            TypeDef::Int(bits) => Some(bits),
            _ => None,
        }
    }

    /// An integer constant's width and value (the bits of that width).
    pub(super) fn int_k(&self, v: V) -> Option<(u32, u64)> {
        let V::Const(i) = v else { return None };
        let (ty, Const::Int(x)) = &self.consts[i as usize] else {
            return None;
        };
        let bits = self.int_bits(*ty)?;
        Some((bits, *x as u64 & mask(bits)))
    }

    /// The value of a 32-bit float constant, given directly or as a bitcast of an `i32` constant.
    pub(super) fn float_k(&self, v: V) -> Option<f32> {
        self.float_bits(v).map(f32::from_bits)
    }

    /// The constant `x` of the integer type `ty`, kept sign-extended as
    /// [`Module::i32`] and [`Module::bool`] keep theirs.
    fn k(&mut self, ty: Ty, bits: u32, x: u64) -> V {
        self.int_const(ty, signed(bits, x & mask(bits)))
    }

    /// [`CALLS`]: the value of call `i` if it is an integer built-in of a
    /// constant whose result is the same number on every host: the bits
    /// reversed (`Bfrev`), the bits counted (`Countbits`). The first-bit
    /// built-ins and every float one are left to the host.
    fn call_of_constants(&mut self, i: u32) -> Option<V> {
        let ty = self.insts[i as usize].ty;
        let Op::Call(f, args) = &self.insts[i as usize].op else {
            return None;
        };
        let &[opcode, x] = &args[..] else { return None };
        let name = self.funcs[*f as usize].name.as_str();
        let ((32, opcode), (32, x)) = (self.int_k(opcode)?, self.int_k(x)?) else {
            return None;
        };
        let x = x as u32;
        let r = match (name, opcode) {
            ("dx.op.unary.i32", 30) => x.reverse_bits(),
            ("dx.op.unaryBits.i32", 31) => x.count_ones(),
            _ => return None,
        };
        (self.int_bits(ty) == Some(32)).then(|| self.k(ty, 32, r as u64))
    }

    /// The value instruction `i` is known to have without it, if any: a
    /// constant or an earlier value. May instead give `i` simpler operands
    /// (`changed` says so).
    /// [`LANES`]: a branch on `x ^ true` branches on `x` the other way round. AMD's driver (RX 6800 XT)
    /// gave other results for programs whose only change was such a branch (4518151afe8c6c09,
    /// 369cbe906ea72764: v2's lane bits fold to a negation there); today's lowering never makes one.
    fn unnegate_branches(&mut self) {
        for b in 0..self.blocks.len() {
            let Some(Term::CondBr(c, t, f)) = self.blocks[b].term else { continue };
            let V::Inst(i) = c else { continue };
            let Op::Bin(Bin::Xor, x, k) = self.insts[i as usize].op else { continue };
            if self.int_bits(self.insts[i as usize].ty) != Some(1) {
                continue;
            }
            let x = match (self.int_k(k), self.int_k(x)) {
                (Some((1, 1)), _) => x,
                (_, Some((1, 1))) => k,
                _ => continue,
            };
            self.blocks[b].term = Some(Term::CondBr(x, f, t));
        }
    }

    /// [`LANES`]: the identities of one-bit values (and of an integer compared with itself) that v2's
    /// lane bits make.
    fn lane_identity(&mut self, i: u32) -> Option<V> {
        let ty = self.insts[i as usize].ty;
        // `x ^ true` (not) of `v`, if it is one
        let not_of = |m: &Self, v: V| -> Option<V> {
            let V::Inst(j) = v else { return None };
            match m.insts.get(j as usize)?.op {
                Op::Bin(Bin::Xor, x, t) if m.int_k(t).is_some_and(|k| k == (1, 1)) => Some(x),
                Op::Bin(Bin::Xor, t, x) if m.int_k(t).is_some_and(|k| k == (1, 1)) => Some(x),
                _ => None,
            }
        };
        match self.insts[i as usize].op {
            Op::Bin(op @ (Bin::And | Bin::Or), a, b) if self.int_bits(ty) == Some(1) => {
                let opposite = not_of(self, a) == Some(b) || not_of(self, b) == Some(a);
                opposite.then(|| self.k(ty, 1, u64::from(op == Bin::Or)))
            }
            Op::Bin(Bin::Xor, _, _) if self.int_bits(ty) == Some(1) => {
                let V::Inst(_) = V::Inst(i) else { return None };
                let x = not_of(self, V::Inst(i))?;
                not_of(self, x)
            }
            Op::Cmp(p, a, b) if a == b && (pred::EQ..=pred::SLE).contains(&p) => {
                let holds = matches!(p, pred::EQ | pred::IUGE | pred::IULE | pred::SGE | pred::SLE);
                let one = self.int_bits_of_bool();
                Some(self.k(one, 1, u64::from(holds)))
            }
            _ => None,
        }
    }

    fn int_bits_of_bool(&mut self) -> Ty {
        self.int(1)
    }

    fn simplify(&mut self, i: u32, changed: &mut bool, passes: u32) -> Option<V> {
        let ty = self.insts[i as usize].ty;
        if passes & LANES != 0
            && let Some(v) = self.lane_identity(i)
        {
            return Some(v);
        }
        match self.insts[i as usize].op {
            Op::Bin(op, a, b) => {
                // Floats: `x + 0.0`, `x * 1.0` and the like are not `x` for
                // every `x` (a negative zero, a signalling NaN).
                let bits = self.int_bits(ty)?;
                let (ka, kb) = (self.int_k(a).map(|k| k.1), self.int_k(b).map(|k| k.1));
                let all = mask(bits);
                if let (Some(x), Some(y)) = (ka, kb) {
                    // A shift by the width or more and a division by zero
                    // have no defined result: left as they are.
                    let amount = u32::try_from(y).ok().filter(|&y| y < bits);
                    let r = match op {
                        Bin::Add => x.wrapping_add(y),
                        Bin::Sub => x.wrapping_sub(y),
                        Bin::Mul => x.wrapping_mul(y),
                        Bin::And => x & y,
                        Bin::Or => x | y,
                        Bin::Xor => x ^ y,
                        Bin::Shl => x << amount?,
                        Bin::LShr => x >> amount?,
                        Bin::AShr => (signed(bits, x) >> amount?) as u64,
                        Bin::UDiv if y != 0 => x / y,
                        Bin::URem if y != 0 => x % y,
                        _ => return None,
                    };
                    return Some(self.k(ty, bits, r));
                }
                match (op, ka, kb) {
                    (
                        Bin::Add | Bin::Sub | Bin::Or | Bin::Xor | Bin::Shl | Bin::LShr | Bin::AShr,
                        _,
                        Some(0),
                    ) => return Some(a),
                    (Bin::Add | Bin::Or | Bin::Xor, Some(0), _) => return Some(b),
                    (Bin::Mul | Bin::UDiv, _, Some(1)) => return Some(a),
                    (Bin::Mul, Some(1), _) => return Some(b),
                    (Bin::Mul | Bin::And, _, Some(0)) => return Some(b),
                    (Bin::Mul | Bin::And, Some(0), _) => return Some(a),
                    (Bin::And, _, Some(m)) if m == all => return Some(a),
                    (Bin::And, Some(m), _) if m == all => return Some(b),
                    (Bin::Or, _, Some(m)) if m == all => return Some(b),
                    (Bin::Or, Some(m), _) if m == all => return Some(a),
                    (Bin::And | Bin::Or, _, _) if a == b => return Some(a),
                    (Bin::Sub | Bin::Xor, _, _) if a == b => return Some(self.k(ty, bits, 0)),
                    _ => {}
                }
                // Power-of-2 integer strength reduction: Mul -> Shl, UDiv -> LShr, URem -> And.
                if let Some(y) = kb
                    && y > 1
                    && y.is_power_of_two()
                {
                    let shift = y.trailing_zeros();
                    if shift < bits {
                        match op {
                            Bin::Mul => {
                                let ksh = self.k(ty, bits, u64::from(shift));
                                self.insts[i as usize].op = Op::Bin(Bin::Shl, a, ksh);
                                *changed = true;
                                return None;
                            }
                            Bin::UDiv => {
                                let ksh = self.k(ty, bits, u64::from(shift));
                                self.insts[i as usize].op = Op::Bin(Bin::LShr, a, ksh);
                                *changed = true;
                                return None;
                            }
                            Bin::URem => {
                                let km = self.k(ty, bits, y - 1);
                                self.insts[i as usize].op = Op::Bin(Bin::And, a, km);
                                *changed = true;
                                return None;
                            }
                            _ => {}
                        }
                    }
                }
                // Constant reassociation: (x op c1) op c2 -> x op (c1 op c2) for Add/And/Or/Xor.
                if let Some(c2) = kb
                    && matches!(op, Bin::Add | Bin::And | Bin::Or | Bin::Xor)
                    && let V::Inst(ai) = a
                    && let Op::Bin(op1, x, y1) = self.insts[ai as usize].op
                    && op1 == op
                {
                    let (inner_x, c1) = if let Some((_, k1)) = self.int_k(y1) {
                        (x, Some(k1))
                    } else if let Some((_, k1)) = self.int_k(x) {
                        (y1, Some(k1))
                    } else {
                        (x, None)
                    };
                    if let Some(c1) = c1 {
                        let comb = match op {
                            Bin::Add => c1.wrapping_add(c2) & all,
                            Bin::And => c1 & c2,
                            Bin::Or => c1 | c2,
                            Bin::Xor => c1 ^ c2,
                            _ => unreachable!(),
                        };
                        if matches!(op, Bin::And) && comb == 0 {
                            return Some(self.k(ty, bits, 0));
                        }
                        if matches!(op, Bin::Or) && comb == all {
                            return Some(self.k(ty, bits, all));
                        }
                        if (matches!(op, Bin::Add | Bin::Or | Bin::Xor) && comb == 0)
                            || (matches!(op, Bin::And) && comb == all)
                        {
                            return Some(inner_x);
                        }
                        let kc = self.k(ty, bits, comb);
                        self.insts[i as usize].op = Op::Bin(op, inner_x, kc);
                        *changed = true;
                        return None;
                    }
                }
                // Shift-pair simplification:
                // LShr(Shl(x, k), k) -> And(x, mask(bits - k));
                // Shl(LShr(x, k), k) -> And(x, !mask(k)).
                if let Some(k2) = kb
                    && k2 > 0
                    && k2 < u64::from(bits)
                    && matches!(op, Bin::LShr | Bin::Shl)
                    && let V::Inst(ai) = a
                    && let Op::Bin(op1, x, y1) = self.insts[ai as usize].op
                    && let Some((_, k1)) = self.int_k(y1)
                {
                    if op == Bin::LShr && op1 == Bin::Shl && k1 == k2 {
                        let km = self.k(ty, bits, mask(bits - k2 as u32));
                        self.insts[i as usize].op = Op::Bin(Bin::And, x, km);
                        *changed = true;
                        return None;
                    }
                    if op == Bin::Shl && op1 == Bin::LShr && k1 == k2 {
                        let km = self.k(ty, bits, all & !mask(k2 as u32));
                        self.insts[i as usize].op = Op::Bin(Bin::And, x, km);
                        *changed = true;
                        return None;
                    }
                }
                // Half pack/unpack elimination:
                // `And(Or(a, b), m)` drops whichever operand has no bits inside `m`;
                // `LShr(Or(a, b), k)` drops whichever operand is masked strictly below bit `k`.
                let disjoint_from = |m_this: &Self, v: V, need_mask: u64| -> bool {
                    if let Some((_, kv)) = m_this.int_k(v) {
                        return (kv & need_mask) == 0;
                    }
                    let V::Inst(vi) = v else { return false };
                    match m_this.insts[vi as usize].op {
                        Op::Bin(Bin::And, x, y) => {
                            m_this.int_k(y).is_some_and(|(_, m2)| (m2 & need_mask) == 0)
                                || m_this.int_k(x).is_some_and(|(_, m2)| (m2 & need_mask) == 0)
                        }
                        Op::Bin(Bin::Shl, _, sh) => m_this
                            .int_k(sh)
                            .is_some_and(|(_, s)| s < u64::from(bits) && (((all << s) & all) & need_mask) == 0),
                        Op::Bin(Bin::LShr, _, sh) => m_this
                            .int_k(sh)
                            .is_some_and(|(_, s)| s < u64::from(bits) && ((all >> s) & need_mask) == 0),
                        Op::Cast(Cast::ZExt, src) => m_this
                            .int_bits(m_this.type_of(src))
                            .is_some_and(|sb| (mask(sb) & need_mask) == 0),
                        _ => false,
                    }
                };
                if op == Bin::And
                    && let Some(m) = kb
                    && let V::Inst(ai) = a
                    && let Op::Bin(Bin::Or, oa, ob) = self.insts[ai as usize].op
                {
                    if disjoint_from(self, oa, m) {
                        self.insts[i as usize].op = Op::Bin(Bin::And, ob, b);
                        *changed = true;
                        return None;
                    }
                    if disjoint_from(self, ob, m) {
                        self.insts[i as usize].op = Op::Bin(Bin::And, oa, b);
                        *changed = true;
                        return None;
                    }
                }
                if op == Bin::LShr
                    && let Some(sh) = kb
                    && sh > 0
                    && sh < u64::from(bits)
                    && let V::Inst(ai) = a
                    && let Op::Bin(Bin::Or, oa, ob) = self.insts[ai as usize].op
                {
                    let upper_mask = all & !mask(sh as u32);
                    if disjoint_from(self, oa, upper_mask) {
                        self.insts[i as usize].op = Op::Bin(Bin::LShr, ob, b);
                        *changed = true;
                        return None;
                    }
                    if disjoint_from(self, ob, upper_mask) {
                        self.insts[i as usize].op = Op::Bin(Bin::LShr, oa, b);
                        *changed = true;
                        return None;
                    }
                }
                None
            }
            Op::Cmp(p, a, b) if p <= pred::TRUE => {
                // Two float constants compare one way (`v_mul_legacy` asks
                // whether its constant factor is zero).
                let (V::Const(x), V::Const(y)) = (a, b) else {
                    return None;
                };
                let (Const::Float(x), Const::Float(y)) =
                    (&self.consts[x as usize].1, &self.consts[y as usize].1)
                else {
                    return None;
                };
                let (x, y) = (f32::from_bits(*x), f32::from_bits(*y));
                let unordered = x.is_nan() || y.is_nan();
                // Bits 0-2 of a predicate: equal, greater, less; bit 3:
                // or unordered.
                let holds = if unordered {
                    p & 8 != 0
                } else {
                    (p & 1 != 0 && x == y) || (p & 2 != 0 && x > y) || (p & 4 != 0 && x < y)
                };
                Some(self.bool(holds))
            }
            Op::Cmp(p, a, b) => {
                if !(pred::EQ..=pred::SLE).contains(&p) {
                    return None;
                }
                let holds = |x: u64, y: u64, bits: u32| {
                    let (sx, sy) = (signed(bits, x), signed(bits, y));
                    match p {
                        pred::EQ => x == y,
                        pred::NE => x != y,
                        pred::IUGT => x > y,
                        pred::IUGE => x >= y,
                        pred::IULT => x < y,
                        pred::IULE => x <= y,
                        pred::SGT => sx > sy,
                        pred::SGE => sx >= sy,
                        pred::SLT => sx < sy,
                        _ => sx <= sy,
                    }
                };
                if let (Some((bits, x)), Some((_, y))) = (self.int_k(a), self.int_k(b)) {
                    return Some(self.bool(holds(x, y, bits)));
                }
                if a == b {
                    return Some(self.bool(holds(0, 0, 32)));
                }
                // A bit widened and tested again is the bit.
                if p == pred::NE
                    && self.int_k(b).is_some_and(|k| k.1 == 0)
                    && let V::Inst(z) = a
                {
                    match self.insts[z as usize].op {
                        Op::Cast(Cast::ZExt, x) if self.type_of(x) == ty => return Some(x),
                        Op::Select(cond, t_v, f_v)
                            if self.int_k(t_v).is_some_and(|k| k.1 != 0)
                                && self.int_k(f_v).is_some_and(|k| k.1 == 0) =>
                        {
                            return Some(cond);
                        }
                        _ => {}
                    }
                }
                None
            }
            Op::Select(c, mut t, mut f) => {
                if let Some((_, c)) = self.int_k(c) {
                    return Some(if c != 0 { t } else { f });
                }
                // Under the same condition an inner select is one of its
                // operands (two guarded writes of one register in a row).
                let mut inner = false;
                while let V::Inst(x) = t
                    && let Op::Select(c2, t2, _) = self.insts[x as usize].op
                    && c2 == c
                {
                    (t, inner) = (t2, true);
                }
                while let V::Inst(x) = f
                    && let Op::Select(c2, _, f2) = self.insts[x as usize].op
                    && c2 == c
                {
                    (f, inner) = (f2, true);
                }
                if t == f {
                    return Some(t);
                }
                if self.int_bits(ty) == Some(1)
                    && self.int_k(t).is_some_and(|k| k.1 == 1)
                    && self.int_k(f).is_some_and(|k| k.1 == 0)
                {
                    return Some(c);
                }
                if inner {
                    self.insts[i as usize].op = Op::Select(c, t, f);
                    *changed = true;
                }
                None
            }
            Op::Cast(op, x) => {
                let from = self.type_of(x);
                let through = match x {
                    V::Inst(y) => match self.insts[y as usize].op {
                        Op::Cast(op2, z) => Some((op2, z)),
                        _ => None,
                    },
                    _ => None,
                };
                match op {
                    Cast::Bitcast => {
                        if from == ty {
                            return Some(x);
                        }
                        // There and back: the bits are the same.
                        if let Some((Cast::Bitcast, z)) = through
                            && self.type_of(z) == ty
                        {
                            return Some(z);
                        }
                        let V::Const(c) = x else { return None };
                        let to_float = matches!(self.types[ty.0 as usize], TypeDef::Float);
                        match self.consts[c as usize].1 {
                            Const::Int(bits) if to_float && self.int_bits(from) == Some(32) => {
                                Some(self.f32(bits as u32))
                            }
                            Const::Float(bits) if self.int_bits(ty) == Some(32) => {
                                Some(self.int_const(ty, i64::from(bits as i32)))
                            }
                            _ => None,
                        }
                    }
                    Cast::ZExt | Cast::SExt | Cast::Trunc => {
                        let to = self.int_bits(ty)?;
                        if let Some((bits, k)) = self.int_k(x) {
                            let k = if op == Cast::SExt {
                                signed(bits, k) as u64
                            } else {
                                k
                            };
                            return Some(self.k(ty, to, k));
                        }
                        // Widened and narrowed again.
                        if op == Cast::Trunc
                            && let Some((Cast::ZExt | Cast::SExt, z)) = through
                            && self.type_of(z) == ty
                        {
                            return Some(z);
                        }
                        // Half pack/unpack: `Trunc(And(y, m), iN)` drops mask if low N bits are all 1;
                        // `Trunc(Or(a, b), iN)` drops whichever operand has low N bits zero.
                        if op == Cast::Trunc
                            && let V::Inst(xi) = x
                        {
                            let lo_mask = mask(to);
                            match self.insts[xi as usize].op {
                                Op::Bin(Bin::And, ya, yb) => {
                                    if self.int_k(yb).is_some_and(|(_, m)| (m & lo_mask) == lo_mask) {
                                        self.insts[i as usize].op = Op::Cast(Cast::Trunc, ya);
                                        *changed = true;
                                        return None;
                                    }
                                    if self.int_k(ya).is_some_and(|(_, m)| (m & lo_mask) == lo_mask) {
                                        self.insts[i as usize].op = Op::Cast(Cast::Trunc, yb);
                                        *changed = true;
                                        return None;
                                    }
                                }
                                Op::Bin(Bin::Or, oa, ob) => {
                                    let low_zero = |m_this: &Self, v: V| -> bool {
                                        if let Some((_, kv)) = m_this.int_k(v) {
                                            return (kv & lo_mask) == 0;
                                        }
                                        let V::Inst(vi) = v else { return false };
                                        match m_this.insts[vi as usize].op {
                                            Op::Bin(Bin::Shl, _, sh) => m_this
                                                .int_k(sh)
                                                .is_some_and(|(_, s)| s >= u64::from(to)),
                                            Op::Bin(Bin::And, xa, xb) => {
                                                m_this.int_k(xb).is_some_and(|(_, m)| (m & lo_mask) == 0)
                                                    || m_this.int_k(xa).is_some_and(|(_, m)| (m & lo_mask) == 0)
                                            }
                                            _ => false,
                                        }
                                    };
                                    if low_zero(self, oa) {
                                        self.insts[i as usize].op = Op::Cast(Cast::Trunc, ob);
                                        *changed = true;
                                        return None;
                                    }
                                    if low_zero(self, ob) {
                                        self.insts[i as usize].op = Op::Cast(Cast::Trunc, oa);
                                        *changed = true;
                                        return None;
                                    }
                                }
                                _ => {}
                            }
                        }
                        None
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// What kind of instruction `i` is for merging.
    pub(super) fn class(&self, effects: &[Effect], i: u32) -> Effect {
        match &self.insts[i as usize].op {
            Op::Bin(..)
            | Op::Cast(..)
            | Op::Cmp(..)
            | Op::Select(..)
            | Op::Extract(..)
            | Op::Gep(..) => Effect::Pure,
            Op::Load(p) => {
                // A constant table reads the same whatever is stored.
                let base = match *p {
                    V::Inst(g) => match &self.insts[g as usize].op {
                        Op::Gep(_, base, _) => *base,
                        _ => *p,
                    },
                    _ => *p,
                };
                match base {
                    V::Global(g) if self.globals[g as usize].init.is_some() => Effect::Pure,
                    _ => Effect::Reads,
                }
            }
            Op::Store(..) | Op::AtomicRmw(..) | Op::CmpXchg(..) => Effect::Writes,
            Op::Phi(_) => Effect::Lanes,
            Op::Call(f, _) => effects[*f as usize],
        }
    }

    /// Whether the program holds a store to a buffer or an atomic (texture
    /// stores change no buffer).
    pub(super) fn stores_to_buffers(&self) -> bool {
        self.blocks.iter().flat_map(|blk| &blk.body).any(|&i| {
            let Op::Call(f, _) = &self.insts[i as usize].op else {
                return false;
            };
            let name = self.funcs[*f as usize].name.as_str();
            let name = name.strip_prefix("dx.op.").unwrap_or(name);
            name.starts_with("bufferStore") || name.starts_with("rawBufferStore") || name.starts_with("atomic")
        })
    }

    pub(super) fn barrier_mode(&self, inst_idx: u32) -> Option<u32> {
        let Op::Call(f, args) = &self.insts[inst_idx as usize].op else {
            return None;
        };
        if self.funcs[*f as usize].name == "dx.op.barrier"
            && let Some(&mode) = args.get(1)
            && let Some((_, bits)) = self.int_k(mode)
        {
            return Some(bits as u32);
        }
        None
    }

    /// Whether `v` is a raw load from the host `SLOT_SHIFTS` table or decoded
    /// from `t252` bits `29..30` via `(entry >> 27) & 12` (values are always `0|4|8|12`).
    pub(super) fn is_slot_shifts_val(&self, mut v: V) -> bool {
        if let V::Inst(id) = v
            && let Op::Bin(Bin::And, a, b) = self.insts[id as usize].op
        {
            let other = if self.int_k(b) == Some((32, 12)) {
                Some(a)
            } else if self.int_k(a) == Some((32, 12)) {
                Some(b)
            } else {
                None
            };
            if let Some(V::Inst(sh)) = other
                && let Op::Bin(Bin::LShr, _, sh_amt) = self.insts[sh as usize].op
                && self.int_k(sh_amt) == Some((32, 27))
            {
                return true;
            }
        }
        if let V::Inst(id) = v
            && let Op::Cast(Cast::Bitcast, inner) = self.insts[id as usize].op
        {
            v = inner;
        }
        let V::Inst(ex_id) = v else { return false };
        let Op::Extract(V::Inst(load_id), 0) = self.insts[ex_id as usize].op else {
            return false;
        };
        let Op::Call(f, args) = &self.insts[load_id as usize].op else {
            return false;
        };
        let fname = self.funcs[*f as usize].name.as_str();
        if fname != "dx.op.rawBufferLoad.f32" && fname != "dx.op.rawBufferLoad.i32" {
            return false;
        }
        let Some(&V::Inst(h_id)) = args.get(1) else {
            return false;
        };
        let Op::Call(af, aargs) = &self.insts[h_id as usize].op else {
            return false;
        };
        if self.funcs[*af as usize].name != "dx.op.annotateHandle" {
            return false;
        }
        let Some(&V::Inst(c_id)) = aargs.get(1) else {
            return false;
        };
        let Op::Call(cf, cargs) = &self.insts[c_id as usize].op else {
            return false;
        };
        if self.funcs[*cf as usize].name != "dx.op.createHandleFromBinding" {
            return false;
        }
        let Some(&V::Const(bind)) = cargs.get(1) else {
            return false;
        };
        let Const::Aggregate(fields) = &self.consts[bind as usize].1 else {
            return false;
        };
        let field = |n: usize| match self.consts.get(*fields.get(n)? as usize)?.1 {
            Const::Int(x) => Some(x as u64 & 0xffff_ffff),
            _ => None,
        };
        field(0) == Some(u64::from(SLOT_SHIFTS))
            && field(2) == Some(u64::from(ROOT_CBV_SPACE))
            && field(3) == Some(0)
    }

    pub(crate) fn raw_run_in_range(&self, base: Option<V>, run_start: u32, span: u32, shift_max: u64) -> bool {
        let base_max = match base {
            None => Some(0),
            Some(bv) => self.u32_max_bound(bv, 8).map(u64::from),
        };
        base_max.is_some_and(|max| max + u64::from(run_start) + u64::from(span) + shift_max <= RAW_RUN_LIMIT)
    }

    /// A sound unsigned `u32` upper bound on integer `v` (up to `depth` ops deep),
    /// returning `None` if unbounded.
    pub(crate) fn u32_max_bound(&self, v: V, depth: u8) -> Option<u32> {
        if let Some((bits, k)) = self.int_k(v) {
            return (bits > 0 && bits <= 32).then_some(k as u32);
        }
        let V::Inst(i) = v else { return None };
        let next = depth.checked_sub(1)?;
        let bits = self.int_bits(self.insts[i as usize].ty)?;
        if bits == 0 || bits > 32 {
            return None;
        }
        let ty_max = if bits == 32 { u32::MAX } else { (1u32 << bits) - 1 };
        match &self.insts[i as usize].op {
            Op::Cast(Cast::ZExt, x) => {
                let xb = self.int_bits(self.type_of(*x))?;
                if xb == 0 || xb > 32 {
                    return None;
                }
                let x_max = if xb == 32 { u32::MAX } else { (1u32 << xb) - 1 };
                Some(self.u32_max_bound(*x, next).unwrap_or(x_max).min(ty_max))
            }
            Op::Cast(Cast::Trunc, x) => {
                Some(self.u32_max_bound(*x, next).map_or(ty_max, |b| b.min(ty_max)))
            }
            Op::Bin(Bin::And, a, b) => {
                match (self.u32_max_bound(*a, next), self.u32_max_bound(*b, next)) {
                    (Some(x), Some(y)) => Some(x.min(y)),
                    (Some(x), None) | (None, Some(x)) => Some(x.min(ty_max)),
                    (None, None) => None,
                }
            }
            Op::Bin(Bin::Or | Bin::Xor, a, b) => {
                let ba = self.u32_max_bound(*a, next)?;
                let bb = self.u32_max_bound(*b, next)?;
                let union = ba | bb;
                let bound = if union == 0 {
                    0
                } else {
                    u32::MAX >> union.leading_zeros()
                };
                Some(bound.min(ty_max))
            }
            Op::Bin(Bin::LShr, a, b) => {
                if let Some((_, sh)) = self.int_k(*b) {
                    if sh >= u64::from(bits) {
                        return None;
                    }
                    let ba = self.u32_max_bound(*a, next).unwrap_or(ty_max);
                    Some(ba >> sh)
                } else {
                    self.u32_max_bound(*a, next)
                }
            }
            Op::Bin(Bin::URem, a, b) => {
                let rem_max = if let Some((_, k)) = self.int_k(*b) {
                    (k > 0).then(|| (k as u32) - 1)
                } else {
                    self.u32_max_bound(*b, next).and_then(|bb| bb.checked_sub(1))
                };
                match (self.u32_max_bound(*a, next), rem_max) {
                    (Some(x), Some(y)) => Some(x.min(y)),
                    (Some(x), None) | (None, Some(x)) => Some(x.min(ty_max)),
                    (None, None) => None,
                }
            }
            Op::Bin(Bin::UDiv, a, b) => {
                if let Some((_, d)) = self.int_k(*b) {
                    if d == 0 {
                        return None;
                    }
                    let ba = self.u32_max_bound(*a, next).unwrap_or(ty_max);
                    Some(ba / (d as u32))
                } else {
                    self.u32_max_bound(*a, next)
                }
            }
            Op::Bin(Bin::Add, a, b) => {
                let ba = self.u32_max_bound(*a, next)?;
                let bb = self.u32_max_bound(*b, next)?;
                ba.checked_add(bb).filter(|&s| s <= ty_max)
            }
            Op::Bin(Bin::Mul, a, b) => {
                let ba = self.u32_max_bound(*a, next)?;
                let bb = self.u32_max_bound(*b, next)?;
                ba.checked_mul(bb).filter(|&s| s <= ty_max)
            }
            Op::Bin(Bin::Shl, a, b) => {
                let (_, sh) = self.int_k(*b)?;
                if sh >= u64::from(bits) {
                    return None;
                }
                let ba = self.u32_max_bound(*a, next)?;
                let shifted = u64::from(ba) << sh;
                (shifted <= u64::from(ty_max)).then_some(shifted as u32)
            }
            Op::Select(_, t, f) => {
                Some(self.u32_max_bound(*t, next)?.max(self.u32_max_bound(*f, next)?))
            }
            Op::Phi(inc) => {
                if inc.is_empty() {
                    return None;
                }
                let mut m = 0u32;
                for &(val, _) in inc {
                    m = m.max(self.u32_max_bound(val, next)?);
                }
                Some(m)
            }
            Op::Call(f, args) => {
                let fname = self.funcs[*f as usize].name.as_str();
                let fname = fname.strip_prefix("dx.op.").unwrap_or(fname);
                if fname.starts_with("threadIdInGroup") {
                    return Some(
                        if args
                            .get(1)
                            .and_then(|&c| self.int_k(c))
                            .is_some_and(|(_, k)| k == 2)
                        {
                            63
                        } else {
                            1023
                        },
                    );
                }
                if fname.starts_with("flattenedThreadIdInGroup") {
                    return Some(1023);
                }
                if fname == "waveGetLaneIndex" {
                    return Some(127);
                }
                if fname.starts_with("binary.") && args.len() == 3 {
                    match self.int_k(args[0]) {
                        Some((_, 40)) => {
                            return match (
                                self.u32_max_bound(args[1], next),
                                self.u32_max_bound(args[2], next),
                            ) {
                                (Some(x), Some(y)) => Some(x.min(y)),
                                (Some(x), None) | (None, Some(x)) => Some(x.min(ty_max)),
                                (None, None) => None,
                            };
                        }
                        Some((_, 39)) => {
                            return Some(
                                self.u32_max_bound(args[1], next)?
                                    .max(self.u32_max_bound(args[2], next)?),
                            );
                        }
                        _ => {}
                    }
                }
                if fname.starts_with("tertiary.")
                    && args.len() == 4
                    && self.int_k(args[0]).is_some_and(|(_, op)| op == 52)
                {
                    let width_bound = self.u32_max_bound(args[1], next).map(|wb| {
                        if wb >= 32 {
                            u32::MAX
                        } else {
                            (1u32 << wb) - 1
                        }
                    });
                    let val_bound = self.u32_max_bound(args[3], next).map(|vb| {
                        if let Some((_, ok)) = self.int_k(args[2])
                            && ok < 32
                        {
                            vb >> ok
                        } else {
                            vb
                        }
                    });
                    return match (width_bound, val_bound) {
                        (Some(a), Some(b)) => Some(a.min(b)),
                        (Some(a), None) | (None, Some(a)) => Some(a),
                        (None, None) => None,
                    };
                }
                None
            }
            _ => None,
        }
    }

    /// Number of guaranteed trailing zero bits on integer `v` (up to `depth` ops deep).
    pub(crate) fn even_low_bits(&self, v: V, depth: u8) -> u32 {
        if let Some((bits, k)) = self.int_k(v) {
            return if k == 0 {
                bits.min(32)
            } else {
                k.trailing_zeros().min(bits).min(32)
            };
        }
        let V::Inst(i) = v else { return 0 };
        let Some(next) = depth.checked_sub(1) else {
            return 0;
        };
        match &self.insts[i as usize].op {
            Op::Bin(Bin::Add | Bin::Sub | Bin::Or | Bin::Xor, a, b) => {
                self.even_low_bits(*a, next).min(self.even_low_bits(*b, next))
            }
            Op::Bin(Bin::And, a, b) => {
                self.even_low_bits(*a, next).max(self.even_low_bits(*b, next))
            }
            Op::Bin(Bin::Mul, a, b) => {
                (self.even_low_bits(*a, next) + self.even_low_bits(*b, next)).min(32)
            }
            Op::Bin(Bin::Shl, a, b) => {
                if let Some((_, sh)) = self.int_k(*b)
                    && sh < 32
                {
                    (self.even_low_bits(*a, next) + sh as u32).min(32)
                } else {
                    self.even_low_bits(*a, next)
                }
            }
            Op::Bin(Bin::LShr, a, b) => {
                if let Some((_, sh)) = self.int_k(*b)
                    && sh < 32
                {
                    self.even_low_bits(*a, next).saturating_sub(sh as u32)
                } else {
                    0
                }
            }
            Op::Select(_, t, f) => {
                self.even_low_bits(*t, next).min(self.even_low_bits(*f, next))
            }
            Op::Phi(inc) => inc
                .iter()
                .map(|&(val, _)| self.even_low_bits(val, next))
                .min()
                .unwrap_or(0),
            Op::Cast(Cast::ZExt | Cast::SExt, x) => self.even_low_bits(*x, next),
            Op::Call(f, args) => {
                let fname = self.funcs[*f as usize].name.as_str();
                let fname = fname.strip_prefix("dx.op.").unwrap_or(fname);
                if fname.starts_with("binary.")
                    && args.len() == 3
                    && self.int_k(args[0]).is_some_and(|(_, op)| (37..=40).contains(&op))
                {
                    self.even_low_bits(args[1], next)
                        .min(self.even_low_bits(args[2], next))
                } else {
                    0
                }
            }
            _ => 0,
        }
    }

    /// [`FIXED`]: whether `i` reads a buffer the program cannot change:
    /// any buffer read where the program stores to none (`every`), else a
    /// read of one of the host's own tables, which no view of the title's
    /// lies in.
    fn fixed_read(&self, i: u32, every: bool) -> bool {
        let call = |v: V, name: &str| -> Option<&[V]> {
            let V::Inst(a) = v else { return None };
            let Op::Call(f, args) = &self.insts[a as usize].op else {
                return None;
            };
            (self.funcs[*f as usize].name == name).then_some(&args[..])
        };
        let Op::Call(f, args) = &self.insts[i as usize].op else {
            return false;
        };
        let name = self.funcs[*f as usize].name.as_str();
        let name = name.strip_prefix("dx.op.").unwrap_or(name);
        if !(name.starts_with("rawBufferLoad") || name.starts_with("bufferLoad")) {
            return false;
        }
        if every {
            return true;
        }
        // The handle's binding: (first, last, space, class), class 0 an SRV.
        let binding = || -> Option<bool> {
            let annotated = call(*args.get(1)?, "dx.op.annotateHandle")?;
            let made = call(*annotated.get(1)?, "dx.op.createHandleFromBinding")?;
            let V::Const(bind) = *made.get(1)? else {
                return None;
            };
            let Const::Aggregate(fields) = &self.consts[bind as usize].1 else {
                return None;
            };
            let field = |n: usize| match self.consts[*fields.get(n)? as usize].1 {
                Const::Int(x) => Some(x as u64 & 0xffff_ffff),
                _ => None,
            };
            let tables = [SLOT_TABLES, SLOT_SHIFTS, SLOT_STRIDES, SLOT_MEMORY].map(u64::from);
            Some(tables.contains(&field(0)?) && field(2)? == u64::from(ROOT_CBV_SPACE) && field(3)? == 0)
        };
        binding().unwrap_or(false)
    }

    fn key(&self, i: u32) -> Option<Key> {
        let inst = &self.insts[i as usize];
        Some(match &inst.op {
            Op::Bin(op, a, b) => {
                // Integer sums, products and bit operations whichever way
                // round; float ones as written (which NaN an operation of
                // two NaNs gives is the hardware's choice by operand).
                let commutes = matches!(op, Bin::Add | Bin::Mul | Bin::And | Bin::Or | Bin::Xor)
                    && self.int_bits(inst.ty).is_some();
                let (a, b) = if commutes && b < a {
                    (*b, *a)
                } else {
                    (*a, *b)
                };
                Key::Bin(*op as u8, a, b)
            }
            Op::Cast(op, v) => Key::Cast(*op as u8, inst.ty, *v),
            Op::Cmp(p, a, b) => Key::Cmp(*p, *a, *b),
            Op::Select(c, t, f) => Key::Select(*c, *t, *f),
            Op::Extract(a, n) => Key::Extract(*a, *n),
            Op::Call(f, args) => Key::Call(*f, args.clone()),
            Op::Gep(ty, p, idx) => Key::Gep(*ty, *p, idx.clone()),
            Op::Load(p) => Key::Load(*p),
            _ => return None,
        })
    }

    /// [`FOLD`], [`REUSE`], [`FACTS`], [`LOADS`] and [`FIXED`]: one walk over the
    /// dominator tree. Returns whether anything changed.
    pub(super) fn merge(&mut self, passes: u32) -> bool {
        if self.blocks.is_empty() {
            return false;
        }
        let effects = self.effects();
        let tree = self.dominator_tree();
        let fixed = (passes & FIXED != 0).then(|| !self.stores_to_buffers());
        let mut repl: Vec<Option<V>> = vec![None; self.insts.len()];
        let mut changed = false;
        // Joins of one value: until none is left (one gone can leave
        // another with one value).
        if passes & FOLD != 0 {
            let mut again = true;
            while again {
                again = false;
                for &b in &tree.order {
                    for &p in &self.blocks[b].phis {
                        if repl[p as usize].is_some() {
                            continue;
                        }
                        let Op::Phi(incoming) = &self.insts[p as usize].op else {
                            continue;
                        };
                        let mut one = None;
                        let mut same = true;
                        for &(v, _) in incoming {
                            let v = resolve(&repl, v);
                            if v == V::Inst(p) {
                                continue;
                            }
                            match one {
                                None => one = Some(v),
                                Some(o) if o == v => {}
                                Some(_) => same = false,
                            }
                        }
                        if let (true, Some(v)) = (same, one) {
                            repl[p as usize] = Some(v);
                            again = true;
                            changed = true;
                        }
                    }
                }
            }
        }
        // The values every path to the block being walked has computed
        // (those of the blocks above it in the tree, and its own so far).
        let mut known: HashMap<Key, V> = HashMap::new();
        // Domain-separated intra-block reads (prevents unrelated stores/outputs
        // from evicting LDS, buffer, texture, or wave CSE entries).
        let mut lds_reads: HashMap<Key, V> = HashMap::new();
        let mut buf_reads: HashMap<Key, V> = HashMap::new();
        let mut tex_reads: HashMap<Key, V> = HashMap::new();
        let mut lane_ops: HashMap<Key, V> = HashMap::new();
        let mut facts = Facts::default();
        let (yes, no) = (self.bool(true), self.bool(false));
        enum Step {
            Enter(usize),
            Leave(Vec<Key>, Learned),
        }
        let mut steps = vec![Step::Enter(0)];
        while let Some(step) = steps.pop() {
            let b = match step {
                Step::Enter(b) => b,
                Step::Leave(keys, learned) => {
                    for k in keys {
                        known.remove(&k);
                    }
                    for v in learned.bits {
                        facts.bits.remove(&v);
                    }
                    for k in learned.compares {
                        facts.compares.remove(&k);
                    }
                    continue;
                }
            };
            let mut added = Vec::new();
            // Reached from one block alone, by one side of its branch: the
            // condition is that side's, here and in every block below.
            let mut learned = Learned::default();
            if passes & FACTS != 0
                && let [p] = tree.preds[b][..]
                && let Some(Term::CondBr(c, t, f)) = self.blocks[p].term
                && t != f
            {
                self.learn(resolve(&repl, c), b == t, &mut facts, &mut learned, 8);
            }
            let known_bit = |facts: &Facts, v: V| match facts.bits.get(&v) {
                Some(true) => yes,
                Some(false) => no,
                None => v,
            };
            lds_reads.clear();
            buf_reads.clear();
            tex_reads.clear();
            lane_ops.clear();
            // Two joins of the same values from the same blocks are one.
            if passes & REUSE != 0 && self.blocks[b].phis.len() > 1 {
                let mut joins: HashMap<Vec<(usize, V)>, V> = HashMap::new();
                for &p in &self.blocks[b].phis {
                    if repl[p as usize].is_some() {
                        continue;
                    }
                    let ty = self.insts[p as usize].ty;
                    let Op::Phi(incoming) = &self.insts[p as usize].op else {
                        continue;
                    };
                    let mut key: Vec<(usize, V)> = incoming
                        .iter()
                        .map(|&(v, from)| (from, resolve(&repl, v)))
                        .collect();
                    key.sort();
                    // The type too: an undefined value of one type is not
                    // that of another.
                    key.push((ty.0 as usize, V::Global(u32::MAX)));
                    match joins.get(&key) {
                        Some(&first) => {
                            repl[p as usize] = Some(first);
                            changed = true;
                        }
                        None => {
                            joins.insert(key, V::Inst(p));
                        }
                    }
                }
            }
            let body = std::mem::take(&mut self.blocks[b].body);
            let mut kept = Vec::with_capacity(body.len());
            for i in body {
                map_operands(&mut self.insts[i as usize].op, |v| {
                    let v = resolve(&repl, v);
                    let bit = known_bit(&facts, v);
                    changed |= bit != v;
                    bit
                });
                if let Op::Cmp(p, x, y) = self.insts[i as usize].op
                    && let Some(&holds) = facts.compares.get(&(p, x, y))
                {
                    repl[i as usize] = Some(if holds { yes } else { no });
                    changed = true;
                    continue;
                }
                if passes & FOLD != 0
                    && let Some(v) = self.simplify(i, &mut changed, passes)
                {
                    repl[i as usize] = Some(v);
                    changed = true;
                    continue;
                }
                if passes & CALLS != 0
                    && let Some(v) = self.call_of_constants(i)
                {
                    repl[i as usize] = Some(v);
                    changed = true;
                    continue;
                }
                let class = self.class(&effects, i);
                let unchanging = match class {
                    Effect::Pure => passes & REUSE != 0,
                    Effect::Reads => fixed.is_some_and(|every| self.fixed_read(i, every)),
                    _ => false,
                };
                if unchanging && let Some(key) = self.key(i) {
                    if let Some(&first) = known.get(&key) {
                        repl[i as usize] = Some(first);
                        changed = true;
                        continue;
                    }
                    known.insert(key.clone(), V::Inst(i));
                    added.push(key);
                }
                // Reads of memory, and wave operations (the same lanes run
                // the whole block): domain-separated CSE.
                if passes & LOADS != 0
                    && matches!(class, Effect::Reads | Effect::Lanes)
                    && let Some(key) = self.key(i)
                {
                    let bucket = match &self.insts[i as usize].op {
                        Op::Load(_) => &mut lds_reads,
                        Op::Call(f, _) => {
                            let cname = self.funcs[*f as usize].name.as_str();
                            let cname = cname.strip_prefix("dx.op.").unwrap_or(cname);
                            if class == Effect::Lanes
                                || cname.starts_with("sample.")
                                || cname.starts_with("sampleBias")
                                || cname.starts_with("sampleCmp.")
                                || cname.starts_with("calculateLOD")
                            {
                                &mut lane_ops
                            } else if cname.starts_with("rawBufferLoad") || cname.starts_with("bufferLoad") {
                                &mut buf_reads
                            } else {
                                &mut tex_reads
                            }
                        }
                        _ => &mut lane_ops,
                    };
                    if let Some(&first) = bucket.get(&key) {
                        repl[i as usize] = Some(first);
                        changed = true;
                        continue;
                    }
                    bucket.insert(key, V::Inst(i));
                }
                if class == Effect::Writes {
                    match &self.insts[i as usize].op {
                        Op::Store(..) | Op::AtomicRmw(..) | Op::CmpXchg(..) => {
                            lds_reads.clear();
                        }
                        Op::Call(f, args) => {
                            let cname = self.funcs[*f as usize].name.as_str();
                            let cname = cname.strip_prefix("dx.op.").unwrap_or(cname);
                            if cname.starts_with("storeOutput")
                                || cname.starts_with("emitIndices")
                                || cname.starts_with("storePrimitiveOutput")
                            {
                                // Shader outputs do not alias LDS, buffers, textures, or lanes.
                            } else if cname.starts_with("discard") {
                                lane_ops.clear();
                            } else if cname.starts_with("bufferStore")
                                || cname.starts_with("rawBufferStore")
                                || cname.starts_with("atomicBinOp")
                                || cname.starts_with("atomicCompareExchange")
                            {
                                buf_reads.clear();
                                if cname.starts_with("atomic") {
                                    tex_reads.clear();
                                }
                            } else if cname.starts_with("textureStore") {
                                tex_reads.clear();
                            } else if cname == "barrier" {
                                // DXIL barrier mode bits: 2=UAV_FENCE_GLOBAL, 4=UAV_FENCE_THREAD_GROUP, 8=TGSM_FENCE.
                                let mode = args.get(1).and_then(|&v| self.int_k(v)).map(|(_, m)| m).unwrap_or(u64::MAX);
                                if mode & 8 != 0 {
                                    lds_reads.clear();
                                }
                                if mode & (2 | 4) != 0 {
                                    buf_reads.clear();
                                    tex_reads.clear();
                                }
                            } else {
                                lds_reads.clear();
                                buf_reads.clear();
                                tex_reads.clear();
                                lane_ops.clear();
                            }
                        }
                        _ => {
                            lds_reads.clear();
                            buf_reads.clear();
                            tex_reads.clear();
                            lane_ops.clear();
                        }
                    }
                }
                kept.push(i);
            }
            self.blocks[b].body = kept;
            if let Some(Term::CondBr(c, t, f)) = self.blocks[b].term {
                let c = known_bit(&facts, resolve(&repl, c));
                self.blocks[b].term = Some(Term::CondBr(c, t, f));
            }
            steps.push(Step::Leave(added, learned));
            for &c in tree.children[b].iter().rev() {
                steps.push(Step::Enter(c));
            }
        }
        if !changed {
            return false;
        }
        // Everything that read a replaced value reads its replacement
        // (joins read values from blocks walked after them).
        for blk in &mut self.blocks {
            blk.phis.retain(|&p| repl[p as usize].is_none());
            if let Some(Term::CondBr(c, t, f)) = blk.term {
                blk.term = Some(Term::CondBr(resolve(&repl, c), t, f));
            }
        }
        let (blocks, insts) = (&self.blocks, &mut self.insts);
        for blk in blocks {
            for &i in blk.phis.iter().chain(&blk.body) {
                map_operands(&mut insts[i as usize].op, |v| resolve(&repl, v));
            }
        }
        true
    }

    /// [`FOLD`]: a branch on a constant goes one way. The side not taken
    /// loses the branching block's values at its joins, and so do the joins
    /// of blocks that nothing reaches any more. Returns whether a branch
    /// changed.
    fn prune(&mut self) -> bool {
        let mut changed = false;
        for b in 0..self.blocks.len() {
            let Some(Term::CondBr(c, t, f)) = self.blocks[b].term else {
                continue;
            };
            // Both sides one block: two edges into it, left as they are.
            if t == f {
                continue;
            }
            let Some((_, k)) = self.int_k(c) else {
                continue;
            };
            let (taken, not) = if k != 0 { (t, f) } else { (f, t) };
            self.blocks[b].term = Some(Term::Br(taken));
            changed = true;
            for n in 0..self.blocks[not].phis.len() {
                let p = self.blocks[not].phis[n];
                if let Op::Phi(incoming) = &mut self.insts[p as usize].op {
                    incoming.retain(|&(_, from)| from != b);
                }
            }
        }
        if !changed {
            return false;
        }
        let reached = self.reached();
        let (blocks, insts) = (&self.blocks, &mut self.insts);
        for (_, blk) in blocks.iter().enumerate().filter(|(b, _)| reached[*b]) {
            for &p in &blk.phis {
                if let Op::Phi(incoming) = &mut insts[p as usize].op {
                    incoming.retain(|&(_, from)| reached[from]);
                }
            }
        }
        true
    }

    /// Whether instruction `i` must stay whatever reads it.
    pub(super) fn has_effect(&self, effects: &[Effect], i: u32) -> bool {
        match &self.insts[i as usize].op {
            Op::Store(..) | Op::AtomicRmw(..) | Op::CmpXchg(..) => true,
            Op::Call(f, _) => effects[*f as usize] == Effect::Writes,
            _ => false,
        }
    }

    /// [`DEAD`]: keeps the instructions with an effect, the branch
    /// conditions, and what they read, transitively; the rest leave their
    /// blocks. Blocks no branch reaches are emptied (they are not written).
    pub(crate) fn drop_dead(&mut self) {
        let effects = self.effects();
        let reached = self.reached();
        let mut live = vec![false; self.insts.len()];
        let mut work: Vec<u32> = Vec::new();
        let mark = |live: &mut [bool], work: &mut Vec<u32>, v: V| {
            if let V::Inst(i) = v
                && !live[i as usize]
            {
                live[i as usize] = true;
                work.push(i);
            }
        };
        for (b, blk) in self.blocks.iter().enumerate() {
            if !reached[b] {
                continue;
            }
            for &i in &blk.body {
                if self.has_effect(&effects, i) {
                    mark(&mut live, &mut work, V::Inst(i));
                }
            }
            if let Some(Term::CondBr(c, ..)) = blk.term {
                mark(&mut live, &mut work, c);
            }
        }
        while let Some(i) = work.pop() {
            for_each_operand(&self.insts[i as usize].op, |v| {
                mark(&mut live, &mut work, v)
            });
        }
        for (b, blk) in self.blocks.iter_mut().enumerate() {
            if reached[b] {
                blk.body.retain(|&i| live[i as usize]);
                blk.phis.retain(|&i| live[i as usize]);
            } else {
                blk.body.clear();
                blk.phis.clear();
            }
        }
        self.drop_unused_functions();
        self.drop_unused_tables();
    }

    /// `VIVIVI_SHADER_LIMIT_LEAVES` (`super::super::limit_leaves`; NOT exact where a lane
    /// reaches the iteration limit): a latch that only steps a loop's iteration count and
    /// leaves to the abort block (nothing but a discard and `ret`) when it reaches the
    /// limit, whose one way in is the loop's own exit test, is joined to that test: the
    /// test's block steps the count and goes back while the loop goes on and the count is
    /// under the limit, else to the loop's own exit. A lane that ends the loop by its own
    /// test does what it did; one the limit stops leaves by the loop's exit with the values
    /// it has, instead of leaving the program. Returns how many latches went.
    ///
    /// With `only`, just the latches whose abort block is one of those (blocks no lane
    /// reaches, `lower`'s `never_block`): exact there, since no lane takes that way.
    pub(crate) fn limit_leaves(&mut self, only: Option<&[usize]>) -> usize {
        let n = self.blocks.len();
        let reached = self.reached();
        let mut preds = vec![Vec::new(); n];
        for b in (0..n).filter(|&b| reached[b]) {
            for &s in successors(self.blocks[b].term).iter() {
                preds[s].push(b);
            }
        }
        let is_abort = |m: &Module, b: usize| -> bool {
            let blk = &m.blocks[b];
            if !blk.phis.is_empty() || !matches!(blk.term, Some(Term::Ret)) {
                return false;
            }
            match blk.body.as_slice() {
                [] => true,
                [i] => matches!(&m.insts[*i as usize].op,
                    Op::Call(f, _) if m.funcs[*f as usize].name.starts_with("dx.op.discard")),
                _ => false,
            }
        };
        let mut joined = 0;
        for l in 0..n {
            if !reached[l] || !self.blocks[l].phis.is_empty() || self.blocks[l].body.len() != 2 {
                continue;
            }
            let Some(Term::CondBr(o, header, abort)) = self.blocks[l].term else { continue };
            if header == abort || !is_abort(self, abort) || only.is_some_and(|o| !o.contains(&abort)) {
                continue;
            }
            let (add, cmp) = (self.blocks[l].body[0], self.blocks[l].body[1]);
            let Op::Bin(Bin::Add, x, y) = self.insts[add as usize].op else { continue };
            let one = |m: &Module, v: V| m.int_k(v).is_some_and(|(_, k)| k == 1);
            if !(one(self, x) || one(self, y)) {
                continue;
            }
            let Op::Cmp(pred::IULT, a, k) = self.insts[cmp as usize].op else { continue };
            if a != V::Inst(add) || self.int_k(k).is_none() || o != V::Inst(cmp) {
                continue;
            }
            let [e] = preds[l].as_slice() else { continue };
            let e = *e;
            let Some(Term::CondBr(c, t, f)) = self.blocks[e].term else { continue };
            if t == f || (t != l && f != l) {
                continue;
            }
            let exit = if t == l { f } else { t };
            // The step and the compare move to the end of the test's block.
            self.blocks[l].body.clear();
            self.blocks[e].body.push(add);
            self.blocks[e].body.push(cmp);
            let on = if t == l {
                c
            } else {
                let yes = self.bool(true);
                self.bin(e, Bin::Xor, c, yes)
            };
            let go = self.bin(e, Bin::And, on, V::Inst(cmp));
            self.blocks[e].term = Some(Term::CondBr(go, header, exit));
            self.blocks[l].term = None;
            for k in 0..self.blocks[header].phis.len() {
                let p = self.blocks[header].phis[k];
                if let Op::Phi(incoming) = &mut self.insts[p as usize].op {
                    for x in incoming.iter_mut().filter(|x| x.1 == l) {
                        x.1 = e;
                    }
                }
            }
            joined += 1;
        }
        if joined > 0 {
            // The latches and abort blocks no branch reaches any more are not written; a
            // declaration only they used must go too (the validator refuses an unused
            // external function: `dx.op.discard` of a pixel program's abort block).
            let reached = self.reached();
            for (b, blk) in self.blocks.iter_mut().enumerate() {
                if !reached[b] {
                    blk.body.clear();
                    blk.phis.clear();
                }
            }
            self.drop_unused_functions();
        }
        joined
    }

    /// See [`Usage`]: over the blocks reached from the entry.
    pub(crate) fn usage(&self) -> Usage {
        let mut u = Usage::default();
        let reached = self.reached();
        let wide = |ty: Ty| self.types[ty.0 as usize] == TypeDef::Int(64);
        // The first field of a handle's annotation: its kind, with the UAV
        // bit; the second: the component type and count.
        let annotation = |h: V| -> Option<(i64, i64)> {
            let V::Inst(a) = h else { return None };
            let Op::Call(f, args) = &self.insts[a as usize].op else {
                return None;
            };
            if self.funcs[*f as usize].name != "dx.op.annotateHandle" {
                return None;
            }
            let V::Const(props) = *args.get(2)? else {
                return None;
            };
            let Const::Aggregate(fields) = &self.consts[props as usize].1 else {
                return None;
            };
            match (
                &self.consts[fields[0] as usize].1,
                &self.consts[fields[1] as usize].1,
            ) {
                (Const::Int(kind), Const::Int(components)) => Some((*kind, *components)),
                _ => None,
            }
        };
        for (_, blk) in self.blocks.iter().enumerate().filter(|(b, _)| reached[*b]) {
            for &i in blk.phis.iter().chain(&blk.body) {
                let inst = &self.insts[i as usize];
                u.int64 |= wide(inst.ty);
                for_each_operand(&inst.op, |v| u.int64 |= wide(self.type_of(v)));
                let Op::Call(f, args) = &inst.op else {
                    continue;
                };
                let name = self.funcs[*f as usize].name.as_str();
                let name = name.strip_prefix("dx.op.").unwrap_or(name);
                if name.starts_with("wave") || name.starts_with("quad") {
                    u.wave_ops = true;
                } else if name == "createHandleFromHeap" {
                    match args.get(2).and_then(|&s| self.int_k(s)) {
                        Some((_, 0)) => u.heap_views = true,
                        _ => u.heap_samplers = true,
                    }
                } else if name.starts_with("atomic") && name.ends_with(".i64") {
                    u.atomic64 = true;
                } else if name.starts_with("textureLoad") || name.starts_with("bufferLoad") {
                    u.typed_uav_loads |= args.get(1).and_then(|&h| annotation(h)).is_none_or(
                        |(kind, components)| kind & 0x1000 != 0 && components >> 8 & 0xff > 1,
                    );
                }
            }
        }
        u
    }

    /// A constant table no remaining load reads leaves the module (the
    /// validator refuses an internal declaration nothing uses). Shared
    /// memory stays declared whether it is read or not.
    fn drop_unused_tables(&mut self) {
        let mut used: Vec<bool> = self.globals.iter().map(|g| g.init.is_none()).collect();
        if used.iter().all(|&u| u) {
            return;
        }
        let mut live_inst = vec![false; self.insts.len()];
        for blk in &self.blocks {
            for &i in blk.phis.iter().chain(&blk.body) {
                live_inst[i as usize] = true;
                for_each_operand(&self.insts[i as usize].op, |v| {
                    if let V::Global(g) = v {
                        used[g as usize] = true;
                    }
                });
            }
        }
        for md in &self.mds {
            if let MdDef::Value(_, V::Global(g)) = md {
                used[*g as usize] = true;
            }
        }
        if used.iter().all(|&u| u) {
            return;
        }
        let mut new = vec![u32::MAX; used.len()];
        for (next, (old, _)) in used.iter().enumerate().filter(|u| *u.1).enumerate() {
            new[old] = next as u32;
        }
        let mut old = 0;
        self.globals.retain(|_| {
            old += 1;
            used[old - 1]
        });
        let renumber = |v: V| match v {
            V::Global(g) if used.get(g as usize).copied().unwrap_or(false) => V::Global(new[g as usize]),
            v => v,
        };
        for (idx, inst) in self.insts.iter_mut().enumerate() {
            if live_inst[idx] {
                map_operands(&mut inst.op, renumber);
            }
        }
        for md in &mut self.mds {
            if let MdDef::Value(_, v) = md {
                *v = renumber(*v);
            }
        }
    }

    /// Declarations no remaining call names leave the module (the validator
    /// refuses an external function nothing uses); the others keep their
    /// order, so `main` stays function 0.
    fn drop_unused_functions(&mut self) {
        let mut used: Vec<bool> = self.funcs.iter().map(|f| f.body).collect();
        let mut live_inst = vec![false; self.insts.len()];
        for blk in &self.blocks {
            for &i in blk.phis.iter().chain(&blk.body) {
                live_inst[i as usize] = true;
                if let Op::Call(f, _) = self.insts[i as usize].op {
                    used[f as usize] = true;
                }
            }
        }
        for md in &self.mds {
            if let MdDef::Value(_, V::Func(f)) = md {
                used[*f as usize] = true;
            }
        }
        if used.iter().all(|&u| u) {
            return;
        }
        let mut new = vec![u32::MAX; used.len()];
        for (next, (old, _)) in used.iter().enumerate().filter(|u| *u.1).enumerate() {
            new[old] = next as u32;
        }
        let mut old = 0;
        self.funcs.retain(|_| {
            old += 1;
            used[old - 1]
        });
        self.func_ids = self
            .funcs
            .iter()
            .enumerate()
            .map(|(i, f)| (f.name.clone(), i as u32))
            .collect();
        // Only live instructions are renumbered; dead instructions that left
        // their block may already hold stale IDs from an earlier pass.
        for (idx, inst) in self.insts.iter_mut().enumerate() {
            if live_inst[idx]
                && let Op::Call(f, _) = &mut inst.op
                && used.get(*f as usize).copied().unwrap_or(false)
            {
                *f = new[*f as usize];
            }
        }
        for md in &mut self.mds {
            if let MdDef::Value(_, V::Func(f)) = md
                && used.get(*f as usize).copied().unwrap_or(false)
            {
                *f = new[*f as usize];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A module with `main` and a call with an effect that takes an i32.
    fn module() -> (Module, V) {
        let mut m = Module::default();
        let void = m.void();
        let main_ty = m.func_ty(void, vec![]);
        let _ = m.ptr(main_ty);
        m.function("main", main_ty, None, true);
        let i32t = m.int(32);
        let use_ty = m.func_ty(void, vec![i32t]);
        let _ = m.ptr(use_ty);
        let used = m.function("dx.op.used", use_ty, Some(Attr::NoUnwind), false);
        (m, used)
    }

    fn reached_blocks(m: &Module) -> Vec<usize> {
        let r = m.reached();
        (0..m.blocks.len()).filter(|&b| r[b]).collect()
    }

    /// Every join of a reached block names each block that leads to it
    /// once, and no other.
    fn well_formed(m: &Module) {
        let r = m.reached();
        let mut preds = vec![Vec::new(); m.blocks.len()];
        for b in (0..m.blocks.len()).filter(|&b| r[b]) {
            for &s in successors(m.blocks[b].term).iter() {
                if !preds[s].contains(&b) {
                    preds[s].push(b);
                }
            }
        }
        for b in (0..m.blocks.len()).filter(|&b| r[b]) {
            assert!(m.blocks[b].term.is_some(), "block {b} has no end");
            for &p in &m.blocks[b].phis {
                let Op::Phi(inc) = &m.insts[p as usize].op else { panic!() };
                let mut from: Vec<usize> = inc.iter().map(|x| x.1).collect();
                from.sort_unstable();
                let mut want = preds[b].clone();
                want.sort_unstable();
                assert_eq!(from, want, "join in block {b}");
            }
        }
    }

    #[test]
    fn a_bit_reversal_and_a_bit_count_of_a_constant_are_numbers() {
        for (name, opcode, x, want, folds) in [
            ("dx.op.unary.i32", 30, 4u32, 0x2000_0000u32, true),
            ("dx.op.unary.i32", 30, 0xFFFF_FFFF, 0xFFFF_FFFF, true),
            ("dx.op.unary.i32", 30, 1, 0x8000_0000, true),
            ("dx.op.unaryBits.i32", 31, 0x0F0F, 8, true),
            // First bit low: the host's.
            ("dx.op.unaryBits.i32", 32, 4, 0, false),
        ] {
            for passes in [MODULE, MODULE & !CALLS] {
                let (mut m, used) = module();
                let i32t = m.int(32);
                let op_ty = m.func_ty(i32t, vec![i32t, i32t]);
                let _ = m.ptr(op_ty);
                let f = m.function(name, op_ty, Some(Attr::ReadNone), false);
                let b = m.new_block();
                let (code, k) = (m.i32(opcode), m.i32(x));
                let r = m.call(b, f, vec![code, k]);
                m.call(b, used, vec![r]);
                m.terminate(b, Term::Ret);
                m.optimise(passes);
                let last = *m.blocks[b].body.last().unwrap();
                let Op::Call(_, args) = &m.insts[last as usize].op else { panic!() };
                let folded = m.int_k(args[0]).map(|k| k.1 as u32);
                if folds && passes & CALLS != 0 {
                    assert_eq!(folded, Some(want), "{name} {opcode} of {x:#x}");
                } else {
                    assert_eq!(folded, None, "{name} {opcode}: left to the host");
                }
            }
        }
    }

    #[test]
    fn blocks_in_a_row_become_one_with_their_instructions_in_order() {
        let (mut m, used) = module();
        let (a, b, c) = (m.new_block(), m.new_block(), m.new_block());
        let (one, two) = (m.i32(1), m.i32(2));
        let x = m.bin(a, Bin::Add, one, two);
        m.terminate(a, Term::Br(b));
        // A join of one value in the joined block: the value stands for it.
        let i32t = m.int(32);
        let j = m.phi(b, i32t);
        m.set_phi(j, vec![(x, a)]);
        let y = m.bin(b, Bin::Add, j, one);
        m.call(b, used, vec![y]);
        m.terminate(b, Term::Br(c));
        m.call(c, used, vec![j]);
        m.terminate(c, Term::Ret);
        let before: Vec<u32> = [a, b, c].iter().flat_map(|&k| m.blocks[k].body.clone()).collect();

        assert!(m.join_blocks());
        assert_eq!(reached_blocks(&m), vec![a]);
        assert_eq!(m.blocks[a].body, before);
        assert!(matches!(m.blocks[a].term, Some(Term::Ret)));
        assert!(m.blocks[a].phis.is_empty() && m.blocks[b].phis.is_empty());
        let V::Inst(yi) = y else { panic!() };
        assert!(matches!(m.insts[yi as usize].op, Op::Bin(Bin::Add, v, _) if v == x));
        let last = *m.blocks[a].body.last().unwrap();
        assert!(matches!(&m.insts[last as usize].op, Op::Call(_, args) if args[..] == [x]));
        // Nothing more to do.
        assert!(!m.join_blocks());
        well_formed(&m);
    }

    #[test]
    fn an_empty_side_of_a_branch_goes_and_the_join_names_the_branching_block() {
        let (mut m, used) = module();
        let (head, left, right, join) = (m.new_block(), m.new_block(), m.new_block(), m.new_block());
        let (one, two) = (m.i32(1), m.i32(2));
        let c = m.cmp(head, pred::EQ, one, two);
        m.terminate(head, Term::CondBr(c, left, right));
        m.terminate(left, Term::Br(join));
        m.terminate(right, Term::Br(join));
        let i32t = m.int(32);
        let j = m.phi(join, i32t);
        m.set_phi(j, vec![(one, left), (two, right)]);
        m.call(join, used, vec![j]);
        m.terminate(join, Term::Ret);

        assert!(m.join_blocks());
        // One empty side went; the other stays, or the branch's two ways to
        // the join could not carry two values.
        assert_eq!(reached_blocks(&m), vec![head, right, join]);
        assert!(matches!(m.blocks[head].term, Some(Term::CondBr(_, t, f)) if t == join && f == right));
        let V::Inst(ji) = j else { panic!() };
        assert!(matches!(&m.insts[ji as usize].op, Op::Phi(inc) if inc[..] == [(one, head), (two, right)]));
        assert!(!m.join_blocks());
        well_formed(&m);
    }

    /// A loop whose own exit test ends the body, then a latch that only counts and
    /// leaves to the abort block at the limit: the blocks and the abort, by name.
    fn limited(m: &mut Module, used: V) -> [usize; 6] {
        let (entry, header, test, latch, abort, exit) =
            (m.new_block(), m.new_block(), m.new_block(), m.new_block(), m.new_block(), m.new_block());
        let (zero, one, limit, ten) = (m.i32(0), m.i32(1), m.i32(128), m.i32(10));
        m.terminate(entry, Term::Br(header));
        let i32t = m.int(32);
        let (x, count) = (m.phi(header, i32t), m.phi(header, i32t));
        m.terminate(header, Term::Br(test));
        let next = m.bin(test, Bin::Add, x, one);
        m.call(test, used, vec![next]);
        let done = m.cmp(test, pred::EQ, next, ten);
        m.terminate(test, Term::CondBr(done, exit, latch));
        let stepped = m.bin(latch, Bin::Add, count, one);
        let ok = m.cmp(latch, pred::IULT, stepped, limit);
        m.terminate(latch, Term::CondBr(ok, header, abort));
        m.set_phi(x, vec![(zero, entry), (next, latch)]);
        m.set_phi(count, vec![(zero, entry), (stepped, latch)]);
        m.terminate(abort, Term::Ret);
        m.call(exit, used, vec![next]);
        m.terminate(exit, Term::Ret);
        [entry, header, test, latch, abort, exit]
    }

    #[test]
    fn a_latch_that_only_counts_joins_the_loops_own_exit_test() {
        let (mut m, used) = module();
        let [entry, header, test, latch, abort, exit] = limited(&mut m, used);
        assert_eq!(m.limit_leaves(None), 1);
        well_formed(&m);
        // The test's block goes back or to the loop's exit; the latch and the abort are gone.
        let Some(Term::CondBr(go, back, out)) = m.blocks[test].term else { panic!() };
        assert_eq!((back, out), (header, exit));
        assert_eq!(reached_blocks(&m), vec![entry, header, test, exit]);
        assert!(!reached_blocks(&m).contains(&latch) && !reached_blocks(&m).contains(&abort));
        // go = (not done) and (count + 1 < limit): the latch's two instructions, then the
        // condition, at the end of the test's block.
        let body = &m.blocks[test].body;
        let V::Inst(g) = go else { panic!() };
        assert_eq!(*body.last().unwrap(), g);
        let Op::Bin(Bin::And, on, ok) = m.insts[g as usize].op else { panic!() };
        assert!(matches!(m.insts[match ok { V::Inst(i) => i as usize, _ => panic!() }].op, Op::Cmp(pred::IULT, ..)));
        assert!(matches!(m.insts[match on { V::Inst(i) => i as usize, _ => panic!() }].op, Op::Bin(Bin::Xor, ..)));
    }

    #[test]
    fn only_the_listed_abort_blocks_are_left_by_the_loops_exit() {
        let (mut m, used) = module();
        let [_, _, test, latch, abort, exit] = limited(&mut m, used);
        let other = m.new_block();
        assert_eq!(m.limit_leaves(Some(&[other])), 0);
        assert!(matches!(m.blocks[test].term, Some(Term::CondBr(_, t, f)) if t == exit && f == latch));
        assert_eq!(m.blocks[latch].body.len(), 2);
        assert_eq!(m.limit_leaves(Some(&[abort])), 1);
        well_formed(&m);
    }

    #[test]
    fn a_loop_keeps_its_header_and_its_blocks_with_code() {
        let (mut m, used) = module();
        let (entry, header, body, exit) = (m.new_block(), m.new_block(), m.new_block(), m.new_block());
        let (zero, one, ten) = (m.i32(0), m.i32(1), m.i32(10));
        m.call(entry, used, vec![zero]);
        m.terminate(entry, Term::Br(header));
        let i32t = m.int(32);
        let i = m.phi(header, i32t);
        let c = m.cmp(header, pred::EQ, i, ten);
        m.terminate(header, Term::CondBr(c, exit, body));
        let next = m.bin(body, Bin::Add, i, one);
        m.call(body, used, vec![next]);
        m.terminate(body, Term::Br(header));
        m.set_phi(i, vec![(zero, entry), (next, body)]);
        m.call(exit, used, vec![i]);
        m.terminate(exit, Term::Ret);

        assert!(!m.join_blocks());
        assert_eq!(reached_blocks(&m), vec![entry, header, body, exit]);
    }

    #[test]
    fn an_empty_block_before_a_loop_and_one_after_it_go() {
        let (mut m, used) = module();
        let (entry, other, pre, header, after, exit) =
            (m.new_block(), m.new_block(), m.new_block(), m.new_block(), m.new_block(), m.new_block());
        let (zero, one, ten) = (m.i32(0), m.i32(1), m.i32(10));
        let c0 = m.cmp(entry, pred::EQ, zero, one);
        m.terminate(entry, Term::CondBr(c0, pre, other));
        m.call(other, used, vec![one]);
        m.terminate(other, Term::Ret);
        m.terminate(pre, Term::Br(header));
        let i32t = m.int(32);
        let i = m.phi(header, i32t);
        let next = m.bin(header, Bin::Add, i, one);
        let c = m.cmp(header, pred::EQ, next, ten);
        m.terminate(header, Term::CondBr(c, after, header));
        m.set_phi(i, vec![(zero, pre), (next, header)]);
        m.terminate(after, Term::Br(exit));
        m.call(exit, used, vec![next]);
        m.terminate(exit, Term::Ret);

        assert!(m.join_blocks());
        // `pre` is left out; `after` and `exit` are one block.
        let left = reached_blocks(&m);
        assert_eq!(left.len(), 4);
        assert!(left.contains(&entry) && left.contains(&other) && left.contains(&header));
        assert!(matches!(m.blocks[entry].term, Some(Term::CondBr(_, t, f)) if t == header && f == other));
        let V::Inst(ii) = i else { panic!() };
        assert!(matches!(&m.insts[ii as usize].op, Op::Phi(inc) if inc[..] == [(zero, entry), (next, header)]));
        well_formed(&m);
    }

    #[test]
    fn an_empty_block_with_several_ways_in_goes_and_the_join_names_each() {
        let (mut m, used) = module();
        let (head, left, right, pass, other, join) =
            (m.new_block(), m.new_block(), m.new_block(), m.new_block(), m.new_block(), m.new_block());
        let (one, two, three) = (m.i32(1), m.i32(2), m.i32(3));
        let c = m.cmp(head, pred::EQ, one, two);
        m.terminate(head, Term::CondBr(c, left, right));
        let c1 = m.cmp(left, pred::EQ, one, three);
        m.call(left, used, vec![one]);
        m.terminate(left, Term::CondBr(c1, pass, other));
        m.call(right, used, vec![two]);
        m.terminate(right, Term::Br(pass));
        m.terminate(pass, Term::Br(join));
        m.call(other, used, vec![three]);
        m.terminate(other, Term::Br(join));
        let i32t = m.int(32);
        let j = m.phi(join, i32t);
        m.set_phi(j, vec![(one, pass), (two, other)]);
        m.call(join, used, vec![j]);
        m.terminate(join, Term::Ret);

        assert!(m.join_blocks());
        assert_eq!(reached_blocks(&m), vec![head, left, right, other, join]);
        assert!(matches!(m.blocks[left].term, Some(Term::CondBr(_, t, f)) if t == join && f == other));
        assert!(matches!(m.blocks[right].term, Some(Term::Br(t)) if t == join));
        let V::Inst(ji) = j else { panic!() };
        assert!(matches!(&m.insts[ji as usize].op, Op::Phi(inc) if inc[..] == [(one, left), (one, right), (two, other)]));
        well_formed(&m);
        assert!(!m.join_blocks());
    }

    #[test]
    fn a_branch_with_both_sides_on_one_block_is_left_alone() {
        let (mut m, used) = module();
        let (head, mid, end) = (m.new_block(), m.new_block(), m.new_block());
        let (one, two) = (m.i32(1), m.i32(2));
        let c = m.cmp(head, pred::EQ, one, two);
        m.terminate(head, Term::CondBr(c, mid, mid));
        m.terminate(mid, Term::Br(end));
        m.call(end, used, vec![one]);
        m.terminate(end, Term::Ret);

        // `mid` has two ways in (the two sides); it and `end` are one block.
        assert!(m.join_blocks());
        assert_eq!(reached_blocks(&m), vec![head, mid]);
        assert!(matches!(m.blocks[head].term, Some(Term::CondBr(_, t, f)) if t == mid && f == mid));
        assert_eq!(m.blocks[mid].body.len(), 1);
    }

    /// `a` leads to `l` or `r`; `l` leads to the empty `e` with a join,
    /// `r` to `e` or `z`; `e` and `z` lead to `t`. With `also`, `l` leads
    /// to `t` too.
    #[allow(clippy::type_complexity)]
    fn carried(also: bool) -> (Module, [usize; 6], [V; 3]) {
        let (mut m, used) = module();
        let (a, l, r, e, z, t) =
            (m.new_block(), m.new_block(), m.new_block(), m.new_block(), m.new_block(), m.new_block());
        let (one, two, three) = (m.i32(1), m.i32(2), m.i32(3));
        let c = m.cmp(a, 32, one, two);
        m.terminate(a, Term::CondBr(c, l, r));
        let x = m.bin(l, Bin::Add, one, two);
        m.call(l, used, vec![x]);
        let d = m.cmp(l, 32, x, two);
        m.terminate(l, if also { Term::CondBr(d, e, t) } else { Term::Br(e) });
        let y = m.bin(r, Bin::Add, two, two);
        m.call(r, used, vec![y]);
        let f = m.cmp(r, 32, y, two);
        m.terminate(r, Term::CondBr(f, e, z));
        let i32t = m.int(32);
        let j = m.phi(e, i32t);
        m.set_phi(j, vec![(x, l), (y, r)]);
        m.terminate(e, Term::Br(t));
        m.call(z, used, vec![one]);
        m.terminate(z, Term::Br(t));
        let k = m.phi(t, i32t);
        let mut from = vec![(j, e), (three, z)];
        if also {
            from.push((three, l));
        }
        m.set_phi(k, from);
        m.call(t, used, vec![k]);
        m.terminate(t, Term::Ret);
        (m, [a, l, r, e, z, t], [x, y, k])
    }

    #[test]
    fn an_empty_block_with_a_join_goes_and_the_join_after_takes_what_each_way_brought() {
        // `l` leads to `t` already: `e` stays.
        let (mut m, [.., e, _, _], _) = carried(true);
        assert!(!m.join(true));
        assert!(reached_blocks(&m).contains(&e));
        // BLOCKS alone leaves a block with a join.
        let (mut m, ..) = carried(false);
        assert!(!m.join(false));
        let (mut m, [a, l, r, _, z, t], [x, y, k]) = carried(false);
        let three = m.i32(3);
        assert!(m.join(true));
        assert_eq!(reached_blocks(&m), vec![a, l, r, z, t]);
        let V::Inst(ki) = k else { panic!() };
        let Op::Phi(inc) = &m.insts[ki as usize].op else { panic!() };
        assert_eq!(inc[..], [(x, l), (y, r), (three, z)]);
        well_formed(&m);
        assert!(!m.join(true));
    }

    #[test]
    fn an_empty_block_whose_join_is_read_elsewhere_stays() {
        let (mut m, used) = module();
        let (a, l, r, e, t) = (m.new_block(), m.new_block(), m.new_block(), m.new_block(), m.new_block());
        let (one, two) = (m.i32(1), m.i32(2));
        let c = m.cmp(a, 32, one, two);
        m.terminate(a, Term::CondBr(c, l, r));
        let x = m.bin(l, Bin::Add, one, two);
        m.call(l, used, vec![x]);
        m.terminate(l, Term::Br(e));
        let y = m.bin(r, Bin::Add, two, two);
        m.call(r, used, vec![y]);
        m.terminate(r, Term::Br(e));
        let i32t = m.int(32);
        let j = m.phi(e, i32t);
        m.set_phi(j, vec![(x, l), (y, r)]);
        m.terminate(e, Term::Br(t));
        m.call(t, used, vec![j]);
        m.terminate(t, Term::Ret);
        // `t` has one way in, so it joins `e`; the join stays where it is.
        assert!(m.join(true));
        assert_eq!(reached_blocks(&m), vec![a, l, r, e]);
        assert_eq!(m.blocks[e].phis.len(), 1);
        well_formed(&m);
    }

    #[test]
    fn dedicated_loop_exit_phi_block_stays_when_post_loop_join_has_outside_pred() {
        // Preheader `entry` skips the loop directly to `join` when `c0` holds;
        // otherwise enters loop `hdr -> latch -> hdr`, with both `hdr` and `latch`
        // exiting to dedicated loop-exit phi block `exit -> join`.
        // `CARRIED` must preserve `exit` so `join` does not become a non-dedicated
        // loop exit (AMD RDNA2 D3D12 miscompile on `dd24ff46af3ae6ee`).
        let (mut m, used) = module();
        let (entry, hdr, latch, exit, join) =
            (m.new_block(), m.new_block(), m.new_block(), m.new_block(), m.new_block());
        let (zero, one, neg1) = (m.i32(0), m.i32(1), m.i32(-1i32 as u32));
        let i32t = m.int(32);

        let c0 = m.cmp(entry, 32, zero, one);
        m.terminate(entry, Term::CondBr(c0, join, hdr));

        let iv = m.phi(hdr, i32t);
        m.call(hdr, used, vec![iv]);
        let found = m.cmp(hdr, 32, iv, one);
        m.terminate(hdr, Term::CondBr(found, exit, latch));

        let next = m.bin(latch, Bin::Add, iv, one);
        m.set_phi(iv, vec![(zero, entry), (next, latch)]);
        let done = m.cmp(latch, 32, next, one);
        m.terminate(latch, Term::CondBr(done, exit, hdr));

        let loop_res = m.phi(exit, i32t);
        m.set_phi(loop_res, vec![(iv, hdr), (neg1, latch)]);
        m.terminate(exit, Term::Br(join));

        let final_res = m.phi(join, i32t);
        m.set_phi(final_res, vec![(neg1, entry), (loop_res, exit)]);
        m.call(join, used, vec![final_res]);
        m.terminate(join, Term::Ret);

        assert!(!m.join(true));
        assert!(reached_blocks(&m).contains(&exit));
        assert_eq!(m.blocks[exit].phis.len(), 1);
        well_formed(&m);
    }

    #[test]
    fn repeated_drop_dead_ignores_stale_ids_in_removed_instructions() {
        let (mut m, used) = module();
        let i32t = m.int(32);
        let op_ty = m.func_ty(i32t, vec![i32t]);
        let _ = m.ptr(op_ty);
        let f1 = m.function("dx.op.unused_a", op_ty, Some(Attr::ReadNone), false);
        let f2 = m.function("dx.op.unused_b", op_ty, Some(Attr::ReadNone), false);
        let f3 = m.function("dx.op.unused_c", op_ty, Some(Attr::ReadNone), false);
        let b = m.new_block();
        let one = m.i32(1);
        let r1 = m.call(b, f1, vec![one]);
        let r2 = m.call(b, f2, vec![one]);
        let _dead_highest = m.call(b, f3, vec![one]);
        m.call(b, used, vec![r1]);
        m.call(b, used, vec![r2]);
        m.terminate(b, Term::Ret);

        // Round 1 drops `f3` (highest func index), leaving `_dead_highest` in
        // `m.insts` with stale func id 4 while `m.funcs.len()` shrinks to 4.
        m.drop_dead();
        assert_eq!(m.funcs.len(), 4);

        // Remove the use of `r2` so Round 2 drops `f2` too — must not OOB
        // indexing `used[4]` on the already-dead instruction in `m.insts`.
        m.blocks[b].body.pop();
        m.drop_dead();
        assert_eq!(m.funcs.len(), 3);
    }
}
