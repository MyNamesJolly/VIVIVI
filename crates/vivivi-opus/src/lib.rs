//! Native Xiph `libopus` 1.5.2 (AVX2/FMA/SSE4.1) drop-in wrapper for `vivivi-hle`'s
//! Xbox APU Opus decoder.

use std::ffi::c_int;
use std::ptr::{self, NonNull};

#[repr(C)]
struct RawOpusDecoder {
    _private: [u8; 0],
}

#[repr(C)]
struct RawOpusEncoder {
    _private: [u8; 0],
}

unsafe extern "C" {
    fn opus_decoder_create(fs: i32, channels: c_int, error: *mut c_int) -> *mut RawOpusDecoder;
    fn opus_decoder_destroy(st: *mut RawOpusDecoder);
    fn opus_decode_float(
        st: *mut RawOpusDecoder,
        data: *const u8,
        len: i32,
        pcm: *mut f32,
        frame_size: c_int,
        decode_fec: c_int,
    ) -> c_int;
    fn vivivi_opus_decoder_reset(st: *mut RawOpusDecoder) -> c_int;

    fn opus_encoder_create(
        fs: i32,
        channels: c_int,
        application: c_int,
        error: *mut c_int,
    ) -> *mut RawOpusEncoder;
    fn opus_encoder_destroy(st: *mut RawOpusEncoder);
    fn opus_encode_float(
        st: *mut RawOpusEncoder,
        pcm: *const f32,
        frame_size: c_int,
        data: *mut u8,
        max_data_bytes: i32,
    ) -> i32;
}

const OPUS_OK: c_int = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Error(pub i32);

/// Native C `libopus` floating-point decoder (thread-movable; no TLS or global mutable state).
pub struct OpusDecoder {
    raw: NonNull<RawOpusDecoder>,
    channels: usize,
}

// SAFETY: `libopus` decoder instances hold all state inside the opaque `OpusDecoder` struct
// with zero thread-local state or mutable globals; only `&mut self` mutates the decoder.
unsafe impl Send for OpusDecoder {}

impl OpusDecoder {
    pub fn new(sample_rate: u32, channels: usize) -> Result<Self, Error> {
        if channels != 1 && channels != 2 {
            return Err(Error(-1));
        }
        let mut err: c_int = 0;
        let ptr = unsafe { opus_decoder_create(sample_rate as i32, channels as c_int, &mut err) };
        if err != OPUS_OK {
            if !ptr.is_null() {
                unsafe { opus_decoder_destroy(ptr) };
            }
            return Err(Error(err));
        }
        let raw = NonNull::new(ptr).ok_or(Error(-7))?;
        Ok(Self { raw, channels })
    }

    #[inline]
    pub fn channels(&self) -> usize {
        self.channels
    }

    #[inline]
    pub fn reset_state(&mut self) -> Result<(), Error> {
        let rc = unsafe { vivivi_opus_decoder_reset(self.raw.as_ptr()) };
        if rc == OPUS_OK { Ok(()) } else { Err(Error(rc)) }
    }

    /// Decodes `packet` (or generates PLC when `packet.is_empty()`) into `output`
    /// (interleaved `f32` samples of at least `frame_size * self.channels`).
    /// Returns the number of decoded samples per channel.
    #[inline]
    pub fn decode(
        &mut self,
        packet: &[u8],
        frame_size: usize,
        output: &mut [f32],
    ) -> Result<usize, Error> {
        let needed = frame_size.saturating_mul(self.channels);
        if output.len() < needed || frame_size > i32::MAX as usize || packet.len() > i32::MAX as usize {
            return Err(Error(-1));
        }
        let (data_ptr, data_len) = if packet.is_empty() {
            (ptr::null(), 0)
        } else {
            (packet.as_ptr(), packet.len() as i32)
        };
        let n = unsafe {
            opus_decode_float(
                self.raw.as_ptr(),
                data_ptr,
                data_len,
                output.as_mut_ptr(),
                frame_size as c_int,
                0,
            )
        };
        if n < 0 {
            Err(Error(n))
        } else {
            Ok(n as usize)
        }
    }
}

impl Drop for OpusDecoder {
    fn drop(&mut self) {
        unsafe { opus_decoder_destroy(self.raw.as_ptr()) };
    }
}

/// Application mode for [`OpusEncoder`] (used by unit tests).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Application {
    Voip = 2048,
    Audio = 2049,
    RestrictedLowdelay = 2051,
}

