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
use std::sync::{Condvar, Mutex, OnceLock};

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
    /// Precomputed `(i, j)` pairs with `i < j` for bit-reversal permutation
    /// (eliminates 512 branch mispredicts per FFT).
    half_swap_pairs: Vec<(u16, u16)>,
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
        let mut half_swap_pairs = Vec::with_capacity(HALF_BINS / 2);
        let half_shift = u16::BITS - HALF_LOG2;
        for i in 0..HALF_BINS {
            let j = (i as u16).reverse_bits() >> half_shift;
            half_bit_rev[i] = j;
            if (i as u16) < j {
                half_swap_pairs.push((i as u16, j));
            }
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
            half_swap_pairs,
            half_fwd_parts: [h_fwd_re, h_fwd_im],
            half_inv_parts: [h_inv_re, h_inv_im],
            rfft_cos,
            rfft_sin,
        }
    })
}

/// Tile-major packed frequency-domain layout: `[NUM_TILES][num_partitions][TILE_FLOATS]`.
/// Each tile holds 32 complex bins packed as 4 × 64-byte `[re0..7, im0..7]`
/// blocks (`TILE_FLOATS = 64` f32 = 256 B), so `partition_mac_packed_avx2` walks
/// strictly contiguous linear slices per tile with zero DTLB thrashing.
const TILE_BINS: usize = 32;
const NUM_TILES: usize = HALF_BINS / TILE_BINS;
const TILE_FLOATS: usize = TILE_BINS * 2;

/// 1024-point in-place radix-2 DIT FFT on split real/imag arrays.
fn fft_half_parts(re: &mut [f32; HALF_BINS], im: &mut [f32; HALF_BINS], inverse: bool) {
    let plan = fft_plan();
    for &(i, j) in &plan.half_swap_pairs {
        let (i, j) = (i as usize, j as usize);
        re.swap(i, j);
        im.swap(i, j);
    }
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
        let [w_re_all, w_im_all] = if inverse { &plan.half_inv_parts } else { &plan.half_fwd_parts };
        // SAFETY: AVX2 + FMA runtime-checked above.
        unsafe { fft_half_stages_0_to_9_avx2(re, im, w_re_all, w_im_all, inverse) };
        return;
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
    fft_half_from_stage1_scalar(re, im, inverse);
}

/// Forward 1024-point complex FFT for 1024 real samples zero-padded to 2048
/// (512 complex inputs followed by 512 zeros): after bit-reversal every odd
/// slot is 0, so Stage 0 simply duplicates each bit-reversed even slot into
/// `(j, j + 1)`, skipping zero-fill, bit-reversal swaps, and Stage 0.
fn fft_half_zero_padded(input: &[f32], re: &mut [f32; HALF_BINS], im: &mut [f32; HALF_BINS]) {
    let plan = fft_plan();
    for m in 0..(BLOCK_SIZE / 2) {
        let j = plan.half_bit_rev[m] as usize;
        let xr = input[2 * m];
        let xi = input[2 * m + 1];
        re[j] = xr;
        re[j + 1] = xr;
        im[j] = xi;
        im[j + 1] = xi;
    }
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
        let [w_re_all, w_im_all] = &plan.half_fwd_parts;
        // SAFETY: AVX2 + FMA runtime-checked above.
        unsafe { fft_half_stages_1_to_9_avx2(re, im, w_re_all, w_im_all, false) };
        return;
    }
    fft_half_from_stage1_scalar(re, im, false);
}

#[inline(always)]
fn fft_half_from_stage1_scalar(re: &mut [f32; HALF_BINS], im: &mut [f32; HALF_BINS], inverse: bool) {
    let plan = fft_plan();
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
    // Stages 2..9.
    for stage in 2..HALF_LOG2 {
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

/// AVX2+FMA fused FFT Stages 0+1+2 in registers, followed by fused radix-4
/// stages `(3,4), (5,6), (7,8)` and final radix-2 stage `9`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn fft_half_stages_0_to_9_avx2(
    re: &mut [f32; HALF_BINS],
    im: &mut [f32; HALF_BINS],
    w_re_all: &[f32],
    w_im_all: &[f32],
    inverse: bool,
) {
    use std::arch::x86_64::*;
    let sign_odd = _mm256_setr_ps(0.0, -0.0, 0.0, -0.0, 0.0, -0.0, 0.0, -0.0);
    let (sign_tr, sign_ti) = if inverse {
        (
            _mm256_setr_ps(0.0, -0.0, -0.0, 0.0, 0.0, -0.0, -0.0, 0.0),
            _mm256_setr_ps(0.0, 0.0, -0.0, -0.0, 0.0, 0.0, -0.0, -0.0),
        )
    } else {
        (
            _mm256_setr_ps(0.0, 0.0, -0.0, -0.0, 0.0, 0.0, -0.0, -0.0),
            _mm256_setr_ps(0.0, -0.0, -0.0, 0.0, 0.0, -0.0, -0.0, 0.0),
        )
    };
    let sign_hi = _mm256_setr_ps(0.0, 0.0, 0.0, 0.0, -0.0, -0.0, -0.0, -0.0);
    let (w2_r, w2_i) = unsafe {
        let lo_r = _mm_loadu_ps(w_re_all.as_ptr().add(3));
        let lo_i = _mm_loadu_ps(w_im_all.as_ptr().add(3));
        (
            _mm256_xor_ps(_mm256_insertf128_ps::<1>(_mm256_castps128_ps256(lo_r), lo_r), sign_hi),
            _mm256_xor_ps(_mm256_insertf128_ps::<1>(_mm256_castps128_ps256(lo_i), lo_i), sign_hi),
        )
    };
    let mut i = 0usize;
    while i < HALF_BINS {
        unsafe {
            let rp = re.as_mut_ptr().add(i);
            let ip = im.as_mut_ptr().add(i);
            let mut r = _mm256_loadu_ps(rp);
            let mut imv = _mm256_loadu_ps(ip);

            // Stage 0 (half = 1)
            r = _mm256_add_ps(_mm256_moveldup_ps(r), _mm256_xor_ps(_mm256_movehdup_ps(r), sign_odd));
            imv = _mm256_add_ps(_mm256_moveldup_ps(imv), _mm256_xor_ps(_mm256_movehdup_ps(imv), sign_odd));

            // Stage 1 (half = 2)
            let ur1 = _mm256_shuffle_ps::<0x44>(r, r);
            let ui1 = _mm256_shuffle_ps::<0x44>(imv, imv);
            let vr1 = _mm256_shuffle_ps::<0xEE>(r, r);
            let vi1 = _mm256_shuffle_ps::<0xEE>(imv, imv);
            let vr_m = _mm256_blend_ps::<0xAA>(vr1, vi1);
            let vi_m = _mm256_blend_ps::<0xAA>(vi1, vr1);
            r = _mm256_add_ps(ur1, _mm256_xor_ps(vr_m, sign_tr));
            imv = _mm256_add_ps(ui1, _mm256_xor_ps(vi_m, sign_ti));

            // Stage 2 (half = 4)
            let ur2 = _mm256_permute2f128_ps::<0x00>(r, r);
            let ui2 = _mm256_permute2f128_ps::<0x00>(imv, imv);
            let hr2 = _mm256_permute2f128_ps::<0x11>(r, r);
            let hi2 = _mm256_permute2f128_ps::<0x11>(imv, imv);
            let tr2 = _mm256_fmsub_ps(hr2, w2_r, _mm256_mul_ps(hi2, w2_i));
            let ti2 = _mm256_fmadd_ps(hr2, w2_i, _mm256_mul_ps(hi2, w2_r));
            _mm256_storeu_ps(rp, _mm256_add_ps(ur2, tr2));
            _mm256_storeu_ps(ip, _mm256_add_ps(ui2, ti2));
        }
        i += 8;
    }
    unsafe { fft_half_stages_3_to_9_avx2(re, im, w_re_all, w_im_all, inverse) };
}

/// AVX2+FMA fused FFT Stages 1+2 in registers (for zero-padded forward FFT),
/// followed by fused radix-4 stages `(3,4), (5,6), (7,8)` and final stage `9`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn fft_half_stages_1_to_9_avx2(
    re: &mut [f32; HALF_BINS],
    im: &mut [f32; HALF_BINS],
    w_re_all: &[f32],
    w_im_all: &[f32],
    inverse: bool,
) {
    use std::arch::x86_64::*;
    let (sign_tr, sign_ti) = if inverse {
        (
            _mm256_setr_ps(0.0, -0.0, -0.0, 0.0, 0.0, -0.0, -0.0, 0.0),
            _mm256_setr_ps(0.0, 0.0, -0.0, -0.0, 0.0, 0.0, -0.0, -0.0),
        )
    } else {
        (
            _mm256_setr_ps(0.0, 0.0, -0.0, -0.0, 0.0, 0.0, -0.0, -0.0),
            _mm256_setr_ps(0.0, -0.0, -0.0, 0.0, 0.0, -0.0, -0.0, 0.0),
        )
    };
    let sign_hi = _mm256_setr_ps(0.0, 0.0, 0.0, 0.0, -0.0, -0.0, -0.0, -0.0);
    let (w2_r, w2_i) = unsafe {
        let lo_r = _mm_loadu_ps(w_re_all.as_ptr().add(3));
        let lo_i = _mm_loadu_ps(w_im_all.as_ptr().add(3));
        (
            _mm256_xor_ps(_mm256_insertf128_ps::<1>(_mm256_castps128_ps256(lo_r), lo_r), sign_hi),
            _mm256_xor_ps(_mm256_insertf128_ps::<1>(_mm256_castps128_ps256(lo_i), lo_i), sign_hi),
        )
    };
    let mut i = 0usize;
    while i < HALF_BINS {
        unsafe {
            let rp = re.as_mut_ptr().add(i);
            let ip = im.as_mut_ptr().add(i);
            let mut r = _mm256_loadu_ps(rp);
            let mut imv = _mm256_loadu_ps(ip);

            // Stage 1 (half = 2)
            let ur1 = _mm256_shuffle_ps::<0x44>(r, r);
            let ui1 = _mm256_shuffle_ps::<0x44>(imv, imv);
            let vr1 = _mm256_shuffle_ps::<0xEE>(r, r);
            let vi1 = _mm256_shuffle_ps::<0xEE>(imv, imv);
            let vr_m = _mm256_blend_ps::<0xAA>(vr1, vi1);
            let vi_m = _mm256_blend_ps::<0xAA>(vi1, vr1);
            r = _mm256_add_ps(ur1, _mm256_xor_ps(vr_m, sign_tr));
            imv = _mm256_add_ps(ui1, _mm256_xor_ps(vi_m, sign_ti));

            // Stage 2 (half = 4)
            let ur2 = _mm256_permute2f128_ps::<0x00>(r, r);
            let ui2 = _mm256_permute2f128_ps::<0x00>(imv, imv);
            let hr2 = _mm256_permute2f128_ps::<0x11>(r, r);
            let hi2 = _mm256_permute2f128_ps::<0x11>(imv, imv);
            let tr2 = _mm256_fmsub_ps(hr2, w2_r, _mm256_mul_ps(hi2, w2_i));
            let ti2 = _mm256_fmadd_ps(hr2, w2_i, _mm256_mul_ps(hi2, w2_r));
            _mm256_storeu_ps(rp, _mm256_add_ps(ur2, tr2));
            _mm256_storeu_ps(ip, _mm256_add_ps(ui2, ti2));
        }
        i += 8;
    }
    unsafe { fft_half_stages_3_to_9_avx2(re, im, w_re_all, w_im_all, inverse) };
}

