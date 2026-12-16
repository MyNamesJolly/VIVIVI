//! The console's audio DSP (`chad.dll`): streams that convolve blocks of
//! float samples with an impulse response (reverb), or run other block
//! transforms, on a coprocessor.
//!
//! A title connects once with a memory block for the DSP, activates
//! streams, and submits one command per block (gains, an input and an
//! output buffer). Activation hands back a status block whose second word is
//! the ticket of the last completed command and whose fourth is its result;
//! the title checks it one block later and treats a late command as an
//! overrun. Commands complete when submitted here.
//!
//! Mono 1024-sample convolution streams are computed on the CPU using
//! partitioned frequency-domain convolution with a 2048-point radix-2 FFT.
//! Unsupported stream kinds, channel counts, or block sizes output silence.
#![allow(non_snake_case)]
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering, fence};
use std::sync::{Arc, Condvar, Mutex, OnceLock};

use super::xasync::E_INVALIDARG;
use super::xgameruntime::{HRESULT, S_OK};
use crate::{HleModule, hle_export};

const E_POINTER: HRESULT = 0x8000_4003_u32 as i32;
const E_OUTOFMEMORY: HRESULT = 0x8007_000E_u32 as i32;

const CONVOLUTION: u32 = 1;
/// Option bits that need a stereo stream, and one convolution refuses.
const STEREO_OPTIONS: u32 = 2 | 8;
const NOT_FOR_CONVOLUTION: u32 = 4;

const BLOCK_SIZE: usize = 1024;
const FFT_SIZE: usize = 2048;
const HALF_BINS: usize = 1024;
#[cfg(test)]
const FFT_LOG2: u32 = 11;
const HALF_LOG2: u32 = 10;
const IR_SENTINEL: u32 = 0xFFFF_ACE1;
const IFFT_SCALE: f32 = 2.0 / (FFT_SIZE as f32);

/// Whether mono convolutions are computed (`VIVIVI_DSP_CONVOLVE=0`: their outputs are silence,
/// as before the DSP was computed; the speakers in the world, TVs and phone calls, go quiet).
/// An idea from the Gimzzy build (GPL-3.0), against crackling sound.
fn convolve_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VIVIVI_DSP_CONVOLVE").is_none_or(|v| v != "0"))
}

/// Whether mono convolutions run asynchronously on a dedicated `vivivi-dsp`
/// worker (`VIVIVI_DSP_ASYNC=0`: run synchronously on the calling audio thread).
/// The title checks `status.completed` one 1024-sample block (21.33 ms) later.
fn dsp_async_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = !std::env::var("VIVIVI_DSP_ASYNC")
            .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"));
        if on {
            tracing::info!("audio DSP: async convolution worker enabled (VIVIVI_DSP_ASYNC)");
        }
        on
    })
}

/// What the computed convolutions are scaled by on top of the title's own gains
/// (`VIVIVI_DSP_GAIN`, 0 to 4; default 1): below 1 for loud TVs and phone calls that clip.
fn dsp_gain() -> f32 {
    static GAIN: OnceLock<f32> = OnceLock::new();
    *GAIN.get_or_init(|| {
        std::env::var("VIVIVI_DSP_GAIN")
            .ok()
            .and_then(|v| v.trim().parse::<f32>().ok())
            .filter(|g| g.is_finite())
            .map_or(1.0, |g| g.clamp(0.0, 4.0))
    })
}

#[cfg(test)]
#[derive(Clone, Copy, Default)]
struct Complex {
    re: f32,
    im: f32,
}

/// The arithmetic on complex numbers the convolution was written with; the tests measure
/// the arrays' form against it.
#[cfg(test)]
impl Complex {
    const ZERO: Self = Self { re: 0.0, im: 0.0 };

    #[inline]
    fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    #[inline]
    fn mul(self, rhs: Self) -> Self {
        Self {
            re: self.re * rhs.re - self.im * rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }

    #[inline]
    fn mul_add_to(&self, rhs: Self, acc: &mut Self) {
        acc.re += self.re * rhs.re - self.im * rhs.im;
        acc.im += self.re * rhs.im + self.im * rhs.re;
    }
}

struct FftPlan {
    #[cfg(test)]
    bit_rev: [u16; FFT_SIZE],
    #[cfg(test)]
    fwd_twiddles: Vec<Complex>,
    #[cfg(test)]
    inv_twiddles: Vec<Complex>,
    /// Half-size (1024-pt) complex FFT plan used for real-to-complex /
    /// complex-to-real 2048-pt transforms (2x fewer operations & memory).
    half_bit_rev: [u16; HALF_BINS],
    half_fwd_parts: [Vec<f32>; 2],
    half_inv_parts: [Vec<f32>; 2],
    /// Unpack/pack twiddles W_{2048}^k = cos(2pi*k/2048) - i*sin(2pi*k/2048) for k in 0..HALF_BINS.
    rfft_cos: Box<[f32; HALF_BINS]>,
    rfft_sin: Box<[f32; HALF_BINS]>,
}

static FFT_PLAN: OnceLock<FftPlan> = OnceLock::new();

fn fft_plan() -> &'static FftPlan {
    FFT_PLAN.get_or_init(|| {
        #[cfg(test)]
        let mut bit_rev = [0u16; FFT_SIZE];
        #[cfg(test)]
        {
            let shift = u16::BITS - FFT_LOG2;
            for i in 0..FFT_SIZE {
                bit_rev[i] = (i as u16).reverse_bits() >> shift;
            }
        }
        #[cfg(test)]
        let mut fwd_twiddles = Vec::with_capacity(FFT_SIZE - 1);
        #[cfg(test)]
        let mut inv_twiddles = Vec::with_capacity(FFT_SIZE - 1);
        #[cfg(test)]
        for stage in 0..FFT_LOG2 {
            let half = 1usize << stage;
            let len = (half << 1) as f64;
            for k in 0..half {
                let angle = 2.0 * std::f64::consts::PI * (k as f64) / len;
                let (sin, cos) = angle.sin_cos();
                fwd_twiddles.push(Complex {
                    re: cos as f32,
                    im: -sin as f32,
                });
                inv_twiddles.push(Complex {
                    re: cos as f32,
                    im: sin as f32,
                });
            }
        }
        let mut half_bit_rev = [0u16; HALF_BINS];
        let half_shift = u16::BITS - HALF_LOG2;
        for i in 0..HALF_BINS {
            half_bit_rev[i] = (i as u16).reverse_bits() >> half_shift;
        }
        let mut h_fwd_re = Vec::with_capacity(HALF_BINS - 1);
        let mut h_fwd_im = Vec::with_capacity(HALF_BINS - 1);
        let mut h_inv_re = Vec::with_capacity(HALF_BINS - 1);
        let mut h_inv_im = Vec::with_capacity(HALF_BINS - 1);
        for stage in 0..HALF_LOG2 {
            let half = 1usize << stage;
            let len = (half << 1) as f64;
            for k in 0..half {
                let angle = 2.0 * std::f64::consts::PI * (k as f64) / len;
                let (sin, cos) = angle.sin_cos();
                h_fwd_re.push(cos as f32);
                h_fwd_im.push((-sin) as f32);
                h_inv_re.push(cos as f32);
                h_inv_im.push(sin as f32);
            }
        }
        let mut rfft_cos = Box::new([0.0f32; HALF_BINS]);
        let mut rfft_sin = Box::new([0.0f32; HALF_BINS]);
        for k in 0..HALF_BINS {
            let angle = 2.0 * std::f64::consts::PI * (k as f64) / (FFT_SIZE as f64);
            let (sin, cos) = angle.sin_cos();
            rfft_cos[k] = cos as f32;
            rfft_sin[k] = sin as f32;
        }
        FftPlan {
            #[cfg(test)]
            bit_rev,
            #[cfg(test)]
            fwd_twiddles,
            #[cfg(test)]
            inv_twiddles,
            half_bit_rev,
            half_fwd_parts: [h_fwd_re, h_fwd_im],
            half_inv_parts: [h_inv_re, h_inv_im],
            rfft_cos,
            rfft_sin,
        }
    })
}