pub struct OpusEncoder {
    raw: NonNull<RawOpusEncoder>,
    channels: usize,
}

unsafe impl Send for OpusEncoder {}

impl OpusEncoder {
    pub fn new(sample_rate: u32, channels: usize, application: Application) -> Result<Self, Error> {
        if channels != 1 && channels != 2 {
            return Err(Error(-1));
        }
        let mut err: c_int = 0;
        let ptr = unsafe {
            opus_encoder_create(
                sample_rate as i32,
                channels as c_int,
                application as c_int,
                &mut err,
            )
        };
        if err != OPUS_OK {
            if !ptr.is_null() {
                unsafe { opus_encoder_destroy(ptr) };
            }
            return Err(Error(err));
        }
        let raw = NonNull::new(ptr).ok_or(Error(-7))?;
        Ok(Self { raw, channels })
    }

    pub fn encode(
        &mut self,
        pcm: &[f32],
        frame_size: usize,
        output: &mut [u8],
    ) -> Result<usize, Error> {
        if pcm.len() < frame_size.saturating_mul(self.channels)
            || frame_size > i32::MAX as usize
            || output.len() > i32::MAX as usize
        {
            return Err(Error(-1));
        }
        let n = unsafe {
            opus_encode_float(
                self.raw.as_ptr(),
                pcm.as_ptr(),
                frame_size as c_int,
                output.as_mut_ptr(),
                output.len() as i32,
            )
        };
        if n < 0 {
            Err(Error(n))
        } else {
            Ok(n as usize)
        }
    }
}