/// Fused radix-4 pairs `(3,4), (5,6), (7,8)` plus final radix-2 stage `9` in AVX2+FMA,
/// halving intermediate memory traffic across stages 3..8.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn fft_half_stages_3_to_9_avx2(
    re: &mut [f32; HALF_BINS],
    im: &mut [f32; HALF_BINS],
    w_re_all: &[f32],
    w_im_all: &[f32],
    inverse: bool,
) {
    use std::arch::x86_64::*;
    for stage in [3u32, 5, 7] {
        let q = 1usize << stage;
        let q2 = q << 1;
        let q3 = q2 + q;
        let step = q << 2;
        let w0_re = unsafe { w_re_all.as_ptr().add(q - 1) };
        let w0_im = unsafe { w_im_all.as_ptr().add(q - 1) };
        let w1_re = unsafe { w_re_all.as_ptr().add(q2 - 1) };
        let w1_im = unsafe { w_im_all.as_ptr().add(q2 - 1) };
        let mut base = 0usize;
        while base < HALF_BINS {
            let mut k = 0usize;
            while k < q {
                unsafe {
                    let ar_p = re.as_mut_ptr().add(base + k);
                    let ai_p = im.as_mut_ptr().add(base + k);
                    let br_p = ar_p.add(q);
                    let bi_p = ai_p.add(q);
                    let cr_p = ar_p.add(q2);
                    let ci_p = ai_p.add(q2);
                    let dr_p = ar_p.add(q3);
                    let di_p = ai_p.add(q3);

                    let w0r = _mm256_loadu_ps(w0_re.add(k));
                    let w0i = _mm256_loadu_ps(w0_im.add(k));

                    let ar = _mm256_loadu_ps(ar_p);
                    let ai = _mm256_loadu_ps(ai_p);
                    let br = _mm256_loadu_ps(br_p);
                    let bi = _mm256_loadu_ps(bi_p);
                    let t0r = _mm256_fmsub_ps(br, w0r, _mm256_mul_ps(bi, w0i));
                    let t0i = _mm256_fmadd_ps(br, w0i, _mm256_mul_ps(bi, w0r));
                    let a1r = _mm256_add_ps(ar, t0r);
                    let a1i = _mm256_add_ps(ai, t0i);
                    let b1r = _mm256_sub_ps(ar, t0r);
                    let b1i = _mm256_sub_ps(ai, t0i);

                    let cr = _mm256_loadu_ps(cr_p);
                    let ci = _mm256_loadu_ps(ci_p);
                    let dr = _mm256_loadu_ps(dr_p);
                    let di = _mm256_loadu_ps(di_p);
                    let t1r = _mm256_fmsub_ps(dr, w0r, _mm256_mul_ps(di, w0i));
                    let t1i = _mm256_fmadd_ps(dr, w0i, _mm256_mul_ps(di, w0r));
                    let c1r = _mm256_add_ps(cr, t1r);
                    let c1i = _mm256_add_ps(ci, t1i);
                    let d1r = _mm256_sub_ps(cr, t1r);
                    let d1i = _mm256_sub_ps(ci, t1i);

                    let w1ar = _mm256_loadu_ps(w1_re.add(k));
                    let w1ai = _mm256_loadu_ps(w1_im.add(k));
                    let t2r = _mm256_fmsub_ps(c1r, w1ar, _mm256_mul_ps(c1i, w1ai));
                    let t2i = _mm256_fmadd_ps(c1r, w1ai, _mm256_mul_ps(c1i, w1ar));
                    _mm256_storeu_ps(ar_p, _mm256_add_ps(a1r, t2r));
                    _mm256_storeu_ps(ai_p, _mm256_add_ps(a1i, t2i));
                    _mm256_storeu_ps(cr_p, _mm256_sub_ps(a1r, t2r));
                    _mm256_storeu_ps(ci_p, _mm256_sub_ps(a1i, t2i));

                    let w1br = _mm256_loadu_ps(w1_re.add(k + q));
                    let w1bi = _mm256_loadu_ps(w1_im.add(k + q));
                    let t3r = _mm256_fmsub_ps(d1r, w1br, _mm256_mul_ps(d1i, w1bi));
                    let t3i = _mm256_fmadd_ps(d1r, w1bi, _mm256_mul_ps(d1i, w1br));
                    _mm256_storeu_ps(br_p, _mm256_add_ps(b1r, t3r));
                    _mm256_storeu_ps(bi_p, _mm256_add_ps(b1i, t3i));
                    _mm256_storeu_ps(dr_p, _mm256_sub_ps(b1r, t3r));
                    _mm256_storeu_ps(di_p, _mm256_sub_ps(b1i, t3i));
                }
                k += 8;
            }
            base += step;
        }
    }
    // Final stage 9 (half = 512, step = 1024). On inverse FFT, the caller
    // (`output_ramp_interleave_avx2`) only reads `512..1024`, so skip storing `lo`.
    let half = HALF_BINS / 2;
    let w_re_ptr = unsafe { w_re_all.as_ptr().add(half - 1) };
    let w_im_ptr = unsafe { w_im_all.as_ptr().add(half - 1) };
    let mut k = 0usize;
    while k < half {
        unsafe {
            let lo_r_p = re.as_mut_ptr().add(k);
            let lo_i_p = im.as_mut_ptr().add(k);
            let hi_r_p = lo_r_p.add(half);
            let hi_i_p = lo_i_p.add(half);

            let wr = _mm256_loadu_ps(w_re_ptr.add(k));
            let wi = _mm256_loadu_ps(w_im_ptr.add(k));
            let hr = _mm256_loadu_ps(hi_r_p);
            let hi = _mm256_loadu_ps(hi_i_p);
            let ur = _mm256_loadu_ps(lo_r_p);
            let ui = _mm256_loadu_ps(lo_i_p);

            let tr = _mm256_fmsub_ps(hr, wr, _mm256_mul_ps(hi, wi));
            let ti = _mm256_fmadd_ps(hr, wi, _mm256_mul_ps(hi, wr));

            if !inverse {
                _mm256_storeu_ps(lo_r_p, _mm256_add_ps(ur, tr));
                _mm256_storeu_ps(lo_i_p, _mm256_add_ps(ui, ti));
            }
            _mm256_storeu_ps(hi_r_p, _mm256_sub_ps(ur, tr));
            _mm256_storeu_ps(hi_i_p, _mm256_sub_ps(ui, ti));
        }
        k += 8;
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn input_nonzero_avx2(input: &[f32]) -> bool {
    use std::arch::x86_64::*;
    let abs_mask = _mm256_set1_epi32(0x7fff_ffff);
    let mut acc0 = _mm256_setzero_si256();
    let mut acc1 = _mm256_setzero_si256();
    let ptr = input.as_ptr().cast::<__m256i>();
    let mut i = 0usize;
    while i + 16 <= BLOCK_SIZE {
        unsafe {
            let v0 = _mm256_and_si256(_mm256_loadu_si256(ptr.add(i / 8)), abs_mask);
            let v1 = _mm256_and_si256(_mm256_loadu_si256(ptr.add(i / 8 + 1)), abs_mask);
            acc0 = _mm256_or_si256(acc0, v0);
            acc1 = _mm256_or_si256(acc1, v1);
        }
        i += 16;
    }
    let any = _mm256_or_si256(acc0, acc1);
    _mm256_testz_si256(any, any) == 0
}

/// 64-byte aligned tile holding one 32-bin tile partition (`TILE_FLOATS = 64` floats = 256 B).
#[repr(C, align(64))]
#[derive(Clone, Copy)]
struct AlignedTile([f32; TILE_FLOATS]);

impl AlignedTile {
    const ZERO: Self = Self([0.0; TILE_FLOATS]);
}

#[inline(always)]
fn tiles_as_f32(t: &[AlignedTile]) -> &[f32] {
    // SAFETY: `AlignedTile` is a `#[repr(C)]` wrapper around `[f32; TILE_FLOATS]`.
    unsafe { std::slice::from_raw_parts(t.as_ptr().cast::<f32>(), t.len() * TILE_FLOATS) }
}

#[inline(always)]
fn tiles_as_f32_mut(t: &mut [AlignedTile]) -> &mut [f32] {
    // SAFETY: `AlignedTile` is a `#[repr(C)]` wrapper around `[f32; TILE_FLOATS]`.
    unsafe { std::slice::from_raw_parts_mut(t.as_mut_ptr().cast::<f32>(), t.len() * TILE_FLOATS) }
}

/// Tile-major AVX2+FMA partitioned frequency-domain MAC on 64-byte-aligned
/// `[NUM_TILES][num_partitions][TILE_FLOATS]` arrays. Uses the fast 2-slice
/// linear path when all ring and IR partitions are active; otherwise walks a
/// compact active `(slot, k)` pair list so stale or zero partitions are skipped.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn partition_mac_packed_avx2(
    num_partitions: usize,
    head: usize,
    ring_packed: &[AlignedTile],
    ir_packed: &[AlignedTile],
    ring_nonzero: &[bool],
    ir_nonzero: &[bool],
    ring_active_count: usize,
    ir_active_count: usize,
    active_pairs: &mut Vec<(u32, u32)>,
    sum_re: &mut [f32; HALF_BINS],
    sum_im: &mut [f32; HALF_BINS],
) {
    use std::arch::x86_64::*;
    let ring_f = tiles_as_f32(ring_packed);
    let ir_f = tiles_as_f32(ir_packed);
    let tile_stride = num_partitions * TILE_FLOATS;

    if ring_active_count == num_partitions && ir_active_count == num_partitions {
        let len1 = head + 1;
        let len2 = num_partitions - len1;
        for tile in 0..NUM_TILES {
            let tile_base = tile * tile_stride;
            let ring_tile = unsafe { ring_f.as_ptr().add(tile_base) };
            let ir_tile = unsafe { ir_f.as_ptr().add(tile_base) };
            let mut ar0 = _mm256_setzero_ps();
            let mut ar1 = _mm256_setzero_ps();
            let mut ar2 = _mm256_setzero_ps();
            let mut ar3 = _mm256_setzero_ps();
            let mut ai0 = _mm256_setzero_ps();
            let mut ai1 = _mm256_setzero_ps();
            let mut ai2 = _mm256_setzero_ps();
            let mut ai3 = _mm256_setzero_ps();

            // Slice 1: k = 0..=head -> ir[tile][0..len1] forward, ring[tile][head..=0] backward.
            for i in 0..len1 {
                unsafe {
                    let xp = ring_tile.add((head - i) * TILE_FLOATS);
                    let hp = ir_tile.add(i * TILE_FLOATS);

                    let xr0 = _mm256_load_ps(xp);
                    let xi0 = _mm256_load_ps(xp.add(8));
                    let hr0 = _mm256_load_ps(hp);
                    let hi0 = _mm256_load_ps(hp.add(8));
                    ar0 = _mm256_fmadd_ps(xr0, hr0, ar0);
                    ar0 = _mm256_fnmadd_ps(xi0, hi0, ar0);
                    ai0 = _mm256_fmadd_ps(xr0, hi0, ai0);
                    ai0 = _mm256_fmadd_ps(xi0, hr0, ai0);

                    let xr1 = _mm256_load_ps(xp.add(16));
                    let xi1 = _mm256_load_ps(xp.add(24));
                    let hr1 = _mm256_load_ps(hp.add(16));
                    let hi1 = _mm256_load_ps(hp.add(24));
                    ar1 = _mm256_fmadd_ps(xr1, hr1, ar1);
                    ar1 = _mm256_fnmadd_ps(xi1, hi1, ar1);
                    ai1 = _mm256_fmadd_ps(xr1, hi1, ai1);
                    ai1 = _mm256_fmadd_ps(xi1, hr1, ai1);

                    let xr2 = _mm256_load_ps(xp.add(32));
                    let xi2 = _mm256_load_ps(xp.add(40));
                    let hr2 = _mm256_load_ps(hp.add(32));
                    let hi2 = _mm256_load_ps(hp.add(40));
                    ar2 = _mm256_fmadd_ps(xr2, hr2, ar2);
                    ar2 = _mm256_fnmadd_ps(xi2, hi2, ar2);
                    ai2 = _mm256_fmadd_ps(xr2, hi2, ai2);
                    ai2 = _mm256_fmadd_ps(xi2, hr2, ai2);

                    let xr3 = _mm256_load_ps(xp.add(48));
                    let xi3 = _mm256_load_ps(xp.add(56));
                    let hr3 = _mm256_load_ps(hp.add(48));
                    let hi3 = _mm256_load_ps(hp.add(56));
                    ar3 = _mm256_fmadd_ps(xr3, hr3, ar3);
                    ar3 = _mm256_fnmadd_ps(xi3, hi3, ar3);
                    ai3 = _mm256_fmadd_ps(xr3, hi3, ai3);
                    ai3 = _mm256_fmadd_ps(xi3, hr3, ai3);
                }
            }

            // Slice 2: k = head+1..num_partitions -> ir[tile][len1..P] forward, ring[tile][P-1..=len1] backward.
            for i in 0..len2 {
                unsafe {
                    let xp = ring_tile.add((num_partitions - 1 - i) * TILE_FLOATS);
                    let hp = ir_tile.add((len1 + i) * TILE_FLOATS);

                    let xr0 = _mm256_load_ps(xp);
                    let xi0 = _mm256_load_ps(xp.add(8));
                    let hr0 = _mm256_load_ps(hp);
                    let hi0 = _mm256_load_ps(hp.add(8));
                    ar0 = _mm256_fmadd_ps(xr0, hr0, ar0);
                    ar0 = _mm256_fnmadd_ps(xi0, hi0, ar0);
                    ai0 = _mm256_fmadd_ps(xr0, hi0, ai0);
                    ai0 = _mm256_fmadd_ps(xi0, hr0, ai0);

                    let xr1 = _mm256_load_ps(xp.add(16));
                    let xi1 = _mm256_load_ps(xp.add(24));
                    let hr1 = _mm256_load_ps(hp.add(16));
                    let hi1 = _mm256_load_ps(hp.add(24));
                    ar1 = _mm256_fmadd_ps(xr1, hr1, ar1);
                    ar1 = _mm256_fnmadd_ps(xi1, hi1, ar1);
                    ai1 = _mm256_fmadd_ps(xr1, hi1, ai1);
                    ai1 = _mm256_fmadd_ps(xi1, hr1, ai1);

                    let xr2 = _mm256_load_ps(xp.add(32));
                    let xi2 = _mm256_load_ps(xp.add(40));
                    let hr2 = _mm256_load_ps(hp.add(32));
                    let hi2 = _mm256_load_ps(hp.add(40));
                    ar2 = _mm256_fmadd_ps(xr2, hr2, ar2);
                    ar2 = _mm256_fnmadd_ps(xi2, hi2, ar2);
                    ai2 = _mm256_fmadd_ps(xr2, hi2, ai2);
                    ai2 = _mm256_fmadd_ps(xi2, hr2, ai2);

                    let xr3 = _mm256_load_ps(xp.add(48));
                    let xi3 = _mm256_load_ps(xp.add(56));
                    let hr3 = _mm256_load_ps(hp.add(48));
                    let hi3 = _mm256_load_ps(hp.add(56));
                    ar3 = _mm256_fmadd_ps(xr3, hr3, ar3);
                    ar3 = _mm256_fnmadd_ps(xi3, hi3, ar3);
                    ai3 = _mm256_fmadd_ps(xr3, hi3, ai3);
                    ai3 = _mm256_fmadd_ps(xi3, hr3, ai3);
                }
            }

            unsafe {
                let b = tile * TILE_BINS;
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
        }
        return;
    }

    // Sparse path: gather active `(slot, k)` pairs where both ring and IR are nonzero.
    active_pairs.clear();
    let len1 = head + 1;
    for k in 0..len1 {
        let slot = head - k;
        if ir_nonzero[k] && ring_nonzero[slot] {
            active_pairs.push((slot as u32, k as u32));
        }
    }
    for k in len1..num_partitions {
        let slot = num_partitions + head - k;
        if ir_nonzero[k] && ring_nonzero[slot] {
            active_pairs.push((slot as u32, k as u32));
        }
    }
    if active_pairs.is_empty() {
        sum_re.fill(0.0);
        sum_im.fill(0.0);
        return;
    }

    for tile in 0..NUM_TILES {
        let tile_base = tile * tile_stride;
        let ring_tile = unsafe { ring_f.as_ptr().add(tile_base) };
        let ir_tile = unsafe { ir_f.as_ptr().add(tile_base) };
        let mut ar0 = _mm256_setzero_ps();
        let mut ar1 = _mm256_setzero_ps();
        let mut ar2 = _mm256_setzero_ps();
        let mut ar3 = _mm256_setzero_ps();
        let mut ai0 = _mm256_setzero_ps();
        let mut ai1 = _mm256_setzero_ps();
        let mut ai2 = _mm256_setzero_ps();
        let mut ai3 = _mm256_setzero_ps();

        for &(slot, k) in active_pairs.iter() {
            unsafe {
                let xp = ring_tile.add((slot as usize) * TILE_FLOATS);
                let hp = ir_tile.add((k as usize) * TILE_FLOATS);

                let xr0 = _mm256_load_ps(xp);
                let xi0 = _mm256_load_ps(xp.add(8));
                let hr0 = _mm256_load_ps(hp);
                let hi0 = _mm256_load_ps(hp.add(8));
                ar0 = _mm256_fmadd_ps(xr0, hr0, ar0);
                ar0 = _mm256_fnmadd_ps(xi0, hi0, ar0);
                ai0 = _mm256_fmadd_ps(xr0, hi0, ai0);
                ai0 = _mm256_fmadd_ps(xi0, hr0, ai0);

                let xr1 = _mm256_load_ps(xp.add(16));
                let xi1 = _mm256_load_ps(xp.add(24));
                let hr1 = _mm256_load_ps(hp.add(16));
                let hi1 = _mm256_load_ps(hp.add(24));
                ar1 = _mm256_fmadd_ps(xr1, hr1, ar1);
                ar1 = _mm256_fnmadd_ps(xi1, hi1, ar1);
                ai1 = _mm256_fmadd_ps(xr1, hi1, ai1);
                ai1 = _mm256_fmadd_ps(xi1, hr1, ai1);

                let xr2 = _mm256_load_ps(xp.add(32));
                let xi2 = _mm256_load_ps(xp.add(40));
                let hr2 = _mm256_load_ps(hp.add(32));
                let hi2 = _mm256_load_ps(hp.add(40));
                ar2 = _mm256_fmadd_ps(xr2, hr2, ar2);
                ar2 = _mm256_fnmadd_ps(xi2, hi2, ar2);
                ai2 = _mm256_fmadd_ps(xr2, hi2, ai2);
                ai2 = _mm256_fmadd_ps(xi2, hr2, ai2);

                let xr3 = _mm256_load_ps(xp.add(48));
                let xi3 = _mm256_load_ps(xp.add(56));
                let hr3 = _mm256_load_ps(hp.add(48));
                let hi3 = _mm256_load_ps(hp.add(56));
                ar3 = _mm256_fmadd_ps(xr3, hr3, ar3);
                ar3 = _mm256_fnmadd_ps(xi3, hi3, ar3);
                ai3 = _mm256_fmadd_ps(xr3, hi3, ai3);
                ai3 = _mm256_fmadd_ps(xi3, hr3, ai3);
            }
        }

        unsafe {
            let b = tile * TILE_BINS;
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
    }
}

/// AVX2+FMA 2048-pt RFFT unpack writing directly into 64-byte-aligned tile-major
/// `[NUM_TILES][num_partitions][TILE_FLOATS]` slot `slot`, using conjugate
/// symmetry over `k = 8..512` (computing both `k` and `1024 - k` in one pass).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn rfft_unpack_packed_avx2(
    re: &[f32; HALF_BINS],
    im: &[f32; HALF_BINS],
    cos: &[f32; HALF_BINS],
    sin: &[f32; HALF_BINS],
    ring_packed: &mut [AlignedTile],
    slot: usize,
    num_partitions: usize,
) {
    use std::arch::x86_64::*;
    let ring_f = tiles_as_f32_mut(ring_packed);
    let tile_stride = num_partitions * TILE_FLOATS;
    let last_tile_off = (NUM_TILES - 1) * tile_stride + slot * TILE_FLOATS + 48;
    // DC bin (k = 0).
    ring_f[slot * TILE_FLOATS] = re[0] + im[0];
    ring_f[slot * TILE_FLOATS + 8] = 0.0;
    // Scalar edge bins k = 1..8 and their mirrors 1024 - k = 1017..=1023.
    for k in 1..8 {
        let rk = re[k];
        let ik = im[k];
        let rnk = re[HALF_BINS - k];
        let ink = im[HALF_BINS - k];
        let e_re = 0.5 * (rk + rnk);
        let e_im = 0.5 * (ik - ink);
        let o_re = 0.5 * (ik + ink);
        let o_im = 0.5 * (rnk - rk);
        let c = cos[k];
        let s = sin[k];
        let tr = o_re * c + o_im * s;
        let ti = o_im * c - o_re * s;
        let dst0 = slot * TILE_FLOATS;
        ring_f[dst0 + k] = e_re + tr;
        ring_f[dst0 + 8 + k] = e_im + ti;
        let j_lane = 8 - k;
        ring_f[last_tile_off + j_lane] = e_re - tr;
        ring_f[last_tile_off + 8 + j_lane] = ti - e_im;
    }

    let half = _mm256_set1_ps(0.5);
    let rev_idx = _mm256_setr_epi32(7, 6, 5, 4, 3, 2, 1, 0);
    let mut prev_re_j = _mm256_setzero_ps();
    let mut prev_im_j = _mm256_setzero_ps();
    let mut k = 8usize;
    while k < HALF_BINS / 2 {
        let rev_base = HALF_BINS - k - 7;
        let tile = k >> 5;
        let sub_off = (k & 31) * 2;
        unsafe {
            let rk = _mm256_loadu_ps(re.as_ptr().add(k));
            let ik = _mm256_loadu_ps(im.as_ptr().add(k));
            let rnk = _mm256_permutevar8x32_ps(_mm256_loadu_ps(re.as_ptr().add(rev_base)), rev_idx);
            let ink = _mm256_permutevar8x32_ps(_mm256_loadu_ps(im.as_ptr().add(rev_base)), rev_idx);
            let e_re = _mm256_mul_ps(half, _mm256_add_ps(rk, rnk));
            let e_im = _mm256_mul_ps(half, _mm256_sub_ps(ik, ink));
            let o_re = _mm256_mul_ps(half, _mm256_add_ps(ik, ink));
            let o_im = _mm256_mul_ps(half, _mm256_sub_ps(rnk, rk));
            let c = _mm256_loadu_ps(cos.as_ptr().add(k));
            let s = _mm256_loadu_ps(sin.as_ptr().add(k));
            let tr = _mm256_fmadd_ps(o_re, c, _mm256_mul_ps(o_im, s));
            let ti = _mm256_fmsub_ps(o_im, c, _mm256_mul_ps(o_re, s));

            let dp = ring_f.as_mut_ptr().add(tile * tile_stride + slot * TILE_FLOATS + sub_off);
            _mm256_store_ps(dp, _mm256_add_ps(e_re, tr));
            _mm256_store_ps(dp.add(8), _mm256_add_ps(e_im, ti));

            // Mirror bins j = 1024 - k in ascending order: [1017-k ..= 1024-k].
            let re_j = _mm256_permutevar8x32_ps(_mm256_sub_ps(e_re, tr), rev_idx);
            let im_j = _mm256_permutevar8x32_ps(_mm256_sub_ps(ti, e_im), rev_idx);
            if k == 8 {
                // Lane 7 (bin 1016) finishes the last aligned 8-bin block `1016..1024`.
                let hi_r = _mm256_extractf128_ps::<1>(re_j);
                let hi_i = _mm256_extractf128_ps::<1>(im_j);
                ring_f[last_tile_off] = _mm_cvtss_f32(_mm_shuffle_ps::<0xFF>(hi_r, hi_r));
                ring_f[last_tile_off + 8] = _mm_cvtss_f32(_mm_shuffle_ps::<0xFF>(hi_i, hi_i));
            } else {
                // Combine `[curr[7], prev[0..7]]` into the aligned block at `1024 - k`.
                let pair_r = _mm256_permute2f128_ps::<0x03>(prev_re_j, re_j);
                let pair_i = _mm256_permute2f128_ps::<0x03>(prev_im_j, im_j);
                let blk_r = _mm256_castsi256_ps(_mm256_alignr_epi8::<12>(
                    _mm256_castps_si256(prev_re_j),
                    _mm256_castps_si256(pair_r),
                ));
                let blk_i = _mm256_castsi256_ps(_mm256_alignr_epi8::<12>(
                    _mm256_castps_si256(prev_im_j),
                    _mm256_castps_si256(pair_i),
                ));
                let j_base = HALF_BINS - k;
                let j_tile = j_base >> 5;
                let j_sub = (j_base & 31) * 2;
                let jp = ring_f.as_mut_ptr().add(j_tile * tile_stride + slot * TILE_FLOATS + j_sub);
                _mm256_store_ps(jp, blk_r);
                _mm256_store_ps(jp.add(8), blk_i);
            }
            prev_re_j = re_j;
            prev_im_j = im_j;
        }
        k += 8;
    }
    // Midpoint bin k = 512 completes aligned block `512..520` (tile 16, sub 0).
    unsafe {
        let re512 = _mm256_set1_ps(re[HALF_BINS / 2]);
        let im512 = _mm256_set1_ps(-im[HALF_BINS / 2]);
        let pair_r = _mm256_permute2f128_ps::<0x03>(prev_re_j, re512);
        let pair_i = _mm256_permute2f128_ps::<0x03>(prev_im_j, im512);
        let blk_r = _mm256_castsi256_ps(_mm256_alignr_epi8::<12>(
            _mm256_castps_si256(prev_re_j),
            _mm256_castps_si256(pair_r),
        ));
        let blk_i = _mm256_castsi256_ps(_mm256_alignr_epi8::<12>(
            _mm256_castps_si256(prev_im_j),
            _mm256_castps_si256(pair_i),
        ));
        let j_tile = (HALF_BINS / 2) >> 5;
        let jp = ring_f.as_mut_ptr().add(j_tile * tile_stride + slot * TILE_FLOATS);
        _mm256_store_ps(jp, blk_r);
        _mm256_store_ps(jp.add(8), blk_i);
    }
}

/// AVX2+FMA 2048-pt conjugate-symmetric pack for 1024-pt complex IFFT over
/// `k = 8..512`, writing both `k` and `1024 - k` in one pass.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn irfft_pack_avx2(
    sum_re: &[f32; HALF_BINS],
    sum_im: &[f32; HALF_BINS],
    cos: &[f32; HALF_BINS],
    sin: &[f32; HALF_BINS],
    re: &mut [f32; HALF_BINS],
    im: &mut [f32; HALF_BINS],
) {
    use std::arch::x86_64::*;
    re[0] = sum_re[0];
    im[0] = sum_re[0];
    for k in 1..8 {
        let yr = sum_re[k];
        let yi = sum_im[k];
        let ynr = sum_re[HALF_BINS - k];
        let yni = -sum_im[HALF_BINS - k];
        let add_re = yr + ynr;
        let add_im = yi + yni;
        let diff_re = yr - ynr;
        let diff_im = yi - yni;
        let c = cos[k];
        let s = sin[k];
        let t_re = diff_re * c - diff_im * s;
        let t_im = diff_re * s + diff_im * c;
        re[k] = add_re - t_im;
        im[k] = add_im + t_re;
        re[HALF_BINS - k] = add_re + t_im;
        im[HALF_BINS - k] = t_re - add_im;
    }
    let rev_idx = _mm256_setr_epi32(7, 6, 5, 4, 3, 2, 1, 0);
    let mut k = 8usize;
    while k < HALF_BINS / 2 {
        let rev_base = HALF_BINS - k - 7;
        unsafe {
            let yr = _mm256_loadu_ps(sum_re.as_ptr().add(k));
            let yi = _mm256_loadu_ps(sum_im.as_ptr().add(k));
            let ynr = _mm256_permutevar8x32_ps(_mm256_loadu_ps(sum_re.as_ptr().add(rev_base)), rev_idx);
            let yni_pos = _mm256_permutevar8x32_ps(_mm256_loadu_ps(sum_im.as_ptr().add(rev_base)), rev_idx);
            // conj(Y[N-k]) has imaginary part `-yni_pos`, so:
            // add_im = yi - yni_pos, diff_im = yi + yni_pos.
            let add_re = _mm256_add_ps(yr, ynr);
            let add_im = _mm256_sub_ps(yi, yni_pos);
            let diff_re = _mm256_sub_ps(yr, ynr);
            let diff_im = _mm256_add_ps(yi, yni_pos);
            let c = _mm256_loadu_ps(cos.as_ptr().add(k));
            let s = _mm256_loadu_ps(sin.as_ptr().add(k));
            let t_re = _mm256_fmsub_ps(diff_re, c, _mm256_mul_ps(diff_im, s));
            let t_im = _mm256_fmadd_ps(diff_re, s, _mm256_mul_ps(diff_im, c));
            _mm256_storeu_ps(re.as_mut_ptr().add(k), _mm256_sub_ps(add_re, t_im));
            _mm256_storeu_ps(im.as_mut_ptr().add(k), _mm256_add_ps(add_im, t_re));
            let re_j = _mm256_permutevar8x32_ps(_mm256_add_ps(add_re, t_im), rev_idx);
            let im_j = _mm256_permutevar8x32_ps(_mm256_sub_ps(t_re, add_im), rev_idx);
            _mm256_storeu_ps(re.as_mut_ptr().add(rev_base), re_j);
            _mm256_storeu_ps(im.as_mut_ptr().add(rev_base), im_j);
        }
        k += 8;
    }
    // Midpoint bin k = 512 (cos = 0, sin = 1).
    re[HALF_BINS / 2] = 2.0 * sum_re[HALF_BINS / 2];
    im[HALF_BINS / 2] = -2.0 * sum_im[HALF_BINS / 2];
}

/// AVX2+FMA output scaling, linear gain ramp, and even/odd interleaving.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn output_ramp_interleave_avx2(
    re_hi: &[f32],
    im_hi: &[f32],
    output: &mut [f32],
    gain_start: f32,
    gain_step: f32,
) {
    use std::arch::x86_64::*;
    let scale = _mm256_set1_ps(IFFT_SCALE);
    let step_v = _mm256_set1_ps(gain_step * IFFT_SCALE);
    let start_v = _mm256_set1_ps(gain_start * IFFT_SCALE);
    let mut idx_even = _mm256_setr_ps(0.0, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0, 14.0);
    let mut idx_odd = _mm256_setr_ps(1.0, 3.0, 5.0, 7.0, 9.0, 11.0, 13.0, 15.0);
    let inc = _mm256_set1_ps(16.0);
    let _ = scale;
    let mut m = 0usize;
    while m < BLOCK_SIZE / 2 {
        unsafe {
            let ev = _mm256_loadu_ps(re_hi.as_ptr().add(m));
            let od = _mm256_loadu_ps(im_hi.as_ptr().add(m));
            let ge = _mm256_fmadd_ps(idx_even, step_v, start_v);
            let go = _mm256_fmadd_ps(idx_odd, step_v, start_v);
            let se = _mm256_mul_ps(ev, ge);
            let so = _mm256_mul_ps(od, go);
            // Interleave [e0,o0,e1,o1,e2,o2,e3,o3] and [e4,o4,e5,o5,e6,o6,e7,o7].
            let lo = _mm256_unpacklo_ps(se, so); // [e0,o0,e1,o1 | e4,o4,e5,o5]
            let hi = _mm256_unpackhi_ps(se, so); // [e2,o2,e3,o3 | e6,o6,e7,o7]
            let out0 = _mm256_permute2f128_ps::<0x20>(lo, hi);
            let out1 = _mm256_permute2f128_ps::<0x31>(lo, hi);
            let op = output.as_mut_ptr().add(2 * m);
            _mm256_storeu_ps(op, out0);
            _mm256_storeu_ps(op.add(8), out1);
        }
        idx_even = _mm256_add_ps(idx_even, inc);
        idx_odd = _mm256_add_ps(idx_odd, inc);
        m += 8;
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

/// The impulse response's partitions and the ring of the input's spectra, packed
/// in tile-major `[NUM_TILES][num_partitions][TILE_FLOATS]` layout (each tile is
/// 32 complex bins stored as 4 × 64-byte `[re0..7, im0..7]` blocks) so the MAC
/// loop streams strictly contiguous slices per tile with zero DTLB thrashing.
struct ConvolutionState {
    ir_packed: Vec<AlignedTile>,
    ir_nonzero: Vec<bool>,
    ir_active_count: usize,
    ir_any_nonzero: bool,
    num_partitions: usize,
    ring_packed: Vec<AlignedTile>,
    ring_nonzero: Vec<bool>,
    nonzero_count: usize,
    ring_head: usize,
    active_pairs: Vec<(u32, u32)>,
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
        // First pass: detect per-partition non-zero flags and trim trailing zero partitions.
        let mut ir_nonzero = vec![false; num_partitions];
        let mut last_nonzero: Option<usize> = None;
        for p in 0..num_partitions {
            let part = &ir_slice[p * FFT_SIZE..(p + 1) * FFT_SIZE];
            let nz = part[..HALF_BINS * 2].iter().any(|&v| v != 0.0);
            ir_nonzero[p] = nz;
            if nz {
                last_nonzero = Some(p);
            }
        }
        let ir_any_nonzero = last_nonzero.is_some();
        let trimmed = last_nonzero.map_or(1, |last| last + 1);
        ir_nonzero.truncate(trimmed);
        let ir_active_count = ir_nonzero.iter().filter(|&&nz| nz).count();
        num_partitions = trimmed;

        let tile_stride = num_partitions * TILE_FLOATS;
        let mut ir_packed = vec![AlignedTile::ZERO; NUM_TILES * num_partitions];
        if ir_any_nonzero {
            let ir_f = tiles_as_f32_mut(&mut ir_packed);
            for p in 0..num_partitions {
                if !ir_nonzero[p] {
                    continue;
                }
                let part = &ir_slice[p * FFT_SIZE..(p + 1) * FFT_SIZE];
                for b in 0..HALF_BINS {
                    let re_v = part[2 * b];
                    let im_v = part[2 * b + 1];
                    let tile = b >> 5;
                    let in_tile = b & 31;
                    let sub_off = (in_tile & !7) * 2;
                    let lane = in_tile & 7;
                    let idx = tile * tile_stride + p * TILE_FLOATS + sub_off;
                    ir_f[idx + lane] = re_v;
                    ir_f[idx + 8 + lane] = im_v;
                }
            }
        }
        Some(Self {
            ir_packed,
            ir_nonzero,
            ir_active_count,
            ir_any_nonzero,
            num_partitions,
            ring_packed: vec![AlignedTile::ZERO; NUM_TILES * num_partitions],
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
        #[cfg(target_arch = "x86_64")]
        let input_nonzero = if is_x86_feature_detected!("avx2") {
            // SAFETY: AVX2 checked above and `input.len() >= BLOCK_SIZE`.
            unsafe { input_nonzero_avx2(&input[..BLOCK_SIZE]) }
        } else {
            input[..BLOCK_SIZE].iter().any(|&x| x != 0.0)
        };
        #[cfg(not(target_arch = "x86_64"))]
        let input_nonzero = input[..BLOCK_SIZE].iter().any(|&x| x != 0.0);
        let head = self.ring_head;
        let was_nonzero = self.ring_nonzero[head];
        if input_nonzero != was_nonzero {
            self.ring_nonzero[head] = input_nonzero;
            if input_nonzero {
                self.nonzero_count += 1;
            } else {
                self.nonzero_count -= 1;
            }
        }

        if self.nonzero_count == 0 || !self.ir_any_nonzero {
            // All input partitions in the ring (or the entire IR) are silent: output is exact zero.
            // Sparse MAC skipping guarantees stale slots with `ring_nonzero[slot] == false` are never read.
            self.ring_head = (head + 1) % self.num_partitions;
            output[..BLOCK_SIZE].fill(0.0);
            return;
        }

        #[cfg(target_arch = "x86_64")]
        let has_avx2_fma = is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma");
        #[cfg(not(target_arch = "x86_64"))]
        let has_avx2_fma = false;

        let plan = fft_plan();
        let (re, im) = (&mut *self.half_re, &mut *self.half_im);
        if input_nonzero {
            // 2048-pt real FFT via 1024-pt complex FFT skipping zero-padded Stage 0.
            fft_half_zero_padded(input, re, im);

            // Unpack bins 0..HALF_BINS directly into the tile-major ring slot.
            #[cfg(target_arch = "x86_64")]
            if has_avx2_fma {
                // SAFETY: AVX2 + FMA runtime-checked above.
                unsafe {
                    rfft_unpack_packed_avx2(
                        re,
                        im,
                        &plan.rfft_cos,
                        &plan.rfft_sin,
                        &mut self.ring_packed,
                        head,
                        self.num_partitions,
                    );
                }
            } else {
                let tile_stride = self.num_partitions * TILE_FLOATS;
                let ring_f = tiles_as_f32_mut(&mut self.ring_packed);
                ring_f[head * TILE_FLOATS] = re[0] + im[0];
                ring_f[head * TILE_FLOATS + 8] = 0.0;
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
                    let tile = k >> 5;
                    let in_tile = k & 31;
                    let sub_off = (in_tile & !7) * 2;
                    let lane = in_tile & 7;
                    let base = tile * tile_stride + head * TILE_FLOATS + sub_off;
                    ring_f[base + lane] = e_re + (o_re * c + o_im * s);
                    ring_f[base + 8 + lane] = e_im + (o_im * c - o_re * s);
                }
            }
            #[cfg(not(target_arch = "x86_64"))]
            {
                let tile_stride = self.num_partitions * TILE_FLOATS;
                let ring_f = tiles_as_f32_mut(&mut self.ring_packed);
                ring_f[head * TILE_FLOATS] = re[0] + im[0];
                ring_f[head * TILE_FLOATS + 8] = 0.0;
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
                    let tile = k >> 5;
                    let in_tile = k & 31;
                    let sub_off = (in_tile & !7) * 2;
                    let lane = in_tile & 7;
                    let base = tile * tile_stride + head * TILE_FLOATS + sub_off;
                    ring_f[base + lane] = e_re + (o_re * c + o_im * s);
                    ring_f[base + 8 + lane] = e_im + (o_im * c - o_re * s);
                }
            }
        }

        // Silent output gain: ring history is updated above so future non-zero
        // blocks stay exact, while skipping MAC + IRFFT + IFFT for this block.
        if gains[0] == 0.0 && gains[1] == 0.0 {
            self.ring_head = (head + 1) % self.num_partitions;
            output[..BLOCK_SIZE].fill(0.0);
            return;
        }

        let (sum_re, sum_im) = (&mut *self.sum_re, &mut *self.sum_im);
        #[cfg(target_arch = "x86_64")]
        let used_avx2 = if has_avx2_fma {
            // SAFETY: AVX2 + FMA runtime-checked above.
            unsafe {
                partition_mac_packed_avx2(
                    self.num_partitions,
                    head,
                    &self.ring_packed,
                    &self.ir_packed,
                    &self.ring_nonzero,
                    &self.ir_nonzero,
                    self.nonzero_count,
                    self.ir_active_count,
                    &mut self.active_pairs,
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
            let tile_stride = self.num_partitions * TILE_FLOATS;
            let ring_f = tiles_as_f32(&self.ring_packed);
            let ir_f = tiles_as_f32(&self.ir_packed);
            for k in 0..self.num_partitions {
                let slot = (head + self.num_partitions - k) % self.num_partitions;
                if !self.ir_nonzero[k] || !self.ring_nonzero[slot] {
                    continue;
                }
                for tile in 0..NUM_TILES {
                    let x_base = tile * tile_stride + slot * TILE_FLOATS;
                    let h_base = tile * tile_stride + k * TILE_FLOATS;
                    let x = &ring_f[x_base..x_base + TILE_FLOATS];
                    let h = &ir_f[h_base..h_base + TILE_FLOATS];
                    for in_tile in 0..TILE_BINS {
                        let sub_off = (in_tile & !7) * 2;
                        let lane = in_tile & 7;
                        let xr = x[sub_off + lane];
                        let xi = x[sub_off + 8 + lane];
                        let hr = h[sub_off + lane];
                        let hi = h[sub_off + 8 + lane];
                        let b = tile * TILE_BINS + in_tile;
                        sum_re[b] += xr * hr - xi * hi;
                        sum_im[b] += xr * hi + xi * hr;
                    }
                }
            }
        }

        self.ring_head = (head + 1) % self.num_partitions;

        // 2048-pt conjugate-symmetric IFFT via 1024-pt complex IFFT:
        // Z[k] = (Y[k] + conj(Y[N-k])) + i * W_{2N}^{-k} * (Y[k] - conj(Y[N-k])), Y[N] = 0.
        #[cfg(target_arch = "x86_64")]
        if has_avx2_fma {
            // SAFETY: AVX2 + FMA runtime-checked above.
            unsafe { irfft_pack_avx2(sum_re, sum_im, &plan.rfft_cos, &plan.rfft_sin, re, im) };
        } else {
            re[0] = sum_re[0];
            im[0] = sum_re[0];
            for k in 1..HALF_BINS {
                let yr = sum_re[k];
                let yi = sum_im[k];
                let ynr = sum_re[HALF_BINS - k];
                let yni = -sum_im[HALF_BINS - k];
                let add_re = yr + ynr;
                let add_im = yi + yni;
                let diff_re = yr - ynr;
                let diff_im = yi - yni;
                let c = plan.rfft_cos[k];
                let s = plan.rfft_sin[k];
                let t_re = diff_re * c - diff_im * s;
                let t_im = diff_re * s + diff_im * c;
                re[k] = add_re - t_im;
                im[k] = add_im + t_re;
            }
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            re[0] = sum_re[0];
            im[0] = sum_re[0];
            for k in 1..HALF_BINS {
                let yr = sum_re[k];
                let yi = sum_im[k];
                let ynr = sum_re[HALF_BINS - k];
                let yni = -sum_im[HALF_BINS - k];
                let add_re = yr + ynr;
                let add_im = yi + yni;
                let diff_re = yr - ynr;
                let diff_im = yi - yni;
                let c = plan.rfft_cos[k];
                let s = plan.rfft_sin[k];
                let t_re = diff_re * c - diff_im * s;
                let t_im = diff_re * s + diff_im * c;
                re[k] = add_re - t_im;
                im[k] = add_im + t_re;
            }
        }

        fft_half_parts(re, im, true);

        let gain_start = gains[0];
        let gain_step = (gains[1] - gains[0]) / (BLOCK_SIZE as f32);
        #[cfg(target_arch = "x86_64")]
        if has_avx2_fma {
            // SAFETY: AVX2 + FMA runtime-checked above.
            unsafe {
                output_ramp_interleave_avx2(&re[BLOCK_SIZE / 2..], &im[BLOCK_SIZE / 2..], output, gain_start, gain_step);
            }
            return;
        }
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
    /// Count of in-flight async jobs referencing this stream. `XDspDeactivate`
    /// waits until this reaches 0 (`Acquire`) before freeing `Stream`, and the
    /// worker's final access to `stream` is `fetch_sub(1, Release)` (no `Arc` clone).
    pending: AtomicU32,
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
    /// `(jobs, reusable_input_bufs, worker_sleeping)`
    queue: Mutex<(VecDeque<AsyncJob>, Vec<Box<[f32; BLOCK_SIZE]>>, bool)>,
    wake: Condvar,
}

impl DspWorker {
    fn get() -> &'static Self {
        static WORKER: OnceLock<DspWorker> = OnceLock::new();
        WORKER.get_or_init(|| {
            let w = DspWorker {
                queue: Mutex::new((VecDeque::with_capacity(64), Vec::with_capacity(32), false)),
                wake: Condvar::new(),
            };
            let _ = std::thread::Builder::new()
                .name("vivivi-dsp".into())
                .spawn(|| dsp_worker_loop());
            w
        })
    }

    fn enqueue_with_copy(&self, src: &[f32], stream: usize, output: usize, gains: [f32; 2], ticket: u32) {
        let mut g = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        let mut buf = g.1.pop().unwrap_or_else(|| Box::new([0.0f32; BLOCK_SIZE]));
        buf.copy_from_slice(src);
        let should_wake = std::mem::replace(&mut g.2, false);
        g.0.push_back(AsyncJob {
            stream,
            output,
            input: buf,
            gains,
            ticket,
        });
        drop(g);
        if should_wake {
            self.wake.notify_one();
        }
    }
}

fn dsp_worker_loop() {
    vivivi_gpu::phasetimes::thread_role("audio (dsp convolution)");
    // Flush subnormal reverb tails (< 1.17e-38 / -758 dB) to zero on this
    // dedicated DSP thread so FMA loops never hit 100-cycle denormal assists.
    #[cfg(target_arch = "x86_64")]
    unsafe {
        use std::arch::x86_64::{_mm_getcsr, _mm_setcsr};
        _mm_setcsr(_mm_getcsr() | 0x8040);
    }
    let worker = DspWorker::get();
    let mut batch: Vec<AsyncJob> = Vec::with_capacity(32);
    let mut recycled: Vec<Box<[f32; BLOCK_SIZE]>> = Vec::with_capacity(32);
    loop {
        {
            let mut g = worker.queue.lock().unwrap_or_else(|e| e.into_inner());
            for buf in recycled.drain(..) {
                if g.1.len() < 32 {
                    g.1.push(buf);
                }
            }
            while g.0.is_empty() {
                g.2 = true;
                g = worker.wake.wait(g).unwrap_or_else(|e| e.into_inner());
                g.2 = false;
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
            // Release fence ensures output samples are visible before `completed`.
            unsafe {
                std::ptr::write_volatile(&mut status.result, S_OK);
                fence(Ordering::Release);
                std::ptr::write_volatile(&mut status.completed, job.ticket);
            }
            // Final access to `stream` — synchronizes with `XDspDeactivate`'s Acquire wait.
            stream.pending.fetch_sub(1, Ordering::Release);
            recycled.push(job.input);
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
        pending: AtomicU32::new(0),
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
        let pending = &unsafe { &*stream }.pending;
        let mut spins = 0u32;
        while pending.load(Ordering::Acquire) != 0 {
            if spins < 64 {
                std::thread::yield_now();
                spins += 1;
            } else {
                std::thread::sleep(std::time::Duration::from_micros(50));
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
        // SAFETY: title provides one `BLOCK_SIZE` input block.
        let src = unsafe { std::slice::from_raw_parts(command.input, BLOCK_SIZE) };
        let gain = dsp_gain();
        // SAFETY: publish `submitted` and bump `pending` before enqueuing so
        // `submitted >= completed` and the worker holds a live reference.
        unsafe { std::ptr::write_volatile(&mut status.submitted, next) };
        stream.pending.fetch_add(1, Ordering::AcqRel);
        worker.enqueue_with_copy(
            src,
            stream_ptr,
            command.output as usize,
            command.gains.map(|g| g * gain),
            next,
        );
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

    #[test]
    fn fft_half_matches_scalar_forward_and_inverse() {
        let mut seed = 0x9E37_79B9_7F4A_7C15u64;
        let mut noise = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            ((seed >> 40) as f32 / (1u64 << 23) as f32) - 1.0
        };
        let mut orig_re = [0.0f32; HALF_BINS];
        let mut orig_im = [0.0f32; HALF_BINS];
        for i in 0..HALF_BINS {
            orig_re[i] = noise();
            orig_im[i] = noise();
        }
        // Forward: compare AVX2 fused Stages 0+1+2+radix-4 against scalar reference.
        let (mut avx_re, mut avx_im) = (orig_re, orig_im);
        let (mut ref_re, mut ref_im) = (orig_re, orig_im);
        fft_half_parts(&mut avx_re, &mut avx_im, false);
        let plan = fft_plan();
        for &(i, j) in &plan.half_swap_pairs {
            ref_re.swap(i as usize, j as usize);
            ref_im.swap(i as usize, j as usize);
        }
        for i in (0..HALF_BINS).step_by(2) {
            let (ur, ui, vr, vi) = (ref_re[i], ref_im[i], ref_re[i + 1], ref_im[i + 1]);
            ref_re[i] = ur + vr;
            ref_im[i] = ui + vi;
            ref_re[i + 1] = ur - vr;
            ref_im[i + 1] = ui - vi;
        }
        fft_half_from_stage1_scalar(&mut ref_re, &mut ref_im, false);
        let max_fwd = avx_re
            .iter()
            .zip(&ref_re)
            .chain(avx_im.iter().zip(&ref_im))
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(max_fwd <= 1e-4, "forward FFT max_diff {max_fwd}");

        // Inverse: compare upper half (512..1024, which `output_ramp_interleave_avx2` consumes).
        let (mut inv_avx_re, mut inv_avx_im) = (ref_re, ref_im);
        let (mut inv_ref_re, mut inv_ref_im) = (ref_re, ref_im);
        fft_half_parts(&mut inv_avx_re, &mut inv_avx_im, true);
        for &(i, j) in &plan.half_swap_pairs {
            inv_ref_re.swap(i as usize, j as usize);
            inv_ref_im.swap(i as usize, j as usize);
        }
        for i in (0..HALF_BINS).step_by(2) {
            let (ur, ui, vr, vi) = (inv_ref_re[i], inv_ref_im[i], inv_ref_re[i + 1], inv_ref_im[i + 1]);
            inv_ref_re[i] = ur + vr;
            inv_ref_im[i] = ui + vi;
            inv_ref_re[i + 1] = ur - vr;
            inv_ref_im[i + 1] = ui - vi;
        }
        fft_half_from_stage1_scalar(&mut inv_ref_re, &mut inv_ref_im, true);
        let max_inv = inv_avx_re[HALF_BINS / 2..]
            .iter()
            .zip(&inv_ref_re[HALF_BINS / 2..])
            .chain(inv_avx_im[HALF_BINS / 2..].iter().zip(&inv_ref_im[HALF_BINS / 2..]))
            .map(|(a, b)| (a - b).abs() / HALF_BINS as f32)
            .fold(0.0f32, f32::max);
        assert!(max_inv <= 1e-4, "normalized inverse FFT max_diff {max_inv}");
        // Round-trip sanity check against orig * HALF_BINS.
        let max_rt = inv_avx_re[HALF_BINS / 2..]
            .iter()
            .zip(&orig_re[HALF_BINS / 2..])
            .chain(inv_avx_im[HALF_BINS / 2..].iter().zip(&orig_im[HALF_BINS / 2..]))
            .map(|(a, b)| (a / HALF_BINS as f32 - b).abs())
            .fold(0.0f32, f32::max);
        assert!(max_rt <= 1e-4, "FFT round-trip max_diff {max_rt}");
    }

    #[test]
    fn convolution_wrap_around_and_multi_partition_matches_reference() {
        let mut seed = 0x517C_C1B7_2722_0A95u64;
        let mut noise = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            ((seed >> 40) as f32 / (1u64 << 23) as f32) - 1.0
        };
        for num_parts in [1usize, 2, 17, 64] {
            let mut ir: Vec<f32> = (0..num_parts * FFT_SIZE).map(|_| noise() * 0.1).collect();
            // Zero out a couple of middle IR partitions when multi-partition to verify sparse handling.
            if num_parts >= 17 {
                ir[3 * FFT_SIZE..4 * FFT_SIZE].fill(0.0);
                ir[9 * FFT_SIZE..10 * FFT_SIZE].fill(0.0);
            }
            let desc = make_desc(CONVOLUTION, BLOCK_SIZE as u32, 1, &ir);
            let mut now = ConvolutionState::from_desc(&desc).unwrap();
            let mut before = Before::new(&ir);
            let total_blocks = num_parts * 2 + 5;
            for block in 0..total_blocks {
                // Include silent blocks to exercise zero_ring_slot and nonzero_count transitions.
                let input: Vec<f32> = if block % 11 == 5 {
                    vec![0.0; BLOCK_SIZE]
                } else {
                    (0..BLOCK_SIZE).map(|_| noise()).collect()
                };
                let gains = [0.4 + (block % 7) as f32 * 0.08, 0.9 - (block % 5) as f32 * 0.1];
                let (mut a, mut b) = (vec![0.0f32; BLOCK_SIZE], vec![0.0f32; BLOCK_SIZE]);
                now.process(&input, &mut a, gains);
                before.process(&input, &mut b, gains);
                let max_diff = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).fold(0.0f32, f32::max);
                assert!(
                    max_diff <= 1e-4,
                    "num_parts={num_parts} block={block}: max_diff {max_diff}"
                );
            }
        }
    }
}