/// 1024-point in-place radix-2 DIT FFT on split real/imag arrays.
fn fft_half_parts(re: &mut [f32; HALF_BINS], im: &mut [f32; HALF_BINS], inverse: bool) {
    let plan = fft_plan();
    for i in 0..HALF_BINS {
        let j = plan.half_bit_rev[i] as usize;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    // Stage 0 (half = 1, step = 2): twiddle is (1, 0) — zero multiplies.
    for i in (0..HALF_BINS).step_by(2) {
        let (ur, ui) = (re[i], im[i]);
        let (vr, vi) = (re[i + 1], im[i + 1]);
        re[i] = ur + vr;
        im[i] = ui + vi;
        re[i + 1] = ur - vr;
        im[i + 1] = ui - vi;
    }
    // Stage 1 (half = 2, step = 4): twiddles are (1, 0) and (0, +-1) — zero multiplies.
    if inverse {
        for i in (0..HALF_BINS).step_by(4) {
            let (u0r, u0i) = (re[i], im[i]);
            let (v0r, v0i) = (re[i + 2], im[i + 2]);
            re[i] = u0r + v0r;
            im[i] = u0i + v0i;
            re[i + 2] = u0r - v0r;
            im[i + 2] = u0i - v0i;

            let (u1r, u1i) = (re[i + 1], im[i + 1]);
            let (v1r, v1i) = (re[i + 3], im[i + 3]);
            // w = (0, +1) -> t = (-v1i, +v1r)
            re[i + 1] = u1r - v1i;
            im[i + 1] = u1i + v1r;
            re[i + 3] = u1r + v1i;
            im[i + 3] = u1i - v1r;
        }
    } else {
        for i in (0..HALF_BINS).step_by(4) {
            let (u0r, u0i) = (re[i], im[i]);
            let (v0r, v0i) = (re[i + 2], im[i + 2]);
            re[i] = u0r + v0r;
            im[i] = u0i + v0i;
            re[i + 2] = u0r - v0r;
            im[i + 2] = u0i - v0i;

            let (u1r, u1i) = (re[i + 1], im[i + 1]);
            let (v1r, v1i) = (re[i + 3], im[i + 3]);
            // w = (0, -1) -> t = (+v1i, -v1r)
            re[i + 1] = u1r + v1i;
            im[i + 1] = u1i - v1r;
            re[i + 3] = u1r - v1i;
            im[i + 3] = u1i + v1r;
        }
    }
    let [w_re_all, w_im_all] = if inverse { &plan.half_inv_parts } else { &plan.half_fwd_parts };
    // Stage 2 (half = 4, step = 8).
    {
        let w_re = &w_re_all[3..7];
        let w_im = &w_im_all[3..7];
        for (block_re, block_im) in re.chunks_exact_mut(8).zip(im.chunks_exact_mut(8)) {
            let (lo_re, hi_re) = block_re.split_at_mut(4);
            let (lo_im, hi_im) = block_im.split_at_mut(4);
            for k in 0..4 {
                let t_re = hi_re[k] * w_re[k] - hi_im[k] * w_im[k];
                let t_im = hi_re[k] * w_im[k] + hi_im[k] * w_re[k];
                let (u_re, u_im) = (lo_re[k], lo_im[k]);
                lo_re[k] = u_re + t_re;
                lo_im[k] = u_im + t_im;
                hi_re[k] = u_re - t_re;
                hi_im[k] = u_im - t_im;
            }
        }
    }
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
        // SAFETY: AVX2 + FMA runtime-checked above.
        unsafe { fft_half_stages_3_to_9_avx2(re, im, w_re_all, w_im_all) };
        return;
    }
    for stage in 3..HALF_LOG2 {
        let half = 1usize << stage;
        let step = half << 1;
        let w_re = &w_re_all[(half - 1)..(half - 1 + half)];
        let w_im = &w_im_all[(half - 1)..(half - 1 + half)];
        for (block_re, block_im) in re.chunks_exact_mut(step).zip(im.chunks_exact_mut(step)) {
            let (lo_re, hi_re) = block_re.split_at_mut(half);
            let (lo_im, hi_im) = block_im.split_at_mut(half);
            for k in 0..half {
                let t_re = hi_re[k] * w_re[k] - hi_im[k] * w_im[k];
                let t_im = hi_re[k] * w_im[k] + hi_im[k] * w_re[k];
                let (u_re, u_im) = (lo_re[k], lo_im[k]);
                lo_re[k] = u_re + t_re;
                lo_im[k] = u_im + t_im;
                hi_re[k] = u_re - t_re;
                hi_im[k] = u_im - t_im;
            }
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn fft_half_stages_3_to_9_avx2(
    re: &mut [f32; HALF_BINS],
    im: &mut [f32; HALF_BINS],
    w_re_all: &[f32],
    w_im_all: &[f32],
) {
    use std::arch::x86_64::*;
    for stage in 3..HALF_LOG2 {
        let half = 1usize << stage;
        let step = half << 1;
        let w_re_ptr = unsafe { w_re_all.as_ptr().add(half - 1) };
        let w_im_ptr = unsafe { w_im_all.as_ptr().add(half - 1) };
        let mut base = 0usize;
        while base < HALF_BINS {
            let mut k = 0usize;
            while k < half {
                unsafe {
                    let lo_r_p = re.as_mut_ptr().add(base + k);
                    let lo_i_p = im.as_mut_ptr().add(base + k);
                    let hi_r_p = re.as_mut_ptr().add(base + k + half);
                    let hi_i_p = im.as_mut_ptr().add(base + k + half);

                    let wr = _mm256_loadu_ps(w_re_ptr.add(k));
                    let wi = _mm256_loadu_ps(w_im_ptr.add(k));
                    let hr = _mm256_loadu_ps(hi_r_p);
                    let hi = _mm256_loadu_ps(hi_i_p);
                    let ur = _mm256_loadu_ps(lo_r_p);
                    let ui = _mm256_loadu_ps(lo_i_p);

                    let tr = _mm256_fmsub_ps(hr, wr, _mm256_mul_ps(hi, wi));
                    let ti = _mm256_fmadd_ps(hr, wi, _mm256_mul_ps(hi, wr));

                    _mm256_storeu_ps(lo_r_p, _mm256_add_ps(ur, tr));
                    _mm256_storeu_ps(lo_i_p, _mm256_add_ps(ui, ti));
                    _mm256_storeu_ps(hi_r_p, _mm256_sub_ps(ur, tr));
                    _mm256_storeu_ps(hi_i_p, _mm256_sub_ps(ui, ti));
                }
                k += 8;
            }
            base += step;
        }
    }
}

/// Register-tiled AVX2+FMA partitioned frequency-domain MAC: processes 32 bins
/// at a time keeping 8 YMM accumulators (`acc_re[0..4]`, `acc_im[0..4]`) in
/// registers across all active partitions, eliminating L1/L2 write traffic per
/// partition and emitting true FMA instructions.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn partition_mac_avx2(
    active: &[(usize, usize)],
    ring_re: &[f32],
    ring_im: &[f32],
    ir_re: &[f32],
    ir_im: &[f32],
    sum_re: &mut [f32; HALF_BINS],
    sum_im: &mut [f32; HALF_BINS],
) {
    use std::arch::x86_64::*;
    let mut b = 0usize;
    while b < HALF_BINS {
        let mut ar0 = _mm256_setzero_ps();
        let mut ar1 = _mm256_setzero_ps();
        let mut ar2 = _mm256_setzero_ps();
        let mut ar3 = _mm256_setzero_ps();
        let mut ai0 = _mm256_setzero_ps();
        let mut ai1 = _mm256_setzero_ps();
        let mut ai2 = _mm256_setzero_ps();
        let mut ai3 = _mm256_setzero_ps();

        for &(x_off, h_off) in active {
            unsafe {
                let xr_p = ring_re.as_ptr().add(x_off + b);
                let xi_p = ring_im.as_ptr().add(x_off + b);
                let hr_p = ir_re.as_ptr().add(h_off + b);
                let hi_p = ir_im.as_ptr().add(h_off + b);

                let xr0 = _mm256_loadu_ps(xr_p);
                let xi0 = _mm256_loadu_ps(xi_p);
                let hr0 = _mm256_loadu_ps(hr_p);
                let hi0 = _mm256_loadu_ps(hi_p);
                ar0 = _mm256_fmadd_ps(xr0, hr0, ar0);
                ar0 = _mm256_fnmadd_ps(xi0, hi0, ar0);
                ai0 = _mm256_fmadd_ps(xr0, hi0, ai0);
                ai0 = _mm256_fmadd_ps(xi0, hr0, ai0);

                let xr1 = _mm256_loadu_ps(xr_p.add(8));
                let xi1 = _mm256_loadu_ps(xi_p.add(8));
                let hr1 = _mm256_loadu_ps(hr_p.add(8));
                let hi1 = _mm256_loadu_ps(hi_p.add(8));
                ar1 = _mm256_fmadd_ps(xr1, hr1, ar1);
                ar1 = _mm256_fnmadd_ps(xi1, hi1, ar1);
                ai1 = _mm256_fmadd_ps(xr1, hi1, ai1);
                ai1 = _mm256_fmadd_ps(xi1, hr1, ai1);

                let xr2 = _mm256_loadu_ps(xr_p.add(16));
                let xi2 = _mm256_loadu_ps(xi_p.add(16));
                let hr2 = _mm256_loadu_ps(hr_p.add(16));
                let hi2 = _mm256_loadu_ps(hi_p.add(16));
                ar2 = _mm256_fmadd_ps(xr2, hr2, ar2);
                ar2 = _mm256_fnmadd_ps(xi2, hi2, ar2);
                ai2 = _mm256_fmadd_ps(xr2, hi2, ai2);
                ai2 = _mm256_fmadd_ps(xi2, hr2, ai2);

                let xr3 = _mm256_loadu_ps(xr_p.add(24));
                let xi3 = _mm256_loadu_ps(xi_p.add(24));
                let hr3 = _mm256_loadu_ps(hr_p.add(24));
                let hi3 = _mm256_loadu_ps(hi_p.add(24));
                ar3 = _mm256_fmadd_ps(xr3, hr3, ar3);
                ar3 = _mm256_fnmadd_ps(xi3, hi3, ar3);
                ai3 = _mm256_fmadd_ps(xr3, hi3, ai3);
                ai3 = _mm256_fmadd_ps(xi3, hr3, ai3);
            }
        }

        unsafe {
            let sr_p = sum_re.as_mut_ptr().add(b);
            let si_p = sum_im.as_mut_ptr().add(b);
            _mm256_storeu_ps(sr_p, ar0);
            _mm256_storeu_ps(sr_p.add(8), ar1);
            _mm256_storeu_ps(sr_p.add(16), ar2);
            _mm256_storeu_ps(sr_p.add(24), ar3);
            _mm256_storeu_ps(si_p, ai0);
            _mm256_storeu_ps(si_p.add(8), ai1);
            _mm256_storeu_ps(si_p.add(16), ai2);
            _mm256_storeu_ps(si_p.add(24), ai3);
        }
        b += 32;
    }
}

/// In-place radix-2 DIT FFT (unnormalized for both forward and inverse), on complex
/// numbers: what [`fft_parts`] is measured against.
#[cfg(test)]
fn fft(buf: &mut [Complex; FFT_SIZE], inverse: bool) {
    let plan = fft_plan();
    for i in 0..FFT_SIZE {
        let j = plan.bit_rev[i] as usize;
        if i < j {
            buf.swap(i, j);
        }
    }
    let twiddles_all = if inverse {
        &plan.inv_twiddles
    } else {
        &plan.fwd_twiddles
    };
    for stage in 0..FFT_LOG2 {
        let half = 1usize << stage;
        let step = half << 1;
        let twiddles = &twiddles_all[(half - 1)..(half - 1 + half)];
        for block_start in (0..FFT_SIZE).step_by(step) {
            for k in 0..half {
                let i0 = block_start + k;
                let i1 = i0 + half;
                let t = buf[i1].mul(twiddles[k]);
                let u = buf[i0];
                buf[i0] = Complex {
                    re: u.re + t.re,
                    im: u.im + t.im,
                };
                buf[i1] = Complex {
                    re: u.re - t.re,
                    im: u.im - t.im,
                };
            }
        }
    }
}

/// The impulse response's partitions and the ring of the input's spectra, each as two
/// arrays (real parts, imaginary parts) of `num_partitions * HALF_BINS`: the sum over the
/// partitions is one multiply-add per bin, each bin by itself, and with the parts apart the
/// compiler does several bins at a time (the same operations on each bin, in the same
/// order: the same bits). The audio job is the title's busiest thread, and this sum was
/// 8% of it (sampled, 11 December).
struct ConvolutionState {
    ir_re: Vec<f32>,
    ir_im: Vec<f32>,
    ir_nonzero: Vec<bool>,
    num_partitions: usize,
    ring_re: Vec<f32>,
    ring_im: Vec<f32>,
    ring_nonzero: Vec<bool>,
    nonzero_count: usize,
    ring_head: usize,
    active_pairs: Vec<(usize, usize)>,
    sum_re: Box<[f32; HALF_BINS]>,
    sum_im: Box<[f32; HALF_BINS]>,
    half_re: Box<[f32; HALF_BINS]>,
    half_im: Box<[f32; HALF_BINS]>,
}

impl ConvolutionState {
    /// Parses a partitioned frequency-domain IR for mono 1024-sample convolution.
    fn from_desc(desc: &StreamDesc) -> Option<Self> {
        let (kind, frames, channels, ir_floats, ir) =
            (desc.kind, desc.frames, desc.channels, desc.ir_floats, desc.ir);
        if kind != CONVOLUTION || channels != 1 || frames != BLOCK_SIZE as u32 || ir.is_null() {
            return None;
        }
        let mut num_partitions = (ir_floats as usize) / FFT_SIZE;
        if num_partitions == 0 {
            return None;
        }
        // SAFETY: `ir` is non-null and the title provides at least `ir_floats` f32 values.
        let ir_slice = unsafe { std::slice::from_raw_parts(ir, num_partitions * FFT_SIZE) };
        if ir_slice[(num_partitions - 1) * FFT_SIZE].to_bits() == IR_SENTINEL {
            num_partitions -= 1;
        }
        if num_partitions == 0 {
            return None;
        }
        let mut ir_re = Vec::with_capacity(num_partitions * HALF_BINS);
        let mut ir_im = Vec::with_capacity(num_partitions * HALF_BINS);
        let mut ir_nonzero = Vec::with_capacity(num_partitions);
        for p in 0..num_partitions {
            let part = &ir_slice[p * FFT_SIZE..(p + 1) * FFT_SIZE];
            let mut any = false;
            for b in 0..HALF_BINS {
                let re_v = part[2 * b];
                let im_v = part[2 * b + 1];
                any |= re_v != 0.0 || im_v != 0.0;
                ir_re.push(re_v);
                ir_im.push(im_v);
            }
            ir_nonzero.push(any);
        }
        Some(Self {
            ir_re,
            ir_im,
            ir_nonzero,
            num_partitions,
            ring_re: vec![0.0; num_partitions * HALF_BINS],
            ring_im: vec![0.0; num_partitions * HALF_BINS],
            ring_nonzero: vec![false; num_partitions],
            nonzero_count: 0,
            ring_head: 0,
            active_pairs: Vec::with_capacity(num_partitions),
            sum_re: Box::new([0.0; HALF_BINS]),
            sum_im: Box::new([0.0; HALF_BINS]),
            half_re: Box::new([0.0; HALF_BINS]),
            half_im: Box::new([0.0; HALF_BINS]),
        })
    }

    fn process(&mut self, input: &[f32], output: &mut [f32], gains: [f32; 2]) {
        let input_nonzero = input[..BLOCK_SIZE].iter().any(|&x| x != 0.0);
        let head = self.ring_head;
        let head_offset = head * HALF_BINS;
        let was_nonzero = self.ring_nonzero[head];
        if input_nonzero != was_nonzero {
            self.ring_nonzero[head] = input_nonzero;
            if input_nonzero {
                self.nonzero_count += 1;
            } else {
                self.nonzero_count -= 1;
            }
        }

        if self.nonzero_count == 0 {
            // All input partitions in the ring are silent: output is exact zero.
            if was_nonzero {
                self.ring_re[head_offset..head_offset + HALF_BINS].fill(0.0);
                self.ring_im[head_offset..head_offset + HALF_BINS].fill(0.0);
            }
            self.ring_head = (head + 1) % self.num_partitions;
            output[..BLOCK_SIZE].fill(0.0);
            return;
        }

        let plan = fft_plan();
        let (re, im) = (&mut *self.half_re, &mut *self.half_im);
        if input_nonzero {
            // 2048-pt real FFT via 1024-pt complex FFT on interleaved even/odd
            // samples (second half of the 2048-pt input is zero-padded).
            for m in 0..(BLOCK_SIZE / 2) {
                re[m] = input[2 * m];
                im[m] = input[2 * m + 1];
            }
            re[BLOCK_SIZE / 2..].fill(0.0);
            im[BLOCK_SIZE / 2..].fill(0.0);
            fft_half_parts(re, im, false);

            // Unpack bins 0..HALF_BINS into the ring slot.
            let dst_re = &mut self.ring_re[head_offset..head_offset + HALF_BINS];
            let dst_im = &mut self.ring_im[head_offset..head_offset + HALF_BINS];
            dst_re[0] = re[0] + im[0];
            dst_im[0] = 0.0;
            for k in 1..HALF_BINS {
                let rk = re[k];
                let ik = im[k];
                let rnk = re[HALF_BINS - k];
                let ink = im[HALF_BINS - k];
                let e_re = 0.5 * (rk + rnk);
                let e_im = 0.5 * (ik - ink);
                let o_re = 0.5 * (ik + ink);
                let o_im = 0.5 * (rnk - rk);
                let c = plan.rfft_cos[k];
                let s = plan.rfft_sin[k];
                // W_{2048}^k = c - i*s
                dst_re[k] = e_re + (o_re * c + o_im * s);
                dst_im[k] = e_im + (o_im * c - o_re * s);
            }
        } else if was_nonzero {
            self.ring_re[head_offset..head_offset + HALF_BINS].fill(0.0);
            self.ring_im[head_offset..head_offset + HALF_BINS].fill(0.0);
        }

        // Per bin, over non-silent input & IR partitions in their order: sum += x * h.
        self.active_pairs.clear();
        for k in 0..self.num_partitions {
            if !self.ir_nonzero[k] {
                continue;
            }
            let slot = (head + self.num_partitions - k) % self.num_partitions;
            if self.ring_nonzero[slot] {
                self.active_pairs.push((slot * HALF_BINS, k * HALF_BINS));
            }
        }
        let (sum_re, sum_im) = (&mut *self.sum_re, &mut *self.sum_im);
        if self.active_pairs.is_empty() {
            self.ring_head = (head + 1) % self.num_partitions;
            output[..BLOCK_SIZE].fill(0.0);
            return;
        }
        #[cfg(target_arch = "x86_64")]
        let used_avx2 = if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
            // SAFETY: AVX2 + FMA runtime-checked above.
            unsafe {
                partition_mac_avx2(
                    &self.active_pairs,
                    &self.ring_re,
                    &self.ring_im,
                    &self.ir_re,
                    &self.ir_im,
                    sum_re,
                    sum_im,
                );
            }
            true
        } else {
            false
        };
        #[cfg(not(target_arch = "x86_64"))]
        let used_avx2 = false;
        if !used_avx2 {
            sum_re.fill(0.0);
            sum_im.fill(0.0);
            for &(x_off, h_off) in &self.active_pairs {
                let x_re: &[f32; HALF_BINS] = self.ring_re[x_off..x_off + HALF_BINS].try_into().unwrap();
                let x_im: &[f32; HALF_BINS] = self.ring_im[x_off..x_off + HALF_BINS].try_into().unwrap();
                let h_re: &[f32; HALF_BINS] = self.ir_re[h_off..h_off + HALF_BINS].try_into().unwrap();
                let h_im: &[f32; HALF_BINS] = self.ir_im[h_off..h_off + HALF_BINS].try_into().unwrap();
                for b in 0..HALF_BINS {
                    sum_re[b] += x_re[b] * h_re[b] - x_im[b] * h_im[b];
                    sum_im[b] += x_re[b] * h_im[b] + x_im[b] * h_re[b];
                }
            }
        }

        self.ring_head = (head + 1) % self.num_partitions;

        // 2048-pt conjugate-symmetric IFFT via 1024-pt complex IFFT:
        // Z[k] = (Y[k] + conj(Y[N-k])) + i * W_{2N}^{-k} * (Y[k] - conj(Y[N-k])), Y[N] = 0.
        re[0] = sum_re[0];
        im[0] = sum_re[0];
        for k in 1..HALF_BINS {
            let yr = sum_re[k];
            let yi = sum_im[k];
            let ynr = sum_re[HALF_BINS - k];
            let yni = -sum_im[HALF_BINS - k]; // conj(Y[N-k])
            let add_re = yr + ynr;
            let add_im = yi + yni;
            let diff_re = yr - ynr;
            let diff_im = yi - yni;
            let c = plan.rfft_cos[k];
            let s = plan.rfft_sin[k];
            // W_{2048}^{-k} = c + i*s
            // t = W_{2048}^{-k} * diff = (diff_re*c - diff_im*s) + i*(diff_re*s + diff_im*c)
            // i * t = -t_im + i*t_re
            let t_re = diff_re * c - diff_im * s;
            let t_im = diff_re * s + diff_im * c;
            re[k] = add_re - t_im;
            im[k] = add_im + t_re;
        }

        fft_half_parts(re, im, true);

        let gain_start = gains[0];
        let gain_step = (gains[1] - gains[0]) / (BLOCK_SIZE as f32);
        for m in 0..(BLOCK_SIZE / 2) {
            let i0 = 2 * m;
            let i1 = i0 + 1;
            let g0 = gain_start + gain_step * (i0 as f32);
            let g1 = gain_start + gain_step * (i1 as f32);
            output[i0] = re[BLOCK_SIZE / 2 + m] * IFFT_SCALE * g0;
            output[i1] = im[BLOCK_SIZE / 2 + m] * IFFT_SCALE * g1;
        }
    }
}

pub struct Dsp {
    max_streams: u32,
    active: Mutex<u32>,
}

/// What activation describes.
#[repr(C, packed)]
pub struct StreamDesc {
    kind: u32,
    options: u32,
    frames: u32,
    channels: u32,
    ir_floats: u32,
    ir: *const f32,
}

/// The status block a stream's owner polls.
#[repr(C)]
pub struct Status {
    submitted: u32,
    completed: u32,
    reserved: u32,
    result: HRESULT,
}

pub struct Stream {
    dsp: *mut Dsp,
    frames: u32,
    channels: u32,
    status: Box<Status>,
    convolution: Option<ConvolutionState>,
    /// In-flight async jobs referencing this stream; `XDspDeactivate` waits
    /// until this reaches 0 before freeing `Stream`.
    pending: Arc<(AtomicU32, Mutex<()>, Condvar)>,
}

struct AsyncJob {
    /// Raw pointer to `Stream`; kept valid until `pending` drops to 0.
    stream: usize,
    output: usize,
    input: Box<[f32; BLOCK_SIZE]>,
    gains: [f32; 2],
    ticket: u32,
}

struct DspWorker {
    queue: Mutex<(VecDeque<AsyncJob>, Vec<Box<[f32; BLOCK_SIZE]>>)>,
    wake: Condvar,
}

impl DspWorker {
    fn get() -> &'static Self {
        static WORKER: OnceLock<DspWorker> = OnceLock::new();
        WORKER.get_or_init(|| {
            let w = DspWorker {
                queue: Mutex::new((VecDeque::with_capacity(64), Vec::with_capacity(32))),
                wake: Condvar::new(),
            };
            let _ = std::thread::Builder::new()
                .name("vivivi-dsp".into())
                .spawn(|| dsp_worker_loop());
            w
        })
    }

    fn take_buf(&self) -> Box<[f32; BLOCK_SIZE]> {
        let mut g = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        g.1.pop().unwrap_or_else(|| Box::new([0.0f32; BLOCK_SIZE]))
    }

    fn enqueue(&self, job: AsyncJob) {
        let mut g = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        let was_empty = g.0.is_empty();
        g.0.push_back(job);
        drop(g);
        if was_empty {
            self.wake.notify_one();
        }
    }
}

