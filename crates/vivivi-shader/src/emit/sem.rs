//! The console instructions' value semantics, shared by today's lowering (`lower.rs`) and the v2 translator
//! (`native\\v2-architecture.md`, stage S0-A): each function computes a console operation's result from its
//! operands' host values in the block `c` of a shader `s`, and nothing else (no register reads or writes, no guards).
//! Moved out of `lower.rs` unchanged, call for call, so today's output is byte-identical (checked on the whole corpus).

use super::bitcode::{Attr, Bin, Cast, Term, V, pred};
use super::shader::{Shader, flags};
use crate::gfx10::{Fields, NULL, Operand};
use crate::ir::{EXEC, Inst, Reg, Value};
use super::lower::{LANE_MASK, Numeric, Val, buffer_format, half_shift};
use crate::native::RootType;

const TWO_PI: f32 = std::f32::consts::TAU;

/// What a lowering gives the shared value semantics: the shader being written, the block a value is made in,
/// and a console instruction's sources as host values (`src`: as bits, `fsrc`: as a float with the input
/// modifiers). Implemented by today's lowering (`lower.rs`) and by v2's emitter.
pub(super) trait Ops {
    fn shader(&mut self) -> &mut Shader;
    fn cur(&self) -> usize;
    fn src(&mut self, inst: &Inst, k: usize) -> Result<V, Why>;
    fn fsrc(&mut self, inst: &Inst, k: usize) -> Result<V, Why>;
    /// Whether a reciprocal's result is read by a rounding to a whole number (lower.rs `rcp_quantized`).
    fn rcp_quantized(&self, inst: &Inst) -> bool;
    /// An f32 narrowed to half bits by the program's f16 rounding mode.
    fn f16_narrow(&mut self, f: V) -> V;
    /// Whether a 16-bit float operation here takes the host's own half operation
    /// ([`super::lower::f16_half_ops`]): MODE rounds 16-bit results to nearest even at this point,
    /// and the instruction has no output modifier (`omod`).
    fn half_ops_here(&self, omod: u8, clamp: bool) -> bool;
    /// Whether this `v_div_fixup_f32` is collapsed directly to a single host `fdiv`
    /// under [`super::lower::sem_here`].
    fn fast_div_here(&self) -> bool {
        false
    }
    /// `x` placed in the low half of register `reg` as `inst` writes it (the high half kept).
    fn low_half(&mut self, inst: &Inst, reg: u8, x: V) -> V;
    /// A 16-bit float source operand as f32.
    fn f16_operand(&mut self, inst: &Inst, op: &Operand) -> Result<V, Why>;
    /// A 64-bit source operand's two dwords.
    fn f64_pair(&mut self, inst: &Inst, k: usize) -> Result<(V, V), Why>;
    /// Source operands read for 16-bit, packed and 64-bit operations, and the result writes, as the lowering
    /// has them (v2's emitter: no guard).
    fn half_fsrc(&mut self, inst: &Inst, k: usize) -> Result<V, Why>;
    fn half_src(&mut self, inst: &Inst, k: usize) -> Result<V, Why>;
    fn packed_src(&mut self, inst: &Inst, k: usize, high: bool, float: bool) -> Result<V, Why>;
    fn i32_of(&mut self, v: Value) -> Result<V, Why>;
    fn src64(&mut self, inst: &Inst, k: usize) -> Result<V, Why>;
    fn src64_dwords(&mut self, inst: &Inst, k: usize) -> Result<(V, V), Why>;
    fn write_f(&mut self, inst: &Inst, f: V, guard: Option<V>) -> Result<(), Why>;
    fn write_i(&mut self, inst: &Inst, x: V, guard: Option<V>) -> Result<(), Why>;
    fn write_half(&mut self, inst: &Inst, x: V, guard: Option<V>) -> Result<(), Why>;
    fn write(&mut self, inst: &Inst, reg: Reg, x: V, guard: Option<V>);
    /// A compare's result: a known lane value (`lane`) or the lane's bit (`lane_bits_for`).
    fn lane(&mut self, inst: &Inst, value: Option<bool>);
    fn lane_bits_for(&mut self, inst: &Inst, r: V);
    fn cvt_norm16(&mut self, inst: &Inst, signed: bool) -> Result<V, Why>;
    /// A scalar result: a register value's host value (`set`; `None` = not read later).
    fn set(&mut self, v: Option<Value>, val: Val);
    /// Whether a scalar value is a lane mask (lowered by the mask analysis, not as bits).
    fn is_mask(&self, v: Option<Value>) -> bool;
    /// The scalar condition bit an instruction reads.
    fn scc_in(&mut self, inst: &Inst) -> Result<V, Why>;
    /// An operand as bits.
    fn operand(&mut self, inst: &Inst, op: &Operand) -> Result<V, Why>;
    /// Whether sources `j` and `k` of `inst` are the same value with the same input modifiers.
    fn same_fsrc(&self, inst: &Inst, j: usize, k: usize) -> bool;
    fn shader_ref(&self) -> &Shader;
    /// Moves the lowering on to block `b` (a function that made blocks ends in its last one).
    fn set_cur(&mut self, b: usize);
    /// The pure helpers ([`Sem`]) in the current block.
    fn sem(&mut self) -> Sem<'_> {
        let c = self.cur();
        Sem { s: self.shader(), c }
    }
}

type Why = &'static str;

/// What [`valu_value`] made: a value written as a float or as bits.
pub(super) enum Out {
    Float(V),
    Int(V),
}


/// A shader and the block a value is computed in.
pub(super) struct Sem<'s> {
    pub s: &'s mut Shader,
    pub c: usize,
}

