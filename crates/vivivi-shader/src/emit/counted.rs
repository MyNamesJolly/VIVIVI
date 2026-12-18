//! Loops that count to a literal: a loop whose one back edge is taken on a
//! compare of a counter with a constant, where the counter starts at a
//! constant and is stepped by a constant once a pass, ends after a number
//! of passes the code states. The lowering leaves the iteration limit
//! (`lower::LOOP_LIMIT`) off such a loop: the limit is for a loop whose end
//! depends on data, and it cut these short where the title counts past it
//! (three pixel programs that take 1,024 samples a pixel were left after
//! 128: a run's loop report).
//!
//! The shape, on the IR's values: the header has one back edge, from a
//! block that ends in `s_cbranch_scc0` or `s_cbranch_scc1`; SCC there is
//! made by `s_cmp_*` or `s_cmpk_*` (32 bits) of a value with a constant;
//! that value is one of the header's joins plus a constant (through
//! `s_add_*`, `s_sub_*`, `s_addk_i32` of constants and plain copies: a
//! loop the title's compiler unrolled steps its counter several times a
//! pass), and the join takes a constant from every entry and itself plus a
//! constant from the back edge. The values are SSA, so each is that
//! function of the join wherever its instruction stands in the loop; a
//! scalar instruction runs in every thread that reaches it
//! (`structure::Structured::guards`), so every thread makes the same
//! passes.//!
//! A second shape, used only with `VIVIVI_SHADER_BIT_LOOPS` (`super::bit_loops`): a loop
//! that takes a set bit off a scalar each pass ([`Counted::bit_passes`]), the title's walk
//! over the distinct values of a wave (`v_readfirstlane_b32` of a mask, `s_ff1_i32_b32`,
//! `s_lshl_b32 1`, `s_xor_b32`, back while the mask is not that one bit). It ends after at
//! most 34 passes whatever the data, so the limit can never stop it and leaving it off
//! changes nothing a lane computes; the driver then keeps far fewer registers for the
//! loops around it (a lane the limit may stop leaves every loop at once, and the driver
//! keeps what each loop carries for such lanes).

use std::collections::HashMap;

use crate::gfx10::{Fields, Operand};
use crate::ir::{EXEC, Exit, Inst, Program, Reg, Value};

/// The most passes a count is followed for. A loop that counts further is
/// not told from one that does not end, and keeps the limit.
const FOLLOWED: u32 = 1 << 20;

#[derive(Clone, Copy)]
enum Rel {
    Eq,
    Ne,
    Gt,
    Ge,
    Lt,
    Le,
}

fn holds(rel: Rel, signed: bool, a: u32, b: u32) -> bool {
    let order = if signed { (a as i32).cmp(&(b as i32)) } else { a.cmp(&b) };
    match rel {
        Rel::Eq => order.is_eq(),
        Rel::Ne => order.is_ne(),
        Rel::Gt => order.is_gt(),
        Rel::Ge => order.is_ge(),
        Rel::Lt => order.is_lt(),
        Rel::Le => order.is_le(),
    }
}

fn immediate(op: Operand) -> Option<u32> {
    match op {
        // (the integers 0 to 64 and -1 to -16; not the floats and the flags)
        Operand::Const(c @ 128..=208) => crate::resource::inline(c),
        Operand::Literal(n) => Some(n),
        _ => None,
    }
}

/// A 32-bit scalar compare of a register with a constant: the relation,
/// whether it is signed, the constant, and the register's value.
fn compare(inst: &Inst) -> Option<(Rel, bool, u32, Value)> {
    let name = inst.name();
    let (immediate_form, rest) = match name.strip_prefix("s_cmpk_") {
        Some(rest) => (true, rest),
        None => (false, name.strip_prefix("s_cmp_")?),
    };
    let (rel, ty) = rest.split_once('_')?;
    let signed = match ty {
        "i32" => true,
        "u32" => false,
        _ => return None,
    };
    let rel = match rel {
        "eq" => Rel::Eq,
        "lg" => Rel::Ne,
        "gt" => Rel::Gt,
        "ge" => Rel::Ge,
        "lt" => Rel::Lt,
        "le" => Rel::Le,
        _ => return None,
    };
    let Fields::Sop { src, imm, .. } = &inst.fields else { return None };
    let k = match (immediate_form, src.as_slice(), imm) {
        (true, [Operand::Scalar { dwords: 1, .. }], Some(k)) => {
            if signed {
                *k as i16 as i32 as u32
            } else {
                u32::from(*k)
            }
        }
        (false, [Operand::Scalar { dwords: 1, .. }, k], _) => immediate(*k)?,
        _ => return None,
    };
    let [(Reg::S(_), v)] = inst.reads.as_slice() else { return None };
    Some((rel, signed, k, *v))
}