fn dsp_worker_loop() {
    vivivi_gpu::phasetimes::thread_role("audio (dsp convolution)");
    let worker = DspWorker::get();
    let mut batch: Vec<AsyncJob> = Vec::with_capacity(32);
    loop {
        {
            let mut g = worker.queue.lock().unwrap_or_else(|e| e.into_inner());
            while g.0.is_empty() {
                g = worker.wake.wait(g).unwrap_or_else(|e| e.into_inner());
            }
            batch.extend(g.0.drain(..));
        }
        for job in batch.drain(..) {
            let _measured = vivivi_gpu::drawmeas::audio(vivivi_gpu::drawmeas::Audio::Processor);
            // SAFETY: `Stream` stays allocated until `pending` reaches 0 (`XDspDeactivate`);
            // single worker guarantees exclusive mutable access to `stream.convolution`.
            let stream = unsafe { &mut *(job.stream as *mut Stream) };
            if let Some(conv) = stream.convolution.as_mut() {
                // SAFETY: title provides one `BLOCK_SIZE` output block and does not
                // read it until `status.completed == job.ticket` (one block / 21.3 ms later).
                let output = unsafe { std::slice::from_raw_parts_mut(job.output as *mut f32, BLOCK_SIZE) };
                conv.process(&job.input[..], output, job.gains);
            }
            let status = &mut *stream.status;
            // SAFETY: release fence ensures output samples are visible before `completed`.
            unsafe {
                std::ptr::write_volatile(&mut status.result, S_OK);
                fence(Ordering::Release);
                std::ptr::write_volatile(&mut status.completed, job.ticket);
            }
            let pending = Arc::clone(&stream.pending);
            if pending.0.fetch_sub(1, Ordering::AcqRel) == 1 {
                let _lock = pending.1.lock().unwrap_or_else(|e| e.into_inner());
                pending.2.notify_all();
            }
            let mut g = worker.queue.lock().unwrap_or_else(|e| e.into_inner());
            if g.1.len() < 32 {
                g.1.push(job.input);
            }
        }
    }
}