impl Sem<'_> {
    /// [`Self::f16_bits`] by the host's conversion ([`super::lower::f16_native`]). Toward zero: the host's
    /// `legacyF32ToF16` (AMD's `v_cvt_pkrtz_f16_f32`) of `|x|`, `x`'s sign or-ed in. To nearest
    /// even, with `a = |x|`:
    /// - `K = 2^(e+13)`, `e` the exponent of `a` held to -14..15: the f32 sum `a + K` has a
    ///   unit in the last place of `2^(e-10)`, the half's unit at `a` (`2^-24` for every half
    ///   denormal), so it rounds `a` to the half grid, to nearest even; `(a + K) - K` is exact;
    /// - from 65520 on (and an infinity) the infinity; a NaN goes through the adds as itself;
    /// - `x`'s sign put back, then converted: exact, since the value is a half (or an infinity
    ///   or a NaN, whose top payload bits the conversion keeps, quieted, as the console does).
    /// f32 denormals give `+-0` whether the host flushes them or not (`a + K` is `K`).
    pub(super) fn f16_bits_native(&mut self, f: V, rtz: bool) -> V {
        // A NaN as the long form makes it (its payload's top bits, quieted, its sign): inside real
        // programs the host's adds and conversion gave NaNs another sign and payload (v2diff, 13 Dec:
        // all 139 differing dwords of 12 heavy programs were NaNs), while every other input matched.
        let r = self.f16_bits_native_raw(f, rtz);
        let c = self.c;
        let x = self.as_int(f);
        let k = |l: &mut Self, v: u32| l.s.m.i32(v);
        let (kabs, inf, k13, k16) = (k(self, 0x7FFF_FFFF), k(self, 0x7F80_0000), k(self, 13), k(self, 16));
        let a = self.s.m.bin(c, Bin::And, x, kabs);
        let is_nan = self.s.m.cmp(c, pred::IUGT, a, inf);
        let payload = self.s.m.bin(c, Bin::LShr, a, k13);
        let (low10, quiet, top) = (k(self, 0x3FF), k(self, 0x7E00), k(self, 0x8000));
        let payload = self.s.m.bin(c, Bin::And, payload, low10);
        let nan = self.s.m.bin(c, Bin::Or, payload, quiet);
        let t = self.s.m.bin(c, Bin::LShr, x, k16);
        let sign = self.s.m.bin(c, Bin::And, t, top);
        let nan = self.s.m.bin(c, Bin::Or, nan, sign);
        self.s.m.select(c, is_nan, nan, r)
    }

    /// [`Self::f16_bits_native`] before its NaN rule.
    fn f16_bits_native_raw(&mut self, f: V, rtz: bool) -> V {
        let c = self.c;
        let i32t = self.s.t.i32;
        let x = self.as_int(f);
        if rtz {
            // Of |f|, the sign put back after: AMD's compiler folds an f32 add (or multiply)
            // that feeds the conversion straight into one `v_fma_mixlo_f16` (one rounding, not
            // the console's two); it cannot through the absolute value.
            let a = self.unary(6, f);
            let h = self.s.op(c, "legacyF32ToF16", Attr::ReadNone, i32t, 130, &[a]);
            let k16 = self.s.m.i32(16);
            let t = self.s.m.bin(c, Bin::LShr, x, k16);
            let m = self.s.m.i32(0x8000);
            let sign = self.s.m.bin(c, Bin::And, t, m);
            return self.s.m.bin(c, Bin::Or, h, sign);
        }
        let k = |l: &mut Self, v: u32| l.s.m.i32(v);
        let m = k(self, 0x7F80_0000);
        let e = self.s.m.bin(c, Bin::And, x, m);
        let least = k(self, 0x3880_0000);
        let e = self.s.op(c, "binary.i32", Attr::ReadNone, i32t, 39, &[e, least]);
        let most = k(self, 0x4700_0000);
        let e = self.s.op(c, "binary.i32", Attr::ReadNone, i32t, 40, &[e, most]);
        let up = k(self, 0x0680_0000);
        let big = self.s.m.bin(c, Bin::Add, e, up);
        let big = self.as_float(big);
        let a = self.unary(6, f);
        let t = self.s.m.bin(c, Bin::Add, a, big);
        let y = self.s.m.bin(c, Bin::Sub, t, big);
        let edge = self.s.m.f32(0x477F_F000);
        let over = self.s.m.cmp(c, pred::OGE, a, edge);
        let inf = self.s.m.f32(0x7F80_0000);
        let y = self.s.m.select(c, over, inf, y);
        let y = self.as_int(y);
        let m = k(self, 0x8000_0000);
        let sign = self.s.m.bin(c, Bin::And, x, m);
        let y = self.s.m.bin(c, Bin::Or, y, sign);
        let y = self.as_float(y);
        self.s.op(c, "legacyF32ToF16", Attr::ReadNone, i32t, 130, &[y])
    }
    /// The shader (as [`Ops::shader`], for closures written for both).
    fn shader(&mut self) -> &mut Shader {
        self.s
    }
    /// v_div_scale_f32's value and its flag (the lane's VCC bit): src0 `a` scaled by 2^64 or 2^-64 where the
    /// division of `num` by `den` would lose range, NaN for a zero numerator or denominator.
    pub(super) fn div_scale(&mut self, a: V, den: V, num: V) -> (V, V) {
        let c = self.c;
        let (ai, ni, di) = (self.as_int(a), self.as_int(num), self.as_int(den));
        let (k23, k255, kabs) = (
            self.s.m.i32(23),
            self.s.m.i32(0xFF),
            self.s.m.i32(0x7FFF_FFFF),
        );
        let (zero, k23_exp, k232_exp, k96) = (
            self.s.m.i32(0),
            self.s.m.i32(23),
            self.s.m.i32(232),
            self.s.m.i32(96),
        );
        let exp_of = |l: &mut Self, x: V| {
            let s = l.shader().m.bin(c, Bin::LShr, x, k23);
            l.shader().m.bin(c, Bin::And, s, k255)
        };
        let (e1, e2) = (exp_of(self, ni), exp_of(self, di));
        let n_abs = self.s.m.bin(c, Bin::And, ni, kabs);
        let d_abs = self.s.m.bin(c, Bin::And, di, kabs);
        let z1 = self.s.m.cmp(c, pred::EQ, n_abs, zero);
        let z2 = self.s.m.cmp(c, pred::EQ, d_abs, zero);
        let any_zero = self.s.m.bin(c, Bin::Or, z1, z2);
        let special = {
            let s1 = self.s.m.cmp(c, pred::EQ, e1, k255);
            let s2 = self.s.m.cmp(c, pred::EQ, e2, k255);
            let a12 = self.s.m.bin(c, Bin::Or, s1, s2);
            self.s.m.bin(c, Bin::Or, a12, any_zero)
        };
        let is_den = self.s.m.cmp(c, pred::EQ, ai, di);
        let diff = self.s.m.bin(c, Bin::Sub, e2, e1);
        let den_tiny = self.s.m.cmp(c, pred::IULE, e2, k23_exp);
        let den_huge = self.s.m.cmp(c, pred::IUGE, e2, k232_exp);
        let num_tiny_exp = self.s.m.cmp(c, pred::IULE, e1, k23_exp);
        let num_huge = self.s.m.cmp(c, pred::IUGE, e1, k232_exp);
        let num_gap = self.s.m.cmp(c, pred::SGE, diff, k96);
        let not_den_huge = {
            let t = self.s.m.bool(true);
            self.s.m.bin(c, Bin::Xor, den_huge, t)
        };
        let num_gap = self.s.m.bin(c, Bin::And, num_gap, not_den_huge);
        let num_tiny = self.s.m.bin(c, Bin::Or, num_tiny_exp, num_gap);
        let up_raw = self.s.m.select(c, is_den, den_tiny, num_tiny);
        let dn_raw = self.s.m.select(c, is_den, den_huge, num_huge);
        let not_special = {
            let t = self.s.m.bool(true);
            self.s.m.bin(c, Bin::Xor, special, t)
        };
        let up = self.s.m.bin(c, Bin::And, up_raw, not_special);
        let dn = self.s.m.bin(c, Bin::And, dn_raw, not_special);
        let uncancelled = {
            let x_tiny = self.s.m.bin(c, Bin::Xor, den_tiny, num_tiny);
            let x_huge = self.s.m.bin(c, Bin::Xor, den_huge, num_huge);
            self.s.m.bin(c, Bin::Or, x_tiny, x_huge)
        };
        let flag_raw = self.s.m.select(c, is_den, uncancelled, up_raw);
        let flag = self.s.m.bin(c, Bin::And, flag_raw, not_special);
        let k_up = self.s.m.f32(0x5F80_0000);
        let k_dn = self.s.m.f32(0x1F80_0000);
        let a_up = self.s.m.bin(c, Bin::Mul, a, k_up);
        let a_dn = self.s.m.bin(c, Bin::Mul, a, k_dn);
        let r = self.s.m.select(c, dn, a_dn, a);
        let r = self.s.m.select(c, up, a_up, r);
        let qnan = self.s.m.f32(0x7FC0_0000);
        let r = self.s.m.select(c, any_zero, qnan, r);
        (r, flag)
    }
    /// v_div_fmas_f32: `a * bb + cc`, scaled by 2^64 or 2^-64 (by `cc`'s exponent) where `vcc` holds.
    pub(super) fn div_fmas(&mut self, a: V, bb: V, cc: V, vcc: V) -> V {
        let c = self.c;
        let tmp = self.fmad(a, bb, cc);
        let ci = self.as_int(cc);
        let (k23, k255, k128) = (self.s.m.i32(23), self.s.m.i32(0xFF), self.s.m.i32(128));
        let sh = self.s.m.bin(c, Bin::LShr, ci, k23);
        let exp = self.s.m.bin(c, Bin::And, sh, k255);
        let exp_ge = self.s.m.cmp(c, pred::IUGE, exp, k128);
        let (k_up, k_dn) = (self.s.m.f32(0x5F80_0000), self.s.m.f32(0x1F80_0000));
        let scale = self.s.m.select(c, exp_ge, k_up, k_dn);
        let scaled = self.s.m.bin(c, Bin::Mul, tmp, scale);
        let r = self.s.m.select(c, vcc, scaled, tmp);
        r
    }
    pub(super) fn add_sub_carry(&mut self, c: usize, add: bool, a: V, b: V, cin: Option<V>) -> (V, V) {
        let op = if add { Bin::Add } else { Bin::Sub };
        let mut r = self.s.m.bin(c, op, a, b);
        // Without a carry in: a + b wraps below a; a - b borrows when a < b.
        let mut carry = if add {
            self.s.m.cmp(c, pred::IULT, r, a)
        } else {
            self.s.m.cmp(c, pred::IULT, a, b)
        };
        if let Some(cin) = cin {
            let one = self.s.m.cast(c, Cast::ZExt, cin, self.s.t.i32);
            let t = r;
            r = self.s.m.bin(c, op, t, one);
            // The carry in carries on when the partial result is all ones
            // (add) or zero (sub).
            let edge = self.s.m.i32(if add { u32::MAX } else { 0 });
            let at_edge = self.s.m.cmp(c, pred::EQ, t, edge);
            let more = self.s.m.bin(c, Bin::And, cin, at_edge);
            carry = self.s.m.bin(c, Bin::Or, carry, more);
        }
        (r, carry)
    }
    pub(super) fn rcp_rounded(&mut self, a: V, r: V) -> V {
        let c = self.c;
        let k = |l: &mut Self, v: u32| l.shader().m.i32(v);
        let ab = self.as_int(a);
        let r0 = self.as_int(r);
        let (frac, hidden) = (k(self, 0x7F_FFFF), k(self, 0x80_0000));
        let (zero, one, k23, k255) = (k(self, 0), k(self, 1), k(self, 23), k(self, 255));
        let ma = self.s.m.bin(c, Bin::And, ab, frac);
        let ma = self.s.m.bin(c, Bin::Or, ma, hidden);
        let e = self.s.m.bin(c, Bin::LShr, ab, k23);
        let e = self.s.m.bin(c, Bin::And, e, k255);
        let e1 = self.s.m.bin(c, Bin::Sub, e, one);
        let top = k(self, super::lower::RCP_EXP_MAX - 1);
        let normal = self.s.m.cmp(c, pred::IULE, e1, top);
        let mr = self.s.m.bin(c, Bin::And, r0, frac);
        let mr = self.s.m.bin(c, Bin::Or, mr, hidden);
        let d = self.s.m.bin(c, Bin::Mul, ma, mr);
        // `1 / ma` = |r| * 2^(e - 127) * 2^-23; `a`'s exponent bits as a float are 2^(e - 127)
        let (abs, exp) = (k(self, 0x7FFF_FFFF), k(self, 0x7F80_0000));
        let inv = self.s.m.bin(c, Bin::And, r0, abs);
        let inv = self.as_float(inv);
        let scale = self.s.m.bin(c, Bin::And, ab, exp);
        let scale = self.as_float(scale);
        let inv = self.s.m.bin(c, Bin::Mul, inv, scale);
        let ulp = self.s.m.f32(0x3400_0000);
        let inv = self.s.m.bin(c, Bin::Mul, inv, ulp);
        let df = self.s.m.cast(c, Cast::SiToFp, d, self.s.t.f32);
        let off = self.s.m.bin(c, Bin::Mul, df, inv);
        let off = self.unary(26, off);
        let off = self.s.m.cast(c, Cast::FpToSi, off, self.s.t.i32);
        let rb = self.s.m.bin(c, Bin::Sub, r0, off);
        let mr = self.s.m.bin(c, Bin::And, rb, frac);
        let mr = self.s.m.bin(c, Bin::Or, mr, hidden);
        let d = self.s.m.bin(c, Bin::Mul, ma, mr);
        let d2 = self.s.m.bin(c, Bin::Shl, d, one);
        let nma = self.s.m.bin(c, Bin::Sub, zero, ma);
        let high = self.s.m.cmp(c, pred::SGT, d2, ma);
        let down = self.s.m.select(c, high, one, zero);
        let rb = self.s.m.bin(c, Bin::Sub, rb, down);
        let low = self.s.m.cmp(c, pred::SLT, d2, nma);
        let up = self.s.m.select(c, low, one, zero);
        let rb = self.s.m.bin(c, Bin::Add, rb, up);
        let rb = self.s.m.select(c, normal, rb, r0);
        self.as_float(rb)
    }
    pub(super) fn f64_to_f32_bits(&mut self, lo: V, hi: V) -> V {
        let c = self.c;
        let k0 = self.s.m.i32(0);
        let k1 = self.s.m.i32(1);
        let sign_mask = self.s.m.i32(0x8000_0000);
        let sign = self.s.m.bin(c, Bin::And, hi, sign_mask);

        let k20 = self.s.m.i32(20);
        let k7ff = self.s.m.i32(0x7FF);
        let exp64 = self.s.m.bin(c, Bin::LShr, hi, k20);
        let exp64 = self.s.m.bin(c, Bin::And, exp64, k7ff);

        let frac_mask = self.s.m.i32(0x000F_FFFF);
        let frac_hi = self.s.m.bin(c, Bin::And, hi, frac_mask);
        let frac_any = self.s.m.bin(c, Bin::Or, frac_hi, lo);
        let frac_nz = self.s.m.cmp(c, pred::NE, frac_any, k0);

        let k3 = self.s.m.i32(3);
        let k29 = self.s.m.i32(29);
        let m23_hi = self.s.m.bin(c, Bin::Shl, frac_hi, k3);
        let m23_lo = self.s.m.bin(c, Bin::LShr, lo, k29);
        let m23 = self.s.m.bin(c, Bin::Or, m23_hi, m23_lo);

        let rem_mask = self.s.m.i32(0x1FFF_FFFF);
        let rem = self.s.m.bin(c, Bin::And, lo, rem_mask);
        let half_rem = self.s.m.i32(0x1000_0000);
        let gt_half = self.s.m.cmp(c, pred::IUGT, rem, half_rem);
        let eq_half = self.s.m.cmp(c, pred::EQ, rem, half_rem);
        let m23_odd_bit = self.s.m.bin(c, Bin::And, m23, k1);
        let m23_odd = self.s.m.cmp(c, pred::NE, m23_odd_bit, k0);
        let tie_up = self.s.m.bin(c, Bin::And, eq_half, m23_odd);
        let norm_round = self.s.m.bin(c, Bin::Or, gt_half, tie_up);
        let norm_inc = self.s.m.select(c, norm_round, k1, k0);

        // Normal range: exp64 in [897, 1150] -> exp32 in [1, 254].
        let k896 = self.s.m.i32(896);
        let k23 = self.s.m.i32(23);
        let exp32 = self.s.m.bin(c, Bin::Sub, exp64, k896);
        let exp32_sh = self.s.m.bin(c, Bin::Shl, exp32, k23);
        let norm_body = self.s.m.bin(c, Bin::Add, exp32_sh, m23);
        let norm_body = self.s.m.bin(c, Bin::Add, norm_body, norm_inc);
        let norm_res = self.s.m.bin(c, Bin::Or, sign, norm_body);

        // Subnormal range: exp64 in [874, 896] -> shift in [1, 23].
        let k897 = self.s.m.i32(897);
        let k32 = self.s.m.i32(32);
        let k31 = self.s.m.i32(31);
        let imp = self.s.m.i32(0x0080_0000);
        let sig24 = self.s.m.bin(c, Bin::Or, imp, m23);
        let raw_shift = self.s.m.bin(c, Bin::Sub, k897, exp64);
        // Clamp shift to [1, 23] so shifts never produce poison outside the subnormal branch.
        let lt1 = self.s.m.cmp(c, pred::IULT, raw_shift, k1);
        let shift = self.s.m.select(c, lt1, k1, raw_shift);
        let gt23 = self.s.m.cmp(c, pred::IUGT, shift, k23);
        let shift = self.s.m.select(c, gt23, k23, shift);
        let sub_m = self.s.m.bin(c, Bin::LShr, sig24, shift);
        let inv_shift = self.s.m.bin(c, Bin::Sub, k32, shift);
        let lost = self.s.m.bin(c, Bin::Shl, sig24, inv_shift);
        let round_bit = self.s.m.bin(c, Bin::LShr, lost, k31);
        let round_on = self.s.m.cmp(c, pred::NE, round_bit, k0);
        let low31 = self.s.m.i32(0x7FFF_FFFF);
        let lost_lo = self.s.m.bin(c, Bin::And, lost, low31);
        let sticky = self.s.m.bin(c, Bin::Or, lost_lo, rem);
        let sticky_on = self.s.m.cmp(c, pred::NE, sticky, k0);
        let sub_odd_bit = self.s.m.bin(c, Bin::And, sub_m, k1);
        let sub_odd = self.s.m.cmp(c, pred::NE, sub_odd_bit, k0);
        let sub_tie = self.s.m.bin(c, Bin::Or, sticky_on, sub_odd);
        let sub_round = self.s.m.bin(c, Bin::And, round_on, sub_tie);
        let sub_inc = self.s.m.select(c, sub_round, k1, k0);
        let sub_body = self.s.m.bin(c, Bin::Add, sub_m, sub_inc);
        let sub_res = self.s.m.bin(c, Bin::Or, sign, sub_body);

        // Underflow range: exp64 < 874. Only exp64 == 873 with non-zero fraction rounds up to min subnormal (1).
        let k873 = self.s.m.i32(873);
        let eq873 = self.s.m.cmp(c, pred::EQ, exp64, k873);
        let round_min = self.s.m.bin(c, Bin::And, eq873, frac_nz);
        let min_bit = self.s.m.select(c, round_min, k1, k0);
        let under_res = self.s.m.bin(c, Bin::Or, sign, min_bit);

        // Overflow / Inf / NaN: exp64 >= 1151.
        let is_exp_all = self.s.m.cmp(c, pred::EQ, exp64, k7ff);
        let is_nan = self.s.m.bin(c, Bin::And, is_exp_all, frac_nz);
        let inf_bits = self.s.m.i32(0x7F80_0000);
        let qnan_bits = self.s.m.i32(0x7FC0_0000);
        let nan_body = self.s.m.bin(c, Bin::Or, qnan_bits, m23);
        let over_body = self.s.m.select(c, is_nan, nan_body, inf_bits);
        let over_res = self.s.m.bin(c, Bin::Or, sign, over_body);

        // Select final result by exponent range.
        let k874 = self.s.m.i32(874);
        let k1151 = self.s.m.i32(1151);
        let is_under = self.s.m.cmp(c, pred::IULT, exp64, k874);
        let is_sub = self.s.m.cmp(c, pred::IULT, exp64, k897);
        let is_over = self.s.m.cmp(c, pred::IUGE, exp64, k1151);
        let r = self.s.m.select(c, is_over, over_res, norm_res);
        let r = self.s.m.select(c, is_sub, sub_res, r);
        self.s.m.select(c, is_under, under_res, r)
    }
    pub(super) fn as_float(&mut self, x: V) -> V {
        self.s.m.cast(self.c, Cast::Bitcast, x, self.s.t.f32)
    }
    pub(super) fn as_int(&mut self, f: V) -> V {
        self.s.m.cast(self.c, Cast::Bitcast, f, self.s.t.i32)
    }
    pub(super) fn unary(&mut self, op: u32, f: V) -> V {
        self.s.op(
            self.c,
            "unary.f32",
            Attr::ReadNone,
            self.s.t.f32,
            op,
            &[f],
        )
    }
    pub(super) fn binary(&mut self, op: u32, a: V, b: V) -> V {
        self.s.op(
            self.c,
            "binary.f32",
            Attr::ReadNone,
            self.s.t.f32,
            op,
            &[a, b],
        )
    }
    /// The hardware's maximum (`max`) or minimum of two floats: DXIL's FMax/FMin, with -0 ordered
    /// below +0 (RDNA2 ISA, `v_max_f32`). With [`super::lower::shader_sem`] the host's own
    /// FMax/FMin alone, which on RDNA 2 order the zeros that way.
    pub(super) fn max_min(&mut self, max: bool, a: V, b: V) -> V {
        let c = self.c;
        let r = self.binary(if max { 35 } else { 36 }, a, b);
        if super::lower::sem_max_here() {
            return r;
        }
        let (ia, ib) = (self.as_int(a), self.as_int(b));
        let either = self.s.m.bin(c, Bin::Or, ia, ib);
        let magnitude = self.s.m.i32(0x7FFF_FFFF);
        let either = self.s.m.bin(c, Bin::And, either, magnitude);
        let zero = self.s.m.i32(0);
        let zeros = self.s.m.cmp(c, pred::EQ, either, zero);
        // Of two zeros, +0 unless both are -0 (max), -0 unless neither (min).
        let op = if max { Bin::And } else { Bin::Or };
        let sign = self.s.m.bin(c, op, ia, ib);
        let signed = self.as_float(sign);
        self.s.m.select(c, zeros, signed, r)
    }
    pub(super) fn fmad(&mut self, a: V, b: V, c: V) -> V {
        self.s.op(
            self.c,
            "tertiary.f32",
            Attr::ReadNone,
            self.s.t.f32,
            46,
            &[a, b, c],
        )
    }
    pub(super) fn bfe(&mut self, a: V, off: V, width: V, signed: bool) -> V {
        let c = self.c;
        let (k31, k32, zero, one, ones) = (
            self.s.m.i32(31),
            self.s.m.i32(32),
            self.s.m.i32(0),
            self.s.m.i32(1),
            self.s.m.i32(u32::MAX),
        );
        let off = self.s.m.bin(c, Bin::And, off, k31);
        let shift = if signed { Bin::AShr } else { Bin::LShr };
        let shifted = self.s.m.bin(c, shift, a, off);
        let full = self.s.m.cmp(c, pred::IUGE, width, k32);
        let w = self.s.m.bin(c, Bin::And, width, k31);
        let mask = self.s.m.bin(c, Bin::Shl, one, w);
        let mask = self.s.m.bin(c, Bin::Sub, mask, one);
        let mask = self.s.m.select(c, full, ones, mask);
        let r = self.s.m.bin(c, Bin::And, shifted, mask);
        if !signed {
            return r;
        }
        // Sign-extend a field narrower than 32 bits (none for width 0).
        let left = self.s.m.bin(c, Bin::Sub, k32, w);
        let left = self.s.m.bin(c, Bin::And, left, k31);
        let t = self.s.m.bin(c, Bin::Shl, r, left);
        let t = self.s.m.bin(c, Bin::AShr, t, left);
        let is0 = self.s.m.cmp(c, pred::EQ, w, zero);
        let keep = self.s.m.bin(c, Bin::Or, full, is0);
        self.s.m.select(c, keep, r, t)
    }
    pub(super) fn is_nan_f32(&mut self, f: V) -> V {
        let c = self.c;
        let bits = self.as_int(f);
        let mask = self.s.m.i32(0x7FFF_FFFF);
        let abs = self.s.m.bin(c, Bin::And, bits, mask);
        let inf = self.s.m.i32(0x7F80_0000);
        self.s.m.cmp(c, pred::IUGT, abs, inf)
    }
    pub(super) fn med3(&mut self, a: V, b: V, third: V) -> V {
        let c = self.c;
        // Constant-bound fast path: when two operands are non-NaN constants `lo <= hi`,
        // `med3(x, lo, hi)` reduces to `Saturate(x)` (1 op, free RDNA 2 clamp modifier)
        // for `[+0.0, 1.0]` under `sem_max_here()`, or 2-op `FMin(FMax(x, lo), hi)`
        // whenever signed-zero ambiguity is absent or `sem_max_here()` holds.
        let ops = [a, b, third];
        let mut consts = [(0u32, V::Const(0)); 3];
        let mut nc = 0usize;
        let mut dyn_v = a;
        for &v in &ops {
            if let Some(bits) = self.s.m.float_bits(v)
                && !f32::from_bits(bits).is_nan()
            {
                consts[nc] = (bits, v);
                nc += 1;
            } else {
                dyn_v = v;
            }
        }
        if nc == 2 {
            let order_f32 = |bits: u32| -> (i32, u32) {
                let f = f32::from_bits(bits);
                if f == 0.0 {
                    // Order -0.0 (0x8000_0000) before +0.0 (0x0000_0000).
                    (0, if bits == 0x8000_0000 { 0 } else { 1 })
                } else if f < 0.0 {
                    (-1, !bits)
                } else {
                    (1, bits)
                }
            };
            let ((lo_b, lo_v), (hi_b, hi_v)) = if order_f32(consts[0].0) <= order_f32(consts[1].0) {
                (consts[0], consts[1])
            } else {
                (consts[1], consts[0])
            };
            let sem_max = super::lower::sem_max_here();
            if sem_max && lo_b == 0x0000_0000 && hi_b == 0x3F80_0000 {
                return self.unary(7, dyn_v);
            }
            if sem_max || (f32::from_bits(lo_b) != 0.0 && f32::from_bits(hi_b) != 0.0) {
                let t = self.binary(35, dyn_v, lo_v);
                return self.binary(36, t, hi_v);
            }
        }
        let lo = self.binary(36, a, b);
        let hi = self.binary(35, a, b);
        let t = self.binary(36, hi, third);
        let median = self.binary(35, lo, t);
        let least = self.binary(36, lo, third);
        let nan_a = self.is_nan_f32(a);
        let nan_b = self.is_nan_f32(b);
        let nan_3 = self.is_nan_f32(third);
        let nan_ab = self.s.m.bin(c, Bin::Or, nan_a, nan_b);
        let nan = self.s.m.bin(c, Bin::Or, nan_ab, nan_3);
        self.s.m.select(c, nan, least, median)
    }
    /// `a - floor(a)`, clamped under 1.0 (`below_one`) as the hardware's never reaches it. With
    /// [`super::lower::shader_sem`] the host's own Frc for 32-bit floats, which on RDNA 2 never
    /// reaches 1.0. Not for 16-bit ones: their fraction is taken in f32 and narrowed after, and an
    /// f32 fraction above 1 - 2^-12 rounds to 1.0 in f16 (the clamp gives 1 - 2^-11, as
    /// `v_fract_f16` does).
    pub(super) fn fract(&mut self, a: V, threshold: f32, below_one: f32) -> V {
        let c = self.c;
        let r = self.unary(22, a);
        if super::lower::sem_fract_here() && below_one.to_bits() == 0x3F7F_FFFF {
            return r;
        }
        let limit = self.s.m.f32(threshold.to_bits());
        let k = self.s.m.f32(below_one.to_bits());
        let over = self.s.m.cmp(c, pred::OGE, r, limit);
        self.s.m.select(c, over, k, r)
    }
    pub(super) fn trig_turns(&mut self, x: V, cosine: bool) -> V {
        let c = self.c;
        let zero = self.s.m.f32(0);
        let whole = self.unary(26, x);
        let part = self.s.m.bin(c, Bin::Sub, x, whole);
        let is_zero = self.s.m.cmp(c, pred::OEQ, x, zero);
        let part = self.s.m.select(c, is_zero, x, part);
        let k = self.s.m.f32(TWO_PI.to_bits());
        let angle = self.s.m.bin(c, Bin::Mul, part, k);
        let r = self.unary(if cosine { 12 } else { 13 }, angle);
        let at = if cosine { 0.25f32 } else { 0.5 };
        let at = self.s.m.f32(at.to_bits());
        let size = self.unary(6, part);
        let exact = self.s.m.cmp(c, pred::OEQ, size, at);
        self.s.m.select(c, exact, zero, r)
    }
    pub(super) fn mul_hi(&mut self, a: V, b: V, signed: bool) -> V {
        let c = self.c;
        let i64t = self.s.m.int(64);
        let ext = if signed { Cast::SExt } else { Cast::ZExt };
        let a = self.s.m.cast(c, ext, a, i64t);
        let b = self.s.m.cast(c, ext, b, i64t);
        let m = self.s.m.bin(c, Bin::Mul, a, b);
        let k32 = self.s.m.int_const(i64t, 32);
        let hi = self.s.m.bin(c, Bin::LShr, m, k32);
        self.s.flags |= flags::INT64;
        self.s.m.cast(c, Cast::Trunc, hi, self.s.t.i32)
    }
    pub(super) fn select_bits(&mut self, x: V, sel: u8, sext: bool) -> V {
        let c = self.c;
        let (width, at) = if sel < 4 {
            (8, 8 * sel)
        } else {
            (16, 16 * (sel - 4))
        };
        let left = self.s.m.i32(u32::from(32 - width - at));
        let t = self.s.m.bin(c, Bin::Shl, x, left);
        let right = self.s.m.i32(32 - u32::from(width));
        let op = if sext { Bin::AShr } else { Bin::LShr };
        self.s.m.bin(c, op, t, right)
    }
    pub(super) fn f16_bits(&mut self, f: V, rtz: bool) -> V {
        if super::lower::f16_native() {
            return self.f16_bits_native(f, rtz);
        }
        if super::lower::f16_short() {
            return self.f16_bits_short(f, rtz);
        }
        let c = self.c;
        let x = self.as_int(f);
        let k = |l: &mut Self, v: u32| l.shader().m.i32(v);
        let (k13, k16, k31) = (k(self, 13), k(self, 16), k(self, 31));
        let t = self.s.m.bin(c, Bin::LShr, x, k16);
        let m = k(self, 0x8000);
        let sign = self.s.m.bin(c, Bin::And, t, m);
        let m = k(self, 0x7FFF_FFFF);
        let a = self.s.m.bin(c, Bin::And, x, m);
        // Normal halves: the exponent rebased, the mantissa rounded.
        let bias = k(self, 0x3800_0000);
        let rebased = self.s.m.bin(c, Bin::Sub, a, bias);
        let normal = if rtz {
            self.s.m.bin(c, Bin::LShr, rebased, k13)
        } else {
            let one = k(self, 1);
            let lsb = self.s.m.bin(c, Bin::LShr, rebased, k13);
            let lsb = self.s.m.bin(c, Bin::And, lsb, one);
            let half = k(self, 0xFFF);
            let up = self.s.m.bin(c, Bin::Add, rebased, half);
            let up = self.s.m.bin(c, Bin::Add, up, lsb);
            self.s.m.bin(c, Bin::LShr, up, k13)
        };
        let (inf, big) = (k(self, 0x7C00), k(self, if rtz { 0x7BFF } else { 0x7C00 }));
        let over = self.s.m.cmp(c, pred::IUGE, normal, inf);
        let normal = self.s.m.select(c, over, big, normal);
        let infinity = k(self, 0x7F80_0000);
        let is_inf = self.s.m.cmp(c, pred::EQ, a, infinity);
        let normal = self.s.m.select(c, is_inf, inf, normal);
        // Denormal halves: the mantissa shifted into units of 2^-24.
        let k23 = k(self, 23);
        let e = self.s.m.bin(c, Bin::LShr, a, k23);
        let k126 = k(self, 126);
        let s = self.s.m.bin(c, Bin::Sub, k126, e);
        let far = self.s.m.cmp(c, pred::IUGT, s, k31);
        let s = self.s.m.select(c, far, k31, s);
        let (frac, hidden, zero) = (k(self, 0x7F_FFFF), k(self, 0x80_0000), k(self, 0));
        let mant = self.s.m.bin(c, Bin::And, a, frac);
        let mant = self.s.m.bin(c, Bin::Or, mant, hidden);
        let f32_denormal = self.s.m.cmp(c, pred::EQ, e, zero);
        let mant = self.s.m.select(c, f32_denormal, zero, mant);
        let q = self.s.m.bin(c, Bin::LShr, mant, s);
        let den = if rtz {
            q
        } else {
            let one = k(self, 1);
            let s1 = self.s.m.bin(c, Bin::Sub, s, one);
            let half = self.s.m.bin(c, Bin::LShr, mant, s1);
            let half = self.s.m.bin(c, Bin::And, half, one);
            let below = self.s.m.bin(c, Bin::Shl, one, s1);
            let below = self.s.m.bin(c, Bin::Sub, below, one);
            let rest = self.s.m.bin(c, Bin::And, mant, below);
            let rest = self.s.m.cmp(c, pred::NE, rest, zero);
            let rest = self.s.m.cast(c, Cast::ZExt, rest, self.s.t.i32);
            let lsb = self.s.m.bin(c, Bin::And, q, one);
            let tie = self.s.m.bin(c, Bin::Or, rest, lsb);
            let up = self.s.m.bin(c, Bin::And, half, tie);
            self.s.m.bin(c, Bin::Add, q, up)
        };
        let min_normal = k(self, 0x3880_0000);
        let small = self.s.m.cmp(c, pred::IULT, a, min_normal);
        let r = self.s.m.select(c, small, den, normal);
        let is_nan = self.s.m.cmp(c, pred::IUGT, a, infinity);
        let payload = self.s.m.bin(c, Bin::LShr, a, k13);
        let (low10, quiet) = (k(self, 0x3FF), k(self, 0x7E00));
        let payload = self.s.m.bin(c, Bin::And, payload, low10);
        let nan = self.s.m.bin(c, Bin::Or, payload, quiet);
        let r = self.s.m.select(c, is_nan, nan, r);
        self.s.m.bin(c, Bin::Or, r, sign)
    }
    pub(super) fn f16_bits_short(&mut self, f: V, rtz: bool) -> V {
        let c = self.c;
        let i32t = self.s.t.i32;
        let x = self.as_int(f);
        let k = |l: &mut Self, v: u32| l.shader().m.i32(v);
        let k13 = k(self, 13);
        let m = k(self, 0x7FFF_FFFF);
        let a = self.s.m.bin(c, Bin::And, x, m);
        let top = self.s.m.bin(c, Bin::LShr, x, k13);
        let n = if rtz {
            let rebias = k(self, 0xC800_0000);
            self.s.m.bin(c, Bin::Add, a, rebias)
        } else {
            let one = k(self, 1);
            let odd = self.s.m.bin(c, Bin::And, top, one);
            let rebias = k(self, 0xC800_0FFF);
            let n = self.s.m.bin(c, Bin::Add, a, rebias);
            self.s.m.bin(c, Bin::Add, n, odd)
        };
        let n = self.s.m.bin(c, Bin::AShr, n, k13);
        let least = k(self, 0x3880_0000);
        let small = self.s.op(c, "binary.i32", Attr::ReadNone, i32t, 40, &[a, least]);
        let small = self.as_float(small);
        let d = if rtz {
            let scale = self.s.m.f32(0x4B80_0000);
            let v = self.s.m.bin(c, Bin::Mul, small, scale);
            self.s.m.cast(c, Cast::FpToUi, v, i32t)
        } else {
            let half = self.s.m.f32(0x3F00_0000);
            let v = self.s.m.bin(c, Bin::Add, small, half);
            let v = self.as_int(v);
            let less = k(self, 0xC100_0000);
            self.s.m.bin(c, Bin::Add, v, less)
        };
        let (low10, quiet) = (k(self, 0x3FF), k(self, 0x7E00));
        let payload = self.s.m.bin(c, Bin::And, top, low10);
        let nan = self.s.m.bin(c, Bin::Or, payload, quiet);
        let infinity = k(self, 0x7F80_0000);
        let is_nan = self.s.m.cmp(c, pred::IUGT, a, infinity);
        let inf = k(self, 0x7C00);
        let most = if rtz {
            let is_inf = self.s.m.cmp(c, pred::EQ, a, infinity);
            let big = k(self, 0x7BFF);
            self.s.m.select(c, is_inf, inf, big)
        } else {
            inf
        };
        let most = self.s.m.select(c, is_nan, nan, most);
        let r = self.s.op(c, "binary.i32", Attr::ReadNone, i32t, 37, &[n, d]);
        let r = self.s.op(c, "binary.i32", Attr::ReadNone, i32t, 38, &[r, most]);
        let k16 = k(self, 16);
        let t = self.s.m.bin(c, Bin::LShr, x, k16);
        let m = k(self, 0x8000);
        let sign = self.s.m.bin(c, Bin::And, t, m);
        self.s.m.bin(c, Bin::Or, r, sign)
    }
}

    /// The console's 32-bit integer operations (`name`) of `inst`, sources read through `o` (v2 stage S0-A:
    /// moved from `lower.rs` call for call; the lane-count operations stay there).
    pub(super) fn integer<O: Ops>(o: &mut O, inst: &Inst, name: &'static str) -> Result<V, Why> {
        let i32t = o.shader().t.i32;
        let c = o.cur();
        let s = |l: &mut O, k| l.src(inst, k);
        let k = |l: &mut O, x: u32| l.shader().m.i32(x);
        let m31 = |l: &mut O, x: V| {
            let k31 = l.shader().m.i32(31);
            l.shader().m.bin(c, Bin::And, x, k31)
        };
        Ok(match name {
            "v_and_b32" | "v_or_b32" | "v_xor_b32" | "v_add_nc_u32" | "v_sub_nc_u32"
            | "v_subrev_nc_u32" | "v_mul_lo_u32" => {
                let (a, b) = (s(o, 0)?, s(o, 1)?);
                let (op, a, b) = match name {
                    "v_and_b32" => (Bin::And, a, b),
                    "v_or_b32" => (Bin::Or, a, b),
                    "v_xor_b32" => (Bin::Xor, a, b),
                    "v_add_nc_u32" => (Bin::Add, a, b),
                    "v_sub_nc_u32" => (Bin::Sub, a, b),
                    "v_subrev_nc_u32" => (Bin::Sub, b, a),
                    _ => (Bin::Mul, a, b),
                };
                o.shader().m.bin(c, op, a, b)
            }
            "v_xnor_b32" => {
                let (a, b) = (s(o, 0)?, s(o, 1)?);
                let x = o.shader().m.bin(c, Bin::Xor, a, b);
                let ones = k(o, u32::MAX);
                o.shader().m.bin(c, Bin::Xor, x, ones)
            }
            "v_not_b32" => {
                let a = s(o, 0)?;
                let ones = k(o, u32::MAX);
                o.shader().m.bin(c, Bin::Xor, a, ones)
            }
            "v_lshlrev_b32" | "v_lshrrev_b32" | "v_ashrrev_i32" => {
                let (sh, a) = (s(o, 0)?, s(o, 1)?);
                let sh = m31(o, sh);
                let op = match name {
                    "v_lshlrev_b32" => Bin::Shl,
                    "v_lshrrev_b32" => Bin::LShr,
                    _ => Bin::AShr,
                };
                o.shader().m.bin(c, op, a, sh)
            }
            "v_lshl_add_u32" | "v_lshl_or_b32" | "v_add_lshl_u32" | "v_and_or_b32"
            | "v_or3_b32" | "v_xad_u32" | "v_add3_u32" | "v_xor3_b32" => {
                let (a, b, d) = (s(o, 0)?, s(o, 1)?, s(o, 2)?);
                match name {
                    "v_lshl_add_u32" | "v_lshl_or_b32" => {
                        let b = m31(o, b);
                        let t = o.shader().m.bin(c, Bin::Shl, a, b);
                        let op = if name == "v_lshl_add_u32" {
                            Bin::Add
                        } else {
                            Bin::Or
                        };
                        o.shader().m.bin(c, op, t, d)
                    }
                    "v_add_lshl_u32" => {
                        let t = o.shader().m.bin(c, Bin::Add, a, b);
                        let d = m31(o, d);
                        o.shader().m.bin(c, Bin::Shl, t, d)
                    }
                    _ => {
                        let (o1, o2) = match name {
                            "v_and_or_b32" => (Bin::And, Bin::Or),
                            "v_or3_b32" => (Bin::Or, Bin::Or),
                            "v_xad_u32" => (Bin::Xor, Bin::Add),
                            "v_add3_u32" => (Bin::Add, Bin::Add),
                            _ => (Bin::Xor, Bin::Xor),
                        };
                        let t = o.shader().m.bin(c, o1, a, b);
                        o.shader().m.bin(c, o2, t, d)
                    }
                }
            }
            "v_mul_u32_u24" | "v_mul_i32_i24" => {
                let (a, b) = (s(o, 0)?, s(o, 1)?);
                if name == "v_mul_u32_u24" {
                    let m = k(o, 0x00FF_FFFF);
                    let a = o.shader().m.bin(c, Bin::And, a, m);
                    let b = o.shader().m.bin(c, Bin::And, b, m);
                    o.shader().m.bin(c, Bin::Mul, a, b)
                } else {
                    let sh = k(o, 8);
                    let a = o.shader().m.bin(c, Bin::Shl, a, sh);
                    let a = o.shader().m.bin(c, Bin::AShr, a, sh);
                    let b = o.shader().m.bin(c, Bin::Shl, b, sh);
                    let b = o.shader().m.bin(c, Bin::AShr, b, sh);
                    o.shader().m.bin(c, Bin::Mul, a, b)
                }
            }
            "v_bfe_u32" | "v_bfe_i32" => {
                let (a, off, w) = (s(o, 0)?, s(o, 1)?, s(o, 2)?);
                // Native DXIL Ubfe (52) / Ibfe (51): masks `w` and `off` to low 5 bits,
                // returns 0 for `w == 0`, shifts right by `off` when `w + off >= 32` —
                // 100% bit-exact with RDNA 2 `v_bfe_u32`/`v_bfe_i32` in 1 op vs 10-17 ops.
                let op = if name == "v_bfe_i32" { 51 } else { 52 };
                o.shader().op(c, "tertiary.i32", Attr::ReadNone, i32t, op, &[w, off, a])
            }
            "v_bfi_b32" => {
                let (m, a, b) = (s(o, 0)?, s(o, 1)?, s(o, 2)?);
                let ones = k(o, u32::MAX);
                let nm = o.shader().m.bin(c, Bin::Xor, m, ones);
                let x = o.shader().m.bin(c, Bin::And, m, a);
                let y = o.shader().m.bin(c, Bin::And, nm, b);
                o.shader().m.bin(c, Bin::Or, x, y)
            }
            "v_max_i32" | "v_min_i32" | "v_max_u32" | "v_min_u32" => {
                let (a, b) = (s(o, 0)?, s(o, 1)?);
                let op = match name {
                    "v_max_i32" => 37,
                    "v_min_i32" => 38,
                    "v_max_u32" => 39,
                    _ => 40,
                };
                o.shader().op(c, "binary.i32", Attr::ReadNone, i32t, op, &[a, b])
            }
            "v_mul_hi_u32" | "v_mul_hi_i32" => {
                let (a, b) = (s(o, 0)?, s(o, 1)?);
                o.sem().mul_hi(a, b, name == "v_mul_hi_i32")
            }
            "v_alignbit_b32" | "v_alignbyte_b32" => {
                // The low dword of {a, b} >> shift.
                let (a, b, sh) = (s(o, 0)?, s(o, 1)?, s(o, 2)?);
                let sh = if name == "v_alignbyte_b32" {
                    let three = k(o, 3);
                    let t = o.shader().m.bin(c, Bin::And, sh, three);
                    let k3 = k(o, 3);
                    o.shader().m.bin(c, Bin::Shl, t, k3)
                } else {
                    m31(o, sh)
                };
                let k32 = k(o, 32);
                let lo = o.shader().m.bin(c, Bin::LShr, b, sh);
                let left = o.shader().m.bin(c, Bin::Sub, k32, sh);
                let left = m31(o, left);
                let hi = o.shader().m.bin(c, Bin::Shl, a, left);
                let zero = k(o, 0);
                let none = o.shader().m.cmp(c, pred::EQ, sh, zero);
                let hi = o.shader().m.select(c, none, zero, hi);
                o.shader().m.bin(c, Bin::Or, lo, hi)
            }
            "v_bfrev_b32" => {
                let a = s(o, 0)?;
                o.shader().op(c, "unary.i32", Attr::ReadNone, i32t, 30, &[a])
            }
            "v_bcnt_u32_b32" => {
                let (a, b) = (s(o, 0)?, s(o, 1)?);
                let n = o.shader().op(c, "unaryBits.i32", Attr::ReadNone, i32t, 31, &[a]);
                o.shader().m.bin(c, Bin::Add, n, b)
            }
            "v_mad_u32_u24" | "v_mad_i32_i24" => {
                let (a, b, d) = (s(o, 0)?, s(o, 1)?, s(o, 2)?);
                let (a, b) = if name == "v_mad_u32_u24" {
                    let m = k(o, 0x00FF_FFFF);
                    (
                        o.shader().m.bin(c, Bin::And, a, m),
                        o.shader().m.bin(c, Bin::And, b, m),
                    )
                } else {
                    let sh = k(o, 8);
                    let a = o.shader().m.bin(c, Bin::Shl, a, sh);
                    let a = o.shader().m.bin(c, Bin::AShr, a, sh);
                    let b = o.shader().m.bin(c, Bin::Shl, b, sh);
                    let b = o.shader().m.bin(c, Bin::AShr, b, sh);
                    (a, b)
                };
                let m = o.shader().m.bin(c, Bin::Mul, a, b);
                o.shader().m.bin(c, Bin::Add, m, d)
            }
            "v_min3_i32" | "v_max3_i32" | "v_min3_u32" | "v_max3_u32" | "v_med3_i32"
            | "v_med3_u32" => {
                let (a, b, d) = (s(o, 0)?, s(o, 1)?, s(o, 2)?);
                let signed = name.ends_with("i32");
                let (min_op, max_op) = if signed { (38, 37) } else { (40, 39) };
                let pick = |l: &mut O, op, x, y| {
                    l.shader().op(c, "binary.i32", Attr::ReadNone, i32t, op, &[x, y])
                };
                match &name[2..6] {
                    "min3" => {
                        let t = pick(o, min_op, a, b);
                        pick(o, min_op, t, d)
                    }
                    "max3" => {
                        let t = pick(o, max_op, a, b);
                        pick(o, max_op, t, d)
                    }
                    _ => {
                        let lo = pick(o, min_op, a, b);
                        let hi = pick(o, max_op, a, b);
                        let t = pick(o, min_op, hi, d);
                        pick(o, max_op, lo, t)
                    }
                }
            }
            "v_perm_b32" => {
                // Byte i of the result is byte S of {src0, src1} (src1 the
                // low dword) for selector byte S below 8; 8-11 repeat the
                // sign of bytes 1 and 3 of src1, then of src0; 12 is 0x00,
                // higher 0xFF.
                let Fields::Valu(v) = &inst.fields else {
                    unreachable!()
                };
                let sel = match v.src.get(2) {
                    Some(&Operand::Literal(x)) => x,
                    Some(&Operand::Const(k)) => crate::resource::inline(k).ok_or(name)?,
                    _ => {
                        // A computed selector: each byte picked at run time.
                        let (a, b, sv) = (s(o, 0)?, s(o, 1)?, s(o, 2)?);
                        let mut r = k(o, 0);
                        for i in 0..4u32 {
                            let (sh, ff) = (k(o, 8 * i), k(o, 0xFF));
                            let sel = o.shader().m.bin(c, Bin::LShr, sv, sh);
                            let sel = o.shader().m.bin(c, Bin::And, sel, ff);
                            // Select a dword and a byte within it.
                            // Later selects handle codes 8 and above.
                            let four = k(o, 4);
                            let zero = k(o, 0);
                            let high = o.shader().m.bin(c, Bin::And, sel, four);
                            let high = o.shader().m.cmp(c, pred::NE, high, zero);
                            let word = o.shader().m.select(c, high, a, b);
                            let three = k(o, 3);
                            let index = o.shader().m.bin(c, Bin::And, sel, three);
                            let bits = o.shader().m.bin(c, Bin::Shl, index, three);
                            let x = o.shader().m.bin(c, Bin::LShr, word, bits);
                            let mut byte = o.shader().m.bin(c, Bin::And, x, ff);
                            // 8-11: the sign of bytes 1, 3 of src1, then of src0.
                            for (n, src, bit) in [(8, b, 15), (9, b, 31), (10, a, 15), (11, a, 31)]
                            {
                                let left = k(o, 31 - bit);
                                let t = o.shader().m.bin(c, Bin::Shl, src, left);
                                let k31 = k(o, 31);
                                let t = o.shader().m.bin(c, Bin::AShr, t, k31);
                                let t = o.shader().m.bin(c, Bin::And, t, ff);
                                let kn = k(o, n);
                                let is = o.shader().m.cmp(c, pred::EQ, sel, kn);
                                byte = o.shader().m.select(c, is, t, byte);
                            }
                            let (k12, z) = (k(o, 12), k(o, 0));
                            let is12 = o.shader().m.cmp(c, pred::EQ, sel, k12);
                            byte = o.shader().m.select(c, is12, z, byte);
                            let above = o.shader().m.cmp(c, pred::IUGT, sel, k12);
                            byte = o.shader().m.select(c, above, ff, byte);
                            let at = k(o, 8 * i);
                            let byte = o.shader().m.bin(c, Bin::Shl, byte, at);
                            r = o.shader().m.bin(c, Bin::Or, r, byte);
                        }
                        return Ok(r);
                    }
                };
                let (a, b) = (s(o, 0)?, s(o, 1)?);
                let mut r = k(o, 0);
                for i in 0..4 {
                    let pick = sel >> (8 * i) & 0xFF;
                    let byte = match pick {
                        0..=7 => {
                            let (src, n) = if pick < 4 { (b, pick) } else { (a, pick - 4) };
                            let sh = k(o, 8 * n);
                            let t = o.shader().m.bin(c, Bin::LShr, src, sh);
                            let ff = k(o, 0xFF);
                            o.shader().m.bin(c, Bin::And, t, ff)
                        }
                        8..=11 => {
                            let src = if pick < 10 { b } else { a };
                            let bit = if pick % 2 == 0 { 15 } else { 31 };
                            let left = k(o, 31 - bit);
                            let t = o.shader().m.bin(c, Bin::Shl, src, left);
                            let k31 = k(o, 31);
                            let t = o.shader().m.bin(c, Bin::AShr, t, k31);
                            let ff = k(o, 0xFF);
                            o.shader().m.bin(c, Bin::And, t, ff)
                        }
                        12 => continue,
                        _ => k(o, 0xFF),
                    };
                    let at = k(o, 8 * i);
                    let byte = o.shader().m.bin(c, Bin::Shl, byte, at);
                    r = o.shader().m.bin(c, Bin::Or, r, byte);
                }
                r
            }
            "v_bfm_b32" => {
                // ((1 << src0[4:0]) - 1) << src1[4:0]
                let (a, b) = (s(o, 0)?, s(o, 1)?);
                let one = k(o, 1);
                let (a, b) = (m31(o, a), m31(o, b));
                let m = o.shader().m.bin(c, Bin::Shl, one, a);
                let m = o.shader().m.bin(c, Bin::Sub, m, one);
                o.shader().m.bin(c, Bin::Shl, m, b)
            }
            "v_cvt_pk_u8_f32" => {
                // src0 rounded to nearest even and saturated to a byte, into
                // byte src1[1:0] of src2.
                let f = o.fsrc(inst, 0)?;
                let (b, d) = (s(o, 1)?, s(o, 2)?);
                let f = o.sem().unary(26, f);
                let (zero, max) = (o.shader().m.f32(0), o.shader().m.f32(255.0f32.to_bits()));
                let f = o.sem().binary(35, f, zero);
                let f = o.sem().binary(36, f, max);
                let x = o.shader().m.cast(c, Cast::FpToUi, f, i32t);
                let (three, k3) = (k(o, 3), k(o, 3));
                let sh = o.shader().m.bin(c, Bin::And, b, three);
                let sh = o.shader().m.bin(c, Bin::Shl, sh, k3);
                let x = o.shader().m.bin(c, Bin::Shl, x, sh);
                let ff = k(o, 0xFF);
                let hole = o.shader().m.bin(c, Bin::Shl, ff, sh);
                let ones = k(o, u32::MAX);
                let hole = o.shader().m.bin(c, Bin::Xor, hole, ones);
                let d = o.shader().m.bin(c, Bin::And, d, hole);
                o.shader().m.bin(c, Bin::Or, d, x)
            }
            "v_ffbl_b32" => {
                // -1 for zero, as DXIL's first-bit-low.
                let a = s(o, 0)?;
                o.shader().op(c, "unaryBits.i32", Attr::ReadNone, i32t, 32, &[a])
            }
            _ => return Err(name),
        })
    }

    /// The console's vector operations whose result is one value written as a float or as bits (v2 stage S0-A:
    /// moved from `lower.rs` `valu_op` call for call); `None` for every other instruction, which `lower.rs` lowers.
    pub(super) fn valu_value<O: Ops>(o: &mut O, inst: &Inst, name: &str) -> Result<Option<Out>, Why> {
        let Fields::Valu(v) = &inst.fields else {
            return Ok(None);
        };
        let _ = v;
        let t_f32 = o.shader().t.f32;
        let t_i32 = o.shader().t.i32;
        let c = o.cur();
        let f = |l: &mut O, k| l.fsrc(inst, k);
        let s = |l: &mut O, k| l.src(inst, k);
        let out_f = |r: V| -> Result<Option<Out>, Why> { Ok(Some(Out::Float(r))) };
        let out_i = |r: V| -> Result<Option<Out>, Why> { Ok(Some(Out::Int(r))) };
        let _ = (&f, &s, c);
        match name {
            "v_cubeid_f32" | "v_cubesc_f32" | "v_cubetc_f32" | "v_cubema_f32" => {
                // Cube-map face coordinates (AMD's ISA): the major axis is z
                // when |z| >= |x| and |z| >= |y|, else y when |y| >= |x|,
                // else x.
                let (x, y, z) = (f(o, 0)?, f(o, 1)?, f(o, 2)?);
                let (ax, ay, az) = (o.sem().unary(6, x), o.sem().unary(6, y), o.sem().unary(6, z));
                let zx = o.shader().m.cmp(c, pred::OGE, az, ax);
                let zy = o.shader().m.cmp(c, pred::OGE, az, ay);
                let zmaj = o.shader().m.bin(c, Bin::And, zx, zy);
                let ymaj = o.shader().m.cmp(c, pred::OGE, ay, ax);
                let zero = o.shader().m.f32(0);
                let neg = |l: &mut O, v: V| l.shader().m.cmp(c, pred::OLT, v, zero);
                let minus = |l: &mut O, v: V| {
                    let z = l.shader().m.f32(0x8000_0000);
                    l.shader().m.bin(c, Bin::Sub, z, v)
                };
                let pick = |l: &mut O, zv: V, yv: V, xv: V| {
                    let t = l.shader().m.select(c, ymaj, yv, xv);
                    l.shader().m.select(c, zmaj, zv, t)
                };
                let r = match name {
                    "v_cubeid_f32" => {
                        let k = |l: &mut O, v: f32| l.shader().m.f32(v.to_bits());
                        let (nz, ny, nx) = (neg(o, z), neg(o, y), neg(o, x));
                        let (f5, f4, f3, f2, f1, f0) = (
                            k(o, 5.0),
                            k(o, 4.0),
                            k(o, 3.0),
                            k(o, 2.0),
                            k(o, 1.0),
                            k(o, 0.0),
                        );
                        let zf = o.shader().m.select(c, nz, f5, f4);
                        let yf = o.shader().m.select(c, ny, f3, f2);
                        let xf = o.shader().m.select(c, nx, f1, f0);
                        pick(o, zf, yf, xf)
                    }
                    "v_cubesc_f32" => {
                        let (nz, nx) = (neg(o, z), neg(o, x));
                        let (mx, mz) = (minus(o, x), minus(o, z));
                        let zf = o.shader().m.select(c, nz, mx, x);
                        let xf = o.shader().m.select(c, nx, z, mz);
                        pick(o, zf, x, xf)
                    }
                    "v_cubetc_f32" => {
                        let ny = neg(o, y);
                        let (my, mz) = (minus(o, y), minus(o, z));
                        let yf = o.shader().m.select(c, ny, mz, z);
                        pick(o, my, yf, my)
                    }
                    _ => {
                        let t = pick(o, z, y, x);
                        let two = o.shader().m.f32(2.0f32.to_bits());
                        o.shader().m.bin(c, Bin::Mul, t, two)
                    }
                };
                out_f(r)
            }
            "v_ffbh_u32" | "v_ffbh_i32" => {
                // Counted from the top bit, -1 when none (DXIL's too).
                let a = s(o, 0)?;
                let op = if name == "v_ffbh_u32" { 33 } else { 34 };
                let r = o.shader().op(c, "unaryBits.i32", Attr::ReadNone, t_i32, op, &[a]);
                out_i(r)
            }
            "v_mov_b32" => {
                if v.abs != 0 || v.neg != 0 || v.clamp || v.omod != 0 {
                    let a = f(o, 0)?;
                    return out_f(a);
                }
                let a = s(o, 0)?;
                out_i(a)
            }
            "v_fma_f32" | "v_fmaak_f32" | "v_fmamk_f32" => {
                // shortcut: DXIL has no fused f32 multiply-add; FMad lets the driver fuse.
                let (a, bb, cc) = (f(o, 0)?, f(o, 1)?, f(o, 2)?);
                let r = o.sem().fmad(a, bb, cc);
                out_f(r)
            }
            "v_div_fixup_f32" => {
                if o.fast_div_here() {
                    let (den, num) = (f(o, 1)?, f(o, 2)?);
                    let r = o.shader().m.bin(c, Bin::SDiv, num, den);
                    return out_f(r);
                }
                let (q, den, num) = (f(o, 0)?, f(o, 1)?, f(o, 2)?);
                let (qi, di, ni) = (o.sem().as_int(q), o.sem().as_int(den), o.sem().as_int(num));
                let (ksign, kabs, kinf) = (
                    o.shader().m.i32(0x8000_0000),
                    o.shader().m.i32(0x7FFF_FFFF),
                    o.shader().m.i32(0x7F80_0000),
                );
                let (kqnan_bit, kneg_qnan, zero) = (
                    o.shader().m.i32(0x0040_0000),
                    o.shader().m.i32(0xFFC0_0000),
                    o.shader().m.i32(0),
                );
                let sign = {
                    let x = o.shader().m.bin(c, Bin::Xor, ni, di);
                    o.shader().m.bin(c, Bin::And, x, ksign)
                };
                let q_abs = o.shader().m.bin(c, Bin::And, qi, kabs);
                let d_abs = o.shader().m.bin(c, Bin::And, di, kabs);
                let n_abs = o.shader().m.bin(c, Bin::And, ni, kabs);
                let q_nan = o.shader().m.cmp(c, pred::IUGT, q_abs, kinf);
                let d_nan = o.shader().m.cmp(c, pred::IUGT, d_abs, kinf);
                let n_nan = o.shader().m.cmp(c, pred::IUGT, n_abs, kinf);
                let d_inf = o.shader().m.cmp(c, pred::EQ, d_abs, kinf);
                let n_inf = o.shader().m.cmp(c, pred::EQ, n_abs, kinf);
                let d_zero = o.shader().m.cmp(c, pred::EQ, d_abs, zero);
                let n_zero = o.shader().m.cmp(c, pred::EQ, n_abs, zero);
                let both_inf = o.shader().m.bin(c, Bin::And, n_inf, d_inf);
                let both_zero = o.shader().m.bin(c, Bin::And, n_zero, d_zero);
                let invalid = o.shader().m.bin(c, Bin::Or, both_inf, both_zero);
                let make_inf = o.shader().m.bin(c, Bin::Or, n_inf, d_zero);
                let make_zero = o.shader().m.bin(c, Bin::Or, d_inf, n_zero);
                let signed_q = o.shader().m.bin(c, Bin::Or, sign, q_abs);
                let signed_inf = o.shader().m.bin(c, Bin::Or, sign, kinf);
                let n_qnan = o.shader().m.bin(c, Bin::Or, ni, kqnan_bit);
                let d_qnan = o.shader().m.bin(c, Bin::Or, di, kqnan_bit);
                // Priority (highest to lowest): n_nan, d_nan, invalid (0/0 or
                // Inf/Inf), make_inf (n_inf or d_zero), make_zero (d_inf or
                // n_zero), q_nan (overflowed quotient -> signed Inf), signed_q.
                // `q_nan` must stay below `make_zero` because `v_div_scale_f32`
                // and `v_fma_f32(-Inf, 0, 1)` produce qNaN on `0 / x` and `x / Inf`.
                let r = o.shader().m.select(c, q_nan, signed_inf, signed_q);
                let r = o.shader().m.select(c, make_zero, sign, r);
                let r = o.shader().m.select(c, make_inf, signed_inf, r);
                let r = o.shader().m.select(c, invalid, kneg_qnan, r);
                let r = o.shader().m.select(c, d_nan, d_qnan, r);
                let r = o.shader().m.select(c, n_nan, n_qnan, r);
                let rf = o.sem().as_float(r);
                out_f(rf)
            }
            "v_max3_f32" | "v_min3_f32" | "v_med3_f32" => {
                let (a, bb, cc) = (f(o, 0)?, f(o, 1)?, f(o, 2)?);
                let r = match name {
                    "v_max3_f32" => {
                        let t = o.sem().max_min(true, a, bb);
                        o.sem().max_min(true, t, cc)
                    }
                    "v_min3_f32" => {
                        let t = o.sem().max_min(false, a, bb);
                        o.sem().max_min(false, t, cc)
                    }
                    _ => o.sem().med3(a, bb, cc),
                };
                out_f(r)
            }
            "v_rcp_f32" | "v_rcp_iflag_f32" => {
                // The host's f32 divide is not exact (D3D allows 2.5 ULP; NVIDIA's `1/x` is
                // off by one ULP for some x). Where a rounding to a whole number reads the
                // reciprocal soon after ([`Self::rcp_quantized`]) that ULP can be a
                // whole step: the title takes `ceil(w * rcp(w / 2))` for a scale of 2, which
                // one ULP high makes 3 (1/984 at a 1968 wide render). There the quotient is
                // corrected to the rounded reciprocal ([`Self::rcp_rounded`]); about 1 in 90
                // of the title's reciprocals. `v_rcp_iflag_f32` is left as it is: its common use
                // is the unsigned divide's estimate, which the divide corrects itself (its
                // `rcp -> mul -> cvt_u32` would match the walk and pay for nothing).
                let a = f(o, 0)?;
                let one = o.shader().m.f32(1.0f32.to_bits());
                let r = o.shader().m.bin(c, Bin::SDiv, one, a);
                let r = if inst.name() == "v_rcp_f32"
                    && o.rcp_quantized(inst)
                {
                    o.sem().rcp_rounded(a, r)
                } else {
                    r
                };
                out_f(r)
            }
            "v_rsq_f32" | "v_sqrt_f32" | "v_log_f32" | "v_exp_f32" | "v_fract_f32"
            | "v_trunc_f32" | "v_floor_f32" | "v_ceil_f32" | "v_rndne_f32" | "v_sin_f32"
            | "v_cos_f32" => {
                let a = f(o, 0)?;
                let op = match name {
                    "v_rsq_f32" => 25,
                    "v_sqrt_f32" => 24,
                    "v_log_f32" => 23,
                    "v_exp_f32" => 21,
                    "v_fract_f32" => 22,
                    "v_trunc_f32" => 29,
                    "v_floor_f32" => 27,
                    "v_ceil_f32" => 28,
                    "v_rndne_f32" => 26,
                    "v_sin_f32" => 13,
                    _ => 12,
                };
                let r = match op {
                    12 | 13 => o.sem().trig_turns(a, op == 12),
                    22 => o.sem().fract(a, 1.0, f32::from_bits(0x3F7F_FFFF)),
                    _ => o.sem().unary(op, a),
                };
                out_f(r)
            }
            "v_cvt_i32_f32" | "v_cvt_u32_f32" | "v_cvt_flr_i32_f32" | "v_cvt_rpi_i32_f32" => {
                let mut a = f(o, 0)?;
                if name == "v_cvt_rpi_i32_f32" {
                    let h = o.shader().m.f32(0.5f32.to_bits());
                    a = o.shader().m.bin(c, Bin::Add, a, h);
                }
                if name != "v_cvt_i32_f32" && name != "v_cvt_u32_f32" {
                    a = o.sem().unary(27, a);
                }
                // D3D's conversions saturate and give 0 for NaN, as the
                // hardware does (checked on the RX 6700 XT and WARP).
                let op = if name == "v_cvt_u32_f32" {
                    Cast::FpToUi
                } else {
                    Cast::FpToSi
                };
                let r = o.shader().m.cast(c, op, a, t_i32);
                out_i(r)
            }
            "v_cvt_f32_f64" => {
                let (lo, hi) = o.f64_pair(inst, 0)?;
                let bits = o.sem().f64_to_f32_bits(lo, hi);
                let r = o.sem().as_float(bits);
                out_f(r)
            }
            "v_cvt_f32_i32" | "v_cvt_f32_u32" | "v_cvt_f32_ubyte0" | "v_cvt_f32_ubyte1"
            | "v_cvt_f32_ubyte2" | "v_cvt_f32_ubyte3" => {
                let mut a = s(o, 0)?;
                if let Some(n) = name.strip_prefix("v_cvt_f32_ubyte") {
                    let sh = o.shader().m.i32(8 * u32::from(n.as_bytes()[0] - b'0'));
                    let ff = o.shader().m.i32(0xff);
                    a = o.shader().m.bin(c, Bin::LShr, a, sh);
                    a = o.shader().m.bin(c, Bin::And, a, ff);
                }
                let op = if name == "v_cvt_f32_i32" {
                    Cast::SiToFp
                } else {
                    Cast::UiToFp
                };
                let r = o.shader().m.cast(c, op, a, t_f32);
                out_f(r)
            }
            "v_cvt_pkrtz_f16_f32" => {
                let (a, bb) = (f(o, 0)?, f(o, 1)?);
                // (toward zero whatever MODE says)
                let lo = o.sem().f16_bits(a, true);
                let hi = o.sem().f16_bits(bb, true);
                let sh = o.shader().m.i32(16);
                let hi = o.shader().m.bin(c, Bin::Shl, hi, sh);
                let r = o.shader().m.bin(c, Bin::Or, lo, hi);
                out_i(r)
            }
            "v_cvt_f16_f32" if v.opsel == 0 => {
                // Rounded as MODE says (nearest even by default) into the low half
                // ([`Self::f16_narrow`]).
                let a = f(o, 0)?;
                let r = o.f16_narrow(a);
                let Some(Operand::Vector { reg, .. }) = v.dst else {
                    return Err("a 16-bit result outside a VGPR");
                };
                let r = o.low_half(inst, reg, r);
                out_i(r)
            }
            "v_pack_b32_f16" => {
                // Two f16 sources (op_sel: their high halves; abs and neg on
                // the sign bit) into the low and high half.
                let mut halves = Vec::new();
                for k in 0..2 {
                    let op = v.src.get(k).ok_or("a missing operand")?;
                    let mut x = o.f16_operand(inst, op)?;
                    if v.opsel >> k & 1 != 0 {
                        let k16 = o.shader().m.i32(16);
                        x = o.shader().m.bin(c, Bin::LShr, x, k16);
                    }
                    let mask = if v.abs >> k & 1 != 0 { 0x7FFF } else { 0xFFFF };
                    let mask = o.shader().m.i32(mask);
                    x = o.shader().m.bin(c, Bin::And, x, mask);
                    if v.neg >> k & 1 != 0 {
                        let sign = o.shader().m.i32(0x8000);
                        x = o.shader().m.bin(c, Bin::Xor, x, sign);
                    }
                    halves.push(x);
                }
                let k16 = o.shader().m.i32(16);
                let hi = o.shader().m.bin(c, Bin::Shl, halves[1], k16);
                let r = o.shader().m.bin(c, Bin::Or, halves[0], hi);
                out_i(r)
            }
            "v_cvt_f32_f16" if v.opsel == 0 => {
                let a = s(o, 0)?;
                let r = o.shader().op(c, "legacyF16ToF32", Attr::ReadNone, t_f32, 131, &[a]);
                out_f(r)
            }
            "v_add_f32" | "v_sub_f32" | "v_subrev_f32" | "v_mul_f32" | "v_mul_legacy_f32"
            | "v_max_f32" | "v_min_f32" => {
                let (a, bb) = (f(o, 0)?, f(o, 1)?);
                let r = match name {
                    "v_add_f32" => o.shader().m.bin(c, Bin::Add, a, bb),
                    "v_sub_f32" => o.shader().m.bin(c, Bin::Sub, a, bb),
                    "v_subrev_f32" => o.shader().m.bin(c, Bin::Sub, bb, a),
                    "v_mul_f32" => o.shader().m.bin(c, Bin::Mul, a, bb),
                    "v_mul_legacy_f32" => legacy_mul(o, inst, a, bb),
                    "v_max_f32" => o.sem().max_min(true, a, bb),
                    _ => o.sem().max_min(false, a, bb),
                };
                out_f(r)
            }
            "v_mad_f32" | "v_madak_f32" | "v_madmk_f32" | "v_mad_legacy_f32" => {
                let (a, bb, cc) = (f(o, 0)?, f(o, 1)?, f(o, 2)?);
                let m = if name == "v_mad_legacy_f32" {
                    legacy_mul(o, inst, a, bb)
                } else {
                    o.shader().m.bin(c, Bin::Mul, a, bb)
                };
                let r = o.shader().m.bin(c, Bin::Add, m, cc);
                out_f(r)
            }
            _ => Ok(None),
        }
    }

    #[allow(clippy::too_many_arguments)]
    /// The low 16 bits of `x` as a half (DXIL's native 16-bit type; [`super::lower::f16_half_ops`]).
    fn as_half<O: Ops>(o: &mut O, x: V) -> V {
        let c = o.cur();
        let i16t = o.shader().m.int(16);
        let halft = o.shader().m.half();
        let t = o.shader().m.cast(c, Cast::Trunc, x, i16t);
        o.shader().m.cast(c, Cast::Bitcast, t, halft)
    }

    /// A half's bits in the low 16 bits of an i32 (the rest 0).
    fn half_bits<O: Ops>(o: &mut O, h: V) -> V {
        let c = o.cur();
        let i16t = o.shader().m.int(16);
        let i32t = o.shader().t.i32;
        let t = o.shader().m.cast(c, Cast::Bitcast, h, i16t);
        o.shader().m.cast(c, Cast::ZExt, t, i32t)
    }

    /// The host's fused half multiply-add (`FMad` of halves: AMD's `v_fma_f16`, one rounding, as the
    /// console's `v_fma_f16` / `v_fmac_f16` / `v_pk_fma_f16`).
    fn fma16<O: Ops>(o: &mut O, a: V, b: V, acc: V) -> V {
        let c = o.cur();
        let halft = o.shader().m.half();
        o.shader().op(c, "tertiary.f16", Attr::ReadNone, halft, 46, &[a, b, acc])
    }

    fn unary16<O: Ops>(o: &mut O, op: u32, h: V) -> V {
        let c = o.cur();
        let halft = o.shader().m.half();
        o.shader().op(c, "unary.f16", Attr::ReadNone, halft, op, &[h])
    }

    fn binary16<O: Ops>(o: &mut O, op: u32, a: V, b: V) -> V {
        let c = o.cur();
        let halft = o.shader().m.half();
        o.shader().op(c, "binary.f16", Attr::ReadNone, halft, op, &[a, b])
    }

    fn sat16<O: Ops>(o: &mut O, h: V) -> V {
        unary16(o, 7, h)
    }

    /// An f16 source as a half, its abs/neg modifiers applied to the bits (as the console does, a
    /// NaN's sign included).
    fn half_hsrc<O: Ops>(o: &mut O, inst: &Inst, k: usize) -> Result<V, Why> {
        let Fields::Valu(v) = &inst.fields else {
            unreachable!()
        };
        let mut h = o.half_src(inst, k)?;
        let c = o.cur();
        if v.abs >> k & 1 != 0 {
            let m = o.shader().m.i32(0x7FFF);
            h = o.shader().m.bin(c, Bin::And, h, m);
        }
        if v.neg >> k & 1 != 0 {
            let m = o.shader().m.i32(0x8000);
            h = o.shader().m.bin(c, Bin::Xor, h, m);
        }
        Ok(as_half(o, h))
    }

    pub(super) fn valu16_op<O: Ops>(o: &mut O, inst: &Inst, name: &str, guard: Option<V>, float1: &[&str], float2: &[&str], float3: &[&str]) -> Result<(), Why> {
        let t_f32 = o.shader().t.f32;
        let t_i32 = o.shader().t.i32;
        let Fields::Valu(v) = &inst.fields else {
            unreachable!()
        };
        let c = o.cur();
        let i32t = t_i32;
        let f32t = t_f32;
        if name == "v_cvt_f32_f16" {
            let f = o.half_fsrc(inst, 0)?;
            return o.write_f(inst, f, guard);
        }
        let float_result = |l: &mut O, mut f: V| -> Result<(), Why> {
            match v.omod {
                0 => {}
                k => {
                    let factor = [1.0f32, 2.0, 4.0, 0.5][usize::from(k)];
                    let k = l.shader().m.f32(factor.to_bits());
                    let lc = l.cur();
                    f = l.shader().m.bin(lc, Bin::Mul, f, k);
                }
            }
            if v.clamp {
                f = l.sem().unary(7, f);
            }
            // Rounded as MODE says ([`Self::f16_narrow`]).
            let h = l.f16_narrow(f);
            l.write_half(inst, h, guard)
        };
        if name == "v_cvt_f16_f32" {
            let f = o.fsrc(inst, 0)?;
            return float_result(o, f);
        }
        // The host's own half operations ([`super::lower::f16_half_ops`]).
        let fused = matches!(name, "v_fma_f16" | "v_fmac_f16");
        let native_core = matches!(
            name,
            "v_add_f16"
                | "v_sub_f16"
                | "v_subrev_f16"
                | "v_mul_f16"
                | "v_fma_f16"
                | "v_fmac_f16"
                | "v_trunc_f16"
                | "v_floor_f16"
                | "v_ceil_f16"
                | "v_rndne_f16"
        );
        let native_max = super::lower::sem_max_here()
            && matches!(
                name,
                "v_max_f16" | "v_min_f16" | "v_max3_f16" | "v_min3_f16" | "v_med3_f16"
            );
        let native_sem = super::lower::sem_here()
            && matches!(
                name,
                "v_rcp_f16" | "v_sqrt_f16" | "v_rsq_f16" | "v_log_f16" | "v_exp_f16"
            );
        if (native_core || native_max || native_sem)
            && o.half_ops_here(v.omod, v.clamp)
            && (!fused || super::lower::f16_half_fma())
        {
            let r = match name {
                "v_add_f16" | "v_sub_f16" | "v_subrev_f16" | "v_mul_f16" | "v_max_f16"
                | "v_min_f16" => {
                    let (a, b) = (half_hsrc(o, inst, 0)?, half_hsrc(o, inst, 1)?);
                    match name {
                        "v_add_f16" => o.shader().m.bin(c, Bin::Add, a, b),
                        "v_sub_f16" => o.shader().m.bin(c, Bin::Sub, a, b),
                        "v_subrev_f16" => o.shader().m.bin(c, Bin::Sub, b, a),
                        "v_mul_f16" => o.shader().m.bin(c, Bin::Mul, a, b),
                        "v_max_f16" => binary16(o, 35, a, b),
                        _ => binary16(o, 36, a, b),
                    }
                }
                "v_max3_f16" | "v_min3_f16" | "v_med3_f16" => {
                    let (a, b, d) = (
                        half_hsrc(o, inst, 0)?,
                        half_hsrc(o, inst, 1)?,
                        half_hsrc(o, inst, 2)?,
                    );
                    match name {
                        "v_max3_f16" => {
                            let t = binary16(o, 35, a, b);
                            binary16(o, 35, t, d)
                        }
                        "v_min3_f16" => {
                            let t = binary16(o, 36, a, b);
                            binary16(o, 36, t, d)
                        }
                        _ => {
                            let lo = binary16(o, 36, a, b);
                            let hi = binary16(o, 35, a, b);
                            let t = binary16(o, 36, hi, d);
                            binary16(o, 35, lo, t)
                        }
                    }
                }
                "v_fma_f16" | "v_fmac_f16" => {
                    let (a, b) = (half_hsrc(o, inst, 0)?, half_hsrc(o, inst, 1)?);
                    let acc = if name == "v_fmac_f16" {
                        // The accumulator is the destination's half that is written.
                        let Some(Operand::Vector { reg, .. }) = v.dst else {
                            return Err("an accumulator");
                        };
                        let x = o.i32_of(inst.read(Reg::V(reg)).ok_or("an accumulator")?)?;
                        let x = if v.opsel >> 3 & 1 != 0 {
                            let k16 = o.shader().m.i32(16);
                            o.shader().m.bin(c, Bin::LShr, x, k16)
                        } else {
                            x
                        };
                        as_half(o, x)
                    } else {
                        half_hsrc(o, inst, 2)?
                    };
                    fma16(o, a, b, acc)
                }
                "v_rcp_f16" => {
                    let a = half_hsrc(o, inst, 0)?;
                    let one_bits = o.shader().m.i32(0x3C00);
                    let one = as_half(o, one_bits);
                    o.shader().m.bin(c, Bin::SDiv, one, a)
                }
                _ => {
                    let a = half_hsrc(o, inst, 0)?;
                    let op = match name {
                        "v_sqrt_f16" => 24,
                        "v_rsq_f16" => 25,
                        "v_log_f16" => 23,
                        "v_exp_f16" => 21,
                        "v_trunc_f16" => 29,
                        "v_floor_f16" => 27,
                        "v_ceil_f16" => 28,
                        _ => 26, // v_rndne_f16
                    };
                    unary16(o, op, a)
                }
            };
            let r = if v.clamp { sat16(o, r) } else { r };
            let h = half_bits(o, r);
            return o.write_half(inst, h, guard);
        }
        if float2.contains(&name) {
            let (a, b) = (o.half_fsrc(inst, 0)?, o.half_fsrc(inst, 1)?);
            let r = match name {
                "v_add_f16" => o.shader().m.bin(c, Bin::Add, a, b),
                "v_sub_f16" => o.shader().m.bin(c, Bin::Sub, a, b),
                "v_subrev_f16" => o.shader().m.bin(c, Bin::Sub, b, a),
                "v_mul_f16" => o.shader().m.bin(c, Bin::Mul, a, b),
                "v_max_f16" => o.sem().max_min(true, a, b),
                _ => o.sem().max_min(false, a, b),
            };
            return float_result(o, r);
        }
        if float3.contains(&name) {
            let (a, b) = (o.half_fsrc(inst, 0)?, o.half_fsrc(inst, 1)?);
            let acc = if matches!(name, "v_fmac_f16" | "v_mac_f16") {
                // The accumulator is the destination's half that is written.
                let Some(Operand::Vector { reg, .. }) = v.dst else {
                    return Err("an accumulator");
                };
                let x = o.i32_of(inst.read(Reg::V(reg)).ok_or("an accumulator")?)?;
                let x = if v.opsel >> 3 & 1 != 0 {
                    let k16 = o.shader().m.i32(16);
                    o.shader().m.bin(c, Bin::LShr, x, k16)
                } else {
                    x
                };
                let m = o.shader().m.i32(0xFFFF);
                let x = o.shader().m.bin(c, Bin::And, x, m);
                o.shader().op(c, "legacyF16ToF32", Attr::ReadNone, f32t, 131, &[x])
            } else {
                o.half_fsrc(inst, 2)?
            };
            let r = match name {
                // shortcut: fused f16 multiply-adds as FMad in f32 (the
                // product is exact; the sum rounds twice).
                "v_fma_f16" | "v_fmac_f16" | "v_mad_f16" | "v_mac_f16" => o.sem().fmad(a, b, acc),
                "v_max3_f16" => {
                    let t = o.sem().max_min(true, a, b);
                    o.sem().max_min(true, t, acc)
                }
                "v_min3_f16" => {
                    let t = o.sem().max_min(false, a, b);
                    o.sem().max_min(false, t, acc)
                }
                _ => o.sem().med3(a, b, acc),
            };
            return float_result(o, r);
        }
        if float1.contains(&name) {
            let r = match name {
                "v_cvt_f16_u16" | "v_cvt_f16_i16" => {
                    let mut x = o.half_src(inst, 0)?;
                    let op = if name == "v_cvt_f16_i16" {
                        let k16 = o.shader().m.i32(16);
                        let t = o.shader().m.bin(c, Bin::Shl, x, k16);
                        x = o.shader().m.bin(c, Bin::AShr, t, k16);
                        Cast::SiToFp
                    } else {
                        Cast::UiToFp
                    };
                    o.shader().m.cast(c, op, x, f32t)
                }
                "v_rcp_f16" => {
                    let a = o.half_fsrc(inst, 0)?;
                    let one = o.shader().m.f32(1.0f32.to_bits());
                    o.shader().m.bin(c, Bin::SDiv, one, a)
                }
                _ => {
                    let a = o.half_fsrc(inst, 0)?;
                    let op = match name {
                        "v_sqrt_f16" => 24,
                        "v_rsq_f16" => 25,
                        "v_log_f16" => 23,
                        "v_exp_f16" => 21,
                        "v_fract_f16" => 22,
                        "v_trunc_f16" => 29,
                        "v_floor_f16" => 27,
                        "v_ceil_f16" => 28,
                        "v_rndne_f16" => 26,
                        "v_sin_f16" => 13,
                        _ => 12,
                    };
                    match op {
                        12 | 13 => o.sem().trig_turns(a, op == 12),
                        // Any f16 in (-2^-11, 0) has fract >= 1 - 2^-12; clamp to 0x3bff (1 - 2^-11).
                        22 => o.sem().fract(a, 1.0 - 1.0 / 4096.0, 1.0 - 1.0 / 2048.0),
                        _ => o.sem().unary(op, a),
                    }
                }
            };
            return float_result(o, r);
        }
        if matches!(name, "v_cvt_u16_f16" | "v_cvt_i16_f16") {
            if v.clamp || v.omod != 0 {
                return Err("modifiers on a 16-bit integer operation");
            }
            // Toward zero, saturating at the 16-bit range (infinities
            // included); NaN gives 0. Clamped in f32 first, where every
            // f16 is exact, so the conversion never leaves i32's range
            // (upstream PR #384's arithmetic; the source's abs and neg
            // modifiers are applied by `half_fsrc`, as before).
            let a = o.half_fsrc(inst, 0)?;
            let (lo, hi) = if name == "v_cvt_u16_f16" {
                (0.0f32, 65535.0f32)
            } else {
                (-32768.0, 32767.0)
            };
            let (lo, hi) = (o.shader().m.f32(lo.to_bits()), o.shader().m.f32(hi.to_bits()));
            let t = o.sem().binary(35, a, lo);
            let t = o.sem().binary(36, t, hi);
            let r = o.shader().m.cast(c, Cast::FpToSi, t, i32t);
            let nan = o.shader().m.cmp(c, pred::UNO, a, a);
            let z = o.shader().m.i32(0);
            let r = o.shader().m.select(c, nan, z, r);
            return o.write_half(inst, r, guard);
        }
        if matches!(name, "v_cvt_norm_i16_f16" | "v_cvt_norm_u16_f16") {
            if v.clamp || v.omod != 0 {
                return Err("modifiers on a 16-bit integer operation");
            }
            let r = o.cvt_norm16(inst, name == "v_cvt_norm_i16_f16")?;
            return o.write_half(inst, r, guard);
        }
        // 16-bit integers: computed on the low halves, the low 16 bits kept.
        if v.clamp || v.omod != 0 || v.abs != 0 || v.neg != 0 {
            return Err("modifiers on a 16-bit integer operation");
        }
        let r = {
            let (mut a, mut b) = (o.half_src(inst, 0)?, o.half_src(inst, 1)?);
            let k16 = o.shader().m.i32(16);
            let sext = |l: &mut O, x: V| {
                let t = l.shader().m.bin(c, Bin::Shl, x, k16);
                l.shader().m.bin(c, Bin::AShr, t, k16)
            };
            if name.ends_with("_i16") {
                a = sext(o, a);
                b = sext(o, b);
            }
            let k15 = o.shader().m.i32(15);
            match name {
                "v_add_nc_u16" => o.shader().m.bin(c, Bin::Add, a, b),
                "v_sub_nc_u16" => o.shader().m.bin(c, Bin::Sub, a, b),
                "v_subrev_nc_u16" => o.shader().m.bin(c, Bin::Sub, b, a),
                "v_mul_lo_u16" => o.shader().m.bin(c, Bin::Mul, a, b),
                "v_lshlrev_b16" | "v_lshrrev_b16" | "v_ashrrev_i16" => {
                    // src0 is the shift (4 bits), src1 the value.
                    let sh = o.shader().m.bin(c, Bin::And, a, k15);
                    let x = if name == "v_ashrrev_i16" {
                        sext(o, b)
                    } else {
                        b
                    };
                    let op = match name {
                        "v_lshlrev_b16" => Bin::Shl,
                        "v_lshrrev_b16" => Bin::LShr,
                        _ => Bin::AShr,
                    };
                    o.shader().m.bin(c, op, x, sh)
                }
                _ => {
                    let p = match name {
                        "v_max_u16" => pred::IUGT,
                        "v_min_u16" => pred::IULT,
                        "v_max_i16" => pred::SGT,
                        _ => pred::SLT,
                    };
                    let t = o.shader().m.cmp(c, p, a, b);
                    o.shader().m.select(c, t, a, b)
                }
            }
        };
        o.write_half(inst, r, guard)
    }

    /// Packed 16-bit operations (`v_pk_*`): each half computed as the
    /// 16-bit operation does, f16 through f32 as in [`Self::valu16`].
    pub(super) fn packed16<O: Ops>(o: &mut O, inst: &Inst, op: &str, guard: Option<V>) -> Result<(), Why> {
        let t_f32 = o.shader().t.f32;
        let Fields::Valu(v) = &inst.fields else {
            unreachable!()
        };
        let float = op.ends_with("_f16");
        let n = match op {
            "fma_f16" | "mad_u16" | "mad_i16" => 3,
            "add_f16" | "mul_f16" | "min_f16" | "max_f16" | "add_u16" | "sub_u16" | "add_i16"
            | "sub_i16" | "mul_lo_u16" | "lshlrev_b16" | "lshrrev_b16" | "ashrrev_i16"
            | "max_u16" | "min_u16" | "max_i16" | "min_i16" => 2,
            _ => return Err("a packed 16-bit operation"),
        };
        if v.omod != 0 || !float && (v.clamp || v.neg != 0 || v.neg_hi != 0) {
            return Err("modifiers on a packed integer operation");
        }
        let c = o.cur();
        let f32t = t_f32;
        let mut halves = Vec::new();
        // The host's own half operations ([`super::lower::f16_half_ops`]).
        let native = float
            && (matches!(op, "add_f16" | "mul_f16")
                || (matches!(op, "min_f16" | "max_f16") && super::lower::sem_max_here())
                || op == "fma_f16" && super::lower::f16_half_fma())
            && o.half_ops_here(v.omod, v.clamp);
        for high in [false, true] {
            if native {
                let mut xs = Vec::new();
                for k in 0..n {
                    let mut h = o.packed_src(inst, k, high, true)?;
                    let neg = if high { v.neg_hi } else { v.neg };
                    if neg >> k & 1 != 0 {
                        let m = o.shader().m.i32(0x8000);
                        h = o.shader().m.bin(c, Bin::Xor, h, m);
                    }
                    xs.push(as_half(o, h));
                }
                let r = match op {
                    "add_f16" => o.shader().m.bin(c, Bin::Add, xs[0], xs[1]),
                    "mul_f16" => o.shader().m.bin(c, Bin::Mul, xs[0], xs[1]),
                    "min_f16" => binary16(o, 36, xs[0], xs[1]),
                    "max_f16" => binary16(o, 35, xs[0], xs[1]),
                    _ => fma16(o, xs[0], xs[1], xs[2]),
                };
                let r = if v.clamp { sat16(o, r) } else { r };
                halves.push(half_bits(o, r));
                continue;
            }
            let mut xs = Vec::new();
            for k in 0..n {
                let h = o.packed_src(inst, k, high, float)?;
                if float {
                    let mut f = o.shader().op(c, "legacyF16ToF32", Attr::ReadNone, f32t, 131, &[h]);
                    let neg = if high { v.neg_hi } else { v.neg };
                    if neg >> k & 1 != 0 {
                        let z = o.shader().m.f32(0x8000_0000);
                        f = o.shader().m.bin(c, Bin::Sub, z, f);
                    }
                    xs.push(f);
                } else {
                    xs.push(h);
                }
            }
            let r = if float {
                let mut f = match op {
                    "add_f16" => o.shader().m.bin(c, Bin::Add, xs[0], xs[1]),
                    "mul_f16" => o.shader().m.bin(c, Bin::Mul, xs[0], xs[1]),
                    "min_f16" => o.sem().max_min(false, xs[0], xs[1]),
                    "max_f16" => o.sem().max_min(true, xs[0], xs[1]),
                    // shortcut: FMad in f32, as v_fma_f16.
                    _ => o.sem().fmad(xs[0], xs[1], xs[2]),
                };
                if v.clamp {
                    f = o.sem().unary(7, f);
                }
                o.f16_narrow(f)
            } else {
                let k16 = o.shader().m.i32(16);
                let sext = |l: &mut O, x: V| {
                    let t = l.shader().m.bin(c, Bin::Shl, x, k16);
                    l.shader().m.bin(c, Bin::AShr, t, k16)
                };
                if op.ends_with("_i16") {
                    for x in &mut xs {
                        *x = sext(o, *x);
                    }
                }
                let k15 = o.shader().m.i32(15);
                match op {
                    "add_u16" | "add_i16" => o.shader().m.bin(c, Bin::Add, xs[0], xs[1]),
                    "sub_u16" | "sub_i16" => o.shader().m.bin(c, Bin::Sub, xs[0], xs[1]),
                    "mul_lo_u16" => o.shader().m.bin(c, Bin::Mul, xs[0], xs[1]),
                    "mad_u16" | "mad_i16" => {
                        let m = o.shader().m.bin(c, Bin::Mul, xs[0], xs[1]);
                        o.shader().m.bin(c, Bin::Add, m, xs[2])
                    }
                    "lshlrev_b16" | "lshrrev_b16" | "ashrrev_i16" => {
                        let sh = o.shader().m.bin(c, Bin::And, xs[0], k15);
                        let bop = match op {
                            "lshlrev_b16" => Bin::Shl,
                            "lshrrev_b16" => Bin::LShr,
                            _ => Bin::AShr,
                        };
                        let x = if op == "ashrrev_i16" {
                            sext(o, xs[1])
                        } else {
                            xs[1]
                        };
                        o.shader().m.bin(c, bop, x, sh)
                    }
                    _ => {
                        let p = match op {
                            "max_u16" => pred::IUGT,
                            "min_u16" => pred::IULT,
                            "max_i16" => pred::SGT,
                            _ => pred::SLT,
                        };
                        let t = o.shader().m.cmp(c, p, xs[0], xs[1]);
                        o.shader().m.select(c, t, xs[0], xs[1])
                    }
                }
            };
            let m = o.shader().m.i32(0xFFFF);
            halves.push(o.shader().m.bin(c, Bin::And, r, m));
        }
        let k16 = o.shader().m.i32(16);
        let hi = o.shader().m.bin(c, Bin::Shl, halves[1], k16);
        let r = o.shader().m.bin(c, Bin::Or, halves[0], hi);
        let Some(Operand::Vector { reg, .. }) = v.dst else {
            return Err("a packed result outside a VGPR");
        };
        o.write(inst, Reg::V(reg), r, guard);
        Ok(())
    }

    pub(super) fn compare<O: Ops>(o: &mut O, inst: &Inst, rest: &str) -> Result<(), Why> {
        let (op, ty) = rest.rsplit_once('_').ok_or("a compare")?;
        let c = o.cur();
        let r = match ty {
            "f32" | "f16" if op == "class" => {
                // Bit k of src1 tests class k: signalling NaN, quiet NaN,
                // -inf, -normal, -denormal, -0, +0, +denormal, +normal, +inf.
                let f16 = ty == "f16";
                let x = if f16 {
                    let Fields::Valu(v) = &inst.fields else {
                        unreachable!()
                    };
                    let mut h = o.half_src(inst, 0)?;
                    if v.abs & 1 != 0 {
                        let m = o.shader().m.i32(0x7FFF);
                        h = o.shader().m.bin(c, Bin::And, h, m);
                    }
                    if v.neg & 1 != 0 {
                        let s = o.shader().m.i32(0x8000);
                        h = o.shader().m.bin(c, Bin::Xor, h, s);
                    }
                    h
                } else {
                    let x = o.fsrc(inst, 0)?;
                    o.sem().as_int(x)
                };
                let mask = o.src(inst, 1)?;
                let k = |l: &mut O, v: u32| l.shader().m.i32(v);
                let (exp_sh, sign_sh, exp_mask, mant_mask, quiet_bit) = if f16 {
                    (10, 15, 0x1F, 0x03FF, 0x0200)
                } else {
                    (23, 31, 0xFF, 0x7F_FFFF, 0x40_0000)
                };
                let (k_exp, k_sign, k_emax, mant, quiet) = (
                    k(o, exp_sh),
                    k(o, sign_sh),
                    k(o, exp_mask),
                    k(o, mant_mask),
                    k(o, quiet_bit),
                );
                let e = o.shader().m.bin(c, Bin::LShr, x, k_exp);
                let e = o.shader().m.bin(c, Bin::And, e, k_emax);
                let m = o.shader().m.bin(c, Bin::And, x, mant);
                let neg = o.shader().m.bin(c, Bin::LShr, x, k_sign);
                let zero = k(o, 0);
                let (e0, emax) = (
                    o.shader().m.cmp(c, pred::EQ, e, zero),
                    o.shader().m.cmp(c, pred::EQ, e, k_emax),
                );
                let m0 = o.shader().m.cmp(c, pred::EQ, m, zero);
                let q = o.shader().m.bin(c, Bin::And, x, quiet);
                let q = o.shader().m.cmp(c, pred::NE, q, zero);
                // Positive classes 6-9; negative ones are 11 minus those.
                let (normal, inf, zero_c, denorm) =
                    (k(o, 8), k(o, 9), k(o, 6), k(o, 7));
                let t = o.shader().m.select(c, m0, zero_c, denorm);
                let t = o.shader().m.select(c, e0, t, normal);
                let t = o.shader().m.select(c, emax, inf, t);
                let eleven = k(o, 11);
                let mirrored = o.shader().m.bin(c, Bin::Sub, eleven, t);
                let is_neg = o.shader().m.cmp(c, pred::NE, neg, zero);
                let t = o.shader().m.select(c, is_neg, mirrored, t);
                let (one, snan) = (k(o, 1), k(o, 0));
                let nan_class = o.shader().m.select(c, q, one, snan);
                let yes = o.shader().m.bool(true);
                let nan = o.shader().m.bin(c, Bin::Xor, m0, yes);
                let nan = o.shader().m.bin(c, Bin::And, nan, emax);
                let t = o.shader().m.select(c, nan, nan_class, t);
                let bit = o.shader().m.bin(c, Bin::LShr, mask, t);
                let bit = o.shader().m.bin(c, Bin::And, bit, one);
                o.shader().m.cmp(c, pred::NE, bit, zero)
            }
            "f32" | "f16" => {
                // Always false or true, NaNs included: constants, as for the
                // integer compares. As `fcmp false`/`fcmp true`, which DXC
                // never emits, WARP removes its device at the first dispatch.
                if op == "f" || op == "tru" {
                    o.lane(inst, Some(op == "tru"));
                    return Ok(());
                }
                let (a, b) = if ty == "f16" {
                    (o.half_fsrc(inst, 0)?, o.half_fsrc(inst, 1)?)
                } else {
                    (o.fsrc(inst, 0)?, o.fsrc(inst, 1)?)
                };
                if op == "lg" {
                    // Ordered and not equal, false for a NaN, as `olt | ogt`.
                    // `fcmp one` means the same, but the AMD D3D12 driver
                    // runs it as unordered (true for a NaN) where NVIDIA
                    // and WARP do not; olt and ogt agree on all three.
                    let lt = o.shader().m.cmp(c, pred::OLT, a, b);
                    let gt = o.shader().m.cmp(c, pred::OGT, a, b);
                    o.shader().m.bin(c, Bin::Or, lt, gt)
                } else {
                    let p = match op {
                        "lt" => pred::OLT,
                        "eq" => pred::OEQ,
                        "le" => pred::OLE,
                        "gt" => pred::OGT,
                        "ge" => pred::OGE,
                        "o" => pred::ORD,
                        "u" => pred::UNO,
                        "nge" => pred::ULT,
                        "nlg" => pred::UEQ,
                        "ngt" => pred::ULE,
                        "nle" => pred::UGT,
                        "neq" => pred::UNE,
                        "nlt" => pred::UGE,
                        _ => return Err(inst.name()),
                    };
                    o.shader().m.cmp(c, p, a, b)
                }
            }
            "u64" | "i64" if !super::lower::i64_compare_dwords() => {
                let (a, b) = (o.src64(inst, 0)?, o.src64(inst, 1)?);
                let signed = ty == "i64";
                let p = match op {
                    "eq" => pred::EQ,
                    "ne" | "lg" => pred::NE,
                    "lt" if signed => pred::SLT,
                    "le" if signed => pred::SLE,
                    "gt" if signed => pred::SGT,
                    "ge" if signed => pred::SGE,
                    "lt" => pred::IULT,
                    "le" => pred::IULE,
                    "gt" => pred::IUGT,
                    "ge" => pred::IUGE,
                    _ => return Err("a 64-bit compare"),
                };
                o.shader().m.cmp(c, p, a, b)
            }
            "u64" | "i64" => {
                // On the two dwords, not as i64 (`VIVIVI_I64_COMPARE_DWORDS`): AMD's D3D12
                // compiler orders 64-bit integers as if their dwords were swapped when the
                // operands share a dword (equality is unaffected), where WARP and NVIDIA
                // compare them right. The high dwords decide, signed for i64; equal ones
                // leave it to the low dwords, unsigned. The same order on every host.
                let (alo, ahi) = o.src64_dwords(inst, 0)?;
                let (blo, bhi) = o.src64_dwords(inst, 1)?;
                let signed = ty == "i64";
                match op {
                    "eq" | "ne" | "lg" => {
                        let lo = o.shader().m.cmp(c, pred::EQ, alo, blo);
                        let hi = o.shader().m.cmp(c, pred::EQ, ahi, bhi);
                        let eq = o.shader().m.bin(c, Bin::And, lo, hi);
                        if op == "eq" {
                            eq
                        } else {
                            let yes = o.shader().m.bool(true);
                            o.shader().m.bin(c, Bin::Xor, eq, yes)
                        }
                    }
                    "lt" | "le" | "gt" | "ge" => {
                        let (hi_p, lo_p) = match (op, signed) {
                            ("lt", true) => (pred::SLT, pred::IULT),
                            ("le", true) => (pred::SLT, pred::IULE),
                            ("gt", true) => (pred::SGT, pred::IUGT),
                            ("ge", true) => (pred::SGT, pred::IUGE),
                            ("lt", false) => (pred::IULT, pred::IULT),
                            ("le", false) => (pred::IULT, pred::IULE),
                            ("gt", false) => (pred::IUGT, pred::IUGT),
                            _ => (pred::IUGT, pred::IUGE),
                        };
                        let hi = o.shader().m.cmp(c, hi_p, ahi, bhi);
                        let hi_eq = o.shader().m.cmp(c, pred::EQ, ahi, bhi);
                        let lo = o.shader().m.cmp(c, lo_p, alo, blo);
                        let lo = o.shader().m.bin(c, Bin::And, hi_eq, lo);
                        o.shader().m.bin(c, Bin::Or, hi, lo)
                    }
                    _ => return Err("a 64-bit compare"),
                }
            }
            "u32" | "i32" | "u16" | "i16" => {
                let (a, b) = if ty.ends_with("16") {
                    let (mut a, mut b) = (o.half_src(inst, 0)?, o.half_src(inst, 1)?);
                    if ty == "i16" {
                        let k16 = o.shader().m.i32(16);
                        for x in [&mut a, &mut b] {
                            let t = o.shader().m.bin(c, Bin::Shl, *x, k16);
                            *x = o.shader().m.bin(c, Bin::AShr, t, k16);
                        }
                    }
                    (a, b)
                } else {
                    (o.src(inst, 0)?, o.src(inst, 1)?)
                };
                let signed = ty == "i32" || ty == "i16";
                let p = match op {
                    "eq" => pred::EQ,
                    "ne" | "lg" => pred::NE,
                    "lt" if signed => pred::SLT,
                    "le" if signed => pred::SLE,
                    "gt" if signed => pred::SGT,
                    "ge" if signed => pred::SGE,
                    "lt" => pred::IULT,
                    "le" => pred::IULE,
                    "gt" => pred::IUGT,
                    "ge" => pred::IUGE,
                    "f" | "t" => {
                        o.lane(inst, Some(op == "t"));
                        return Ok(());
                    }
                    _ => return Err("an integer compare"),
                };
                o.shader().m.cmp(c, p, a, b)
            }
            _ => return Err(inst.name()),
        };
        o.lane_bits_for(inst, r);
        Ok(())
    }

    pub(super) fn sop<O: Ops>(o: &mut O, inst: &Inst) -> Result<(), Why> {
        let t_i32 = o.shader().t.i32;
        let Fields::Sop { dst, src, imm } = &inst.fields else {
            unreachable!()
        };
        let name = inst.name();
        let scc = inst.write(Reg::Scc);
        let dst_code = match dst {
            Some(Operand::Scalar { code, .. }) => Some(*code),
            _ => None,
        };
        let lo = dst_code.and_then(|c| inst.write(Reg::S(c)));
        if inst.write(Reg::S(EXEC)).is_some() || o.is_mask(lo) {
            return Err(LANE_MASK);
        }
        if matches!(
            name,
            "s_setreg_imm32_b32" | "s_setreg_b32" | "s_swappc_b64" | "s_version"
        ) || name.starts_with("s_waitcnt")
        {
            // shortcut: of the float MODE register only the round mode of 16-bit results
            // is followed ([`round16`]); s_swappc_b64 is the vertex fetch call, whose
            // results arrive as inputs.
            return Err("a register the emitter does not model");
        }
        if name == "s_getpc_b64" {
            // The address of the next instruction is no number the host has: tables in
            // the code are read by their tracked address. As a number the counter is
            // that instruction's offset in the code, so an address paths join before
            // one load is the byte in the code, whichever table each path took
            // (resource tracking gives such a join as the computed term, with no base).
            let z = o.shader().m.i32(0);
            let at = o.shader().m.i32(inst.machine.offset as u32 + 4);
            let hi = dst_code.and_then(|c| inst.write(Reg::S(c + 1)));
            o.set(lo, Val::I32(at));
            o.set(hi, Val::I32(z));
            return Ok(());
        }
        let c = o.cur();
        let src32 = |l: &mut O, k: usize| -> Result<V, Why> {
            // SOPK arithmetic reads its destination as the first source.
            if k == 0 && matches!(name, "s_addk_i32" | "s_mulk_i32") {
                let d = dst.as_ref().ok_or("a missing operand")?;
                return l.operand(inst, d);
            }
            let op = src.get(k).ok_or("a missing operand")?;
            l.operand(inst, op)
        };
        let sext16 = |l: &mut O| l.shader().m.i32(i32::from(imm.unwrap_or(0) as i16) as u32);
        // Dword `h` of 64-bit source `k` (inline constants sign-extend).
        let half = |l: &mut O, k: usize, h: u8| -> Result<V, Why> {
            match src.get(k) {
                Some(&Operand::Scalar { code, .. }) if code != NULL => {
                    let v = inst.read(Reg::S(code + h)).ok_or("an unread operand")?;
                    l.i32_of(v)
                }
                Some(op) if h == 0 => l.operand(inst, op),
                Some(Operand::Const(k)) => {
                    let x = crate::resource::inline(*k).ok_or("a special operand")?;
                    Ok(l.shader().m.i32(if (x as i32) < 0 { u32::MAX } else { 0 }))
                }
                _ => Ok(l.shader().m.i32(0)),
            }
        };
        if let Some(op) = name.strip_prefix("s_bitcmp") {
            // SCC is whether bit src1 (mod 32, or mod 64 for the 64-bit form)
            // of src0 is clear (bitcmp0) or set (bitcmp1).
            let (bit, k31) = (src32(o, 1)?, o.shader().m.i32(31));
            let idx = o.shader().m.bin(c, Bin::And, bit, k31);
            let word = if op.ends_with("_b64") {
                let (a, b) = (half(o, 0, 0)?, half(o, 0, 1)?);
                let k32 = o.shader().m.i32(32);
                let upper = o.shader().m.bin(c, Bin::And, bit, k32);
                let z = o.shader().m.i32(0);
                let upper = o.shader().m.cmp(c, pred::NE, upper, z);
                o.shader().m.select(c, upper, b, a)
            } else {
                src32(o, 0)?
            };
            let shifted = o.shader().m.bin(c, Bin::LShr, word, idx);
            let one = o.shader().m.i32(1);
            let tested = o.shader().m.bin(c, Bin::And, shifted, one);
            let want = o.shader().m.i32(u32::from(op.starts_with('1')));
            let r = o.shader().m.cmp(c, pred::EQ, tested, want);
            o.set(scc, Val::Bit(r));
            return Ok(());
        }
        if let Some(op) = name.strip_prefix("s_cmp_").filter(|o| o.ends_with("_u64")) {
            // eq and lg only: both dwords.
            let mut r = None;
            for h in 0..2 {
                let (a, b) = (half(o, 0, h)?, half(o, 1, h)?);
                let e = o.shader().m.cmp(c, pred::EQ, a, b);
                r = Some(match r {
                    Some(x) => o.shader().m.bin(c, Bin::And, x, e),
                    None => e,
                });
            }
            let mut r = r.expect("two dwords");
            if op.starts_with("lg") {
                let t = o.shader().m.bool(true);
                r = o.shader().m.bin(c, Bin::Xor, r, t);
            }
            o.set(scc, Val::Bit(r));
            return Ok(());
        }
        if let Some(op) = name.strip_prefix("s_cmp_").or(name.strip_prefix("s_cmpk_")) {
            let (a, b) = if name.starts_with("s_cmpk_") {
                let b = if op.ends_with("_i32") {
                    sext16(o)
                } else {
                    o.shader().m.i32(u32::from(imm.unwrap_or(0)))
                };
                (src32(o, 0)?, b)
            } else {
                if op.ends_with("64") {
                    return Err("a 64-bit scalar compare");
                }
                (src32(o, 0)?, src32(o, 1)?)
            };
            let signed = op.ends_with("_i32");
            let p = match &op[..2] {
                "eq" => pred::EQ,
                "lg" => pred::NE,
                "gt" if signed => pred::SGT,
                "ge" if signed => pred::SGE,
                "lt" if signed => pred::SLT,
                "le" if signed => pred::SLE,
                "gt" => pred::IUGT,
                "ge" => pred::IUGE,
                "lt" => pred::IULT,
                "le" => pred::IULE,
                _ => return Err("a scalar compare"),
            };
            let r = o.shader().m.cmp(c, p, a, b);
            o.set(scc, Val::Bit(r));
            return Ok(());
        }
        let wide = name.ends_with("_b64") || name.ends_with("_u64") || name.ends_with("_i64");
        if wide {
            let hi = dst_code.and_then(|c| inst.write(Reg::S(c + 1)));
            let nonzero = |l: &mut O, a: V, b: V| {
                let o = l.shader().m.bin(c, Bin::Or, a, b);
                let z = l.shader().m.i32(0);
                l.shader().m.cmp(c, pred::NE, o, z)
            };
            return match name {
                "s_bcnt0_i32_b64" | "s_bcnt1_i32_b64" => {
                    let (a, b) = (half(o, 0, 0)?, half(o, 0, 1)?);
                    let i32t = t_i32;
                    let na = o.shader().op(c, "unaryBits.i32", Attr::ReadNone, i32t, 31, &[a]);
                    let nb = o.shader().op(c, "unaryBits.i32", Attr::ReadNone, i32t, 31, &[b]);
                    let ones = o.shader().m.bin(c, Bin::Add, na, nb);
                    let r = if name == "s_bcnt0_i32_b64" {
                        let width = o.shader().m.i32(64);
                        o.shader().m.bin(c, Bin::Sub, width, ones)
                    } else {
                        ones
                    };
                    o.set(lo, Val::I32(r));
                    let z = o.shader().m.i32(0);
                    let s = o.shader().m.cmp(c, pred::NE, r, z);
                    o.set(scc, Val::Bit(s));
                    Ok(())
                }
                "s_ff1_i32_b64" => {
                    // The lowest set bit; -1 for none (as DXIL's first bit low).
                    let (a, b) = (half(o, 0, 0)?, half(o, 0, 1)?);
                    let i32t = t_i32;
                    let fa = o.shader().op(c, "unaryBits.i32", Attr::ReadNone, i32t, 32, &[a]);
                    let fb = o.shader().op(c, "unaryBits.i32", Attr::ReadNone, i32t, 32, &[b]);
                    let (z, k32) = (o.shader().m.i32(0), o.shader().m.i32(32));
                    let fb32 = o.shader().m.bin(c, Bin::Add, fb, k32);
                    let none = o.shader().m.cmp(c, pred::EQ, b, z);
                    let fb = o.shader().m.select(c, none, fb, fb32);
                    let low = o.shader().m.cmp(c, pred::NE, a, z);
                    let r = o.shader().m.select(c, low, fa, fb);
                    o.set(lo, Val::I32(r));
                    Ok(())
                }
                "s_and_b64" | "s_or_b64" | "s_xor_b64" | "s_andn2_b64" | "s_orn2_b64"
                | "s_nand_b64" | "s_nor_b64" | "s_xnor_b64" | "s_not_b64" => {
                    let ones = o.shader().m.i32(u32::MAX);
                    let mut r = Vec::new();
                    for h in 0..2u8 {
                        let a = half(o, 0, h)?;
                        let x = if name == "s_not_b64" {
                            o.shader().m.bin(c, Bin::Xor, a, ones)
                        } else {
                            let mut b = half(o, 1, h)?;
                            if name.contains("n2") {
                                b = o.shader().m.bin(c, Bin::Xor, b, ones);
                            }
                            let op = match &name[2..5] {
                                "and" | "nan" => Bin::And,
                                "or_" | "orn" | "nor" => Bin::Or,
                                _ => Bin::Xor,
                            };
                            let x = o.shader().m.bin(c, op, a, b);
                            if matches!(name, "s_nand_b64" | "s_nor_b64" | "s_xnor_b64") {
                                o.shader().m.bin(c, Bin::Xor, x, ones)
                            } else {
                                x
                            }
                        };
                        r.push(x);
                    }
                    o.set(lo, Val::I32(r[0]));
                    o.set(hi, Val::I32(r[1]));
                    let s = nonzero(o, r[0], r[1]);
                    o.set(scc, Val::Bit(s));
                    Ok(())
                }
                "s_lshl_b64" | "s_lshr_b64" | "s_ashr_i64" => {
                    let (a, b) = (half(o, 0, 0)?, half(o, 0, 1)?);
                    let n = src32(o, 1)?;
                    let i64t = o.shader().m.int(64);
                    o.shader().flags |= flags::INT64;
                    let a = o.shader().m.cast(c, Cast::ZExt, a, i64t);
                    let b = o.shader().m.cast(c, Cast::ZExt, b, i64t);
                    let k32 = o.shader().m.int_const(i64t, 32);
                    let b = o.shader().m.bin(c, Bin::Shl, b, k32);
                    let x = o.shader().m.bin(c, Bin::Or, a, b);
                    let k63 = o.shader().m.i32(63);
                    let n = o.shader().m.bin(c, Bin::And, n, k63);
                    let n = o.shader().m.cast(c, Cast::ZExt, n, i64t);
                    let op = match name {
                        "s_lshl_b64" => Bin::Shl,
                        "s_lshr_b64" => Bin::LShr,
                        _ => Bin::AShr,
                    };
                    let r = o.shader().m.bin(c, op, x, n);
                    let rl = o.shader().m.cast(c, Cast::Trunc, r, t_i32);
                    let rh = o.shader().m.bin(c, Bin::LShr, r, k32);
                    let rh = o.shader().m.cast(c, Cast::Trunc, rh, t_i32);
                    o.set(lo, Val::I32(rl));
                    o.set(hi, Val::I32(rh));
                    let s = nonzero(o, rl, rh);
                    o.set(scc, Val::Bit(s));
                    Ok(())
                }
                "s_mov_b64" => {
                    // Each half by itself: two numbers that travel as a pair (two scalars
                    // parked in neighbouring VGPR lanes, say) need not both have a value.
                    for (h, v) in [(0, lo), (1, hi)] {
                        let val = match half(o, 0, h) {
                            Ok(a) => Val::I32(a),
                            Err(why) => Val::Missing(why),
                        };
                        o.set(v, val);
                    }
                    Ok(())
                }
                "s_cselect_b64" => {
                    let cond = o.scc_in(inst)?;
                    for (h, v) in [(0, lo), (1, hi)] {
                        let (a, b) = (half(o, 0, h)?, half(o, 1, h)?);
                        let r = o.shader().m.select(c, cond, a, b);
                        o.set(v, Val::I32(r));
                    }
                    Ok(())
                }
                _ => Err(name),
            };
        }
        let m = &mut o.shader().m;
        let _ = m;
        let (r, carry): (V, Option<V>) = match name {
            "s_mov_b32" => (src32(o, 0)?, None),
            "s_movk_i32" => (sext16(o), None),
            "s_cselect_b32" => {
                let cond = o.scc_in(inst)?;
                let (a, b) = (src32(o, 0)?, src32(o, 1)?);
                (o.shader().m.select(c, cond, a, b), None)
            }
            "s_sext_i32_i8" | "s_sext_i32_i16" => {
                let a = src32(o, 0)?;
                let sel = if name == "s_sext_i32_i8" { 0 } else { 4 };
                (o.sem().select_bits(a, sel, true), None)
            }
            "s_brev_b32" => {
                let a = src32(o, 0)?;
                let r = o.shader().op(c, "unary.i32", Attr::ReadNone, t_i32, 30, &[a]);
                (r, None)
            }
            "s_not_b32" => {
                let a = src32(o, 0)?;
                let ones = o.shader().m.i32(u32::MAX);
                (o.shader().m.bin(c, Bin::Xor, a, ones), None)
            }
            "s_add_u32" | "s_add_i32" | "s_addk_i32" => {
                let a = src32(o, 0)?;
                let b = if name == "s_addk_i32" {
                    sext16(o)
                } else {
                    src32(o, 1)?
                };
                let r = o.shader().m.bin(c, Bin::Add, a, b);
                let carry = if name == "s_add_u32" {
                    Some(o.shader().m.cmp(c, pred::IULT, r, a))
                } else {
                    None
                };
                (r, carry)
            }
            "s_sub_u32" | "s_sub_i32" => {
                let (a, b) = (src32(o, 0)?, src32(o, 1)?);
                let r = o.shader().m.bin(c, Bin::Sub, a, b);
                let carry = (name == "s_sub_u32").then(|| o.shader().m.cmp(c, pred::IULT, a, b));
                (r, carry)
            }
            "s_addc_u32" | "s_subb_u32" => {
                let (a, b) = (src32(o, 0)?, src32(o, 1)?);
                let cin = o.scc_in(inst)?;
                let (r, carry) = o.sem().add_sub_carry(c, name == "s_addc_u32", a, b, Some(cin));
                (r, Some(carry))
            }
            "s_mul_i32" | "s_mulk_i32" => {
                let a = src32(o, 0)?;
                let b = if name == "s_mulk_i32" {
                    sext16(o)
                } else {
                    src32(o, 1)?
                };
                (o.shader().m.bin(c, Bin::Mul, a, b), None)
            }
            "s_mul_hi_u32" | "s_mul_hi_i32" => {
                let (a, b) = (src32(o, 0)?, src32(o, 1)?);
                (o.sem().mul_hi(a, b, name.ends_with("i32")), None)
            }
            "s_flbit_i32_b32" | "s_flbit_i32" => {
                // The first bit from the top (differing from the sign for
                // the signed form), -1 for none: DXIL's first-bit-high.
                let a = src32(o, 0)?;
                let op = if name == "s_flbit_i32_b32" { 33 } else { 34 };
                let r = o.shader().op(c, "unaryBits.i32", Attr::ReadNone, t_i32, op, &[a]);
                (r, None)
            }
            "s_bcnt0_i32_b32" => {
                let a = src32(o, 0)?;
                let ones = o.shader().op(c, "unaryBits.i32", Attr::ReadNone, t_i32, 31, &[a]);
                let width = o.shader().m.i32(32);
                (o.shader().m.bin(c, Bin::Sub, width, ones), None)
            }
            "s_ff1_i32_b32" | "s_bcnt1_i32_b32" => {
                // First set bit (-1 for zero, as DXIL's), or the bit count.
                let a = src32(o, 0)?;
                let op = if name == "s_ff1_i32_b32" { 32 } else { 31 };
                let r = o.shader().op(c, "unaryBits.i32", Attr::ReadNone, t_i32, op, &[a]);
                (r, None)
            }
            "s_bfe_u32" | "s_bfe_i32" => {
                // src1: offset in bits 0-4, width in bits 16-22.
                let (a, b) = (src32(o, 0)?, src32(o, 1)?);
                let (k16, k127) = (o.shader().m.i32(16), o.shader().m.i32(0x7F));
                let w = o.shader().m.bin(c, Bin::LShr, b, k16);
                let w = o.shader().m.bin(c, Bin::And, w, k127);
                (o.sem().bfe(a, b, w, name == "s_bfe_i32"), None)
            }
            "s_and_b32" | "s_or_b32" | "s_xor_b32" | "s_andn2_b32" | "s_orn2_b32"
            | "s_nand_b32" | "s_nor_b32" | "s_xnor_b32" => {
                let (a, mut b) = (src32(o, 0)?, src32(o, 1)?);
                let ones = o.shader().m.i32(u32::MAX);
                if name.contains("n2") {
                    b = o.shader().m.bin(c, Bin::Xor, b, ones);
                }
                let op = match &name[2..5] {
                    "and" | "nan" => Bin::And,
                    "or_" | "orn" | "nor" => Bin::Or,
                    _ => Bin::Xor,
                };
                let mut r = o.shader().m.bin(c, op, a, b);
                if matches!(name, "s_nand_b32" | "s_nor_b32" | "s_xnor_b32") {
                    r = o.shader().m.bin(c, Bin::Xor, r, ones);
                }
                (r, None)
            }
            "s_lshl_b32" | "s_lshr_b32" | "s_ashr_i32" => {
                let (a, b) = (src32(o, 0)?, src32(o, 1)?);
                let k31 = o.shader().m.i32(31);
                let b = o.shader().m.bin(c, Bin::And, b, k31);
                let op = match name {
                    "s_lshl_b32" => Bin::Shl,
                    "s_lshr_b32" => Bin::LShr,
                    _ => Bin::AShr,
                };
                (o.shader().m.bin(c, op, a, b), None)
            }
            "s_lshl1_add_u32" | "s_lshl2_add_u32" | "s_lshl3_add_u32" | "s_lshl4_add_u32" => {
                let (a, b) = (src32(o, 0)?, src32(o, 1)?);
                let shift = u32::from(name.as_bytes()[6] - b'0');
                let k = o.shader().m.i32(shift);
                let t = o.shader().m.bin(c, Bin::Shl, a, k);
                let r = o.shader().m.bin(c, Bin::Add, t, b);
                // SCC is the 32-bit unsigned carry-out of `(a << shift) + b`:
                // either non-zero bits were shifted out of `a`, or `t + b` wrapped.
                let hi_shift = o.shader().m.i32(32 - shift);
                let hi = o.shader().m.bin(c, Bin::LShr, a, hi_shift);
                let z = o.shader().m.i32(0);
                let shift_ov = o.shader().m.cmp(c, pred::NE, hi, z);
                let add_ov = o.shader().m.cmp(c, pred::IULT, r, t);
                let carry = o.shader().m.bin(c, Bin::Or, shift_ov, add_ov);
                (r, Some(carry))
            }
            "s_min_u32" | "s_max_u32" | "s_min_i32" | "s_max_i32" => {
                let (a, b) = (src32(o, 0)?, src32(o, 1)?);
                let p = match name {
                    "s_min_u32" => pred::IULT,
                    "s_max_u32" => pred::IUGT,
                    "s_min_i32" => pred::SLT,
                    _ => pred::SGT,
                };
                let t = o.shader().m.cmp(c, p, a, b);
                // SCC is 1 iff src0 won the comparison (`src0 < src1` or `src0 > src1`).
                (o.shader().m.select(c, t, a, b), Some(t))
            }
            "s_abs_i32" => {
                let a = src32(o, 0)?;
                let z = o.shader().m.i32(0);
                let neg = o.shader().m.cmp(c, pred::SLT, a, z);
                let n = o.shader().m.bin(c, Bin::Sub, z, a);
                (o.shader().m.select(c, neg, n, a), None)
            }
            "s_bitset0_b32" | "s_bitset1_b32" => {
                // Sets (clears) bit src[4:0] of the destination it reads.
                let old = o.operand(inst, dst.as_ref().ok_or("a missing operand")?)?;
                let a = src32(o, 0)?;
                let (k31, one) = (o.shader().m.i32(31), o.shader().m.i32(1));
                let a = o.shader().m.bin(c, Bin::And, a, k31);
                let bit = o.shader().m.bin(c, Bin::Shl, one, a);
                if name == "s_bitset1_b32" {
                    (o.shader().m.bin(c, Bin::Or, old, bit), None)
                } else {
                    let ones = o.shader().m.i32(u32::MAX);
                    let nb = o.shader().m.bin(c, Bin::Xor, bit, ones);
                    (o.shader().m.bin(c, Bin::And, old, nb), None)
                }
            }
            "s_bfm_b32" => {
                let (a, b) = (src32(o, 0)?, src32(o, 1)?);
                let k31 = o.shader().m.i32(31);
                let one = o.shader().m.i32(1);
                let a = o.shader().m.bin(c, Bin::And, a, k31);
                let b = o.shader().m.bin(c, Bin::And, b, k31);
                let m = o.shader().m.bin(c, Bin::Shl, one, a);
                let m = o.shader().m.bin(c, Bin::Sub, m, one);
                (o.shader().m.bin(c, Bin::Shl, m, b), None)
            }
            _ => return Err(name),
        };
        o.set(lo, Val::I32(r));
        if let Some(scc) = scc {
            let val = match carry {
                Some(k) => Val::Bit(k),
                None if matches!(
                    name,
                    "s_mov_b32"
                        | "s_movk_i32"
                        | "s_cselect_b32"
                        | "s_brev_b32"
                        | "s_mul_i32"
                        | "s_mulk_i32"
                ) =>
                {
                    return Ok(());
                }
                None if name.starts_with("s_add") || name.starts_with("s_sub") => {
                    Val::Missing("the carry of a scalar operation")
                }
                None => {
                    let z = o.shader().m.i32(0);
                    Val::Bit(o.shader().m.cmp(c, pred::NE, r, z))
                }
            };
            o.set(Some(scc), val);
        }
        Ok(())
    }

    /// `0 × anything = 0`, as in D3D9: the product of sources 0 and 1 of `inst`, `a`
    /// and `b` as [`Self::fsrc`] reads them.
    ///
    /// A source multiplied by itself is the plain product, which gives the same bits for
    /// every value: the legacy rule gives +0 where `x == 0` holds (±0, and a denormal
    /// where the host's compare flushes it), and there `x × x` is +0 too (a denormal's
    /// square is below half the least denormal, so +0 to nearest whether the host
    /// flushes or not); everywhere else the legacy product is the plain one.
    pub(super) fn legacy_mul<O: Ops>(o: &mut O, inst: &Inst, a: V, b: V) -> V {
        let c = o.cur();
        if o.same_fsrc(inst, 0, 1) {
            return o.shader().m.bin(c, Bin::Mul, a, a);
        }
        let m = o.shader().m.bin(c, Bin::Mul, a, b);
        // Under the clamp of a `v_mul_legacy_f32`, Saturate makes +0 of the -0 and the NaN
        // where the plain product and the legacy one differ ([`super::lower::shader_satmul`]).
        if super::lower::satmul_here()
            && inst.name() == "v_mul_legacy_f32"
            && matches!(&inst.fields, Fields::Valu(v) if v.clamp && v.omod == 0)
        {
            return m;
        }
        let zero = o.shader().m.f32(0);
        // If either source is a literal ±0.0, legacy multiply is unconditionally +0.0
        // (even against ±Inf or NaN).
        let is_lit_zero = |v: V| o.shader_ref().m.float_bits(v).is_some_and(|b| (b & 0x7FFF_FFFF) == 0);
        if is_lit_zero(a) || is_lit_zero(b) {
            return zero;
        }
        if super::lower::mul_legacy_min() {
            // One compare ([`mul_legacy_min`], larp-amd #833): a normal constant source is
            // never 0 (`K × ±0` is still +0 by the other's compare, `K × ±inf` and `K × NaN`
            // the plain product); else `min(|a|, |b|) == 0` holds exactly where one of them
            // is ±0, FMin giving the other operand for a NaN. Normal, not only finite and
            // nonzero: a denormal constant is 0 to a host whose compare flushes it. The
            // constant is seen as a literal is read too, the bits of an i32 constant
            // (`Module::float_bits`): until 10 Dec only a float constant was, which no source
            // is, and every guard took the FMin form (0 of 2,261 in three heavy programs).
            let finite_nonzero = |v: V| o.shader_ref().m.float_bits(v).map(f32::from_bits).is_some_and(f32::is_normal);
            let z = match (finite_nonzero(a), finite_nonzero(b)) {
                (true, true) => return m,
                // Under `VIVIVI_SHADER_SEM=1`/`max` (`sem_max_here()`, which already relaxes
                // signed-zero ordering on RDNA 2), a normal constant operand can never produce
                // `0 * Inf` or `0 * NaN`: plain `fmul` matches on every non-zero value and
                // differs only in `-0.0` vs `+0.0`.
                (true, false) | (false, true) if super::lower::sem_max_here() => return m,
                (true, false) => o.shader().m.cmp(c, pred::OEQ, b, zero),
                (false, true) => o.shader().m.cmp(c, pred::OEQ, a, zero),
                (false, false) => {
                    let abs_a = o.sem().unary(6, a);
                    let abs_b = o.sem().unary(6, b);
                    let min = o.sem().binary(36, abs_a, abs_b);
                    o.shader().m.cmp(c, pred::OEQ, min, zero)
                }
            };
            return o.shader().m.select(c, z, zero, m);
        }
        let az = o.shader().m.cmp(c, pred::OEQ, a, zero);
        let bz = o.shader().m.cmp(c, pred::OEQ, b, zero);
        let z = o.shader().m.bin(c, Bin::Or, az, bz);
        o.shader().m.select(c, z, zero, m)
    }

    /// [`Self::norm_quotient`] in integers only, for any width up to 16: `Q`
    /// as there, 8 more bits when that leaves fewer than 25 (codes of wide
    /// formats near 0), then rounded to 24 bits to nearest even with the
    /// remainder as sticky bit, and assembled as float bits.
    pub(super) fn exact_norm<O: Ops>(o: &mut O, a: V, w: u32) -> V {
        let c = o.cur();
        let d = (1u64 << w) - 1;
        let (kk, r) = ((1u64 << 32) / d, (1u64 << 32) % d);
        let k = |l: &mut O, v: u64| l.shader().m.i32(v as u32);
        let (one, zero, dv, k8) = (k(o, 1), k(o, 0), k(o, d), k(o, 8));
        let kv = k(o, kk);
        let mut q = o.shader().m.bin(c, Bin::Mul, a, kv);
        let mut rem = a;
        if r != 1 {
            let rv = k(o, r);
            let t = o.shader().m.bin(c, Bin::Mul, a, rv);
            let more = o.shader().m.bin(c, Bin::UDiv, t, dv);
            q = o.shader().m.bin(c, Bin::Add, q, more);
            rem = o.shader().m.bin(c, Bin::URem, t, dv);
        }
        // The exponent's bias less the 32 (or 40) fraction bits of `q`; the
        // shift below is added.
        let mut bias = k(o, 127 + 23 - 32);
        if kk < 1 << 24 {
            // Fewer than 25 bits for the smallest codes: 8 more.
            let t = o.shader().m.bin(c, Bin::Shl, rem, k8);
            let more = o.shader().m.bin(c, Bin::UDiv, t, dv);
            let rest = o.shader().m.bin(c, Bin::URem, t, dv);
            let wide = o.shader().m.bin(c, Bin::Shl, q, k8);
            let wide = o.shader().m.bin(c, Bin::Or, wide, more);
            let limit = k(o, 1 << 24);
            let small = o.shader().m.cmp(c, pred::IULT, q, limit);
            q = o.shader().m.select(c, small, wide, q);
            rem = o.shader().m.select(c, small, rest, rem);
            let b40 = k(o, 127 + 23 - 40);
            bias = o.shader().m.select(c, small, b40, bias);
        }
        // Bits to drop: the bit length less 24, 1 to 8.
        let mut shift = one;
        for bit in 25..32 {
            let at = k(o, 1 << bit);
            let ge = o.shader().m.cmp(c, pred::IUGE, q, at);
            let add = o.shader().m.select(c, ge, one, zero);
            shift = o.shader().m.bin(c, Bin::Add, shift, add);
        }
        let mant = o.shader().m.bin(c, Bin::LShr, q, shift);
        let below = o.shader().m.bin(c, Bin::Sub, shift, one);
        let half = o.shader().m.bin(c, Bin::LShr, q, below);
        let half = o.shader().m.bin(c, Bin::And, half, one);
        let low = o.shader().m.bin(c, Bin::Shl, one, below);
        let low = o.shader().m.bin(c, Bin::Sub, low, one);
        let low = o.shader().m.bin(c, Bin::And, q, low);
        let rest = o.shader().m.bin(c, Bin::Or, low, rem);
        let sticky = o.shader().m.cmp(c, pred::NE, rest, zero);
        let odd = o.shader().m.bin(c, Bin::And, mant, one);
        let tie = o.shader().m.select(c, sticky, one, odd);
        let up = o.shader().m.bin(c, Bin::And, half, tie);
        let mant = o.shader().m.bin(c, Bin::Add, mant, up);
        // Rounding up to 2^24 moves to the next exponent.
        let k24 = k(o, 24);
        let carry = o.shader().m.bin(c, Bin::LShr, mant, k24);
        let mant = o.shader().m.bin(c, Bin::LShr, mant, carry);
        let e = o.shader().m.bin(c, Bin::Add, bias, shift);
        let e = o.shader().m.bin(c, Bin::Add, e, carry);
        let k23 = k(o, 23);
        let e = o.shader().m.bin(c, Bin::Shl, e, k23);
        let fraction = k(o, 0x7F_FFFF);
        let m = o.shader().m.bin(c, Bin::And, mant, fraction);
        let bits = o.shader().m.bin(c, Bin::Or, e, m);
        let is_zero = o.shader().m.cmp(c, pred::EQ, a, zero);
        o.shader().m.select(c, is_zero, zero, bits)
    }

    /// The bits of the float nearest to `a / d`, `d = 2^w - 1`, for codes
    /// `0 <= a < d` and `w <= 16`: what the console's buffer unit gives for
    /// a normalized code. The host's division is not exact (the RX 6700 XT
    /// returns 8-bit codes one ulp high and some 16-bit codes one ulp low),
    /// and titles truncate `x * d` back to the code (a material index in a
    /// vertex colour's alpha), which a quotient one ulp low turns into the
    /// code below. (VIctory da82e444, by cool_fox 9a6c829d6.)
    ///
    /// `Q = floor(a * 2^32 / d) = a * K + floor(a * r / d)` with `K =
    /// floor(2^32 / d)` and `r = 2^32 mod d` (no division when `r` is 1:
    /// widths dividing 32). `a / d` is never exact for `0 < a < d` (`d`
    /// odd, `r` coprime to it), so `Q` rounds to 24 bits up exactly when
    /// its highest dropped bit is set, and the result is that integer (at
    /// most 2^24, so its conversion is exact on any host) scaled by a power
    /// of two; `Q` itself when it fits, the quotient's further bits then
    /// lying below half an ulp. That holds for every code of every width but
    /// 11 and 12 (checked for all codes of widths 2 to 16, `buffer_tests`),
    /// which take [`Self::exact_norm`]. The host's conversion of a larger
    /// integer is not relied on: WARP rounds those above 2^31 otherwise.
    pub(super) fn norm_quotient<O: Ops>(o: &mut O, a: V, w: u32) -> V {
        let t_f32 = o.shader().t.f32;
        if super::lower::sem_here() && (2..=16).contains(&w) {
            // Verified across every code 0 <= a < 2^w - 1: trunc(f32(a) * inv * f32(d)) == a
            // and f32(d - 1) * inv < 1.0, replacing 22-38 DXIL ops + UDiv with UiToFp + FMul.
            const INV_BITS: [u32; 15] = [
                0x3eaaaaab, // w=2,  d=3
                0x3e124925, // w=3,  d=7
                0x3d888889, // w=4,  d=15
                0x3d042109, // w=5,  d=31
                0x3c820821, // w=6,  d=63
                0x3c010205, // w=7,  d=127
                0x3b808081, // w=8,  d=255
                0x3b004021, // w=9,  d=511
                0x3a802009, // w=10, d=1023
                0x3a001003, // w=11, d=2047
                0x39800801, // w=12, d=4095
                0x39000401, // w=13, d=8191
                0x38800201, // w=14, d=16383
                0x38000101, // w=15, d=32767
                0x37800081, // w=16, d=65535
            ];
            let c = o.cur();
            let f = o.shader().m.cast(c, Cast::UiToFp, a, t_f32);
            let inv = o.shader().m.f32(INV_BITS[(w - 2) as usize]);
            let q = o.shader().m.bin(c, Bin::Mul, f, inv);
            return o.sem().as_int(q);
        }
        if matches!(w, 11 | 12) {
            return exact_norm(o, a, w);
        }
        let c = o.cur();
        let d = (1u64 << w) - 1;
        let (kk, r) = ((1u64 << 32) / d, (1u64 << 32) % d);
        let k = |l: &mut O, v: u64| l.shader().m.i32(v as u32);
        let (one, kv) = (k(o, 1), k(o, kk));
        let mut q = o.shader().m.bin(c, Bin::Mul, a, kv);
        if r != 1 {
            let (rv, dv) = (k(o, r), k(o, d));
            let t = o.shader().m.bin(c, Bin::Mul, a, rv);
            let more = o.shader().m.bin(c, Bin::UDiv, t, dv);
            q = o.shader().m.bin(c, Bin::Add, q, more);
        }
        // The bits to drop (1 to 8) from the exponent of `q >> 8`, which
        // converts exactly (fewer than 25 bits); none when `q` fits.
        let k8 = k(o, 8);
        let top = o.shader().m.bin(c, Bin::LShr, q, k8);
        let top = o.shader().m.cast(c, Cast::UiToFp, top, t_f32);
        let top = o.sem().as_int(top);
        let k23 = k(o, 23);
        let e = o.shader().m.bin(c, Bin::LShr, top, k23);
        let bias = k(o, 127 + 15);
        let shift = o.shader().m.bin(c, Bin::Sub, e, bias);
        let (zero, b24) = (k(o, 0), k(o, 1 << 24));
        let fits = o.shader().m.cmp(c, pred::IULT, q, b24);
        let shift = o.shader().m.select(c, fits, zero, shift);
        // Rounded up when the highest dropped bit is set: `a / d` is never
        // exact, so a dropped half is more than half, never a tie.
        let up = o.shader().m.bin(c, Bin::Shl, q, one);
        let up = o.shader().m.bin(c, Bin::LShr, up, shift);
        let up = o.shader().m.bin(c, Bin::And, up, one);
        let m = o.shader().m.bin(c, Bin::LShr, q, shift);
        let m = o.shader().m.bin(c, Bin::Add, m, up);
        // At most 2^24: exact as a float, and so its scale by 2^(shift - 32).
        let f = o.shader().m.cast(c, Cast::UiToFp, m, t_f32);
        let b95 = k(o, 127 - 32);
        let scale = o.shader().m.bin(c, Bin::Add, shift, b95);
        let scale = o.shader().m.bin(c, Bin::Shl, scale, k23);
        let scale = o.sem().as_float(scale);
        let f = o.shader().m.bin(c, Bin::Mul, f, scale);
        o.sem().as_int(f)
    }

    pub(super) fn format_load<O: Ops>(o: &mut O, h: V, off: V, format: u8, channels: u32) -> Result<Vec<V>, Why> {
        let t_f32 = o.shader().t.f32;
        let t_i32 = o.shader().t.i32;
        let t_res_ret = o.shader().t.res_ret;
        let (bits, numeric) = buffer_format(format).ok_or("a buffer format")?;
        let c = o.cur();
        let total: u32 = bits.iter().sum();
        let (u, align) = (o.shader().m.undef(t_i32), o.shader().m.i32(4));
        let load = |l: &mut O, at: V, n: u32| -> Vec<V> {
            let mask = l.shader().m.i8((1u8 << n) - 1);
            let r = l.shader().op(
                c,
                "rawBufferLoad.f32",
                Attr::ReadOnly,
                t_res_ret,
                139,
                &[h, at, u, mask, align],
            );
            (0..n)
                .map(|k| {
                    let x = l.shader().m.extract(c, r, k);
                    l.sem().as_int(x)
                })
                .collect()
        };
        let words = if total < 32 {
            // A byte or half inside the dword that holds it.
            let (not3, three) = (o.shader().m.i32(!3), o.shader().m.i32(3));
            let at = o.shader().m.bin(c, Bin::And, off, not3);
            let w = load(o, at, 1)[0];
            let byte = o.shader().m.bin(c, Bin::And, off, three);
            let sh = o.shader().m.bin(c, Bin::Shl, byte, three);
            vec![o.shader().m.bin(c, Bin::LShr, w, sh)]
        } else {
            load(o, off, total / 32)
        };
        let float = |l: &mut O, f: V| l.sem().as_int(f);
        let mut out = Vec::new();
        let mut at = 0;
        for &w in bits {
            let word = words[(at / 32) as usize];
            let field = if w == 32 {
                word
            } else {
                let sh = o.shader().m.i32(at % 32);
                let t = o.shader().m.bin(c, Bin::LShr, word, sh);
                let m = o.shader().m.i32((1 << w) - 1);
                o.shader().m.bin(c, Bin::And, t, m)
            };
            at += w;
            // Sign-extended from the field's top bit.
            let signed = |l: &mut O| {
                if w == 32 {
                    return field;
                }
                let k = l.shader().m.i32(32 - w);
                let t = l.shader().m.bin(c, Bin::Shl, field, k);
                l.shader().m.bin(c, Bin::AShr, t, k)
            };
            let f32t = t_f32;
            // A normalized format's ends are exactly 1.0 and -1.0, and every
            // code between gives the float nearest its quotient, as the
            // console's buffer unit converts it: the host's division is not
            // exact (AMD gave some codes one ulp off), and titles truncate
            // `x * (2^n - 1)` back to the code (a material index in a vertex
            // colour's alpha). (VIctory da82e444, by cool_fox 9a6c829d6.)
            let x = match numeric {
                Numeric::Unorm => {
                    let top = (1u64 << w) - 1;
                    let q = if w <= 16 {
                        let q = norm_quotient(o, field, w);
                        o.sem().as_float(q)
                    } else {
                        let f = o.shader().m.cast(c, Cast::UiToFp, field, f32t);
                        let max = o.shader().m.f32((top as f32).to_bits());
                        o.shader().m.bin(c, Bin::SDiv, f, max)
                    };
                    let (high, one) = (o.shader().m.i32(top as u32), o.shader().m.f32(1.0f32.to_bits()));
                    let at_top = o.shader().m.cmp(c, pred::EQ, field, high);
                    let q = o.shader().m.select(c, at_top, one, q);
                    float(o, q)
                }
                Numeric::Snorm => {
                    let s = signed(o);
                    let top = (1u32 << (w - 1)) - 1;
                    let q = if w <= 17 {
                        // The magnitude's quotient, signed (codes at and
                        // below -top are -1.0 below).
                        let (zero, sign) = (o.shader().m.i32(0), o.shader().m.i32(0x8000_0000));
                        let neg = o.shader().m.cmp(c, pred::SLT, s, zero);
                        let minus = o.shader().m.bin(c, Bin::Sub, zero, s);
                        let m = o.shader().m.select(c, neg, minus, s);
                        let q = norm_quotient(o, m, w - 1);
                        let sign = o.shader().m.select(c, neg, sign, zero);
                        let q = o.shader().m.bin(c, Bin::Or, q, sign);
                        o.sem().as_float(q)
                    } else {
                        let f = o.shader().m.cast(c, Cast::SiToFp, s, f32t);
                        let max = o.shader().m.f32((top as f32).to_bits());
                        o.shader().m.bin(c, Bin::SDiv, f, max)
                    };
                    // The lowest value is -1.0 too, as is the one above it.
                    let (high, one) = (o.shader().m.i32(top), o.shader().m.f32(1.0f32.to_bits()));
                    let at_top = o.shader().m.cmp(c, pred::SGE, s, high);
                    let q = o.shader().m.select(c, at_top, one, q);
                    let low = o.shader().m.i32(top.wrapping_neg());
                    let minus_one = o.shader().m.f32((-1.0f32).to_bits());
                    let at_bottom = o.shader().m.cmp(c, pred::SLE, s, low);
                    let q = o.shader().m.select(c, at_bottom, minus_one, q);
                    float(o, q)
                }
                Numeric::Uscaled => {
                    let f = o.shader().m.cast(c, Cast::UiToFp, field, f32t);
                    float(o, f)
                }
                Numeric::Sscaled => {
                    let s = signed(o);
                    let f = o.shader().m.cast(c, Cast::SiToFp, s, f32t);
                    float(o, f)
                }
                Numeric::Uint => field,
                Numeric::Sint => signed(o),
                Numeric::Float if w == 32 => field,
                Numeric::Float => {
                    let h = match half_shift(w) {
                        0 => field,
                        k => {
                            let sh = o.shader().m.i32(k);
                            o.shader().m.bin(c, Bin::Shl, field, sh)
                        }
                    };
                    let f = o.shader().op(c, "legacyF16ToF32", Attr::ReadNone, f32t, 131, &[h]);
                    float(o, f)
                }
            };
            out.push(x);
        }
        let one = match numeric {
            Numeric::Uint | Numeric::Sint => 1,
            _ => 1.0f32.to_bits(),
        };
        for k in out.len() as u32..channels {
            out.push(o.shader().m.i32(if k == 3 { one } else { 0 }));
        }
        out.truncate(channels as usize);
        Ok(out)
    }

    pub(super) fn cube_direction<O: Ops>(o: &mut O, s: V, t: V, face: V) -> [V; 3] {
        let t_i32 = o.shader().t.i32;
        let c = o.cur();
        let k = |l: &mut O, v: f32| l.shader().m.f32(v.to_bits());
        let (two, three) = (k(o, 2.0), k(o, 3.0));
        let u = o.shader().m.bin(c, Bin::Mul, s, two);
        let u = o.shader().m.bin(c, Bin::Sub, u, three);
        let v = o.shader().m.bin(c, Bin::Mul, t, two);
        let v = o.shader().m.bin(c, Bin::Sub, v, three);
        let z = o.shader().m.f32(0x8000_0000);
        let (nu, nv) = (
            o.shader().m.bin(c, Bin::Sub, z, u),
            o.shader().m.bin(c, Bin::Sub, z, v),
        );
        let (one, mone) = (k(o, 1.0), k(o, -1.0));
        let f = o.shader().m.cast(c, Cast::FpToUi, face, t_i32);
        // Per face +x, -x, +y, -y, +z, -z.
        let table = [
            [one, mone, u, u, u, nu],
            [nv, nv, one, mone, nv, nv],
            [nu, u, v, nv, one, mone],
        ];
        table.map(|row| {
            let mut r = row[0];
            for (n, &x) in row.iter().enumerate().skip(1) {
                let kn = o.shader().m.i32(n as u32);
                let is = o.shader().m.cmp(c, pred::EQ, f, kn);
                r = o.shader().m.select(c, is, x, r);
            }
            r
        })
    }

    /// `lo`, `hi` plus the instruction's byte offset `off`, with the carry.
    pub(super) fn address_plus<O: Ops>(o: &mut O, lo: V, hi: V, off: i32) -> (V, V) {
        let t_i32 = o.shader().t.i32;
        if off == 0 {
            return (lo, hi);
        }
        let c = o.cur();
        let i32t = t_i32;
        let k = o.shader().m.i32(off as u32);
        let sum = o.shader().m.bin(c, Bin::Add, lo, k);
        // Up: a carry when the sum wrapped below `lo`. Down: a borrow when
        // it wrapped above.
        let wrapped = o.shader().m.cmp(c, if off > 0 { pred::IULT } else { pred::IUGT }, sum, lo);
        let one = o.shader().m.cast(c, Cast::ZExt, wrapped, i32t);
        let hi = o.shader().m.bin(c, if off > 0 { Bin::Add } else { Bin::Sub }, hi, one);
        (sum, hi)
    }

    /// The dword of the host's table of view shifts at heap slot `index`
    /// (`shader.rs` `SLOT_SHIFTS`), in the current block.
    pub(super) fn shift_at<O: Ops>(o: &mut O, index: V) -> V {
        let t_i32 = o.shader().t.i32;
        let t_res_ret = o.shader().t.res_ret;
        let c = o.cur();
        // Inside the table whatever the index: a root view has no bounds of
        // its own (the heap's slots all lie below its end).
        let last = o.shader().m.i32(super::shader::SLOT_STRIDES_COUNT - 1);
        let i32t = t_i32;
        let slot = o.shader().op(c, "binary.i32", Attr::ReadNone, i32t, 40, &[index, last]);
        let two = o.shader().m.i32(2);
        let byte = o.shader().m.bin(c, Bin::Shl, slot, two);
        let h = o.shader().root_srv_handle(super::shader::SLOT_SHIFTS);
        // (Read at a slot clamped to the table's dwords: its byte offset stays below 8 MiB.)
        o.shader().unclamped.insert(h);
        let iu = o.shader().m.undef(t_i32);
        let mask = o.shader().m.i8(1);
        let align = o.shader().m.i32(4);
        let r = o.shader().op(
            c,
            "rawBufferLoad.f32",
            Attr::ReadOnly,
            t_res_ret,
            139,
            &[h, byte, iu, mask, align],
        );
        let f = o.shader().m.extract(c, r, 0);
        o.sem().as_int(f)
    }

    /// The byte offset `off` through a raw view that begins `shift` bytes
    /// early, in the current block: `off + shift`, or `off` itself where the
    /// sum passes 2^32. An offset of 2^32 - 4, say (an element below index
    /// 0), lies outside the console's view and outside the host's, and must
    /// not wrap onto the bytes the host's view has before the console's.
    pub(super) fn shifted<O: Ops>(o: &mut O, off: V, shift: V) -> V {
        let c = o.cur();
        let biased = o.shader().m.bin(c, Bin::Add, off, shift);
        let wrapped = o.shader().m.cmp(c, pred::IULT, biased, shift);
        o.shader().m.select(c, wrapped, off, biased)
    }

    pub(super) fn join64<O: Ops>(o: &mut O, lo: V, hi: V) -> V {
        let c = o.cur();
        let ty = o.shader().m.int(64);
        let lo = o.shader().m.cast(c, Cast::ZExt, lo, ty);
        let hi = o.shader().m.cast(c, Cast::ZExt, hi, ty);
        let shift = o.shader().m.int_const(ty, 32);
        let hi = o.shader().m.bin(c, Bin::Shl, hi, shift);
        o.shader().m.bin(c, Bin::Or, lo, hi)
    }

    /// What `ds_max_f32` (`max`) or `ds_min_f32` writes over the dword
    /// `mem` with `data` (float bits; see [`Lower::lds_float_min_max`]).
    pub(super) fn lds_float_pick<O: Ops>(o: &mut O, mem: V, data: V, max: bool) -> V {
        let c = o.cur();
        let k = |l: &mut O, v: u32| l.shader().m.i32(v);
        let (abs_mask, inf, quiet, zero) = (
            k(o, 0x7FFF_FFFF),
            k(o, 0x7F80_0000),
            k(o, 0x40_0000),
            k(o, 0),
        );
        let nan = |l: &mut O, x: V| {
            let m = l.shader().m.bin(c, Bin::And, x, abs_mask);
            l.shader().m.cmp(c, pred::IUGT, m, inf)
        };
        let snan = |l: &mut O, x: V| {
            let n = nan(l, x);
            let q = l.shader().m.bin(c, Bin::And, x, quiet);
            let sig = l.shader().m.cmp(c, pred::EQ, q, zero);
            l.shader().m.bin(c, Bin::And, n, sig)
        };
        // A total order of the numbers as signed integers, -0 below +0:
        // negative floats' magnitude bits reversed.
        let key = |l: &mut O, x: V| {
            let k31 = l.shader().m.i32(31);
            let sign = l.shader().m.bin(c, Bin::AShr, x, k31);
            let flip = l.shader().m.bin(c, Bin::And, sign, abs_mask);
            l.shader().m.bin(c, Bin::Xor, x, flip)
        };
        let (dk, mk) = (key(o, data), key(o, mem));
        let take = o.shader().m.cmp(c, if max { pred::SGT } else { pred::SLT }, dk, mk);
        let r = o.shader().m.select(c, take, data, mem);
        let (dn, mn) = (nan(o, data), nan(o, mem));
        // One NaN: the number; two quiet NaNs: the data.
        let r = o.shader().m.select(c, mn, data, r);
        let both = o.shader().m.bin(c, Bin::And, dn, mn);
        let only_data = {
            let t = o.shader().m.bool(true);
            let not_both = o.shader().m.bin(c, Bin::Xor, both, t);
            o.shader().m.bin(c, Bin::And, dn, not_both)
        };
        let r = o.shader().m.select(c, only_data, mem, r);
        // Signalling NaNs win, quieted: the data's first.
        let qm = o.shader().m.bin(c, Bin::Or, mem, quiet);
        let sm = snan(o, mem);
        let r = o.shader().m.select(c, sm, qm, r);
        let qd = o.shader().m.bin(c, Bin::Or, data, quiet);
        let sd = snan(o, data);
        o.shader().m.select(c, sd, qd, r)
    }

    pub(super) fn lds_float_min_max<O: Ops>(o: &mut O, p: V, data: V, max: bool) -> V {
        let t_i32 = o.shader().t.i32;
        let pre = o.cur();
        let init = o.shader().m.load(pre, p);
        let (lp, exit) = (o.shader().m.new_block(), o.shader().m.new_block());
        o.shader().m.terminate(pre, Term::Br(lp));
        let i32t = t_i32;
        let old = o.shader().m.phi(lp, i32t);
        o.set_cur(lp);
        let new = lds_float_pick(o, old, data, max);
        let prev = o.shader().m.cmpxchg(lp, p, old, new);
        let done = o.shader().m.cmp(lp, pred::EQ, prev, old);
        o.shader().m.set_phi(old, vec![(init, pre), (prev, lp)]);
        o.shader().m.terminate(lp, Term::CondBr(done, exit, lp));
        o.set_cur(exit);
        old
    }

    /// `ds_add_u32` on the LDS dword at `p` with `data`, as a compare-exchange
    /// loop (`by_hash::EXCHANGED_ADDS`): the dword's value is read, and the sum
    /// is stored if the dword still holds it, else the loop goes round with
    /// what it holds. The value the sum was made from returns, as an atomic
    /// add's old value does.
    pub(super) fn lds_exchanged_add<O: Ops>(o: &mut O, p: V, data: V) -> V {
        let t_i32 = o.shader().t.i32;
        let pre = o.cur();
        let init = o.shader().m.load(pre, p);
        let (lp, exit) = (o.shader().m.new_block(), o.shader().m.new_block());
        o.shader().m.terminate(pre, Term::Br(lp));
        let i32t = t_i32;
        let old = o.shader().m.phi(lp, i32t);
        let new = o.shader().m.bin(lp, Bin::Add, old, data);
        let prev = o.shader().m.cmpxchg(lp, p, old, new);
        let done = o.shader().m.cmp(lp, pred::EQ, prev, old);
        o.shader().m.set_phi(old, vec![(init, pre), (prev, lp)]);
        o.shader().m.terminate(lp, Term::CondBr(done, exit, lp));
        o.set_cur(exit);
        old
    }

    /// `x` of lane `src` (in this lane's quad) through quad reads, whose
    /// lane must be a constant.
    pub(super) fn quad_pick<O: Ops>(o: &mut O, x: V, src: V) -> V {
        let t_i32 = o.shader().t.i32;
        o.shader().flags |= flags::WAVE_OPS;
        let c = o.cur();
        let three = o.shader().m.i32(3);
        let q = o.shader().m.bin(c, Bin::And, src, three);
        let mut r = x;
        for n in 0..4 {
            let kn = o.shader().m.i32(n);
            let read = o.shader().op(
                c,
                "quadReadLaneAt.i32",
                Attr::NoUnwind,
                t_i32,
                122,
                &[x, kn],
            );
            let is = o.shader().m.cmp(c, pred::EQ, q, kn);
            r = o.shader().m.select(c, is, read, r);
        }
        r
    }

    /// A buffer atomic `op` (an `atomicBinOp` operation, or `u32::MAX` for
    /// compare-exchange, whose `vals` are new then compare) through `h` at
    /// `coords`, in the current block: the value the memory held.
    pub(super) fn buffer_atomic<O: Ops>(o: &mut O, op: u32, h: V, coords: [V; 3], vals: &[V]) -> V {
        let t_i32 = o.shader().t.i32;
        let i32t = t_i32;
        if op == u32::MAX {
            let mut args = vec![h];
            args.extend(coords);
            args.extend([vals[1], vals[0]]);
            { let oc = o.cur(); o.shader().op(oc, "atomicCompareExchange.i32", Attr::NoUnwind, i32t, 79, &args) }
        } else {
            let mut args = vec![h, o.shader().m.i32(op)];
            args.extend(coords);
            args.push(vals[0]);
            { let oc = o.cur(); o.shader().op(oc, "atomicBinOp.i32", Attr::NoUnwind, i32t, 78, &args) }
        }
    }

    /// The dword at the computed byte `a` (taken down to a dword's start,
    /// as a constant buffer's rows are read) of the constants at byte `at`
    /// of raw buffer `h` ([`Self::table_constants`]).
    pub(super) fn constants_dword<O: Ops>(o: &mut O, h: V, at: V, a: V) -> V {
        let t_i32 = o.shader().t.i32;
        let t_res_ret = o.shader().t.res_ret;
        let c = o.cur();
        let whole = o.shader().m.i32(!3);
        let a = o.shader().m.bin(c, Bin::And, a, whole);
        let byte = o.shader().m.bin(c, Bin::Add, at, a);
        let iu = o.shader().m.undef(t_i32);
        let mask = o.shader().m.i8(1);
        let align = o.shader().m.i32(4);
        let r = o.shader().op(
            c,
            "rawBufferLoad.f32",
            Attr::ReadOnly,
            t_res_ret,
            139,
            &[h, byte, iu, mask, align],
        );
        let x = o.shader().m.extract(c, r, 0);
        o.sem().as_int(x)
    }

    /// The 16 bytes of row `row` of the constants at byte `at` of raw
    /// buffer `h` ([`Self::table_constants`]), as the load's result: four
    /// floats to read as integers.
    pub(super) fn constants_row<O: Ops>(o: &mut O, h: V, at: V, row: u32) -> V {
        let t_i32 = o.shader().t.i32;
        let t_res_ret = o.shader().t.res_ret;
        let c = o.cur();
        let k = o.shader().m.i32(row << 4);
        let byte = o.shader().m.bin(c, Bin::Add, at, k);
        let iu = o.shader().m.undef(t_i32);
        let mask = o.shader().m.i8(15);
        let align = o.shader().m.i32(4);
        o.shader().op(
            c,
            "rawBufferLoad.f32",
            Attr::ReadOnly,
            t_res_ret,
            139,
            &[h, byte, iu, mask, align],
        )
    }

    /// The dword at a computed byte address of a constant buffer.
    pub(super) fn cbuffer_dword<O: Ops>(o: &mut O, h: V, a: V) -> V {
        let t_cbuf_ret = o.shader().t.cbuf_ret;
        let c = o.cur();
        let four = o.shader().m.i32(4);
        let ri = o.shader().m.bin(c, Bin::LShr, a, four);
        let r = o.shader().op(
            c,
            "cbufferLoadLegacy.i32",
            Attr::ReadOnly,
            t_cbuf_ret,
            59,
            &[h, ri],
        );
        let two = o.shader().m.i32(2);
        let three = o.shader().m.i32(3);
        let comp = o.shader().m.bin(c, Bin::LShr, a, two);
        let comp = o.shader().m.bin(c, Bin::And, comp, three);
        let mut x = o.shader().m.extract(c, r, 0);
        for j in 1..4 {
            let e = o.shader().m.extract(c, r, j);
            let jc = o.shader().m.i32(j);
            let is = o.shader().m.cmp(c, pred::EQ, comp, jc);
            x = o.shader().m.select(c, is, e, x);
        }
        x
    }

    /// The heap index of the descriptor at byte `addr` of what a root
    /// parameter of type `root` points at, in the current block: `addr`
    /// over the descriptor size. A view table's descriptor is the slot in
    /// dword `addr / 32` of the stage's lists
    /// ([`super::shader::SLOT_TABLES`]), and an index the program computes
    /// into the view heap stops at the end of the title's slots
    /// ([`super::shader::view_title_limit`], a null slot).
    pub(super) fn heap_slot<O: Ops>(o: &mut O, root: RootType, addr: V, sampler: bool) -> V {
        let t_i32 = o.shader().t.i32;
        let t_res_ret = o.shader().t.res_ret;
        let c = o.cur();
        let shift = o.shader().m.i32(if sampler { 4 } else { 5 });
        let index = o.shader().m.bin(c, Bin::LShr, addr, shift);
        if sampler {
            return index;
        }
        let i32t = t_i32;
        match root {
            RootType::Table => {
                let two = o.shader().m.i32(2);
                let byte = o.shader().m.bin(c, Bin::Shl, index, two);
                let h = o.shader().root_srv_handle(super::shader::SLOT_TABLES);
                let iu = o.shader().m.undef(i32t);
                let mask = o.shader().m.i8(1);
                let align = o.shader().m.i32(4);
                let r = o.shader().op(
                    c,
                    "rawBufferLoad.f32",
                    Attr::ReadOnly,
                    t_res_ret,
                    139,
                    &[h, byte, iu, mask, align],
                );
                let f = o.shader().m.extract(c, r, 0);
                o.sem().as_int(f)
            }
            RootType::ResourceHeap => match super::shader::view_title_limit() {
                0 => index,
                limit => {
                    // (`dx.op.binary` UMin, as `Shader::heap_handle` clamps)
                    let end = o.shader().m.i32(limit);
                    o.shader().op(c, "binary.i32", Attr::ReadNone, i32t, 40, &[index, end])
                }
            },
            _ => index,
        }
    }

    /// A table list's word `entry` read either way, in the current block:
    /// whether its top bit says the bytes lie in the heap view
    /// ([`super::shader::CONSTANTS_IN_HEAP`],
    /// [`super::shader::BYTES_IN_HEAP`]); the heap slot of the raw view to
    /// read them through, the heap view's then and else the word; and the
    /// byte at which they begin in the heap view (the low 28 bits, in units
    /// of 16 bytes), which means nothing otherwise.
    pub(super) fn in_heap<O: Ops>(o: &mut O, entry: V) -> (V, V, V) {
        let c = o.cur();
        let zero = o.shader().m.i32(0);
        // Top bit set iff `entry < 0` as signed 32-bit integer (1 op vs LShr+Cmp).
        let in_heap = o.shader().m.cmp(c, pred::SLT, entry, zero);
        let heap_view = o.shader().m.i32(super::shader::heap_view_slot());
        let slot = o.shader().m.select(c, in_heap, heap_view, entry);
        // (The shift drops the flag: offsets are below 2^32 bytes.)
        let four = o.shader().m.i32(4);
        let offset = o.shader().m.bin(c, Bin::Shl, entry, four);
        (in_heap, slot, offset)
    }
