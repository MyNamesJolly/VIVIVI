# VIVIVI (MyNamesJolly Performance Fork — Wave 21)

A heavily optimized fork of [VIctory](https://github.com/Marvisak/VIctory) / [larp](https://github.com/gamingwithhomie/larp), a compatibility layer that runs an Xbox Series title natively on Windows from files the user supplies.

**This repository contains no game files, code, or assets.** You need your own copy of the game. It is not affiliated with or endorsed by the game's developer or publisher.

> **Current Build:** **Wave 21 (`release-max` Fat-LTO, `x86-64-v3`)** — lossless CPU, RT, descriptor/barrier, and shader-compiler overhaul combining Waves 18–21 with all 6 verified `_re` reverse-engineering leads (`VIVIVI_OPT_RT_BATCH_READ`, `VIVIVI_RT_COLLECTOR_ENTITY_PREFETCH`, `VIVIVI_SHADER_PACK_MEM`, `VIVIVI_OPT_OWNED_DIFF`, `VIVIVI_CONSTRAINED_NOTIFY`, live `When::Now` settings), `VIVIVI_TTAS_SPINFIX`, `VIVIVI_OPT_FENCE_WAIT`, `VIVIVI_OPT_REUSE_FAST`, `VIVIVI_OPT_BARRIER_STACK`, anti-crackle audio (Wave 20), and opt-in SM 5.1 MVFG frame gen. **3× 60s City benchmark:** median **`26.71 → 22.95 ms`** (`43.6 fps`, **`-14.1%`**), p95 **`33.74 → 27.77 ms`**, p99 **`40.63 → 30.00 ms`** (`-10.63 ms`), frames `>35 ms` **`54 → 3`** (**`-94.4%`**), **16/16 consecutive City runs clean (`0` errors)**. **3× 60s Porch:** p99 **`38.13 → 31.79 ms`**, `>35 ms` **`39 → 12`** (**`-69.2%`**). Zero loss of visual or audio fidelity.

---

## Measured Performance (Waves 12 → 21)

### Wave 21 Final Verification (`3× 60s` each, `1920x1080`, default flags, zero fidelity loss)
| Scene | Build | Median (FPS) | p95 | p99 | `>35 ms` | `>50 ms` | Card | Stability |
|---|---|---:|---:|---:|---:|---:|---:|---|
| **City** | Wave 21 Base | `26.71 ms` (`37.4`) | `33.74 ms` | `40.63 ms` | `54` | `11` | `21.15 ms` | 1/3 `0x887A0007` |
| **City** | **Wave 21 Final** | **`22.95 ms` (`43.6`, `-14.1%`)** | **`27.77 ms`** | **`30.00 ms`** | **`3` (`-94.4%`)** | **`1`** | **`20.02 ms`** | **0/3 (`16/16` clean, `0` err)** |
| **Porch** | Wave 21 Base | `23.96 ms` (`41.7`) | `29.58 ms` | `38.13 ms` | `39` | `5` | `22.43 ms` | `0` err |
| **Porch** | **Wave 21 Final** | **`23.78 ms` (`42.1`)** | **`28.64 ms`** | **`31.79 ms`** | **`12` (`-69.2%`)** | **`1`** | **`21.68 ms`** | **`0` err** |

### Test Rig & Settings
| Component | Specification |
|---|---|
| **CPU** | AMD Ryzen 5 5600 (6C / 12T) |
| **GPU** | AMD Radeon RX 6800 XT (RDNA 2, 16 GB VRAM, ReBAR, driver `32.0.21045.35002`) |
| **RAM** | 32 GB DDR4 |
| **Display / Upscaler** | `1920x1080`, **FSR `4.1.2` Native AA** (`1920x1072 → 1920x1080`; `VIVIVI_FSR_VERSION=3.1` optional), **HDR10** verified (`R10G10B10A2` PQ/P2020) |
| **Profile** | `series-x`, `release-max` + fat-LTO + PGO (`x86-64-v3`) |
| **Build Errors** | `0` errors, **`97/97` replacement shaders active (`usable=97 refused=0`)** |
| **Warm World Load** | `~36–41 s` (zero shader-cache invalidation across Waves 11.1 → 17) |

### Porch Benchmark (`1920x1080`, 60 FPS Cap, FSR Native AA, DoF Off, `6,400–6,550` Draws)
| Run | Mode | Median (FPS) | p95 | p99 | p99.9 | Key Notes |
|---|---|---:|---:|---:|---:|---|
| **Wave 12** (`w12-cardtimes`) | `CARD_TIMES=1` | `26.51 ms` (`37.72`) | `28.96 ms` | `30.34 ms` | `32.02 ms` | gfx `22.29 ms`, frame wait `4.24 ms`, `FEED_DIRECT` `54 us` |
| **Wave 13** (`w13-porch-cardtimes`) | `CARD_TIMES=1` | **`23.23 ms` (`43.04`)** | **`25.55 ms`** | `26.73 ms` | **`27.57 ms`** | **`+5.32 fps`, `-4.45 ms` p99.9**, gfx `21.62 ms`, wait `1.13 ms`, `FEED_DIRECT` `82 us` |
| **Wave 14A** (`w14a-porch-cardtimes-v2`) | `CARD_TIMES=1` | `23.75 ms` (`42.10`) | `26.25 ms` | `27.62 ms` | `29.69 ms` | gfx **`21.52 ms`**; 10 active Porch rebuilt compute shaders (`-0.256 ms/f` across 9 visible) |
| **Wave 15** (`w15-record-ct`) | `CARD_TIMES=1` | `23.41 ms` (`42.72`) | `25.92 ms` | `27.19 ms` | `64.55 ms` | `not yet sent 0.679 → 0.000 ms`, `copy queue wait 0.179 → 0.120 ms`, `title_cpu_ms 213.35 ms`, `10,891` transient lists |
| **Wave 16** (`w16-record-ct`) | `CARD_TIMES=1` | `23.42 ms` (`41.41` avg) | `27.98 ms` | **`26.76 ms`** | **`44.03 ms`** | **`title_cpu_ms 213.35 → 204.64 ms (-4.1%, p99 -4.6%)`**, `ours` `-3.0%`, `transient lists -17.2% (9,023)`, `z_framewait -58.6%`, `present -31.4%`, FSR `4.1.2` |
| **Wave 17** (`w17c-record-ct` / `w17b-nohooks` A/B) | `CARD_TIMES=1` | `25.24 ms`* (`w17b` `23.60 ms`) | `31.56 ms`* | `39.64 ms`* | — | `z_cardbefore -98.3%`, `FEED_DIRECT 65→20 us (-69%)`, `vivivi-gameinput -57.9%`, `vivivi-reaper -13.0%`, **12/12 Wave 17D hooks `-7.23 ms/f` `title_cpu_ms` vs `nohooks`** *(note: bg `ffmpeg` ~10 threads spiked `ct` tail & `b1`)* |
| **Wave 13** (`w13-porch-bench`) | Uninstrumented | `22.73 ms` (`44.00`) | `24.84 ms` | `25.97 ms` | `26.81 ms` | `0` errors, `usable=86 refused=0` |
| **Wave 14A** (`w14a-porch-bench`) | Uninstrumented | **`22.53 ms` (`44.39`)** | `25.07 ms` | `26.49 ms` | `28.72 ms` | `0` errors, `usable=97 refused=0` |
| **Wave 15** (`w15-record-bench-1/-2`) | Uninstrumented | `22.74 / 23.00 ms` (`41.96` avg) | `28.45–28.50 ms` | `26.33–27.03 ms` | `44.48–46.86 ms` | `oCPU 11.32 / 11.48 ms`, `dstorage 1.12 / 0.74 ms/f`, `0` errors |
| **Wave 16** (`w16-record-bench-1/-2`) | Uninstrumented | `22.91 / 23.10 ms` (`41.71` avg) | `27.75–28.32 ms` | `26.34–27.07 ms` | `52.72–53.46 ms` | **`dstorage 0.51 / 0.50 ms/f (-54% / -32%)`**, `title_top_ms -3.0%`, 7/7 Wave 16D detours active, HDR10 verified, `0` errors |
| **Wave 17** (`w17c-record-bench-1/-2`) | Uninstrumented | `24.90* / 23.54 ms` | `27.42* / 26.01 ms` | `28.59* / 27.72 ms` | — | **`vivivi-land -12.2% / -18.7%`**, **`vivivi-reaper -30.5% / -23.3%`**, **`execute_ms -5.2% / -19.7%`**, **`z_queue -24.6%` (`b2`)**, **`vivivi-gameinput -55.5% / -47.4%`**, **`vivivi-apu -37.9%/-40.4%` (`b1`) & `-21.0%/-29.4%` (`b2`)**, **`vivivi-dsp -28.5% / -69.8%`**, `0` errors *(bg `ffmpeg` affected `b1` wall time)* |

**Wave 14A per-shader GPU wins on RX 6800 XT (4-interval steady median, `w13` → `w14a-v2`):**
- `776d835da5ffa646` (#1 compute shader): `0.883 → 0.788 ms` (**`-0.095 ms`, `-10.8%`**) + city twin `87df99711607dd60`
- `8cb27ccf2d50c606`: `0.205 → 0.161 ms` (**`-0.044 ms`, `-21.5%`**)
- `940c2635dc1312f4`: `0.229 → 0.191 ms` (**`-0.038 ms`, `-16.6%`**)
- `2dc364df5d3278b8`: `0.309 → 0.281 ms` (**`-0.028 ms`, `-9.1%`**)
- `f0c91b4d2578f5bf` (`WaveSize(64)`): `0.148 → 0.121 ms` (**`-0.027 ms`, `-18.2%`**)
- `230256e20bfd61ab`: `0.171 → 0.160 ms` (**`-0.011 ms`, `-6.7%`**)
- `46539424133f9b74`: `0.117 → 0.110 ms` (**`-0.007 ms`, `-6.0%`**)
- `a53a7977fe762268`: `0.132 → 0.127 ms` (**`-0.005 ms`, `-3.4%`**)
- `982f3cccd5c04294`: `0.126 → 0.125 ms` (**`-0.001 ms`, `-0.8%`**)
- `3d547602bdedb4eb`: `0.114 → <0.110 ms` *(dropped off top list)*

### Live City Driving (`1920x1080`, 30 FPS Cap, FSR 3.1.6 Native AA)
| Run | Steady Frames | Draws (Avg / Max) | Avg FPS (ms) | Median | 1% Low | 0.1% Low | `>40 ms` | `>50 ms` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| **Wave 16** (`live city drive`, FSR `4.1.2`) | `5,283` | `8,822` avg | — | — | p99 **`36.03 ms`** | p99.9 **`39.91 ms`** | **`99.91% <= 40 ms`** (`5`f) | `ours_cpu 24.00→22.09 ms (-8.0%)`, `apu -11.1%`, `dstorage -6.6%` |
| **Wave 12** (`live drive`) | — | — | **`29.87`** | **`33.34 ms`** | p99 `38.41 ms` | p99.9 `43.36 ms` | **`99.5% <= 40 ms`** | `texmake 0.00 ms`, `card_busy 25.45 ms` med |
| **Wave 11** (`prev`) | `6,481` | `9,278` / `28,160` | `29.77` (`33.59 ms`) | `33.33 ms` | `25.27` (`39.57 ms`) | `21.07` (`47.45 ms`) | `8.3 / 1k` | `3` (max `138.2 ms`) |
| **Wave 11.1 — Short Drive** | `2,911` | `8,905` / `17,088` | **`29.97` (`33.37 ms`)** | `33.33 ms` | **`28.47` (`35.13 ms`)** | **`24.72` (`40.46 ms`)** | **`1.4 / 1k`** | **`0`** (max `49.8 ms`) |
| **Wave 11.1 — 6.3-min Drive (All)** | `10,819` | `8,255` / `16,192` | **`29.44` (`33.96 ms`)** | `33.36 ms` | `22.64` (`44.17 ms`) | `18.90` (`52.92 ms`) | `27.9 / 1k` | `1.7 / 1k` (`18`f) |
| **Wave 11.1 — Heavy (`>=7k` draws)** | `8,747` | `8,813` / `16,192` | `29.44` (`33.97 ms`) | `33.37 ms` | `22.44` (`44.56 ms`) | `19.07` (`52.44 ms`) | `33.4 / 1k` | `1.7 / 1k` (`15`f) |
| **Wave 11.1 — Ultra (`>=9k` draws)** | `3,685` | `9,926` / `16,192` | `29.29` (`34.14 ms`) | `33.39 ms` | `22.24` (`44.95 ms`) | `19.20` (`52.07 ms`) | `39.3 / 1k` | `1.6 / 1k` (`6`f) |

**Key live-drive improvements (Wave 11 → Wave 12):**
- World-entry texture backlog (`entry-60 z_texsend`): **`21.59 ms` → `0.69 ms` (`31×` faster)** — eliminates the 1–2 s black-prop delay on initial save load.
- Mid-drive `texmake` stalls (Wave 12): **`0.00 ms`** via `take_paced` `max_unmade` cap; `card_busy` `25.45 ms` med under 30 FPS cap.
- Steady page faults / frame (Wave 11.1): **`327.6` → `102.3` avg (`-69%`), `53,018` → `5,853` max (`-89%`)** (`1.0` median in the 6.3-min drive).
- Readback sync stalls (`card_ms`): **`0.00 ms` avg, `0.6 ms` max** across all `11,069` frames.

---

## Major Changes (Waves 1–17)

### Wave 17 — 12 Native Game CPU Detours/Patches, Passive `heapfeed` Locks, Opus/APU/GameInput/DStorage Cuts & Host/Descriptor Batching
- **Wave 17A (`gameinput/sdl.rs`, `gameinput/stats.rs`, `vivivi-opus`, `apu.rs`, `dstorage.rs`):** adaptive SDL polling (`4 ms` active / `32 ms` idle, skip `SDL_UpdateGamepads` with 0 pads, `rumble_dirty` atomic) + `DEBUG`-gated stats (`-47%` to `-58%` `vivivi-gameinput`); inlined Opus range decoder fast paths + 4-byte `_byteswap_ulong` refill, non-variadic `celt_decoder_set_frame_params`, gated `CELT_GET_MODE`, AVX2+FMA `mdct.c` pre-rotate / `vq.c` normalize / `kiss_fft.c` butterflies; specialized APU `Converter::run` + pitch-1.0 zero-extra-copy fast path (`-21%` to `-40%` `vivivi-apu`); direct uncompressed DirectStorage reads (bounce fallback on `1784`/`998`) + hoisted `is_cached()`.
- **Wave 17B (`heapfeed.rs`, `draw.rs`, `pipeline.rs`, `barriers.rs`, `descriptor/stage.rs`, `descriptor.rs`):** passive `PaddedStripeLock::wait_until_unlocked()` with `WakeByAddressAll`, `256`-iter spin, and `COARSE_COUNT=2048` (64 MiB wrap; `FEED_DIRECT` **`-45%` to `-69%`**); `Built::bytes_mask` unlocking incremental AVX2 carry with static fed-heap `BYTES` views; cached `pipeline_flags: u8` on `draw::State`; 1-entry `last_copy` cache in `barriers.rs`; batched `stage::sweep()` and single `WAITING.lock()` in `descriptor::make_waiting()`. *(Reverted inline `TargetViewCache` after Porch caught 1.2 KB `State` bloat hurting `z_queue_ms`/`vivivi-land`.)*
- **Wave 17C (`host.rs`, `list.rs`, `slotfree.rs`, `texevents.rs`, `resource.rs`, `allocators.rs`):** skip `Touch::of` when `COMPUTE` inactive `>60f`; `Batch::declared_writes` dedup + `declared_list` reuse + overlap-only flush + MRU cache (`z_cardbefore_ms -98.5%`, `execute_ms -2.8% to -19.7%`); coalesced `HostTexture::stated_batch`; atomic `allocators::leases_taken`; `slotfree` & `list::recycle_flights` (`overflow_states`) reaper offloads; `texevents::take_paced` + `LAST_SENT_GEN` skip + `tried_batch` + `unmark_due`; zero-clone `pre_storage.append`; `HostList` atomic fast-skips; shrunk `BatchCom` to true COM drops with `BELOW_NORMAL` `vivivi-reaper` and restored gated `sweep()`/`linger_send()`/`slotfree::send()`. *(Reverted `vivivi-housekeep` per-submit thread and `list::detach_parts` `FastMap` after Porch verification.)*
- **Wave 17D (`vivivi-game/src/hooks.rs`, `apps/vivivi/src/hooks.rs`, `apps/vivivi/src/run.rs`):** 12 PE-verified native game CPU detours/patches (`G1` EBU R128 loudness ring, `G2a/b/c` `sinf`/`exp2f`/`log2f` CRT thunks, `G3` `tzcnt` job-edge bitset, `G4` AVX2 8-plane frustum culler, `G5` SSE2 SwissTable sweep, `G6` AVX2 7-plane bit-sliced decrementer, `G7` register-only fractional comb IIR, `G8a/b` 2× MPMC `xchg→mov`, `G9` AVX2 `u32` hash lookup), gated by `VIVIVI_OPT_GAME_HOOKS && VIVIVI_W17_HOOKS` with per-hook `VIVIVI_W17_G1..G9` toggles (**`-7.23 ms/f`** `title_cpu_ms` vs `VIVIVI_W17_HOOKS=0`).
- **Config (`play.cmd`):** restored all 5 Wave 14A DXILs (`usable=97`), reverted temporary `VIVIVI_ANISOTROPY=16`, and set `VIVIVI_PHASE_ORDER=1,81,25,11,78` for downtown driving (`phase 81` finished last in 41% of heavy frames).

### Wave 16 — 7 Native Game CPU Detours, C `liblz4`, Opus AVX2/TLS, Single-Pass Descriptors & Incremental Table Carry
- **Wave 16A (`ahead.rs`, `dstorage.rs`, `dstorage/ahead.rs`, `vivivi-opus`, `apu.rs`):** restored C `liblz4` (`lz4::block::decompress_to_buffer`) fixing Wave 15's `dstorage` regression (`-32%` to `-54%` 6-worker `dstorage` CPU); pre-resolved unpack-ahead records outside scheduler lock + lock-free counting `cached_hint` + inline `FxHashMap` + monotonic `can_coalesce_span` + stack batch arrays; replaced Opus `USE_ALLOCA` with a 128 KiB 32B-aligned TLS pseudostack + `/Gy /Ob3 /GS-` + SSE4.1 `celt_exp2` + AVX2+FMA CELT (`kf_bfly2/4/5`, `clt_mdct_backward_c`, `denormalise_bands`, `comb_filter_const_c`); flat `Vec<f32>` APU resampler + `pitch==1.0` bulk fast path + AVX2 8-frame stereo deinterleave.
- **Wave 16B (`descriptor/stage.rs`, `descriptor.rs`, `descriptor/host.rs`, `texevents.rs`):** single-pass `stage::take_or_quick` + `Taken::slot()`, 2-lane `carried_words` hash, `Apart<AtomicU64>` for `SEQ`/`MOVED`, `Box<Framed>`, `host::make_resolved` (single `shadow::found()`), fast `host::fed_bytes`, optimistic lock-free `HostHeap::make_from` pre-check, `has_kept` bitset, fused `view_stride_kind_and_null`, 16 KiB `DynamicSlots` bitset + `free_blocks`, hoisted `copy_simple` `shader_slot`, and lock-free counting `texevents::ShownFilter`.
- **Wave 16C (`draw.rs`, `host.rs`):** `records_diff_mask_avx2` incremental CBV/table carry (`10,891 → 9,023` transient lists built, `-17.2%`), `Seen::ready_synced`, skipped `CONSTANTS_IN_HEAP` in `Retaken`, stack `[u32; 64]` `user_data` + `u64` presence bitmask, `HadWords::Inline([u32; 32], u8)`, boxed `ListsScratch` pointer swap, `State::root_uav` via `self.single` (`SINGLES_AT_ONCE=64`), removed redundant `WHOLE` mutex+map, and non-RMW `HostList` epoch increments.
- **Wave 16D (`vivivi-game/src/hooks.rs`, `apps/vivivi/src/hooks.rs`, `apps/vivivi/src/run.rs`):** 7 new PE-verified native Rust/AVX2 game detours (`VIVIVI_W16_HOOKS`, default ON; individual `VIVIVI_W16_H1..H7` bisect toggles): Test-Before-Lock scene/LOD update (`0x02628250`), collapsed TLS scale + branchless SIMD LOD math (`0x05579ce0`), register-only 2-stage K-weighting biquad (`0x04e5f5e0`), cached Granlund-Montgomery 64-bit `div` + deduplicated ECS lookup (`0x00086d80`), fused 4-fn read-only predicate leaf (`0x04ec80c0`), TLS + AVX2 `f32 -> i16` PCM (`0x04e64b10`), and inlined Vyukov MPMC pop with `pause` (`0x04d9d9f0`).

### Wave 15 — `x86-64-v3`, `heapfeed`/`draw`/DSP/Texture/XMA, GPU-Bubble Cuts & RTGI `precise` Restoration
- **Build & Memory (`config.toml`, `ahead.rs`, `heapfeed.rs`, `heap_events.rs`, `safecopy.rs`):** `-C target-cpu=x86-64-v3`, `/O2 /Oi /Ot /Gy /arch:AVX2`, `lz4_flex` in `ahead::decode`, zero-bitset 256-coarse-lock `heapfeed` (`8 MiB` wrap, fused `TLS_COUNTS`, `FEED_DIRECT` `85 → 52 us`), `TransientRetired` upload deduplication (`VIVIVI_HEAP_CHECK=1`: 58/58 `0` diffs), and 64 B Zen 3 WC-aligned `safecopy.rs`.
- **Render Workers & GPU Bubbles (`descriptor.rs`, `draw.rs`, `resource.rs`, `barriers.rs`, `copyback.rs`, `host.rs`, `queue.rs`, `perf_flags.rs`, `rt.rs`):** `Heap::index` `DIV -> SHR`, 12 KiB 2-way `shape_number` cache, lock-free `OnceLock<Made>` + zero-`Arc`-clone barriers, CBV fed-heap fast cache, `execute_indirect` `find_ref`, `BUILT_KEEP_BYTES=64 KiB`, dropped `SYNC_ALL` from `barriers::around` & `depth_written`, batched enhanced buffer/texture readback barriers, `COPIES_FIRST`/`COPY_SIGNAL_EARLY` default ON + hoisted copy-queue sends + inline small compute copies, post-execute `linger_send`, high-res waitable timer in `queue::watch_values`, and `VIVIVI_RT_COUNTERS_ON_CARD=1` default ON (`a submission not yet sent 0.679 → 0.000 ms`, `copy queue wait -33% to -61%`, `oCPU -14.7%`).
- **Hooks, DSP, Texture & XMA (`hooks.rs`, `dsp.rs`, `texture.rs`, `xma.rs`):** branchless 2×-interleaved AVX2+FMA Mode 0 `vbap_find_tri` (10k-trial bit-exact test) + inlined MRU cache + install-time AVX2 dispatch; 64 B aligned sparse zero-partition DSP convolution + half-loop RFFT/IRFFT; 4/8-row L1 micro-tile texture detiling + shift/mask addressing; fused AVX2 XMA FFT + single-call dequant loop.
- **RT Reflections & Lighting Audit (`shaders/replace`):** verified TLAS/BLAS, refits, rehydrate cache (`46%–81%` hit rate), instance masks, and `RayQuery` lowering are 100% healthy with zero dropped rays or quality caps; restored **3,475 `precise` lines** across all **22** RTGI / ScreenProbes / IrradianceCache / VBuffer shaders and added `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES` to `trace_shadow_rays.hlsli:623,625`.

### Wave 14A — Heavy GPU Native HLSL Compute Shader Rebuilds
- Rebuilt 15 of the heaviest unreplaced compute shaders into native SM 6.6 HLSL via `dxil-spirv` + `spirv-cross` + DXC `-O3` (`ResourceDescriptorHeap` & raw `t252`/`t253` restoration, `Load2/Load3/Load4` coalescing, promoted narrowed RMW `RWTexture<float>` → `<float4>`, `[WaveSize(64)]` on `f0c91b4d`, stripped `precise` & legacy muls).
- Every candidate was GPU-verified with `v2diff` on the RX 6800 XT and live Porch screenshots; kept **11 winning shaders** (`-0.256 ms/frame` across 9 visible Porch passes + `3d547602` off top list + city twin `87df9971`) and pruned 4 slower candidates (`39f0e9ae`, `44dfb4c9`, `57724872`, `34fb51b8`). Zero shader-cache invalidation, zero visual artifacts.

### Wave 13 — 19 Native Game Hooks/Patches, CPU/DSP/Hitch Overhaul & 19 Shader Optimizations
- **Track 13A (`apps/vivivi`, `crates/vivivi-game`):** VBAP v2 (32-slot aligned cache, MRU slot-0 fast path, 2× unroll + hoisted AVX2 accum) plus **14 `GO` detours and 5 in-place byte patches** across audio (9: `mix_zero`/resampler `vmovntps->vmovaps`, AVX2 Block-8 DF-I & `f64` TDF-II biquads, Kogge-Stone envelope/1-pole IIR, AVX2 4-knot Bezier, branchless `u32` bsearch, inline 22-tap delay quantize), jobs (5: AVX2 zero-skip scheduler, fast-mod tracker insert, 43 B TTAS spinlock, SwissTable miss fast path, `prefetchnta->t0` + null guard), and small helpers (5: 15 B IEEE-754 `log2f`, pow2 bump alloc, AVX2 sparse page release/hash clear/tagged-ptr filter).
- **Track 13B (`safecopy`, `heapfeed`, `dsp`, `draw`, `stage`, `host`, `barriers`):** rewritten AVX2 in-place reader; diagnostics-gated `heapfeed` counters (512 batch) + 32 KiB hierarchical coarse locks (`COARSE_SHIFT=6`, 128 locks in L1D; `FEED_DIRECT` lock wait `82 us` med); tile-major `[32][P][64]` DSP convolution + fused AVX2 FFT stages; 32 B `CompactRecords` + read-only AVX2 carry fast path + hoisted scratch + COM reaper offload; hard 3 ms `z_texsend` budget clamp; `LAYOUT_DEPTH_STENCIL_READ` barrier sync/access fix.
- **Track 13C (`shaders/replace`):** cleaned dead write-only `groupshared` & multi-`RayQuery` state across 12 RT shaders, hoisted `uvScale`/handles/`spvTextureSize` in 6× `6d7fe774` twins, and switched `2561af95` to native RDNA 2 `[WaveSize(64)]` removing all 7 barriers (`-8,772 B` DXIL, all 19 validated).

### Wave 12 (+ Live `heat_haze` Toggle)
- **CPU & streaming:** 8,192 × 512 B cache-line-aligned futex `PaddedStripeLock`, asymmetric epoch `CARDS_OWN` via `FlushProcessWriteBuffers()`, adjacent `.dat` read coalescing (`<=16` reqs / `<=512 KiB` span / `<=64 KiB` gap), 2-hit `ChunkCache` admission filter, `take_paced` `max_unmade` cap eliminating mid-drive `texmake` bursts, and zero-Arc/TLS descriptor fast paths.
- **Native game hooks:** AVX2 8-wide SoA VBAP, AVX2+FMA 36-ch Ambisonics matvec, and fast-mod/inline Murmur3 hash lookups.
- **GPU & HDR10:** full DoF skip (`depth_of_field = off`) + clean resolve twin swaps, live `heat_haze = off` toggle in `settings.ini`, narrowed `barriers::around` post-copy sync/access, and HDR10 `R10G10B10A2` game-plane promotion + premultiplied-alpha PQ UI blending (`VIVIVI_HDR=1`).

### Wave 11.1 — Fidelity & Streaming-Smoothness Hotfix
- **Close-range ground shadow fix (all 36 shadow replacement shaders):** restored exact IEEE `precise` math and helpers across `191ecaed66eea3b1.compute.hlsl` (keeping `[WaveSize(64)]`) and 35 RT shadow shaders (4 `CS_RTDistantShadowTrace*`, 20 `RTShadowTrace32*`, 11 local-light RT shadow shaders) while preserving `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES` and Wave 7A `TMin` clamps (plus matching `TMin` clamp on `17829ac71aab4e8d.compute.hlsl`). Recompiled all 36 DXILs (`usable=86 refused=0`) at `0.00 ms` measured GPU cost.
- **Instant prop textures on save load:** converted `mips::OPS`, `mips::PENDING_REMAKES`, and `texevents::Queue::mirrors` from `Vec::split_off` to `VecDeque` `O(k)` front drains; replaced `mips::ahead`'s `1 ms` sleep with light `yield_now()` above 256 backlog; added adaptive loading-screen (`LAST_FRAME_SUBS <= 4`) and catch-up upload budgets in `host.rs`.
- **Page-fault storm fix:** capped `ChunkCache::MAX_ENTRY` in `dstorage/ahead.rs` at `256 KiB` (below mimalloc's `512 KiB` OS-alloc cutoff) and defaulted `VIVIVI_DSTORAGE_AHEAD_CACHE_MB=64` so cache churn stays inside warm RAM slabs.
- **Landing & reaper efficiency:** split `descriptor::stage::end_batch` into `take_ready()` inside `floor::locks()` + `let_go_batch()` outside, and drained `copies_held` / `wrote` / `open_uses` Arcs into pre-sized flat `BatchCom` vectors via `.drain(..)` to keep `HostList` capacities warm while offloading `Arc::drop` to `vivivi-reaper`.

### Waves 1–11 — Architecture, CPU, GPU, Audio & Streaming
- **Rendering & D3D12 submission:** `cmdbuf_pool_init` detour raises command-buffer chunk count `216 -> 448` (`-96%` max chunk wait); lock-free `HostList` recording fields & single-owner `ListCell`; single-pass `stage::take_or_quick`; `set_targets`/`set_heaps` dedup; zero-count draw skips; independent COPY (SDMA) queue for immutable texture readbacks (`+16 MiB` CPU cache); `VIVIVI_FED_GPU_UPLOAD=1` ReBAR direct write for the fed graphics heap; dedicated RT scratch heaps; VRAM-budgeted static BLAS rehydrate cache (`2 GiB`); 16-slot deadlock-safe `VIVIVI_PHASE_ORDER` prioritizing lighting, shadows, water, and downtown g-buffer phases.
- **Title-code fast paths (native Rust/AVX2 hooks):** `job_pool` atomic CAS + `WaitOnAddress` worker wake/wait; `fn_50A1190` `O(N)` flat hash dedup merge; `fn_03e1f540` 64-bit `tzcnt`/`blsr` sparse-bitset scan; `rdev_fence_wait_q` `WaitOnAddress`; `strm_remove_q` map-section pinning.
- **Memory & DirectStorage:** unbuffered NVMe reads (`VIVIVI_DSTORAGE_UNBUFFERED=1`) with per-read file handles (`VIVIVI_DSTORAGE_OWN_HANDLES=1`), FIFO dispatch, 16-shard tracking, 64 MiB 16-shard compressed-chunk LRU (`<256 KiB` entries), unpacked store support (`VIVIVI_DSTORAGE_AHEAD`), MSVC `/arch:AVX2+BMI2` on `libzstd` and C `liblz4`, `768 MiB` large-order-preserving pager hot pool, `D3D12MA::BlockVector::Free` priority-floor fix, and background-thread soft CPU-sets on 6C/12T.
- **Shader translator (`vivivi-shader`) & RX 6000 (RDNA 2):** lossless DXIL codegen optimizations (smem 4-dword coalescing, LDS `base+k`, cold `URem`, native `Ubfe`/`Ibfe` & int min/max, `med3` clamp, `mbcnt(-1)`, RayQuery miss gating & paired `ORD`, half unpack/`pow2`/reassoc/CSE), `VIVIVI_F16_SHORT` / `VIVIVI_F16_HALF_OPS`, `VIVIVI_SHADER_SEM`, `VIVIVI_SHADER_SATMUL`, `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES`, `heap_first_lane` / `heap_nonuniform` AMD crash fixes, and FSR `3.1.6` Native AA override (avoids FSR 4.1.2 emulated FP8 cost on RDNA 2: `~0.4 ms` vs `~3.9 ms`).
- **Audio:** native AVX2 C `libopus 1.5.2` (`FLOAT_APPROX`, `/fp:fast`, AVX2 comb filter), 64B-packed AVX2+FMA DSP convolution + RFFT with silent fast path, zero-copy XMA2 + AVX2 IMDCT, and lock-free APU enqueue.
- **Input & UX:** Raw Input keyboard bitmap, throttled SDL gamepad polling, native DualSense/DS4 HID (USB/BT, lightbar, adaptive triggers), PlayStation/PC button prompts, 7-language UI, HDR10, live exposure (`F10`), and embedded window/exe icon.

---

## Recommended Launch Flags (RX 6000 / 6C–12T Example)

Place these in your launcher script (e.g. `play.cmd`) before calling `bin\vivivi.exe run "%GAME%" --execute --console series-x`:

```bat
set "LARP_DISPLAY_MODE=windowed"
set "LARP_RESOLUTION=1920x1080"
set "LARP_UPSCALER=fsr"
set "VIVIVI_FSR_PATH=%HERE%bin\fsr"
set "VIVIVI_FSR_VERSION=3.1"

set "VIVIVI_PHASE_ORDER=1,78,69,25,11,76,14,24,67,13,30"
set "VIVIVI_DSTORAGE_SCRATCH=1"
set "VIVIVI_DSTORAGE_OWN_HANDLES=1"
set "VIVIVI_DSTORAGE_UNBUFFERED=1"
set "VIVIVI_DSTORAGE_WORKERS=6"
set "VIVIVI_DSTORAGE_FIFO=1"
set "VIVIVI_DSTORAGE_PRIORITY=below"
set "VIVIVI_DSTORAGE_AHEAD=E:\path\to\unpacked-store"

set "VIVIVI_F16_SHORT=1"
set "VIVIVI_F16_HALF_OPS=1"
set "VIVIVI_SHADER_SEM=1"
set "VIVIVI_SHADER_SATMUL=1"

set "VIVIVI_MIPS_PREMAKE=0"
set "VIVIVI_COPIES_FIRST=1"
set "VIVIVI_COPY_SIGNAL_EARLY=1"
set "VIVIVI_INLINE_SMALL_COPIES=0"
set "VIVIVI_RT_SCRATCH_HEAPS=1"
set "VIVIVI_FED_GPU_UPLOAD=1"
set "VIVIVI_TRANSIENT_FLOOR=1"
set "VIVIVI_KEEP_ONCE=1"
set "VIVIVI_HEAP_HOLD_SECS=600"
set "VIVIVI_FLOOR_ONCE=1"
set "VIVIVI_PAGER_DECOMMIT_LATER=1"
set "VIVIVI_FEED_OUTSIDE=1"
set "VIVIVI_FEED_DIRECT=1"
set "VIVIVI_FEED_SPIN=0"
set "VIVIVI_GLOBAL_TABLE_LOCKS=block"
set "VIVIVI_PACE_DROP=1"
set "VIVIVI_STREAM_PRIORITY=normal"
set "VIVIVI_STREAM_CATEGORY_SCALE=3:2"
set "VIVIVI_QUAD_LATER_THREADS=1"
set "VIVIVI_TRANSLATE_EXTRA_THREADS=4"
```

> **Note:** On **RDNA 2 (RX 6000)** GPUs, keep `VIVIVI_FSR_VERSION=3.1` (`FSR 3.1.6` Native AA). On newer GPUs with native FP8 support, you can remove that line to use FSR 4.1.2. Set `VIVIVI_HDR=1` to enable HDR10 output on HDR-capable displays, and optionally set `depth_of_field = off` and `heat_haze = off` in `settings.ini`. Also make sure to copy **both** `vivivi.exe` **and** the compiled `shader-replace\*.dxil` files into `VIVIVI\bin\`.

---

## Documentation Hub

| Guide | What It Covers |
|---|---|
| **[Setup, Quick Start & Save Migration](docs/setup-and-quickstart.md)** | Required `VIVIVI\` folder structure, `nv-profile`, VRAM presets (`series-s` vs `series-x`), laptop iGPU fix, save transfers |
| **[Troubleshooting, Exit Codes & Crash Offsets](docs/troubleshooting-and-crashes.md)** | Fixes for `-2005270523`, `-1073741819` (AMD), `-1073740791` (`WaterTarget`), `-2147483645` |
| **[Controls, Mouse & Keyboard, DualSense & Mods](docs/controls-and-input.md)** | Raw Input mouse capture, default keys, custom [`controls.example.ini`](docs/controls.example.ini), DualSense USB/BT, `mods\` loader |
| **[Community FAQ (Q&A)](docs/faq.md)** | UMA RAM/FPS, RT & resolution defaults, 8 GB crash fix, building from source |
| **[CLI & Environment Variables Reference](docs/environment-variables.md)** | `vivivi.exe` commands and `VIVIVI_*` environment switches |

---

## Quick Start (Ready-to-Launch Release Folder)

Download the pre-built release archive from **[GitHub Releases (`VIVIVI-Wave11.1-win64.zip`)](https://github.com/MyNamesJolly/VIVIVI/releases/latest)** — it already includes `vivivi.exe`, compiled `shader-replace\` DXILs, FSR 3.1/4 DLLs, SDL3, D3D12 Agility SDK, and pre-tuned launchers. *(Note: the `main-amd` branch source is now at **Wave 14A** with `97` replacement shaders; the pre-built release archive is currently **Wave 11.1**.)*

> **Important:** Do **not** run `bin\vivivi.exe` by itself. Extract the entire folder and launch through the `.cmd` scripts.

1. **Extract** `VIVIVI-Wave11.1-win64.zip` anywhere (e.g. `C:\VIVIVI\`).
2. Double-click **`configure.cmd`** and select your unpacked game folder (`game_scarlett_master.exe` + `.rpf` files).
3. **NVIDIA GPUs (first time):** Right-click **`nv-profile.cmd`** → **Run as administrator** to raise the D3D12 shader heap (`2048 MB` for 12 GB+ VRAM, `1024 MB` for 8–10 GB).
4. **Laptops / iGPUs:** Set `bin\vivivi.exe` to **High Performance** in Windows Graphics Settings.
5. Double-click **`series-x.cmd`** (16 GB+ VRAM) or **`series-s.cmd`** (8–12 GB VRAM). Wait for shader/pipeline compilation to hit 100% on first launch before input unlocks. Edit **`options.ini`** in Notepad to change resolution, window mode, upscaler, FSR version, controls, or frame-rate cap.

### Bug Reports
Generate a sanitized log zip (Windows username automatically stripped):
```powershell
& "C:\path\to\VIVIVI\bin\vivivi.exe" zip-logs
```
Attach the generated archive from `VIVIVI\logs\` along with your GPU, driver version, CPU, RAM, and launcher in **[GitHub Issues](https://github.com/MyNamesJolly/VIVIVI/issues)**.

---

## Building from Source

Requirements: Windows 10/11 x64, Rust (`stable`), Visual Studio 2022 C++ Build Tools, and Windows 10/11 SDK (`dxc.exe`).

```powershell
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --profile release-max --target x86_64-pc-windows-msvc -p vivivi --bin vivivi
# Copy target\x86_64-pc-windows-msvc\release-max\vivivi.exe into VIVIVI\bin\
```

For full PGO builds, train with `-C profile-generate`, merge with `llvm-profdata`, and rebuild with `-C target-cpu=x86-64-v3 -C profile-use=<path>.profdata` and `CARGO_PROFILE_RELEASE_MAX_LTO=fat` / `CARGO_PROFILE_RELEASE_MAX_CODEGEN_UNITS=1`.

---

## Credits & License

- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and contributors (`GPL-3.0-or-later`).
- **[larp](https://github.com/gamingwithhomie/larp)** (Community Enhanced Fork) and upstream contributors.
- **[Darner](https://github.com/tyr0nsur/Darner)** and contributors (`GPL-3.0-or-later`) for DualSense HID, button prompts, `nv-profile`, HDR10, exposure, AMD `amdxc64` fixes, and controller hold.
- **[XCL](https://github.com/ivall/xcl)** by ivall and contributors (`GPL-2.0-only`) as behavioral reference.

Licensed under **GPL-3.0-or-later**. See [LICENSE](LICENSE).