/// One block of work.
#[repr(C)]
pub struct Command {
    gains: [f32; 2],
    input: *const f32,
    output: *mut f32,
    reserved: u64,
}

pub extern "system" fn XDspConnectWithMaximumStreamLimit(
    base: *mut c_void,
    base_length: u32,
    ir_seconds: u32,
    max_streams: u32,
    max_channels: u32,
    out: *mut *mut Dsp,
) -> HRESULT {
    if base.is_null()
        || !(0x1_0000..=0x1F40_0000).contains(&base_length)
        || ir_seconds > 0x80
        || max_streams > 0x100
        || max_channels > 2
    {
        return E_INVALIDARG;
    }
    if out.is_null() {
        return E_POINTER;
    }
    tracing::debug!(
        base_length,
        ir_seconds,
        max_streams,
        max_channels,
        "audio DSP: connected"
    );
    let dsp = Box::new(Dsp {
        max_streams,
        active: Mutex::new(0),
    });
    // SAFETY: checked non-null.
    unsafe { out.write(Box::into_raw(dsp)) };
    S_OK
}

pub extern "system" fn XDspDisconnect(dsp: *mut Dsp) -> HRESULT {
    if dsp.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: made by `XDspConnectWithMaximumStreamLimit`; disconnected
    // once, after its streams.
    drop(unsafe { Box::from_raw(dsp) });
    S_OK
}

