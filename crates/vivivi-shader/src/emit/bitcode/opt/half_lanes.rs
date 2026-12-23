//! Native `half` lane splitting for packed `f16x2` `i32` joins (`VIVIVI_HALF_LANES`, default ON).
//! Ported from LMB (`emit/bitcode/opt/half_lanes.rs`).
//!
//! When a module uses native 16-bit `half` operations (`TypeDef::Half`), packed
//! `f16x2` values carried across `i32` `Op::Phi` or `Op::Select` joins and unpacked
//! only via `Trunc -> i16 -> Bitcast -> half` (low lane) and
//! `LShr(_, 16) -> Trunc -> i16 -> Bitcast -> half` (high lane) are split into
//! native `half` `Op::Phi` / `Op::Select` twins whenever the original packed `i32`
//! join becomes completely dead afterwards.

use super::super::Inst;
use super::{Bin, Cast, Const, Module, Op, Ty, TypeDef, V, for_each_operand};

const LANE_DEPTH: u8 = 8;
const LANE_USE_DEPTH: u8 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lane {
    Half(V),
    Bits(u16),
    Undef,
    Join(u32, u8),
}

struct LaneSink {
    trunc: u32,
    join: u32,
    lane: u8,
}

struct LanePair {
    join: u32,
    lane: u8,
    inputs: Vec<Option<Lane>>,
    blocked: bool,
}

impl Module {
    fn lane_of(&self, v: V, lane: u8, is_join: &[bool], depth: u8) -> Option<Lane> {
        if let V::Const(c) = v {
            if matches!(self.consts[c as usize].1, Const::Undef) {
                return Some(Lane::Undef);
            }
            let Some((32, k)) = self.int_k(v) else {
                return None;
            };
            return Some(Lane::Bits((k >> (16 * u32::from(lane))) as u16));
        }
        let V::Inst(i) = v else { return None };
        if self.int_bits(self.insts[i as usize].ty) != Some(32) {
            return None;
        }
        if is_join[i as usize] {
            return Some(Lane::Join(i, lane));
        }
        let depth = depth.checked_sub(1)?;
        match self.insts[i as usize].op {
            Op::Cast(Cast::ZExt, x) if self.int_bits(self.type_of(x)) == Some(16) => {
                if lane == 1 {
                    Some(Lane::Bits(0))
                } else {
                    self.word_of(x, is_join, depth)
                }
            }
            Op::Bin(Bin::And, a, b) => {
                let (x, k) = match (self.int_k(a), self.int_k(b)) {
                    (_, Some((32, k))) => (a, k),
                    (Some((32, k)), _) => (b, k),
                    _ => return None,
                };
                match (k >> (16 * u32::from(lane))) & 0xFFFF {
                    0 => Some(Lane::Bits(0)),
                    0xFFFF => self.lane_of(x, lane, is_join, depth),
                    _ => None,
                }
            }
            Op::Bin(Bin::Or | Bin::Xor, a, b) => {
                self.lane_beside_zero(a, b, lane, is_join, depth)
            }
            Op::Bin(Bin::Add, a, b) => {
                let carry_free = lane == 0
                    || [a, b]
                        .into_iter()
                        .any(|x| self.lane_of(x, 0, is_join, depth) == Some(Lane::Bits(0)));
                if carry_free {
                    self.lane_beside_zero(a, b, lane, is_join, depth)
                } else {
                    None
                }
            }
            Op::Bin(Bin::Shl, x, s) if self.int_k(s) == Some((32, 16)) => {
                if lane == 0 {
                    Some(Lane::Bits(0))
                } else {
                    self.lane_of(x, 0, is_join, depth)
                }
            }
            Op::Bin(Bin::LShr, x, s) if self.int_k(s) == Some((32, 16)) => {
                if lane == 1 {
                    Some(Lane::Bits(0))
                } else {
                    self.lane_of(x, 1, is_join, depth)
                }
            }
            _ => None,
        }
    }

