use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let opus = manifest_dir.join("vendor").join("opus");
    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let target_features = std::env::var("CARGO_CFG_TARGET_FEATURE").unwrap_or_default();
    println!("cargo:rerun-if-env-changed=CFLAGS_x86_64_pc_windows_msvc");
    println!("cargo:rerun-if-env-changed=CFLAGS");
    let cflags_has_avx2 = ["CFLAGS_x86_64_pc_windows_msvc", "CFLAGS"]
        .into_iter()
        .filter_map(|k| std::env::var(k).ok())
        .any(|v| {
            let low = v.to_ascii_lowercase();
            low.contains("/arch:avx2") || low.contains("-mavx2")
        });
    let presume_avx2 = target_arch == "x86_64"
        && (target_features.split(',').any(|f| f == "avx2") || cflags_has_avx2);
    let is_msvc = target_env == "msvc";

    println!("cargo:rerun-if-changed=src/shim.c");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=vendor/opus/celt/mathops.h");
    println!("cargo:rerun-if-changed=vendor/opus/celt/stack_alloc.h");
    println!("cargo:rerun-if-changed=vendor/opus/celt/entdec.h");
    println!("cargo:rerun-if-changed=vendor/opus/celt/entdec.c");
    println!("cargo:rerun-if-changed=vendor/opus/celt/celt.h");
    println!("cargo:rerun-if-changed=vendor/opus/celt/celt_decoder.c");
    println!("cargo:rerun-if-changed=vendor/opus/celt/kiss_fft.c");
    println!("cargo:rerun-if-changed=vendor/opus/celt/mdct.c");
    println!("cargo:rerun-if-changed=vendor/opus/celt/vq.c");
    println!("cargo:rerun-if-changed=vendor/opus/celt/bands.c");
    println!("cargo:rerun-if-changed=vendor/opus/celt/celt.c");
    println!("cargo:rerun-if-changed=vendor/opus/celt/x86/pitch_sse.c");
    println!("cargo:rerun-if-changed=vendor/opus/src/opus_decoder.c");

    let common_sources: &[&str] = &[
        // CELT core
        "celt/bands.c",
        "celt/celt.c",
        "celt/celt_encoder.c",
        "celt/celt_decoder.c",
        "celt/cwrs.c",
        "celt/entcode.c",
        "celt/entdec.c",
        "celt/entenc.c",
        "celt/kiss_fft.c",
        "celt/laplace.c",
        "celt/mathops.c",
        "celt/mdct.c",
        "celt/modes.c",
        "celt/pitch.c",
        "celt/celt_lpc.c",
        "celt/quant_bands.c",
        "celt/rate.c",
        "celt/vq.c",
        // SILK core
        "silk/CNG.c",
        "silk/code_signs.c",
        "silk/init_decoder.c",
        "silk/decode_core.c",
        "silk/decode_frame.c",
        "silk/decode_parameters.c",
        "silk/decode_indices.c",
        "silk/decode_pulses.c",
        "silk/decoder_set_fs.c",
        "silk/dec_API.c",
        "silk/enc_API.c",
        "silk/encode_indices.c",
        "silk/encode_pulses.c",
        "silk/gain_quant.c",
        "silk/interpolate.c",
        "silk/LP_variable_cutoff.c",
        "silk/NLSF_decode.c",
        "silk/NSQ.c",
        "silk/NSQ_del_dec.c",
        "silk/PLC.c",
        "silk/shell_coder.c",
        "silk/tables_gain.c",
        "silk/tables_LTP.c",
        "silk/tables_NLSF_CB_NB_MB.c",
        "silk/tables_NLSF_CB_WB.c",
        "silk/tables_other.c",
        "silk/tables_pitch_lag.c",
        "silk/tables_pulses_per_block.c",
        "silk/VAD.c",
        "silk/control_audio_bandwidth.c",
        "silk/quant_LTP_gains.c",
        "silk/VQ_WMat_EC.c",
        "silk/HP_variable_cutoff.c",
        "silk/NLSF_encode.c",
        "silk/NLSF_VQ.c",
        "silk/NLSF_unpack.c",
        "silk/NLSF_del_dec_quant.c",
        "silk/process_NLSFs.c",
        "silk/stereo_LR_to_MS.c",
        "silk/stereo_MS_to_LR.c",
        "silk/check_control_input.c",
        "silk/control_SNR.c",
        "silk/init_encoder.c",
        "silk/control_codec.c",
        "silk/A2NLSF.c",
        "silk/ana_filt_bank_1.c",
        "silk/biquad_alt.c",
        "silk/bwexpander_32.c",
        "silk/bwexpander.c",
        "silk/debug.c",
        "silk/decode_pitch.c",
        "silk/inner_prod_aligned.c",
        "silk/lin2log.c",
        "silk/log2lin.c",
        "silk/LPC_analysis_filter.c",
        "silk/LPC_inv_pred_gain.c",
        "silk/table_LSF_cos.c",
        "silk/NLSF2A.c",
        "silk/NLSF_stabilize.c",
        "silk/NLSF_VQ_weights_laroia.c",
        "silk/pitch_est_tables.c",
        "silk/resampler.c",
        "silk/resampler_down2_3.c",
        "silk/resampler_down2.c",
        "silk/resampler_private_AR2.c",
        "silk/resampler_private_down_FIR.c",
        "silk/resampler_private_IIR_FIR.c",
        "silk/resampler_private_up2_HQ.c",
        "silk/resampler_rom.c",
        "silk/sigm_Q15.c",
        "silk/sort.c",
        "silk/sum_sqr_shift.c",
        "silk/stereo_decode_pred.c",
        "silk/stereo_encode_pred.c",
        "silk/stereo_find_predictor.c",
        "silk/stereo_quant_pred.c",
        "silk/LPC_fit.c",
        // SILK float
        "silk/float/apply_sine_window_FLP.c",
        "silk/float/corrMatrix_FLP.c",
        "silk/float/encode_frame_FLP.c",
        "silk/float/find_LPC_FLP.c",
        "silk/float/find_LTP_FLP.c",
        "silk/float/find_pitch_lags_FLP.c",
        "silk/float/find_pred_coefs_FLP.c",
        "silk/float/LPC_analysis_filter_FLP.c",
        "silk/float/LTP_analysis_filter_FLP.c",
        "silk/float/LTP_scale_ctrl_FLP.c",
        "silk/float/noise_shape_analysis_FLP.c",
        "silk/float/process_gains_FLP.c",
        "silk/float/regularize_correlations_FLP.c",
        "silk/float/residual_energy_FLP.c",
        "silk/float/warped_autocorrelation_FLP.c",
        "silk/float/wrappers_FLP.c",
        "silk/float/autocorrelation_FLP.c",
        "silk/float/burg_modified_FLP.c",
        "silk/float/bwexpander_FLP.c",
        "silk/float/energy_FLP.c",
        "silk/float/inner_product_FLP.c",
        "silk/float/k2a_FLP.c",
        "silk/float/LPC_inv_pred_gain_FLP.c",
        "silk/float/pitch_analysis_core_FLP.c",
        "silk/float/scale_copy_vector_FLP.c",
        "silk/float/scale_vector_FLP.c",
        "silk/float/schur_FLP.c",
        "silk/float/sort_FLP.c",
        // Opus top-level + float analysis
        "src/opus.c",
        "src/opus_decoder.c",
        "src/opus_encoder.c",
        "src/extensions.c",
        "src/opus_multistream.c",
        "src/opus_multistream_encoder.c",
        "src/opus_multistream_decoder.c",
        "src/repacketizer.c",
        "src/opus_projection_encoder.c",
        "src/opus_projection_decoder.c",
        "src/mapping_matrix.c",
        "src/analysis.c",
        "src/mlp.c",
        "src/mlp_data.c",
    ];

    let x86_rtcd_and_sse: &[&str] = &[
        "celt/x86/x86cpu.c",
        "celt/x86/x86_celt_map.c",
        "celt/x86/pitch_sse.c",
        "celt/x86/pitch_sse2.c",
        "celt/x86/vq_sse2.c",
        "celt/x86/celt_lpc_sse4_1.c",
        "celt/x86/pitch_sse4_1.c",
        "silk/x86/x86_silk_map.c",
        "silk/x86/NSQ_sse4_1.c",
        "silk/x86/NSQ_del_dec_sse4_1.c",
        "silk/x86/VAD_sse4_1.c",
        "silk/x86/VQ_WMat_EC_sse4_1.c",
    ];

    let x86_avx2: &[&str] = &[
        "celt/x86/pitch_avx.c",
        "silk/x86/NSQ_del_dec_avx2.c",
        "silk/float/x86/inner_product_FLP_avx2.c",
    ];

    let configure_common = |b: &mut cc::Build| {
        b.include(opus.join("include"))
            .include(opus.join("celt"))
            .include(opus.join("silk"))
            .include(opus.join("silk").join("float"))
            .include(&opus)
            .define("OPUS_BUILD", "1")
            .define("FLOATING_POINT", "1")
            .define("FLOAT_APPROX", "1")
            .define("VIVIVI_TLS_PSEUDOSTACK", "1")
            .define("HAVE_LRINTF", "1")
            .define("HAVE_LRINT", "1")
            .define("PACKAGE_VERSION", "\"1.5.2\"")
            .warnings(false);
        if is_msvc {
            b.flag("/O2").flag("/Oi").flag("/Ot").flag("/Gy").flag("/Ob3").flag("/GS-").flag("/fp:fast");
        } else {
            b.opt_level(3);
        }
        if target_arch == "x86_64" {
            b.define("OPUS_HAVE_RTCD", "1")
                .define("OPUS_X86_MAY_HAVE_SSE", "1")
                .define("OPUS_X86_MAY_HAVE_SSE2", "1")
                .define("OPUS_X86_MAY_HAVE_SSE4_1", "1")
                .define("OPUS_X86_MAY_HAVE_AVX", "1")
                .define("OPUS_X86_MAY_HAVE_AVX2", "1")
                .define("OPUS_X86_PRESUME_SSE", "1")
                .define("OPUS_X86_PRESUME_SSE2", "1");
            if presume_avx2 {
                b.define("OPUS_X86_PRESUME_SSE4_1", "1")
                    .define("OPUS_X86_PRESUME_AVX", "1")
                    .define("OPUS_X86_PRESUME_AVX2", "1");
                if is_msvc {
                    b.flag("/arch:AVX2");
                } else {
                    b.flag("-mavx2").flag("-mfma");
                }
            }
        }
    };

    let mut base = cc::Build::new();
    configure_common(&mut base);
    base.file(manifest_dir.join("src").join("shim.c"));
    for rel in common_sources {
        base.file(opus.join(rel));
    }
    if target_arch == "x86_64" {
        for rel in x86_rtcd_and_sse {
            if !presume_avx2 && !is_msvc && rel.contains("sse4_1") {
                continue;
            }
            base.file(opus.join(rel));
        }
        if presume_avx2 {
            for rel in x86_avx2 {
                base.file(opus.join(rel));
            }
        }
    }
    base.compile("vivivi_opus_base");

    if target_arch == "x86_64" && !presume_avx2 {
        if !is_msvc {
            let mut sse41 = cc::Build::new();
            configure_common(&mut sse41);
            sse41.flag("-msse4.1");
            for rel in x86_rtcd_and_sse.iter().filter(|r| r.contains("sse4_1")) {
                sse41.file(opus.join(rel));
            }
            sse41.compile("vivivi_opus_sse41");
        }
        let mut avx2 = cc::Build::new();
        configure_common(&mut avx2);
        if is_msvc {
            avx2.flag("/arch:AVX2");
        } else {
            avx2.flag("-mavx2").flag("-mfma");
        }
        for rel in x86_avx2 {
            avx2.file(opus.join(rel));
        }
        avx2.compile("vivivi_opus_avx2");
    }
}