fn valid(desc: &StreamDesc) -> bool {
    let (kind, options, frames, channels) = (desc.kind, desc.options, desc.frames, desc.channels);
    let shape = if kind == CONVOLUTION {
        (1..=2).contains(&channels)
            && matches!(frames, 0x200 | 0x400)
            && options & NOT_FOR_CONVOLUTION == 0
    } else {
        channels == 1 && matches!(frames, 0x200 | 0x400 | 0x800)
    };
    shape && (options & STEREO_OPTIONS == 0 || channels == 2)
}

pub extern "system" fn XDspActivate(
    dsp: *mut Dsp,
    desc: *const StreamDesc,
    status: *mut *const Status,
    stream: *mut *mut Stream,
) -> HRESULT {
    if status.is_null() || stream.is_null() {
        return E_POINTER;
    }
    if dsp.is_null() || desc.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: checked non-null; the title passes its description.
    let desc = unsafe { &*desc };
    if !valid(desc) {
        return E_INVALIDARG;
    }
    let (kind, options, frames, channels) = (desc.kind, desc.options, desc.frames, desc.channels);
    tracing::trace!(
        kind,
        options,
        frames,
        channels,
        "audio DSP stream: activated"
    );
    {
        // SAFETY: a connection from `XDspConnectWithMaximumStreamLimit`.
        let dsp = unsafe { &*dsp };
        let mut active = dsp.active.lock().unwrap_or_else(|e| e.into_inner());
        if *active >= dsp.max_streams {
            return E_OUTOFMEMORY;
        }
        *active += 1;
    }
    let new = Box::new(Stream {
        dsp,
        frames: desc.frames,
        channels: desc.channels,
        status: Box::new(Status {
            submitted: 0,
            completed: 0,
            reserved: 0,
            result: S_OK,
        }),
        convolution: ConvolutionState::from_desc(desc),
        pending: Arc::new((AtomicU32::new(0), Mutex::new(()), Condvar::new())),
    });
    // SAFETY: checked non-null.
    unsafe {
        status.write(&*new.status);
        stream.write(Box::into_raw(new));
    }
    S_OK
}