    fn word_of(&self, x: V, is_join: &[bool], depth: u8) -> Option<Lane> {
        if let Some((16, k)) = self.int_k(x) {
            return Some(Lane::Bits(k as u16));
        }
        let V::Inst(i) = x else { return None };
        match self.insts[i as usize].op {
            Op::Cast(Cast::Bitcast, h)
                if matches!(self.types[self.type_of(h).0 as usize], TypeDef::Half) =>
            {
                Some(Lane::Half(h))
            }
            Op::Cast(Cast::Trunc, y) => self.lane_of(y, 0, is_join, depth),
            _ => None,
        }
    }

    fn lane_beside_zero(&self, a: V, b: V, lane: u8, is_join: &[bool], depth: u8) -> Option<Lane> {
        let zero = Some(Lane::Bits(0));
        let la = self.lane_of(a, lane, is_join, depth);
        if la == zero {
            return self.lane_of(b, lane, is_join, depth);
        }
        if self.lane_of(b, lane, is_join, depth) == zero {
            la
        } else {
            None
        }
    }

    fn join_inputs(&self, join: u32) -> Vec<V> {
        match &self.insts[join as usize].op {
            Op::Phi(incoming) => incoming.iter().map(|&(v, _)| v).collect(),
            &Op::Select(_, t, f) => vec![t, f],
            _ => unreachable!(),
        }
    }

    fn is_lane_plumbing(&self, i: u32) -> bool {
        let inst = &self.insts[i as usize];
        self.int_bits(inst.ty) == Some(32)
            && matches!(
                inst.op,
                Op::Bin(
                    Bin::And | Bin::Or | Bin::Xor | Bin::Add | Bin::Shl | Bin::LShr,
                    ..
                )
            )
    }

    fn is_word_trunc(&self, i: u32, i16t: Ty) -> bool {
        let inst = &self.insts[i as usize];
        inst.ty == i16t && matches!(inst.op, Op::Cast(Cast::Trunc, _))
    }

    fn join_dies(&self, join: u32, users: &[Vec<u32>], folded: &[bool], i16t: Ty) -> bool {
        users[join as usize].iter().all(|&u| {
            if folded[u as usize] || self.is_word_trunc(u, i16t) {
                return true;
            }
            if let Op::Bin(Bin::LShr, V::Inst(x), s) = self.insts[u as usize].op
                && x == join
                && self.int_k(s) == Some((32, 16))
                && users[u as usize]
                    .iter()
                    .all(|&t| self.is_word_trunc(t, i16t))
            {
                return true;
            }
            self.plumbing_dies(u, users, folded, LANE_USE_DEPTH)
        })
    }

    fn plumbing_dies(&self, i: u32, users: &[Vec<u32>], folded: &[bool], depth: u8) -> bool {
        let Some(depth) = depth.checked_sub(1) else {
            return false;
        };
        self.is_lane_plumbing(i)
            && users[i as usize]
                .iter()
                .all(|&u| folded[u as usize] || self.plumbing_dies(u, users, folded, depth))
    }

    fn feeds_half(&self, trunc: u32, users: &[Vec<u32>], half: Ty) -> bool {
        users[trunc as usize].iter().any(|&u| {
            let inst = &self.insts[u as usize];
            inst.ty == half && matches!(inst.op, Op::Cast(Cast::Bitcast, _))
        })
    }