/// A register stepped by a constant: the value stepped and the step.
fn stepped(inst: &Inst) -> Option<(Value, u32)> {
    let Fields::Sop { src, imm, .. } = &inst.fields else { return None };
    let [(Reg::S(_), from)] = inst.reads.as_slice() else { return None };
    let step = match (inst.name(), src.as_slice(), imm) {
        ("s_add_i32" | "s_add_u32", [Operand::Scalar { dwords: 1, .. }, k], _)
        | ("s_add_i32" | "s_add_u32", [k, Operand::Scalar { dwords: 1, .. }], _) => immediate(*k)?,
        ("s_sub_i32" | "s_sub_u32", [Operand::Scalar { dwords: 1, .. }, k], _) => immediate(*k)?.wrapping_neg(),
        ("s_addk_i32", [], Some(k)) => *k as i16 as i32 as u32,
        _ => return None,
    };
    (step != 0).then_some((*from, step))
}

/// A program's values by the instruction that makes each.
pub(super) struct Counted<'a> {
    p: &'a Program,
    made: HashMap<Value, (usize, usize)>,
}

impl<'a> Counted<'a> {
    pub(super) fn new(p: &'a Program) -> Self {
        let mut made = HashMap::new();
        for (b, block) in p.blocks.iter().enumerate() {
            for (i, inst) in block.insts.iter().enumerate() {
                for &(_, v) in &inst.writes {
                    made.insert(v, (b, i));
                }
            }
        }
        Self { p, made }
    }