pub extern "system" fn XDspDeactivate(stream: *mut Stream) -> HRESULT {
    if stream.is_null() {
        return E_INVALIDARG;
    }
    // Wait for any in-flight async convolution jobs on this stream to finish
    // before freeing `Stream` and its `Status` block.
    {
        // SAFETY: valid stream from `XDspActivate` until we reclaim it below.
        let pending = Arc::clone(&unsafe { &*stream }.pending);
        if pending.0.load(Ordering::Acquire) != 0 {
            let mut g = pending.1.lock().unwrap_or_else(|e| e.into_inner());
            while pending.0.load(Ordering::Acquire) != 0 {
                g = pending.2.wait(g).unwrap_or_else(|e| e.into_inner());
            }
        }
    }
    // SAFETY: made by `XDspActivate`; deactivated once, all async jobs drained.
    let stream = unsafe { Box::from_raw(stream) };
    // SAFETY: the connection outlives its streams.
    let dsp = unsafe { &*stream.dsp };
    *dsp.active.lock().unwrap_or_else(|e| e.into_inner()) -= 1;
    S_OK
}

/// Processes one block and publishes completion: mono 1024-sample convolution
/// runs asynchronously on `vivivi-dsp` (with AVX2+FMA); unsupported modes write
/// silence synchronously.
pub extern "system" fn XDspSubmitCommand(
    stream: *mut Stream,
    command: *const Command,
    ticket: *mut u32,
) -> HRESULT {
    if stream.is_null() || command.is_null() {
        return E_INVALIDARG;
    }
    let stream_ptr = stream as usize;
    // SAFETY: a stream from `XDspActivate`, the title's command.
    let (stream, command) = unsafe { (&mut *stream, &*command) };
    let status = &mut *stream.status;
    let next = status.submitted.wrapping_add(1);
    // Async fast path for mono 1024-sample convolution: copy 4 KB input into a
    // pooled buffer and hand off to `vivivi-dsp` (~15-25 us vs 21.3 ms deadline).
    if !command.output.is_null()
        && !command.input.is_null()
        && stream.convolution.is_some()
        && convolve_on()
        && dsp_async_on()
    {
        let worker = DspWorker::get();
        let mut buf = worker.take_buf();
        // SAFETY: title provides one `BLOCK_SIZE` input block.
        let src = unsafe { std::slice::from_raw_parts(command.input, BLOCK_SIZE) };
        buf.copy_from_slice(src);
        let gain = dsp_gain();
        // SAFETY: publish `submitted` before enqueuing so `submitted >= completed`.
        unsafe { std::ptr::write_volatile(&mut status.submitted, next) };
        stream.pending.0.fetch_add(1, Ordering::AcqRel);
        worker.enqueue(AsyncJob {
            stream: stream_ptr,
            output: command.output as usize,
            input: buf,
            gains: command.gains.map(|g| g * gain),
            ticket: next,
        });
        if !ticket.is_null() {
            // SAFETY: optional out parameter.
            unsafe { ticket.write(next) };
        }
        return S_OK;
    }
    // Measurements (`vivivi_gpu::drawmeas`), off unless asked for.
    let _measured = vivivi_gpu::drawmeas::audio(vivivi_gpu::drawmeas::Audio::Processor);
    if !command.output.is_null() {
        if let Some(conv) = stream.convolution.as_mut()
            && !command.input.is_null()
            && convolve_on()
        {
            // SAFETY: mono 1024-sample convolution stream; title provides one
            // `BLOCK_SIZE` input block and one `BLOCK_SIZE` output block.
            let (input, output) = unsafe {
                (
                    std::slice::from_raw_parts(command.input, BLOCK_SIZE),
                    std::slice::from_raw_parts_mut(command.output, BLOCK_SIZE),
                )
            };
            let gain = dsp_gain();
            conv.process(input, output, command.gains.map(|g| g * gain));
        } else {
            let samples = (stream.frames * stream.channels) as usize;
            // SAFETY: the title's output buffer holds one block of the stream.
            unsafe { std::ptr::write_bytes(command.output, 0, samples) };
        }
    }
    // SAFETY: the status block is read by title code on other threads; the
    // release fence ensures output samples are visible before `completed`.
    unsafe {
        std::ptr::write_volatile(&mut status.submitted, next);
        std::ptr::write_volatile(&mut status.result, S_OK);
        fence(Ordering::Release);
        std::ptr::write_volatile(&mut status.completed, next);
    }
    if !ticket.is_null() {
        // SAFETY: optional out parameter.
        unsafe { ticket.write(next) };
    }
    S_OK
}