    pub(super) fn split_f16x2_joins(&mut self) -> bool {
        let find = |t: TypeDef| {
            self.types
                .iter()
                .position(|x| *x == t)
                .map(|i| Ty(i as u32))
        };
        let (Some(half), Some(i16t), Some(i32t)) = (
            find(TypeDef::Half),
            find(TypeDef::Int(16)),
            find(TypeDef::Int(32)),
        ) else {
            return false;
        };
        let n = self.insts.len();
        let mut home = vec![None; n];
        for (b, blk) in self.blocks.iter().enumerate() {
            for &i in blk.phis.iter().chain(&blk.body) {
                home[i as usize] = Some(b);
            }
        }
        if !(0..n).any(|i| home[i].is_some() && self.insts[i].ty == half) {
            return false;
        }
        let is_join: Vec<bool> = (0..n)
            .map(|i| {
                home[i].is_some()
                    && self.insts[i].ty == i32t
                    && matches!(self.insts[i].op, Op::Phi(_) | Op::Select(..))
            })
            .collect();
        let mut users = vec![Vec::new(); n];
        for blk in &self.blocks {
            for &u in blk.phis.iter().chain(&blk.body) {
                for_each_operand(&self.insts[u as usize].op, |v| {
                    if let V::Inst(d) = v {
                        users[d as usize].push(u);
                    }
                });
            }
        }
        let mut extracts = Vec::new();
        for blk in &self.blocks {
            for &t in &blk.body {
                if !self.is_word_trunc(t, i16t) {
                    continue;
                }
                let Op::Cast(Cast::Trunc, V::Inst(x)) = self.insts[t as usize].op else {
                    continue;
                };
                if is_join[x as usize] {
                    extracts.push(LaneSink {
                        trunc: t,
                        join: x,
                        lane: 0,
                    });
                } else if let Op::Bin(Bin::LShr, V::Inst(j), s) = self.insts[x as usize].op
                    && self.int_k(s) == Some((32, 16))
                    && is_join[j as usize]
                {
                    extracts.push(LaneSink {
                        trunc: t,
                        join: j,
                        lane: 1,
                    });
                }
            }
        }
        let mut slot = vec![[None::<usize>; 2]; n];
        let mut pairs: Vec<LanePair> = Vec::new();
        let mut stack: Vec<(u32, u8)> = extracts
            .iter()
            .filter(|s| self.feeds_half(s.trunc, &users, half))
            .map(|s| (s.join, s.lane))
            .collect();
        while !stack.is_empty() {
            while let Some((join, lane)) = stack.pop() {
                if slot[join as usize][usize::from(lane)].is_some() {
                    continue;
                }
                let inputs: Vec<Option<Lane>> = self
                    .join_inputs(join)
                    .into_iter()
                    .map(|v| self.lane_of(v, lane, &is_join, LANE_DEPTH))
                    .collect();
                for l in inputs.iter().flatten() {
                    if let Lane::Join(q, ql) = *l
                        && slot[q as usize][usize::from(ql)].is_none()
                    {
                        stack.push((q, ql));
                    }
                }
                let blocked = inputs.iter().any(Option::is_none);
                slot[join as usize][usize::from(lane)] = Some(pairs.len());
                pairs.push(LanePair {
                    join,
                    lane,
                    inputs,
                    blocked,
                });
            }
            stack = extracts
                .iter()
                .filter(|s| {
                    let lanes = slot[s.join as usize];
                    lanes.iter().any(Option::is_some) && lanes[usize::from(s.lane)].is_none()
                })
                .map(|s| (s.join, s.lane))
                .collect();
        }
        if pairs.is_empty() {
            return false;
        }
        let mut folded = vec![false; n];
        loop {
            let mut changed = false;
            for p in 0..pairs.len() {
                if pairs[p].blocked {
                    continue;
                }
                let needs_blocked = pairs[p].inputs.iter().flatten().any(|l| match *l {
                    Lane::Join(q, ql) => {
                        slot[q as usize][usize::from(ql)].is_some_and(|d| pairs[d].blocked)
                    }
                    _ => false,
                });
                let sibling_blocked = slot[pairs[p].join as usize]
                    .iter()
                    .flatten()
                    .any(|&s| pairs[s].blocked);
                if needs_blocked || sibling_blocked {
                    pairs[p].blocked = true;
                    changed = true;
                }
            }
            for (j, f) in folded.iter_mut().enumerate() {
                *f = slot[j].iter().any(Option::is_some)
                    && slot[j].iter().flatten().all(|&p| !pairs[p].blocked);
            }
            for j in 0..n {
                if folded[j] && !self.join_dies(j as u32, &users, &folded, i16t) {
                    for p in slot[j].into_iter().flatten() {
                        pairs[p].blocked = true;
                    }
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        if !extracts.iter().any(|s| folded[s.join as usize]) {
            return false;
        }
        let mut twin = vec![[None::<u32>; 2]; n];
        for p in pairs.iter().filter(|p| folded[p.join as usize]) {
            let id = self.insts.len() as u32;
            let b = home[p.join as usize].expect("a placed join");
            let (op, list) = match self.insts[p.join as usize].op {
                Op::Phi(_) => (Op::Phi(Vec::new()), &mut self.blocks[b].phis),
                Op::Select(c, ..) => (
                    Op::Select(c, V::Inst(id), V::Inst(id)),
                    &mut self.blocks[b].body,
                ),
                _ => unreachable!(),
            };
            let at = list
                .iter()
                .position(|&x| x == p.join)
                .expect("a join in its block");
            list.insert(at + 1, id);
            self.insts.push(Inst { ty: half, op });
            twin[p.join as usize][usize::from(p.lane)] = Some(id);
        }
        for p in pairs.iter().filter(|p| folded[p.join as usize]) {
            let lanes: Vec<V> = p
                .inputs
                .iter()
                .map(|l| match l.expect("an unblocked lane") {
                    Lane::Half(h) => h,
                    Lane::Bits(bits) => self.f16(bits),
                    Lane::Undef => self.undef(half),
                    Lane::Join(q, ql) => {
                        V::Inst(twin[q as usize][usize::from(ql)].expect("a folded twin"))
                    }
                })
                .collect();
            let op = match &self.insts[p.join as usize].op {
                Op::Phi(incoming) => Op::Phi(
                    incoming
                        .iter()
                        .zip(&lanes)
                        .map(|(&(_, b), &v)| (v, b))
                        .collect(),
                ),
                &Op::Select(c, ..) => Op::Select(c, lanes[0], lanes[1]),
                _ => unreachable!(),
            };
            let id = twin[p.join as usize][usize::from(p.lane)].expect("a folded twin");
            self.insts[id as usize].op = op;
        }
        for s in extracts.iter().filter(|s| folded[s.join as usize]) {
            let id = twin[s.join as usize][usize::from(s.lane)].expect("a folded twin");
            self.insts[s.trunc as usize].op = Op::Cast(Cast::Bitcast, V::Inst(id));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Attr, MODULE, Term, pred};
    use super::*;

    struct HalfLab {
        m: Module,
        half: Ty,
        i16t: Ty,
        i32t: Ty,
        load_h: V,
        load_i: V,
        use_h: V,
        use_i: V,
    }

    fn half_lab() -> HalfLab {
        let mut m = Module::default();
        let void = m.void();
        let half = m.half();
        let i16t = m.int(16);
        let i32t = m.int(32);
        let main_ty = m.func_ty(void, vec![]);
        m.ptr(main_ty);
        m.function("main", main_ty, None, true);
        let lh_ty = m.func_ty(half, vec![i32t]);
        m.ptr(lh_ty);
        let load_h = m.function("dx.op.loadHalf", lh_ty, Some(Attr::ReadNone), false);
        let li_ty = m.func_ty(i32t, vec![i32t]);
        m.ptr(li_ty);
        let load_i = m.function("dx.op.loadInt", li_ty, Some(Attr::ReadNone), false);
        let uh_ty = m.func_ty(void, vec![half]);
        m.ptr(uh_ty);
        let use_h = m.function("dx.op.useHalf", uh_ty, Some(Attr::NoUnwind), false);
        let ui_ty = m.func_ty(void, vec![i32t]);
        m.ptr(ui_ty);
        let use_i = m.function("dx.op.useInt", ui_ty, Some(Attr::NoUnwind), false);
        HalfLab {
            m,
            half,
            i16t,
            i32t,
            load_h,
            load_i,
            use_h,
            use_i,
        }
    }

    impl HalfLab {
        fn pack(&mut self, blk: usize, lo: V, hi: V) -> V {
            let lo16 = self.m.cast(blk, Cast::Bitcast, lo, self.i16t);
            let hi16 = self.m.cast(blk, Cast::Bitcast, hi, self.i16t);
            let lo32 = self.m.cast(blk, Cast::ZExt, lo16, self.i32t);
            let hi32 = self.m.cast(blk, Cast::ZExt, hi16, self.i32t);
            let sh16 = self.m.i32(16);
            let hi_sh = self.m.bin(blk, Bin::Shl, hi32, sh16);
            self.m.bin(blk, Bin::Or, lo32, hi_sh)
        }

        fn unpack(&mut self, blk: usize, packed: V) -> (V, V) {
            let lo16 = self.m.cast(blk, Cast::Trunc, packed, self.i16t);
            let lo = self.m.cast(blk, Cast::Bitcast, lo16, self.half);
            let sh16 = self.m.i32(16);
            let hi32 = self.m.bin(blk, Bin::LShr, packed, sh16);
            let hi16 = self.m.cast(blk, Cast::Trunc, hi32, self.i16t);
            let hi = self.m.cast(blk, Cast::Bitcast, hi16, self.half);
            (lo, hi)
        }
    }

    #[test]
    fn splits_packed_f16x2_phi_lanes_into_native_half_phis() {
        let mut lab = half_lab();
        let [entry, left, right, join] = std::array::from_fn(|_| lab.m.new_block());
        let zero = lab.m.i32(0);
        let one = lab.m.i32(1);
        let two = lab.m.i32(2);
        let three = lab.m.i32(3);
        let flag = lab.m.call(entry, lab.load_i, vec![zero]);
        let cond = lab.m.cmp(entry, pred::NE, flag, zero);
        lab.m.terminate(entry, Term::CondBr(cond, left, right));

        let l0 = lab.m.call(left, lab.load_h, vec![zero]);
        let l1 = lab.m.call(left, lab.load_h, vec![one]);
        let p_left = lab.pack(left, l0, l1);
        lab.m.terminate(left, Term::Br(join));

        let r0 = lab.m.call(right, lab.load_h, vec![two]);
        let r1 = lab.m.call(right, lab.load_h, vec![three]);
        let p_right = lab.pack(right, r0, r1);
        lab.m.terminate(right, Term::Br(join));

        let phi = lab.m.phi(join, lab.i32t);
        lab.m.set_phi(phi, vec![(p_left, left), (p_right, right)]);
        let (lo, hi) = lab.unpack(join, phi);
        let sum = lab.m.bin(join, Bin::Add, lo, hi);
        lab.m.call(join, lab.use_h, vec![sum]);
        lab.m.terminate(join, Term::Ret);

        crate::emit::with_half_lanes(true, || lab.m.optimise(MODULE));

        // Original i32 phi is gone, replaced by two native `half` phis.
        assert_eq!(lab.m.blocks[join].phis.len(), 2);
        for &p in &lab.m.blocks[join].phis {
            assert_eq!(lab.m.insts[p as usize].ty, lab.half);
        }
        assert!(!lab.m.write().is_empty());
    }

    #[test]
    fn splits_packed_f16x2_select_lanes_with_const_and_undef() {
        let mut lab = half_lab();
        let entry = lab.m.new_block();
        let zero = lab.m.i32(0);
        let one = lab.m.i32(1);
        let flag = lab.m.call(entry, lab.load_i, vec![zero]);
        let cond = lab.m.cmp(entry, pred::NE, flag, zero);

        let h0 = lab.m.call(entry, lab.load_h, vec![zero]);
        let h1 = lab.m.call(entry, lab.load_h, vec![one]);
        let packed = lab.pack(entry, h0, h1);
        // Constant 0x3C00_4000 => low half 0x4000 (2.0), high half 0x3C00 (1.0).
        let k = lab.m.i32(0x3C00_4000);
        let sel1 = lab.m.select(entry, cond, packed, k);
        let u = lab.m.undef(lab.i32t);
        let sel2 = lab.m.select(entry, cond, sel1, u);
        let (lo, hi) = lab.unpack(entry, sel2);
        let sum = lab.m.bin(entry, Bin::Add, lo, hi);
        lab.m.call(entry, lab.use_h, vec![sum]);
        lab.m.terminate(entry, Term::Ret);

        crate::emit::with_half_lanes(true, || lab.m.optimise(MODULE));

        let half_selects = lab.m.blocks[entry]
            .body
            .iter()
            .filter(|&&i| {
                lab.m.insts[i as usize].ty == lab.half
                    && matches!(lab.m.insts[i as usize].op, Op::Select(..))
            })
            .count();
        let i32_selects = lab.m.blocks[entry]
            .body
            .iter()
            .filter(|&&i| {
                lab.m.insts[i as usize].ty == lab.i32t
                    && matches!(lab.m.insts[i as usize].op, Op::Select(..))
            })
            .count();
        assert!(half_selects >= 2, "expected native half selects, got {half_selects}");
        assert_eq!(i32_selects, 0, "packed i32 selects should be dead and eliminated");
        assert!(!lab.m.write().is_empty());
    }

    #[test]
    fn blocks_split_when_packed_i32_join_has_non_trunc_user() {
        let mut lab = half_lab();
        let entry = lab.m.new_block();
        let zero = lab.m.i32(0);
        let one = lab.m.i32(1);
        let flag = lab.m.call(entry, lab.load_i, vec![zero]);
        let cond = lab.m.cmp(entry, pred::NE, flag, zero);
        let h0 = lab.m.call(entry, lab.load_h, vec![zero]);
        let h1 = lab.m.call(entry, lab.load_h, vec![one]);
        let packed = lab.pack(entry, h0, h1);
        let k = lab.m.i32(0x3C00_4000);
        let sel = lab.m.select(entry, cond, packed, k);
        let (lo, _) = lab.unpack(entry, sel);
        lab.m.call(entry, lab.use_h, vec![lo]);
        // Extra i32 user keeps `sel` alive, so splitting must not happen.
        lab.m.call(entry, lab.use_i, vec![sel]);
        lab.m.terminate(entry, Term::Ret);

        assert!(!lab.m.split_f16x2_joins());
    }

    #[test]
    fn pipeline_respects_half_lanes_switch() {
        let build = || {
            let mut lab = half_lab();
            let entry = lab.m.new_block();
            let zero = lab.m.i32(0);
            let one = lab.m.i32(1);
            let flag = lab.m.call(entry, lab.load_i, vec![zero]);
            let cond = lab.m.cmp(entry, pred::NE, flag, zero);
            let h0 = lab.m.call(entry, lab.load_h, vec![zero]);
            let h1 = lab.m.call(entry, lab.load_h, vec![one]);
            let packed = lab.pack(entry, h0, h1);
            let k = lab.m.i32(0x3C00_4000);
            let sel = lab.m.select(entry, cond, packed, k);
            let (lo, hi) = lab.unpack(entry, sel);
            let sum = lab.m.bin(entry, Bin::Add, lo, hi);
            lab.m.call(entry, lab.use_h, vec![sum]);
            lab.m.terminate(entry, Term::Ret);
            lab
        };
        for on in [true, false] {
            let mut lab = build();
            crate::emit::with_half_lanes(on, || lab.m.optimise(MODULE));
            let has_half_select = lab.m.blocks[0].body.iter().any(|&i| {
                lab.m.insts[i as usize].ty == lab.half
                    && matches!(lab.m.insts[i as usize].op, Op::Select(..))
            });
            assert_eq!(has_half_select, on);
            assert!(!lab.m.write().is_empty());
        }
    }
}