    fn inst(&self, v: Value) -> Option<&'a Inst> {
        let &(b, i) = self.made.get(&v)?;
        Some(&self.p.blocks[b].insts[i])
    }

    /// `v`, or the value it is a plain copy of (`s_mov_b32` of a register).
    fn source(&self, mut v: Value) -> Value {
        for _ in 0..8 {
            let Some(inst) = self.inst(v) else { break };
            let Fields::Sop { src, .. } = &inst.fields else { break };
            let ("s_mov_b32", [Operand::Scalar { dwords: 1, .. }], [(Reg::S(_), from)]) =
                (inst.name(), src.as_slice(), inst.reads.as_slice())
            else {
                break;
            };
            v = *from;
        }
        v
    }

    /// `v` as a value plus a constant: the value under its constant steps
    /// and plain copies.
    fn plus(&self, v: Value) -> (Value, u32) {
        let (mut v, mut by) = (self.source(v), 0u32);
        for _ in 0..64 {
            let Some((from, step)) = self.inst(v).and_then(stepped) else { break };
            by = by.wrapping_add(step);
            v = self.source(from);
        }
        (v, by)
    }

    /// The constant `v` is, where one instruction says so.
    fn constant(&self, v: Value) -> Option<u32> {
        let inst = self.inst(self.source(v))?;
        let Fields::Sop { src, imm, .. } = &inst.fields else { return None };
        match (inst.name(), src.as_slice(), imm) {
            ("s_mov_b32", [k], _) => immediate(*k),
            ("s_movk_i32", [], Some(k)) => Some(*k as i16 as i32 as u32),
            _ => None,
        }
    }

    /// The passes the loop at `header` makes each time it is entered, if it
    /// counts to a literal (the module's comment). `back` tells the
    /// header's predecessors that are back edges.
    pub(super) fn passes(&self, header: usize, back: impl Fn(usize) -> bool) -> Option<u32> {
        let h = &self.p.blocks[header];
        let mut latches = h.preds.iter().enumerate().filter(|&(_, &q)| back(q));
        let (at, &latch) = latches.next()?;
        if latches.next().is_some() {
            return None;
        }
        let l = &self.p.blocks[latch];
        let Exit::Branch { taken, not_taken } = l.exit else { return None };
        if (taken == header) == (not_taken == header) {
            return None;
        }
        let branch = l.insts.last()?;
        let on = match branch.name() {
            "s_cbranch_scc1" => true,
            "s_cbranch_scc0" => false,
            _ => return None,
        };
        // The back edge is taken while the compare gives this.
        let stays = on == (taken == header);
        let scc = branch.reads.iter().find(|r| r.0 == Reg::Scc)?.1;
        let (rel, signed, k, tested) = compare(self.inst(scc)?)?;
        // The join the test reads, and what the back edge gives it.
        let (join, ahead) = self.plus(tested);
        let join = h.phis.iter().find(|f| f.value == join)?;
        if join.args.len() != h.preds.len() {
            return None;
        }
        let (mut start, mut step) = (None, 0);
        for (i, &arg) in join.args.iter().enumerate() {
            if i == at {
                let (from, by) = self.plus(arg);
                if from != join.value || by == 0 {
                    return None;
                }
                step = by;
            } else {
                let c = self.constant(arg)?;
                if start.is_some_and(|s| s != c) {
                    return None;
                }
                start = Some(c);
            }
        }
        let mut c = start?;
        for n in 1..=FOLLOWED {
            if holds(rel, signed, c.wrapping_add(ahead), k) != stays {
                return Some(n);
            }
            c = c.wrapping_add(step);
        }
        None
    }

    /// `v`, or the value it is a copy of: [`Self::source`], and `v_mov_b32` of a
    /// scalar into a VGPR (no modifiers), which puts that value in every lane it writes.
    fn through_moves(&self, mut v: Value) -> Value {
        for _ in 0..8 {
            v = self.source(v);
            let Some(inst) = self.inst(v) else { break };
            if inst.name() != "v_mov_b32" {
                break;
            }
            let Fields::Valu(f) = &inst.fields else { break };
            if f.sdwa.is_some() || f.dpp.is_some() || f.neg != 0 || f.abs != 0 || f.clamp || f.omod != 0 {
                break;
            }
            let mut scalars = inst.reads.iter().filter(|r| matches!(r.0, Reg::S(c) if c != EXEC && c != EXEC + 1));
            let (Some(&(_, from)), None) = (scalars.next(), scalars.next()) else { break };
            // (Its own VGPR is read too: lanes off in EXEC keep the old value. A lane goes
            // round a loop only through the blocks that write it, so those lanes are not
            // in the loop.)
            v = from;
        }
        v
    }

    /// The value whose lowest set bit `bit` is: `bit` made as `s_lshl_b32 1, n` with
    /// `n = s_and_b32 f, 31` and `f = s_ff1_i32_b32 m` (bit 31 when `m` is 0: `s_ff1`
    /// gives -1 there).
    fn lowest_bit_of(&self, bit: Value) -> Option<Value> {
        let lshl = self.inst(self.source(bit))?;
        let Fields::Sop { src, .. } = &lshl.fields else { return None };
        let ("s_lshl_b32", [one, Operand::Scalar { dwords: 1, .. }], [(Reg::S(_), n)]) =
            (lshl.name(), src.as_slice(), lshl.reads.as_slice())
        else {
            return None;
        };
        if immediate(*one) != Some(1) {
            return None;
        }
        let and = self.inst(self.source(*n))?;
        let Fields::Sop { src, .. } = &and.fields else { return None };
        let k = match (and.name(), src.as_slice()) {
            ("s_and_b32", [Operand::Scalar { dwords: 1, .. }, k]) | ("s_and_b32", [k, Operand::Scalar { dwords: 1, .. }]) => {
                immediate(*k)?
            }
            _ => return None,
        };
        let [(Reg::S(_), f)] = and.reads.as_slice() else { return None };
        if k != 31 {
            return None;
        }
        let ff1 = self.inst(self.source(*f))?;
        let ("s_ff1_i32_b32", [(Reg::S(_), m)]) = (ff1.name(), ff1.reads.as_slice()) else {
            return None;
        };
        Some(self.source(*m))
    }

    /// At most how many passes the loop at `header` makes each time it is entered, if
    /// each pass takes a set bit off a scalar and the back edge is taken only while
    /// more than that bit is left (the module's comment, second shape):
    /// - the header has one back edge; the branch that takes it is the latch's own, or
    ///   that of the one block the latch only continues (the latch then holds copies);
    /// - it is taken while `m != b` (`s_cmp_eq_u32` / `s_cmp_lg_u32` and SCC), where
    ///   `b` is the lowest set bit of `m` ([`Self::lowest_bit_of`]);
    /// - `m` is one of the header's joins, or `v_readfirstlane_b32` of one, and the
    ///   back edge gives that join `m ^ b` or `m & !b` (through copies).
    ///
    /// Each pass leaves every lane's join with one set bit fewer than the value it was
    /// made from (or bit 31 alone, from 0), and the value read is some lane's join, so
    /// after `k` passes no join has more than `32 - k` bits: by pass 33 `m` has one bit
    /// (`m == b`, the loop is left) or none (one more pass, then one bit). A lane may
    /// leave earlier by the loop's other exits.
    pub(super) fn bit_passes(&self, header: usize, back: impl Fn(usize) -> bool) -> Option<u32> {
        let h = &self.p.blocks[header];
        let mut latches = h.preds.iter().enumerate().filter(|&(_, &q)| back(q));
        let (at, &latch) = latches.next()?;
        if latches.next().is_some() {
            return None;
        }
        let (b, via) = match self.p.blocks[latch].exit {
            Exit::Branch { .. } => (latch, header),
            Exit::Jump(_) if self.p.blocks[latch].preds.len() == 1 => (self.p.blocks[latch].preds[0], latch),
            _ => return None,
        };
        let bl = &self.p.blocks[b];
        let Exit::Branch { taken, not_taken } = bl.exit else { return None };
        if (taken == via) == (not_taken == via) {
            return None;
        }
        let branch = bl.insts.last()?;
        let on = match branch.name() {
            "s_cbranch_scc1" => true,
            "s_cbranch_scc0" => false,
            _ => return None,
        };
        // The back edge is taken while the compare gives this.
        let stays = on == (taken == via);
        let scc = branch.reads.iter().find(|r| r.0 == Reg::Scc)?.1;
        let cmp = self.inst(scc)?;
        let back_while_differ = match cmp.name() {
            "s_cmp_eq_u32" | "s_cmp_eq_i32" => !stays,
            "s_cmp_lg_u32" | "s_cmp_lg_i32" => stays,
            _ => return None,
        };
        let [(Reg::S(_), x), (Reg::S(_), y)] = cmp.reads.as_slice() else { return None };
        let (x, y) = (self.source(*x), self.source(*y));
        if !back_while_differ {
            return None;
        }
        let (m, bit) = if self.lowest_bit_of(y) == Some(x) {
            (x, y)
        } else if self.lowest_bit_of(x) == Some(y) {
            (y, x)
        } else {
            return None;
        };
        let join = match h.phis.iter().find(|f| f.value == m) {
            Some(j) => j,
            None => {
                let read = self.inst(m)?;
                if read.name() != "v_readfirstlane_b32" {
                    return None;
                }
                let mut vectors = read.reads.iter().filter(|r| matches!(r.0, Reg::V(_)));
                let (Some(&(_, j)), None) = (vectors.next(), vectors.next()) else { return None };
                h.phis.iter().find(|f| f.value == j)?
            }
        };
        if join.args.len() != h.preds.len() {
            return None;
        }
        let next = self.inst(self.through_moves(join.args[at]))?;
        let reads: Vec<Value> = next
            .reads
            .iter()
            .filter(|r| matches!(r.0, Reg::S(_)))
            .map(|r| self.source(r.1))
            .collect();
        let clears = match (next.name(), reads.as_slice()) {
            ("s_xor_b32", [p, q]) => (*p == m && *q == bit) || (*p == bit && *q == m),
            ("s_andn2_b32", [p, q]) => *p == m && *q == bit,
            _ => false,
        };
        clears.then_some(34)
    }
}