impl Drop for OpusEncoder {
    fn drop(&mut self) {
        unsafe { opus_encoder_destroy(self.raw.as_ptr()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_mono_and_stereo_and_plc() {
        for ch in [1usize, 2usize] {
            let mut enc = OpusEncoder::new(48_000, ch, Application::Audio).unwrap();
            let mut dec = OpusDecoder::new(48_000, ch).unwrap();
            let mut pcm_in = vec![0.0f32; 960 * ch];
            for i in 0..960 {
                let s = (i as f32 * 0.05).sin() * 0.5;
                for c in 0..ch {
                    pcm_in[i * ch + c] = s;
                }
            }
            let mut pkt = vec![0u8; 4000];
            let nbytes = enc.encode(&pcm_in, 960, &mut pkt).unwrap();
            assert!(nbytes > 0);

            let mut pcm_out = vec![0.0f32; 5760 * ch];
            let nsamples = dec.decode(&pkt[..nbytes], 5760, &mut pcm_out).unwrap();
            assert_eq!(nsamples, 960);

            // PLC on empty slice (matches apu.rs FLUSH behavior)
            let plc_samples = dec.decode(&[], 960, &mut pcm_out).unwrap();
            assert_eq!(plc_samples, 960);

            dec.reset_state().unwrap();
        }
    }

    #[test]
    fn multiframe_celt_mono_and_stereo_various_sizes() {
        // Exercises CELT MDCT, KissFFT (bfly2/bfly4/bfly5), denormalise_bands, comb filter,
        // celt_exp2 floor, and TLS pseudostack across frame sizes and consecutive frames.
        for ch in [1usize, 2usize] {
            for frame_size in [120usize, 240, 480, 960, 1920, 2880] {
                let mut enc = OpusEncoder::new(48_000, ch, Application::RestrictedLowdelay).unwrap();
                let mut dec = OpusDecoder::new(48_000, ch).unwrap();
                let mut pcm_in = vec![0.0f32; frame_size * ch];
                let mut pkt = vec![0u8; 4000];
                let mut pcm_out = vec![0.0f32; frame_size * ch];
                let mut total_energy = 0.0f64;

                for frame in 0..8usize {
                    for i in 0..frame_size {
                        let t = (frame * frame_size + i) as f32 / 48_000.0;
                        let s0 = (t * std::f32::consts::TAU * 440.0).sin() * 0.45
                            + (t * std::f32::consts::TAU * 1320.0).sin() * 0.15;
                        pcm_in[i * ch] = s0;
                        if ch == 2 {
                            let s1 = (t * std::f32::consts::TAU * 660.0).sin() * 0.4
                                + (t * std::f32::consts::TAU * 1760.0).sin() * 0.1;
                            pcm_in[i * ch + 1] = s1;
                        }
                    }
                    let nbytes = enc.encode(&pcm_in, frame_size, &mut pkt).unwrap();
                    assert!(nbytes > 0, "ch={ch} frame_size={frame_size} frame={frame}");
                    let nsamples = dec.decode(&pkt[..nbytes], frame_size, &mut pcm_out).unwrap();
                    assert_eq!(nsamples, frame_size, "ch={ch} frame_size={frame_size} frame={frame}");
                    for (idx, &s) in pcm_out.iter().enumerate() {
                        assert!(
                            s.is_finite() && s.abs() <= 1.5,
                            "ch={ch} frame_size={frame_size} frame={frame} idx={idx} sample={s}"
                        );
                        total_energy += f64::from(s) * f64::from(s);
                    }
                }
                let mean_energy = total_energy / (8 * frame_size * ch) as f64;
                assert!(
                    mean_energy > 0.01,
                    "ch={ch} frame_size={frame_size}: unexpected low energy {mean_energy}"
                );
            }
        }
    }

    #[test]
    fn multiframe_celt_bitrate_sweep_and_entdec_refill() {
        unsafe extern "C" {
            fn opus_encoder_ctl(st: *mut RawOpusEncoder, request: c_int, ...) -> c_int;
        }
        const OPUS_SET_BITRATE_REQUEST: c_int = 4002;
        const OPUS_SET_COMPLEXITY_REQUEST: c_int = 4010;

        for ch in [1usize, 2usize] {
            for frame_size in [120usize, 240, 480, 960, 1920, 2880] {
                for bitrate in [24_000i32, 64_000, 128_000, 256_000] {
                    let mut enc = OpusEncoder::new(48_000, ch, Application::RestrictedLowdelay).unwrap();
                    let rc1 = unsafe { opus_encoder_ctl(enc.raw.as_ptr(), OPUS_SET_BITRATE_REQUEST, bitrate) };
                    assert_eq!(rc1, OPUS_OK);
                    let rc2 = unsafe { opus_encoder_ctl(enc.raw.as_ptr(), OPUS_SET_COMPLEXITY_REQUEST, 10i32) };
                    assert_eq!(rc2, OPUS_OK);
                    let mut dec = OpusDecoder::new(48_000, ch).unwrap();
                    let mut pcm_in = vec![0.0f32; frame_size * ch];
                    let mut pkt = vec![0u8; 4000];
                    let mut pcm_out = vec![0.0f32; frame_size * ch];
                    let mut total_energy = 0.0f64;

                    for frame in 0..6usize {
                        for i in 0..frame_size {
                            let t = (frame * frame_size + i) as f32 / 48_000.0;
                            let s0 = (t * std::f32::consts::TAU * 330.0).sin() * 0.4
                                + (t * std::f32::consts::TAU * 990.0).sin() * 0.15
                                + (t * std::f32::consts::TAU * 2400.0).sin() * 0.08;
                            pcm_in[i * ch] = s0;
                            if ch == 2 {
                                let s1 = (t * std::f32::consts::TAU * 523.25).sin() * 0.35
                                    + (t * std::f32::consts::TAU * 1569.75).sin() * 0.12
                                    + (t * std::f32::consts::TAU * 3100.0).sin() * 0.08;
                                pcm_in[i * ch + 1] = s1;
                            }
                        }
                        let nbytes = enc.encode(&pcm_in, frame_size, &mut pkt).unwrap();
                        assert!(nbytes > 0, "ch={ch} frame_size={frame_size} bitrate={bitrate} frame={frame}");
                        let nsamples = dec.decode(&pkt[..nbytes], frame_size, &mut pcm_out).unwrap();
                        assert_eq!(
                            nsamples, frame_size,
                            "ch={ch} frame_size={frame_size} bitrate={bitrate} frame={frame}"
                        );
                        for (idx, &s) in pcm_out.iter().enumerate() {
                            assert!(
                                s.is_finite() && s.abs() <= 1.5,
                                "ch={ch} frame_size={frame_size} bitrate={bitrate} frame={frame} idx={idx} sample={s}"
                            );
                            total_energy += f64::from(s) * f64::from(s);
                        }
                    }
                    let mean_energy = total_energy / (6 * frame_size * ch) as f64;
                    assert!(
                        mean_energy > 0.005,
                        "ch={ch} frame_size={frame_size} bitrate={bitrate}: low energy {mean_energy}"
                    );
                }
            }
        }
    }
}