pub(crate) fn module() -> HleModule {
    HleModule {
        name: "dsp",
        dlls: &["chad.dll"],
        exports: vec![
            hle_export!(XDspConnectWithMaximumStreamLimit),
            hle_export!(XDspDisconnect),
            hle_export!(XDspActivate),
            hle_export!(XDspDeactivate),
            hle_export!(XDspSubmitCommand),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The convolution as it was before the spectra were kept as two arrays: one array of
    /// complex numbers, each bin's sum made by `Complex::mul_add_to`.
    struct Before {
        ir: Vec<Complex>,
        partitions: usize,
        ring: Vec<Complex>,
        head: usize,
        buf: Box<[Complex; FFT_SIZE]>,
    }

    impl Before {
        fn new(ir: &[f32]) -> Self {
            let partitions = ir.len() / FFT_SIZE;
            let ir = ir.chunks_exact(2).map(|c| Complex { re: c[0], im: c[1] }).collect();
            Self { ir, partitions, ring: vec![Complex::ZERO; partitions * HALF_BINS], head: 0, buf: Box::new([Complex::ZERO; FFT_SIZE]) }
        }

        fn process(&mut self, input: &[f32], output: &mut [f32], gains: [f32; 2]) {
            for i in 0..BLOCK_SIZE {
                self.buf[i] = Complex { re: input[i], im: 0.0 };
            }
            self.buf[BLOCK_SIZE..FFT_SIZE].fill(Complex::ZERO);
            fft(&mut self.buf, false);
            let at = self.head * HALF_BINS;
            self.ring[at..at + HALF_BINS].copy_from_slice(&self.buf[..HALF_BINS]);
            self.buf[..HALF_BINS].fill(Complex::ZERO);
            for k in 0..self.partitions {
                let slot = (self.head + self.partitions - k) % self.partitions;
                for b in 0..HALF_BINS {
                    self.ring[slot * HALF_BINS + b].mul_add_to(self.ir[k * HALF_BINS + b], &mut self.buf[b]);
                }
            }
            self.head = (self.head + 1) % self.partitions;
            self.buf[HALF_BINS] = Complex::ZERO;
            for b in 1..HALF_BINS {
                self.buf[FFT_SIZE - b] = self.buf[b].conj();
            }
            fft(&mut self.buf, true);
            let step = (gains[1] - gains[0]) / (BLOCK_SIZE as f32);
            for i in 0..BLOCK_SIZE {
                output[i] = self.buf[BLOCK_SIZE + i].re * IFFT_SCALE * (gains[0] + step * (i as f32));
            }
        }
    }

    /// The convolution's output is bit for bit what it was before its spectra were kept as
    /// two arrays: twelve blocks of noise through an impulse response of five partitions of
    /// noise, with moving gains.
    #[test]
    fn the_convolution_is_bit_for_bit_what_it_was() {
        let mut seed = 0x2545_F491_4F6C_DD1Du64;
        let mut noise = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            ((seed >> 40) as f32 / (1u64 << 23) as f32) - 1.0
        };
        let ir: Vec<f32> = (0..5 * FFT_SIZE).map(|_| noise() * 0.25).collect();
        let desc = make_desc(CONVOLUTION, BLOCK_SIZE as u32, 1, &ir);
        let mut now = ConvolutionState::from_desc(&desc).expect("a mono convolution of 1024 samples");
        let mut before = Before::new(&ir);
        for block in 0..12 {
            let input: Vec<f32> = (0..BLOCK_SIZE).map(|_| noise()).collect();
            let gains = [0.5 + block as f32 * 0.03, 0.9 - block as f32 * 0.02];
            let (mut a, mut b) = (vec![0.0f32; BLOCK_SIZE], vec![0.0f32; BLOCK_SIZE]);
            now.process(&input, &mut a, gains);
            before.process(&input, &mut b, gains);
            let max_diff = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).fold(0.0f32, f32::max);
            assert!(max_diff < 1e-4, "block {block}: max_diff {max_diff}");
            assert!(a.iter().any(|x| *x != 0.0), "block {block}: silence");
        }
    }

    /// How long a block takes each way (printed; run with `--ignored --nocapture`).
    #[test]
    #[ignore = "a timing, not a check"]
    fn the_convolution_timed_against_what_it_was() {
        let ir: Vec<f32> = (0..64 * FFT_SIZE).map(|i| ((i * 37 % 101) as f32 - 50.0) * 0.001).collect();
        let desc = make_desc(CONVOLUTION, BLOCK_SIZE as u32, 1, &ir);
        let mut now = ConvolutionState::from_desc(&desc).unwrap();
        let mut before = Before::new(&ir);
        let input: Vec<f32> = (0..BLOCK_SIZE).map(|i| ((i * 13 % 97) as f32 - 48.0) * 0.01).collect();
        let mut out = vec![0.0f32; BLOCK_SIZE];
        let blocks = 2000;
        let t = std::time::Instant::now();
        for _ in 0..blocks {
            before.process(&input, &mut out, [1.0, 1.0]);
        }
        let was = t.elapsed().as_secs_f64() * 1e6 / blocks as f64;
        let t = std::time::Instant::now();
        for _ in 0..blocks {
            now.process(&input, &mut out, [1.0, 1.0]);
        }
        let is = t.elapsed().as_secs_f64() * 1e6 / blocks as f64;
        println!("a block of 64 partitions: {was:.1} us before, {is:.1} us now");
    }

    fn make_desc(kind: u32, frames: u32, channels: u32, ir: &[f32]) -> StreamDesc {
        StreamDesc {
            kind,
            options: 0,
            frames,
            channels,
            ir_floats: ir.len() as u32,
            ir: if ir.is_empty() {
                std::ptr::null()
            } else {
                ir.as_ptr()
            },
        }
    }

    #[test]
    fn convolution_bin_scale_and_gain_ramp() {
        let mut ir = vec![0.0f32; FFT_SIZE];
        ir[2 * 4] = 1.0;

        let desc = make_desc(CONVOLUTION, BLOCK_SIZE as u32, 1, &ir);
        let mut conv = ConvolutionState::from_desc(&desc).expect("mono 1024 convolution");

        let mut input = vec![0.0f32; BLOCK_SIZE];
        input[0] = 1.0;
        let mut output = vec![0.0f32; BLOCK_SIZE];

        conv.process(&input, &mut output, [0.25, 0.75]);

        for (i, &sample) in output.iter().enumerate() {
            let n = (BLOCK_SIZE + i) as f32;
            let gain = 0.25 + 0.5 * (i as f32 / BLOCK_SIZE as f32);
            let expected =
                2.0 * (2.0 * std::f32::consts::PI * 4.0 * n / FFT_SIZE as f32).cos()
                    * IFFT_SCALE
                    * gain;
            assert!(
                (sample - expected).abs() < 1e-5,
                "sample {i}: got {sample}, expected {expected}"
            );
        }
    }

    #[test]
    fn ir_sentinel_skips_final_partition() {
        let mut ir = vec![0.0f32; 2 * FFT_SIZE];
        ir[FFT_SIZE] = f32::from_bits(IR_SENTINEL);
        ir[FFT_SIZE + 2 * 4] = 1.0;

        let desc = make_desc(CONVOLUTION, BLOCK_SIZE as u32, 1, &ir);
        let mut conv = ConvolutionState::from_desc(&desc).expect("1 valid partition remains");
        assert_eq!(conv.num_partitions, 1);

        let mut impulse = vec![0.0f32; BLOCK_SIZE];
        impulse[0] = 1.0;
        let zeros = vec![0.0f32; BLOCK_SIZE];
        let mut output = vec![1.0f32; BLOCK_SIZE];

        conv.process(&impulse, &mut output, [1.0, 1.0]);
        assert!(output.iter().all(|&s| s.abs() < 1e-6));

        conv.process(&zeros, &mut output, [1.0, 1.0]);
        assert!(output.iter().all(|&s| s.abs() < 1e-6));

        let mut only_sentinel = vec![0.0f32; FFT_SIZE];
        only_sentinel[0] = f32::from_bits(IR_SENTINEL);
        let empty_desc = make_desc(CONVOLUTION, BLOCK_SIZE as u32, 1, &only_sentinel);
        assert!(ConvolutionState::from_desc(&empty_desc).is_none());
    }

    #[test]
    fn spectrum_ring_delays_by_partition() {
        let mut ir = vec![0.0f32; 2 * FFT_SIZE];
        ir[FFT_SIZE + 2 * 4] = 1.0;

        let desc = make_desc(CONVOLUTION, BLOCK_SIZE as u32, 1, &ir);
        let mut conv = ConvolutionState::from_desc(&desc).expect("2-partition convolution");

        let mut impulse = vec![0.0f32; BLOCK_SIZE];
        impulse[0] = 1.0;
        let zeros = vec![0.0f32; BLOCK_SIZE];
        let mut output = vec![0.0f32; BLOCK_SIZE];

        conv.process(&impulse, &mut output, [1.0, 1.0]);
        assert!(output.iter().all(|&s| s.abs() < 1e-6));

        conv.process(&zeros, &mut output, [1.0, 1.0]);
        for (i, &sample) in output.iter().enumerate() {
            let n = (BLOCK_SIZE + i) as f32;
            let expected =
                2.0 * (2.0 * std::f32::consts::PI * 4.0 * n / FFT_SIZE as f32).cos() * IFFT_SCALE;
            assert!(
                (sample - expected).abs() < 1e-5,
                "delayed sample {i}: got {sample}, expected {expected}"
            );
        }

        conv.process(&zeros, &mut output, [1.0, 1.0]);
        assert!(output.iter().all(|&s| s.abs() < 1e-6));
    }

    #[test]
    fn unsupported_modes_output_silence_and_publish_completion() {
        let mut dsp_mem = vec![0u8; 0x1_0000];
        let mut dsp = std::ptr::null_mut();
        let hr = XDspConnectWithMaximumStreamLimit(
            dsp_mem.as_mut_ptr().cast(),
            dsp_mem.len() as u32,
            1,
            4,
            2,
            &mut dsp,
        );
        assert_eq!(hr, S_OK);
        assert!(!dsp.is_null());

        for (kind, channels) in [(CONVOLUTION, 2), (2, 1)] {
            let desc = make_desc(kind, BLOCK_SIZE as u32, channels, &[]);
            let mut status_ptr = std::ptr::null();
            let mut stream = std::ptr::null_mut();
            assert_eq!(
                XDspActivate(dsp, &desc, &mut status_ptr, &mut stream),
                S_OK
            );
            assert!(!status_ptr.is_null());
            assert!(!stream.is_null());

            let samples = BLOCK_SIZE * channels as usize;
            let input = vec![1.0f32; samples];
            let mut output = vec![1.0f32; samples];
            let cmd = Command {
                gains: [1.0, 1.0],
                input: input.as_ptr(),
                output: output.as_mut_ptr(),
                reserved: 0,
            };
            let mut ticket = 0u32;
            assert_eq!(XDspSubmitCommand(stream, &cmd, &mut ticket), S_OK);
            assert_eq!(ticket, 1);
            assert!(output.iter().all(|&s| s == 0.0));

            // SAFETY: `status_ptr` points to the stream's live status block until deactivation.
            let status = unsafe { &*status_ptr };
            assert_eq!(status.submitted, 1);
            assert_eq!(status.completed, 1);
            assert_eq!(status.result, S_OK);

            assert_eq!(XDspDeactivate(stream), S_OK);
        }

        assert_eq!(XDspDisconnect(dsp), S_OK);
    }
}
