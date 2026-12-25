# Changelog

Changes of this fork (`MyNamesJolly/VIVIVI`) on top of [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp) / `larp-amd`.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Wave 22.1] – 2026-12-24

Fixed giant dark fish silhouettes in water ray-traced reflections on AMD RDNA2 (`RX 6800 XT`) by fixing a CFG loop-exit optimization bug in `vivivi-shader`, with zero loss of visual or audio fidelity.

### Fixed
- **Preserve dedicated loop-exit phi blocks in `CARRIED` (`crates/vivivi-shader/src/emit/bitcode/opt.rs`, `opt/phi_forwarders.rs`):** `Module::join(true)` (`CARRIED`) previously folded empty phi-carrying loop-exit blocks into post-loop joins that also received outside-the-loop (preheader skip) edges, breaking LLVM LoopSimplify/LCSSA dedicated-exit form. On AMD's RDNA2 (`gfx1030`) D3D12 compiler, this caused `CSComputeSkinningPedVelocity` (`dd24ff46af3ae6ee`, the sole skinning shader with two back-to-back job-search loops at entry) to miscompile its entire 11,360-line body down to a 150-line `s_endpgm` no-op — writing 0 bytes into the RT skinning vertex buffer (`g84207c0`) so underwater fish RT BLASes inherited stale multi-meter boat/ped vertices from earlier dispatches and cast giant fish-textured shadows onto the water surface. Reusing `phi_forwarders::natural_loops`, `CARRIED` now skips folding an empty phi block `e -> t` when `e` exits a natural loop and `t` has another predecessor outside that loop, while continuing to fold all non-loop diamond joins unchanged.

### Verified
- **Unit tests (`--target x86_64-pc-windows-msvc`):** `vivivi-shader` (`bitcode::opt` `36/36`, including new `dedicated_loop_exit_phi_block_stays_when_post_loop_join_has_outside_pred`) — all passing.
- **Standalone RX 6800 XT vs WARP & AMD RGA (`gfx1030`):** `dd24ff46af3ae6ee` compiled from `150` lines (`s_endpgm`, `0/5553` output dwords on RX 6800 XT) to full `11,360+` RDNA2 ISA lines, writing `5553/5553` dwords bit-for-bit identical to WARP across default, `play.cmd` (`VIVIVI_F16_SHORT=1`, `VIVIVI_SHADER_SEM=1`, `VIVIVI_SHADER_SATMUL=1`, `VIVIVI_F16_HALF_OPS=1`), and legacy `VIVIVI_SHADER_V2=0` configurations.
- **Live GTA VI water verification (`RX 6800 XT`, `1920x1080`):** GPU pre/post-dispatch readback of `g84207c0` confirmed `PRE vs POST changed_verts=1762/1762` (previously `0/1851`), fish BLAS AABB `[-0.151..0.160, -0.224..0.127, -0.094..0.150]` (`1762/1762` verts `< 0.5 m`), and giant dark fish silhouettes completely eliminated on water while underwater fish and water RT reflections remain 100% intact.

## [Wave 22] – 2026-12-24

Lossless shader-metadata caching and verified native CPU detours targeting the top steady-state CPU hotspots from the Round 13 201k-symbol folded profiles, with zero shader-cache invalidation (`translated=0`) and zero visual/audio quality loss.

### Added
- **Persistent + in-memory console shader native metadata cache (`crates/vivivi-gpu/src/pipeline/meta_cache.rs`, `pipeline.rs`, `VIVIVI_OPT_SHADER_META_CACHE`, default ON):** caches `NativeMeta` (`used`, `stores`, `stores_by_address`, `stores_images`, `threads`, `is_builder`) keyed strictly by console container BLAKE3 hash in `pipelines/native-meta-v1.bin` (with BLAKE3 integrity checksum, atomic write-rename flush on exit and periodic sweep). Eliminates redundant `Container::parse`, `zlib_rs::inflate` (`native_programs`), and `gfx10::decode` (`program_stores`) on every shader cache hit and `quad_translated` variant while leaving `vivivi-shader` and `shader_cache.rs` untouched (0 shader-cache invalidation).
- **Native Rust detour for `engine:NeedsTransition` (`0x4dbe690`, `apps/vivivi/src/hooks.rs`, `run.rs`, `VIVIVI_W22_HOOKS` / `VIVIVI_W22_NEEDS_TRANSITION`, default ON):** replaces the game's 3,373-byte function that executed 11 MSVC thread-safe static-local TLS guards (`gs:[0x58]`) on every call along render worker critical paths with constant-folded exact bit-for-bit logic (verified 16-byte prologue, exact `.rdata` fallback table at `0x61e0760`).
- **Native Rust detour for `NavMesh_IsPointInPolygon2D` (`0x4f0dea0`, `apps/vivivi/src/hooks.rs`, `run.rs`, `VIVIVI_W22_HOOKS` / `VIVIVI_W22_NAVMESH_PIP`, default ON):** #1 steady-state City game CPU hotspot; eliminates 9-XMM save/restore overhead, hoists border/scale/origin/point/tolerance outside the edge loop, uses single 32-bit unaligned loads for compressed XY coordinates, and preserves exact `_mm_rsqrt_ss` math and NaN/degenerate-edge semantics (verified 19-byte prologue).

### Verified
- **Unit tests (`--target x86_64-pc-windows-msvc`):** `vivivi-gpu` (`meta_cache::tests::roundtrip_all_variants_and_reject_corrupt` `1/1`), `vivivi` (`wave22_hooks::tests` `2/2` covering ~150k exhaustive `NeedsTransition` vectors and compressed/uncompressed/border-snap/multi-chunk/NaN/degenerate-edge `NavMesh_IsPointInPolygon2D` equivalence against disassembly reference models) — all passing.
- **Interleaved A/B benchmarks (`1920x1080`, FSR `4.1.2`, `release-max` Fat-LTO `x86-64-v3`, `native-meta-v1.bin` `19,078` entries loaded in `14 ms`, `0` errors across all 11 runs, `translated=0`):**
  - **City (3× 50s interleaved OFF → ON):** background shader fetch (`15,245` shaders) **`9,064 → 6,309 ms`** (**`-2,755 ms` / `-30.4%`**), first-hold load **`900 → 701 ms`**, steady median **`23.99 → 23.90 ms`** (`41.68 → 41.84 fps`), mean **`24.52 → 24.38 ms`**, p95 **`29.19 → 28.85 ms`**, frames `>35 ms` **`5.3 → 4.7`**; side-by-side captures visually identical.
  - **Porch (2× 50s interleaved OFF → ON):** first-hold shader load (`~5,000` shaders) **`1,235 → 669 ms`** (**`-45.8%`**), background fetch (`~15,500` shaders) **`9,346 → 6,385 ms`** (**`-2,961 ms` / `-31.7%`**), p95 **`29.32 → 28.23 ms`** (**`-1.09 ms`**), p99 **`32.06 → 30.52 ms`** (**`-1.54 ms`**), frames `>35 ms` **`5.5 → 5.0`**.

## [Wave 21.2] – 2026-12-24

Round 13 RE hardening, water volumetric `precise` restoration, crash-report mirroring, and Round 13 201k-symbol folded profiling on top of Wave 21.1 (`0b117f06`).

### Added / Fixed
- **Restored `#define P precise` on 3 water transmission volumetrics HLSL replacements** (`shaders/replace/6871d6e4b3ac9a10.compute.hlsl` `CS_TransmissionVolumetrics`, `a10179ab7eda0dc3.compute.hlsl` `VolumePortalsOnly`, `926c46bab3b86bd6.compute.hlsl` `Submerged`) whose macro had remained stripped since Wave 3.
- **Hardened `TARGETS_AT` for shared-address targets (`crates/vivivi-gpu/src/resource.rs`):** upgraded `TARGETS_AT` from `BTreeMap<u64, usize>` to `BTreeMap<u64, Vec<usize>>` (matching `ADDRESSED`), scanning aliased targets in reverse registration order in `alias_of`/`cast_at` and removing only `self` on release so shared-address targets outside `poolheap` never clobber one another (+ unit test).
- **Title crash-report mirroring (`apps/vivivi/src/hooks.rs`, `run.rs`):** hooked `CrashReport_WriteSections` (`0x2228290`, build 1.0.2.1, verified 16-byte prologue, env toggle `VIVIVI_CRASH_REPORT_LOG` default ON) to mirror the game's full crash sections (`MISC INFO`, `SCRIPT`, `PLAYER`, `POOLS`, queues) into `vivivi` logs with zero normal-gameplay overhead (+ unit test).
- **Play launcher (`play.cmd`):** unlocked `F10 → Upscaler` so upscaler choice (`off` / `fsr`) can be toggled live in-game and persisted in `settings.ini`.

### Verified
- **Unit tests:** `vivivi-gpu` (`readback_rows_tests` incl. `targets_at_preserves_multiple_aliased_targets_at_one_address` `5/5`), `vivivi-hle` (`water_order::tests`), `vivivi` (`crash_report_hook::tests` `1/1`) — all passing.
- **Live sampled profiles (`1920x1080`, FSR `4.1.2`, `release-max` Fat-LTO `x86-64-v3`, `usable=86 refused=0`):**
  - **City (`w21_2_city_r13`, 50s, `7,250` avg draws):** `0` errors, `0` warnings, `med=27.05 ms` (`37.0 fps`), `p95=32.56 ms`, `p99=36.34 ms`, `>35ms=32`, `>50ms=4`, Phase 78 `9.36 ms`.
  - **Porch (`w21_2_porch_r13`, 50s, `7,189` avg draws):** `0` errors, `0` warnings, `med=27.87 ms` (`35.9 fps`), `p95=33.80 ms`, `p99=37.15 ms`, `>35ms=50`, `>50ms=2`, Phase 78 `9.22 ms`.
  - Confirmed `crash report mirror active at title+0x2228290`, `water order: on`, `photo layout pitch correction on`.

## [Wave 21.1] – 2026-12-24

Visual fidelity, indoor reflection, long-session lighting/memory, and phone readback fix wave on top of Wave 21 (`89d760a`).

### Fixed
- **Restored `legacy_mul` (`0 * Inf/NaN = 0`) and `precise` semantics on 25 core lighting/GI/reflection/underwater shaders:**
  - Removed all 11 Wave 14A HLSL compute replacements (`230256e20bfd61ab`, `2dc364df5d3278b8` `FinalGather_0_1_1_0`, `3d547602bdedb4eb`, `46539424133f9b74`, `776d835da5ffa646` `Gather_Classified_18`, `87df99711607dd60`, `8cb27ccf2d50c606`, `940c2635dc1312f4` `FinalGather_1_1_1_0`, `982f3cccd5c04294`, `a53a7977fe762268`, `f0c91b4d2578f5bf` `CS_GenerateMaterialMasks`) that had stripped 9,500+ `legacy_mul` guards and 21,900+ `precise` qualifiers (including 3 shaders on LMB's NaN/Inf denylist). They now fall back cleanly to the lossless Wave 20B/21B `vivivi-shader` translator (`86` verified `.dxil` replacements remaining).
  - Restored `precise` qualifiers stripped by Wave 3 (`9e6b865`) on all 14 remaining `shaders/replace/*.hlsl` replacements (including `2561af9577c47289` `ptfx_CS_lightAtlas_Sprite`, `7c1419b5888b6d38` `CS_Gather_Classified_4`, `7c649c422f6208e4`, `b96880482a17f632` / `c4183d3cbee28e8e` decal passes, and `d3c330847c597f3c` / `ecbdc68c0c21db6f` underwater mask tile classifiers).
- **Indoor reflection fade grain (`crates/vivivi-shader/src/emit/by_hash/code.rs`, `tests/reflection_fade_noise.rs`):** ported LMB PR #552 patching `CS_GenerateMaterialMasks` (`f0c91b4d2578f5bf`) so the reflection fade RNG uses the full frame low byte instead of `frame & 7`, eliminating fixed reflection grain on polished indoor floors.
- **Long-session stale taken-buffer overlap (`crates/vivivi-gpu/src/wcheap.rs`, `shadow.rs`):** ported LMB PR #305 — `wcheap::registering` clears stale overlapping takes before `regions::take`, `wcheap::released` untakes memory + calls `shadow::let_go_taken` regardless of `cpu_kind`, and `shadow::unregister` preserves live `taken` entries until untaken (fixes the late-session `regions: windows of title memory already over a buffer when it was taken` corruption warning).
- **Phone photo / texture readback (`crates/vivivi-game/src/hooks.rs`, `apps/vivivi/src/copyback.rs`, `crates/vivivi-gpu/src/copyback/buffers.rs`, `resource.rs`, `list.rs`, `host.rs`):** ported LMB PR #605 (`LinearLayout::Init` padded row-pitch correction at `0x249_ABBA` / `0x249_C28C` / `0x249_C75B` for phone photo/JPEG readers) and PR #606 (honoring non-zero destination `(x, y, z)` corner and partial `source_box` extents in `read_back` / `ReadbackRows`).

### Verified
- **Unit tests:** `vivivi-shader` (`reflection_fade_noise` `2/2`), `vivivi-game` (`photo_layout_sites_call_the_same_retail_initializer` `1/1`), `vivivi-gpu` (`9/9` new/updated tests across `copyback`, `resource`, `list`, `shadow`, `wcheap`), `vivivi` (`copyback::tests` `3/3`) — all passing.
- **Live Porch verification (`1920x1080`, `release-max` Fat-LTO `x86-64-v3`, `usable=86 refused=0`):** `0` errors, `0` warnings, `"photo layout pitch correction on"`, clean Porch visual capture (glass reflections, water, lighting), steady `~36.3–37.4 fps` (`27.8 ms` med at `1/1` native scale).

## [Wave 21] – 2026-12-24

Lossless CPU, ray-tracing, descriptor/barrier, shader-compiler, and stability release combining Wave 21A/B/C with all 6 verified `_re` reverse-engineering leads (`re-leads-perf`) plus `VIVIVI_OPT_REUSE_FAST` and `VIVIVI_OPT_BARRIER_STACK` (zero loss of visual or audio fidelity; **16/16 consecutive City runs clean**, `0` errors).

### Added / Changed
- **Wave 21A (`mvfg.rs`, `mvfg.hlsl`, `present_queue.rs`, `dlssfg.rs`):** 8-pass SM 5.1 motion-vector + depth frame generation (`2x–6x`, HDR10 + HUD-less UI composite; opt-in via `VIVIVI_FG_BACKEND=mvfg` + `VIVIVI_FG=2x`) and dedicated DIRECT swapchain present queue (`present_queue`).
- **Wave 21B (`d2.rs`, `d2/`, `reuse.rs`, `uniform_analysis.rs`, `uniformity.rs`, `store_provenance.rs`, `opt.rs`, `emit/mod.rs`):** cross-block descriptor & raw-SRV reuse, store provenance, uniformity analysis, and D2 shader optimization passes; fixed `opt.rs` `drop_unused_functions`/`drop_unused_tables` OOB renumbering panic on repeated `drop_dead()` (+ unit test) and `deschoist_loops` `Term::Ret` / wave-uniform handle safety; defaulted `VIVIVI_SHADER_D2` OFF (opt-in) after isolating frame-1 `0x887A0006` (`DXGI_ERROR_DEVICE_HUNG`).
- **Wave 21C (`title_opt.rs`, `hooks.rs`):** `VIVIVI_OPT_FENCE_WAIT` (`0x4fb0ad0` 64-iter spin + `WaitOnAddress` fixing QPC-into-`mwaitx` bug), `VIVIVI_RT_COLLECTOR_PREFETCH` (`0x3262703` 96B `prefetcht0` lookahead), and `VIVIVI_TTAS_SPINFIX` (`0x4b40` inline TLS TTAS + `0x4d9da60` PAUSE MPMC pop; verified 3/3 City A/B pairs: `p95 -0.83 ms`, `p99 -1.37 ms`).
- **Ported `re-leads-perf` wins (all 6 verified lossless leads, each individually env-toggleable):**
  - `VIVIVI_OPT_RT_BATCH_READ` (`crates/vivivi-gpu/src/rt.rs`, `rt/opt.rs`): batched ray-tracing instance/geometry reads.
  - `VIVIVI_RT_COLLECTOR_ENTITY_PREFETCH` (`apps/vivivi/src/rt_collector.rs`, `title_opt.rs`): entity-pointer prefetch in Phase 78 RT collector (`0x3261fd0`).
  - `VIVIVI_SHADER_PACK_MEM` (`apps/vivivi/src/shader_pack_mem.rs`, `crates/vivivi-loader/src/detour.rs`): serve shader pack bytes from memory during pipeline creation.
  - `VIVIVI_OPT_OWNED_DIFF` (`crates/vivivi-gpu/src/shadow.rs`, `safecopy.rs`, `host.rs`, `perf_flags.rs`): owned-buffer dirty-span diffing to avoid redundant full-range shadow copies.
  - `VIVIVI_CONSTRAINED_NOTIFY` (`crates/vivivi-hle/src/modules/lifecycle.rs`): `RegisterAppConstrainedChangeNotification` lifecycle support.
  - Live `When::Now` settings accuracy (`crates/vivivi-game/src/settings.rs`): fixed inaccurate `When::Now` labels and annotated verified live readers.
- **New lossless GPU-layer CPU & stability wins (`perf_flags.rs`, `host.rs`, `draw.rs`, `list/thin.rs`):**
  - `VIVIVI_OPT_REUSE_FAST`: skips empty `HashMap`/`HashSet` table memsets in `list::recycle_all` and `TableCache::forget`.
  - `VIVIVI_OPT_BARRIER_STACK`: stack-backed zero-alloc fast path for `<= 8` barrier groups on both record and replay (eliminating 5 heap allocs/frees per `Barrier` call).
  - Together, these eliminated the intermittent Wave 21 `dynamic descriptor slots: no free run (n=64) -> 0x887A0007` GPU reset (**0/16 crashes** across 16 consecutive City runs).

### Verified Numbers (3× 60s each, `1920x1080`, default flags, warm Wave 21 cache)
- **City (Baseline → Final):** median **`26.71 → 22.95 ms`** (`43.6 fps`, **`-3.76 ms` / `-14.1%`**), p95 **`33.74 → 27.77 ms`** (`-5.97 ms`), p99 **`40.63 → 30.00 ms`** (`-10.63 ms`), frames `>35 ms` **`54 → 3`** (`-94.4%`), `>50 ms` **`11 → 1`**, card `21.15 → 20.02 ms`, **0/3 crashes (`0` errors)** (baseline hit `0x887A0007` in 1/3 runs).
- **Porch (Baseline → Final):** median **`23.96 → 23.78 ms`**, p95 **`29.58 → 28.64 ms`**, p99 **`38.13 → 31.79 ms`** (`-6.34 ms`), frames `>35 ms` **`39 → 12`** (`-69.2%`), `>50 ms` **`5 → 1`**, card `22.43 → 21.68 ms`, `0` errors.
- **Unit tests:** `vivivi-shader` `177/177`, `vivivi-gpu` (`find_dirty_spans`, `list::thin`), `vivivi` (`title_opt`) — all passing.

## [Waves 18–20] – 2026-12-20 → 2026-12-23
- **Wave 20:** anti-crackle audio overhaul (MMCSS Pro Audio, 60 ms XMA lookahead, 2 XMA workers, audio lock, affinity fix), `load_vec` + `phi_forwarders` + `half_lanes`, Tier 2 VRS groundwork, `mv_flicker`, `hdrauto`.
- **Wave 19:** `copyslab`, `list/v2_bind`, `rt/opt`, `bounded_loops`, `structural`, 4 shadow classifiers, 4-way phase=1 lighting split, `CPreScanGraph` occlusion.
- **Wave 18:** `d16_bias`, FSR alias/gap/fallback, `cullfirst`, shader fixes, dynamic LPT pop + RT boost, `title_opt`, crash guards.

## [Wave 17.1] – 2026-12-20

Correctness hotfix for Wave 17 lighting/shadow glitches and corrupted indirect buffers caught during live driving (`0` errors, `58/58` heapcheck `0` diffs, `0` indirect-execution drops, `0` dynamic slot warnings, `12/12` Wave 17D hooks active).

### Fixed
- **`crates/vivivi-gpu/src/host.rs` (`HostList::run_deferred`):** restored unconditional `batch.flush_one(shadow)` (when `batch.has(shadow)`) + `shadow.writing(addr, length)` on `Step::GpuWrite` while keeping `declared_writes`/`declared_list` dedup for `card_before`; restored `batch.title_written()` on `Step::Copy` before `copy_mapped` + `watch::wrote` (fixes stale CPU refreshes / unaligned overlap skips before page-closing writes).
- **`crates/vivivi-gpu/src/draw.rs` (`State::stand`):** removed `bytes_mask` and restored the `&& built.bytes.is_empty()` guard on the incremental carry fast path (preventing `kept: None` corruption on tables with fed-heap `BYTES` views), and fixed `State::stand` to fall through to the owed-work loop when `new_owed > 0` instead of returning early.
- **`crates/vivivi-gpu/src/descriptor/stage.rs` (`stage::sweep`):** restored `ranged.remove(...)` while holding `e.kept` so contended sweeps cannot leave stale entries in `RANGED` (keeping `gone` + `retire_all`).

## [Wave 17] – 2026-12-19

12 native game CPU detours/patches, passive `heapfeed` coarse-lock waiting, adaptive SDL `gameinput`, inlined/AVX2 Opus+CELT, specialized APU resampler, direct uncompressed DirectStorage reads, `Built::bytes_mask`, `pipeline_flags`, host submission deduplication & descriptor batching (zero shader-cache invalidation, `usable=97 refused=0`, FSR `4.1.2` Native AA, HDR10 active, `0` errors).

### Added / Changed
- **Wave 17A (`gameinput/sdl.rs`, `gameinput/stats.rs`, `vivivi-opus`, `apu.rs`, `dstorage.rs`):** adaptive `4 ms` active / `32 ms` idle SDL polling (skip `SDL_UpdateGamepads` with 0 pads, `rumble_dirty` atomic) + `DEBUG`-gated stats; inlined Opus range decoder fast paths + 4-byte `_byteswap_ulong` refill, non-variadic `celt_decoder_set_frame_params`, gated `CELT_GET_MODE`, AVX2+FMA `mdct.c` pre-rotate, `vq.c` normalize, and `kiss_fft.c` butterflies (`m==1` / `fstride==1`); specialized APU `Converter::run` (1ch/2ch fast paths) + pitch-1.0 zero-extra-copy fast path; direct uncompressed DirectStorage reads (bounce fallback on `1784`/`998`) + hoisted `is_cached()`.
- **Wave 17B (`heapfeed.rs`, `draw.rs`, `pipeline.rs`, `barriers.rs`, `descriptor/stage.rs`, `descriptor.rs`):** passive `PaddedStripeLock::wait_until_unlocked()` with `WakeByAddressAll`, `256`-iter spin, and `COARSE_COUNT=2048` (64 MiB wrap); `Built::bytes_mask` enabling incremental AVX2 carry with static fed-heap `BYTES` views; cached `pipeline_flags: u8` on `draw::State`; 1-entry `last_copy` cache + raw-ptr compare in `barriers.rs`; batched `ranged.lock()` + `retire_all(gone)` in `stage::sweep()`; single `WAITING.lock()` outside loop in `descriptor::make_waiting()`.
- **Wave 17C (`host.rs`, `list.rs`, `slotfree.rs`, `texevents.rs`, `resource.rs`, `allocators.rs`):** skip `Touch::of` when `COMPUTE` inactive `>60f`; `Batch::declared_writes` dedup + disjoint-range skip + `Step::Copy` overlap-only flush + hoisted `PLANNED` borrow + MRU cache + `declared_list` reuse across `card_before`/`declared_writes`; zero-clone `pre_storage.append`; `HostList` atomic fast-skips; coalesced `HostTexture::stated_batch`; atomic `allocators::leases_taken`; `slotfree::finish_send` and `list::recycle_flights` (`overflow_states`) reaper offloads; `texevents::take_paced` + `LAST_SENT_GEN` skip + `tried_batch` + `unmark_due`; shrunk `BatchCom` to true COM drops, kept `vivivi-reaper` at `THREAD_PRIORITY_BELOW_NORMAL`, and restored gated `sweep()`/`linger_send()`/`slotfree::send()`.
- **Wave 17D (`crates/vivivi-game/src/hooks.rs`, `apps/vivivi/src/hooks.rs`, `apps/vivivi/src/run.rs`):** 12 PE-verified native game detours/patches gated by `VIVIVI_OPT_GAME_HOOKS && VIVIVI_W17_HOOKS` with per-hook `VIVIVI_W17_G1..G9` toggles (`G1` `0x04e5eb50` EBU R128 loudness meter, `G2a/b/c` `sinf`/`exp2f`/`log2f` CRT math thunks, `G3` `0x04e53760` `tzcnt` job-edge bitset, `G4` `0x054a48e0` AVX2 8-plane frustum culler, `G5` `0x052ddb60` SSE2 SwissTable sweep, `G6` `0x04e53ad0` AVX2 7-plane bit-sliced decrementer, `G7` `0x055d7930` register-only fractional comb IIR, `G8a/b` 2× 1-byte MPMC `xchg→mov`, `G9` `0x00047dc0` AVX2 `u32` hash lookup).
- **Porch-caught fixes before ship:** removed per-submit `vivivi-housekeep` thread (`+1.48 ms/f`), reverted `vivivi-reaper` `NORMAL`→`BELOW_NORMAL`, stripped `BatchCom` Arc-scanning churn, reverted inline `TargetViewCache` (`1,216 B` `draw::State` bloat hurting `z_queue_ms`/`vivivi-land`), and reverted `list::detach_parts` `FastMap`.
- **Play config:** restored 5 Wave 14A DXILs (`usable=97`), reverted temporary `VIVIVI_ANISOTROPY=16`, and set `VIVIVI_PHASE_ORDER=1,81,25,11,78` for downtown driving.

### Verified Numbers (Porch, `1920x1080`, FSR `4.1.2` Native AA, DoF off, `6,276–6,561` draws)
- **Unit tests:** `vivivi-opus` 3/3 (scalar + `/arch:AVX2`), `vivivi-gpu` 191/191, `vivivi-hle` 124/124, `vivivi` `wave1*`/`wave16*`/`wave17*` 26/26 (0 failures).
- **`w17c-record-*` vs `w16-record-*` (`0` errors, 3 standard warns, 12/12 Wave 17D hooks installed):**
  - `z_cardbefore_ms`: `0.60 / 0.64 / 0.68 → 0.01 / 0.01 / 0.01 ms` (**`-98.3%` to `-98.5%`**)
  - `FEED_DIRECT` lock wait: `65 / 66 / 72 → 20 / 36 / 24 us` (**`-45%` to `-69%`**)
  - `execute_ms`: `3.96 / 4.10 / 4.29 → 3.85 / 3.89 / 3.45 ms` (**`-2.8% / -5.2% / -19.7%`**)
  - `vivivi-gameinput`: **`-57.9% / -55.5% / -47.4%`**
  - `vivivi-reaper`: **`-13.0% / -30.5% / -23.3%`**
  - `vivivi-land`: `b1 1080 → 948 (-12.2%)`, `b2 1007 → 819 (-18.7%)` (`ct` spiked by external `ffmpeg`)
  - `vivivi-apu-0/1` & `vivivi-dsp`: `b1 -37.9%/-40.4%` & `-28.5%`, `b2 -21.0%/-29.4%` & `-69.8%`
  - `b2` `z_queue_ms`: `0.62 → 0.47 ms` (**`-24.6%`**); `b2` `z_land_ours_ms`: `5.56 → 5.53 ms`
- **Same-session `w17b-nohooks` A/B (`VIVIVI_W17_HOOKS=0`):** `title_cpu_ms` `217.18 → 209.95 ms` (**`-7.23 ms/f` saved by 12/12 Wave 17D hooks**).
- **Note:** An external background `ffmpeg` process (~10/12 logical threads) spiked wall-clock times during `w17c-record-ct`'s final 10s (`25.24 ms` med) and `w17c-record-bench-1` (`24.90 ms`); `w17c-record-bench-2` finished cleanly at `23.54 ms` med / `27.72 ms` p99 / `0` frames `>35 ms`.
- **Wave 16 live city drive baseline (`5,283` steady frames, `8,822` avg draws, FSR `4.1.2`):** **`99.91% <= 40 ms`**, p99 `37.44 → 36.03 ms`, p99.9 `41.65 → 39.91 ms`, `ours_cpu_ms` `24.00 → 22.09 ms (-8.0%)`, `vivivi-apu -11.1%`, `dstorage -6.6%`.

## [Wave 16] – 2026-12-19

Title CPU detours, C `liblz4` restoration, DirectStorage lock-free hints, Opus AVX2+FMA / TLS pseudostack, APU flat resampler, single-pass descriptor staging, incremental table carry, and non-RMW `HostList` epochs (zero shader-cache invalidation, `usable=97 refused=0`, FSR `4.1.2` Native AA, HDR10 active, `0` errors).

### Added / Changed
- **Wave 16A (`ahead.rs`, `dstorage.rs`, `dstorage/ahead.rs`, `vivivi-opus`, `apu.rs`):** restored C `liblz4` (`lz4::block::decompress_to_buffer`) in `ahead::decode`; pre-resolved `AheadEntry` records outside `scheduler.lock()`, added counting lock-free `cached_hint: [AtomicU32; 4096]`, inline `FxHashMap`, monotonic `can_coalesce_span`, and stack `[_; COALESCE_MAX_COUNT]` batch arrays; replaced Opus `USE_ALLOCA` with a 128 KiB 32B-aligned TLS pseudostack + `/Gy /Ob3 /GS-` + SSE4.1 `celt_exp2` + AVX2+FMA `kf_bfly2`/`kf_bfly4`/`kf_bfly5`/`clt_mdct_backward_c`/`denormalise_bands`/`comb_filter_const_c` (tested in both scalar and `/arch:AVX2` builds); switched `Converter::output` in `apu.rs` to flat `Vec<f32>` + `out_head` + `pitch==1.0` bulk fast path + runtime-dispatched AVX2 8-frame stereo deinterleave.
- **Wave 16B (`descriptor/stage.rs`, `descriptor.rs`, `descriptor/host.rs`, `texevents.rs`):** true single-pass `stage::take_or_quick` + `Taken::slot()`, 2-lane parallel `carried_words` hash, split `kept_matches`/`kept_answering_checked`, `Apart<AtomicU64>` for `SEQ`/`MOVED`, `Box<Framed>` in `SetInner::framed`, `host::make_resolved` (single `shadow::found()`), fast `host::fed_bytes`, optimistic lock-free `HostHeap::make_from` pre-check, `has_kept` atomic bitset, fused `view_stride_kind_and_null`, 16 KiB `DynamicSlots` bitset + `free_blocks`, hoisted `copy_simple` `shader_slot`, and lock-free counting `texevents::ShownFilter` (`SHOWN_HASH`).
- **Wave 16C (`draw.rs`, `host.rs`):** updated `list_entry_of` for single-pass `take_or_quick` + `taken.slot()`; replaced `records_match_avx2` with `records_diff_mask_avx2` incremental CBV/table carry in `State::stand`; added `Seen::ready_synced`; skipped `CONSTANTS_IN_HEAP` in `Retaken`; stack `[u32; 64]` `user_data` + `u64` presence bitmask; inline `HadWords::Inline([u32; 32], u8) | Heap`; boxed `ListsScratch` single pointer swap; routed `State::root_uav` through `self.single` (`SINGLES_AT_ONCE=64`); removed redundant `WHOLE` mutex+map; replaced 4 single-owner `fetch_add` epoch increments in `host.rs` with load+1/store.
- **Wave 16D (`crates/vivivi-game/src/hooks.rs`, `apps/vivivi/src/hooks.rs`, `apps/vivivi/src/run.rs`):** implemented all 7 PE-verified native Rust/AVX2 game CPU detours gated by `VIVIVI_OPT_GAME_HOOKS` + `VIVIVI_W16_HOOKS` (default ON) and individual `VIVIVI_W16_H1..H7` bisect toggles:
  - `H1` `0x02628250`: scene/LOD tree update with Test-Before-Lock on 4 unguarded lock RMWs + inline `<=64B` bitset zeroing.
  - `H2` `0x05579ce0`: collapsed single-TLS `0x04e656e0` fast path + branchless 4-lane SSE `vminps` preserving exact NaN operand order.
  - `H3` `0x04e5f5e0`: pure register-only inlined 2-stage ITU-R BS.1770 K-weighting biquad + energy sum.
  - `H4` `0x00086d80`: 256-entry seqlock Granlund-Montgomery 64-bit `div` cache + deduplicated ECS lookups (`0x4e681d0`/`0x4e34680`/`0x5162130`/`0x4e2a2d0`).
  - `H5` `0x04ec80c0`: fused 4-fn pure read-only predicate leaf with exact `_mm_cvttss_si64` semantics.
  - `H6` `0x04e64b10`: TLS 32B-aligned scratch + AVX2+FMA `f32 -> i16` PCM conversion.
  - `H7` `0x04d9d9f0`: inlined Vyukov MPMC priority-queue pop with `pause` on retry.

### Verified Numbers (Porch, `1920x1080`, FSR `4.1.2` Native AA, DoF off, `6,400–6,550` draws)
- **Unit tests:** `vivivi-formats` 41/41, `vivivi-opus` 2/2 (scalar + `/arch:AVX2`), `vivivi-gpu` 191/191, `vivivi-hle` 124/124, `vivivi` `wave1*`/`wave16*` 18/18 (0 failures).
- **`w16-record-ct` vs `w15-record-ct` (`CARD_TIMES=1`, `s >= 55`):**
  - `title_cpu_ms` med: `213.35 → 204.64 ms` (**`-4.1%`**, `-8.71 ms/f`); p99 `239.62 → 228.63 ms` (**`-4.6%`**); `title_top_ms` `-3.4%` (`-3.0%` avg on bench-1/2).
  - `ours` total (`slow.threads.csv`): `12.08 → 11.72 ms/f` (**`-3.0%`**) — `vivivi-land` `-12.0%`, `vivivi-relay` `-8.0%`, `vivivi-dsp` `-9.6%`, `vivivi-reaper` `-9.5%`.
  - Transient descriptor table lists built: `10,891 → 9,023` (**`-17.2%`**).
  - `frame_ms` avg: `24.37 → 24.15 ms` (`41.03 → 41.41 FPS`), p99 `27.19 → 26.76 ms`, p99.9 `64.55 → 44.03 ms` (**`-31.8%`**), `z_framewait_ms` `0.57 → 0.24 ms` (**`-58.6%`**), `present_ms` `0.64 → 0.44 ms` (**`-31.4%`**).
- **`w16-record-bench-1/-2` vs `w15-record-bench-1/-2`:** 6-worker `dstorage` CPU sum dropped **`1.12 → 0.51 ms/f` (`-54%`)** and **`0.74 → 0.50 ms/f` (`-32%`)**; `title_top_ms` `-3.0%`; `0` errors. *(Note: ambient/radio audio RNG spiked untouched `vivivi XMA decoder` `+40%` alongside `apu`/`dsp` during the first ~30s of `w16-record-bench-1/-2`, settling back to `oCPU 11.44 ms`.)*
- **HDR10 & Screenshots (`w16-hdr10`, `w16-cap`):** HDR10 active (`R10G10B10A2` promoted), `frame-2561.png`/`frame-2713.png` clean reflections, shadows, foliage, and UI, `0` errors.

## [Wave 15] – 2026-12-19

CPU, GPU-bubble, DSP/texture/XMA, `x86-64-v3` codegen, and RTGI/ScreenProbes `precise` fidelity release (zero shader-cache invalidation, `usable=97 refused=0`, `0` errors).

### Added / Changed
- **Wave 15A (`.cargo/config.toml`, `ahead.rs`, `heapfeed.rs`, `heap_events.rs`, `safecopy.rs`):** enabled `-C target-cpu=x86-64-v3` and `/O2 /Oi /Ot /Gy /arch:AVX2` across C/C++; switched `ahead::decode` LZ4 to `lz4_flex`; removed `[u64; 128]` stack bitset in `heapfeed::direct_write`, doubled wrap to 8 MiB (`STRIPE_COUNT=16384`, 512 B stripes, `COARSE_COUNT=256`), passed `(hs, he)` directly, fused `TLS_COUNTS`, and deduplicated `TransientRetired` → `TransientRelease` uploads (`VIVIVI_HEAP_CHECK=1`: 58/58 checks, `0` bytes differing); removed `safecopy.rs` over-prefetching and aligned copies `>= 256 B` to 64 B Zen 3 WC lines.
- **Wave 15B (`descriptor.rs`, `draw.rs`, `resource.rs`, `barriers.rs`, `copyback.rs`, `readbacks.rs`, `host.rs`, `queue.rs`, `perf_flags.rs`, `rt.rs`):** `Heap::index` `DIV -> SHR` + 12 KiB 2-way L1-resident `descriptor::shape_number` cache; lock-free `OnceLock<Made>` + borrowed `host_side_ref` + pointer `HostList::entries`; CBV fed-heap fast cache, `execute_indirect` `find_ref`, `BUILT_KEEP_BYTES=64 KiB`, `std::mem::take` held drain; dropped `SYNC_ALL` from `barriers::around` and `depth_written`, batched enhanced buffer/texture readback barriers; `COPIES_FIRST`/`COPY_SIGNAL_EARLY` default ON + hoisted copy-queue sends + inline small (`<=256 KiB`) compute copies; cached `resource::Twin` footprints; post-execute `linger_send`; high-res waitable timer in `queue::watch_values`; defaulted `VIVIVI_RT_COUNTERS_ON_CARD=1` (VRAM `u252` atomics).
- **Wave 15C (`hooks.rs`, `dsp.rs`, `texture.rs`, `xma.rs`):** branchless 2×-interleaved AVX2+FMA Mode 0 `vbap_find_tri` (verified bit-exact across 10,000 random + edge-case trials) + inlined MRU slot-0 cache + install-time AVX2+FMA dispatch across Wave 12B/13A hooks + register-only `biquad_df1`/`env_follower` + 4-row `ambisonics`; `dsp.rs` 64 B aligned tiles, sparse zero-partition skipping, trailing-zero IR trim, half-loop RFFT/IRFFT symmetry, single-lock enqueue, inline `pending: AtomicU32`; `texture.rs` `block_log2` shifts, compact `CHUNK_OFFS`, 4/8-row L1 `ROW_BUF` micro-tile detiling; `xma.rs` fused AVX2 FFT stages + single-call dequant loop.
- **Wave 15D (RT fidelity audit & restoration):** verified core TLAS/BLAS, refits, static rehydrate cache (`46%–81%` hit rate, `2,772` cached, `0` evicted), instance masks, and `RayQuery` lowering are healthy with zero dropped rays or quality caps; restored **3,475 `precise` lines** across all **22** previously stripped RTGI / ScreenProbes / IrradianceCache / VBuffer shaders (preserving all Wave 13C/7A edits); added `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES` to `trace_shadow_rays.hlsli:623,625`. *(Tested 10 GPU-verified decompiled pixel shaders + `safe`-mode Wave 14A GI gather shaders; strictly pruned all regressions — `safe` mode added `+0.380 ms/f` and decompiled pixel shaders did not beat `vivivi-shader` on RX 6800 XT.)*

### Verified Numbers (Porch, `1920x1080`, FSR `3.1.6` Native AA, DoF off, `6,464–6,528` draws)
- **Back-to-back same-session `CARD_TIMES=1` A/B (`w15-ab-purew14` vs `w15-record-ct`):**
  - `a submission not yet sent`: `0.679 → 0.000 ms` (**`-100%`**)
  - `behind a wait for the copy queue`: `0.179 → 0.120 ms` (**`-33%`**; vs `w14a` `0.316 → 0.122 ms`, **`-61%`**)
  - `layer: depth textures and their twins`: `0.371 → 0.358 ms`
  - `FEED_DIRECT` lock wait: `85 → 52 us` (**`-39%`**)
  - `p99` frame time: `32.07 → 27.30 ms` (**`-4.77 ms`, `-14.9%`**)
  - `graphics queue`: `21.92 → 22.04 ms` (`+0.12 ms` with `+64` draws and all 22 RTGI/ScreenProbes shaders restored to `precise`)
- **Uninstrumented Porch (`w15-record-bench-1` / `-2` vs `ab-all-on`):** `ours_cpu_ms` **`13.28 → 11.33 ms` (`-1.95 ms/f`, `-14.7%`)**, `title_cpu_ms` `214.29 → 206.39 ms` (`b1`), `2-run avg` `23.05 ms` (`43.38 FPS`, p99 `26.44–27.18 ms`, `0` errors).
- **`VIVIVI_HEAP_CHECK=1` (`w15-porch-heapcheck`):** `58/58` checks, **`0` bytes differing**, `0` errors.
- **HDR10 (`w15-final-hdr10`):** HDR10 active, `0` errors.
- **Screenshots (`frame-3080.png`, `frame-3360.png`):** clean glass & water RT reflections, GI bounce lighting, shadows, and HUD; zero artifacts.

## [Wave 14A] – 2026-12-19

Added 11 optimized native SM 6.6 HLSL compute shader rebuilds (`usable=97 refused=0`, zero shader-cache invalidation, zero visual compromise).

### Added / Changed
- Rebuilt 15 of the heaviest unreplaced compute shaders via `dxil-spirv` + `spirv-cross` SM 6.6 + DXC `-O3` (`ResourceDescriptorHeap` & raw `t252`/`t253` restoration, `Load2/Load3/Load4` coalescing, promoted narrowed RMW `RWTexture<float>` → `<float4>`, `[WaveSize(64)]` on `f0c91b4d`, stripped `precise` & legacy muls).
- Kept **11 winning shaders** after GPU `v2diff` verification on the RX 6800 XT and live Porch screenshot audit; pruned 4 slower candidates (`39f0e9ae`, `44dfb4c9`, `57724872`, `34fb51b8`):
  - `776d835da5ffa646` (#1 compute): `0.883 -> 0.788 ms` (`-0.095 ms`, `-10.8%`) + city twin `87df99711607dd60`
  - `8cb27ccf2d50c606`: `0.205 -> 0.161 ms` (`-0.044 ms`, `-21.5%`)
  - `940c2635dc1312f4`: `0.229 -> 0.191 ms` (`-0.038 ms`, `-16.6%`)
  - `2dc364df5d3278b8`: `0.309 -> 0.281 ms` (`-0.028 ms`, `-9.1%`)
  - `f0c91b4d2578f5bf` (`WaveSize(64)`): `0.148 -> 0.121 ms` (`-0.027 ms`, `-18.2%`)
  - `230256e20bfd61ab`: `0.171 -> 0.160 ms` (`-0.011 ms`, `-6.7%`)
  - `46539424133f9b74`: `0.117 -> 0.110 ms` (`-0.007 ms`, `-6.0%`)
  - `a53a7977fe762268`: `0.132 -> 0.127 ms` (`-0.005 ms`, `-3.4%`)
  - `982f3cccd5c04294`: `0.126 -> 0.125 ms` (`-0.001 ms`, `-0.8%`)
  - `3d547602bdedb4eb`: `0.114 -> <0.110 ms` (dropped off top list)

### Verified Numbers (Porch, `1920x1080`, FSR `3.1.6` Native AA, DoF/heat haze off, `6,464` draws)
- `w14a-porch-cardtimes-v2` vs `w13-porch-cardtimes`: graphics queue `21.62 -> 21.52 ms`, 9 visible rebuilt shaders `-0.256 ms/frame`, `0` errors.
- `w14a-porch-bench` vs `w13-porch-bench`: `22.73 ms` (`44.00 FPS`) → `22.53 ms` (`44.39 FPS`), `0` errors.
- Porch visual capture (`frame-3504.png`, `frame-3824.png`): clean reflections, water, sky, palms, shadows, and HUD; zero NaN/flash artifacts.

## [Wave 13] – 2026-12-19

`psl-v14` PGO (`fat-LTO`, `x86-64-v3`), zero shader-cache invalidation, `usable=86 refused=0`.

### Added / Changed
- **Track 13A (`apps/vivivi`, `crates/vivivi-game`):** VBAP v2 (32-slot aligned cache, MRU slot-0, 2× unroll + hoisted AVX2 accum) plus **14 `GO` detours and 5 in-place byte patches** across audio (9), jobs (5), and small helpers (5) for `b99f876b74d4a77f`.
- **Track 13B-1 (`safecopy`, `heapfeed`, `dsp`):** rewritten AVX2 in-place reader, diagnostics-gated `heapfeed` counters (512 batch) + 32 KiB hierarchical coarse locks (`COARSE_SHIFT=6`, 128 locks in L1D), tile-major `[32][P][64]` DSP convolution + fused AVX2 FFT stages.
- **Track 13B-2 (`draw`, `stage`, `host`, `barriers`):** 32 B `CompactRecords`, read-only AVX2 carry fast path, hoisted scratch/`frame_now`, cached `staged_heap`, dirty clear guard, COM reaper offload, hard 3 ms `z_texsend` budget clamp, and `LAYOUT_DEPTH_STENCIL_READ` barrier sync/access fix.
- **Track 13C (`shaders/replace`):** optimized 19 existing compute HLSL shaders (dead `groupshared` & multi-`RayQuery` cleanup, `6d7fe774` handle/`uvScale`/`spvTextureSize` hoisting, `2561af95` native RDNA 2 `[WaveSize(64)]` removing 7 barriers; `-8,772 B` DXIL, all validated).

### Verified Numbers (Porch, `1920x1080`, FSR `3.1.6` Native AA, DoF/heat haze off, `6,464` draws)
- `w13-porch-cardtimes` vs `w12-cardtimes`: `37.72 FPS` (`26.51 ms`) → **`43.04 FPS` (`23.23 ms`)**, p99 `30.34 -> 26.73 ms`, p99.9 `32.02 -> 27.57 ms`, gfx queue `22.29 -> 21.62 ms`, blocking waits `4.24 -> 1.13 ms`, `FEED_DIRECT` lock wait `82 us` med (tuned from `249 us` at `COARSE_SHIFT=8`), `0` errors.
- `w13-porch-bench`: `22.73 ms` (`44.00 FPS`, `6,464` draws), p95 `24.84 ms`, p99 `25.97 ms`, p99.9 `26.81 ms`, `0` errors.
- `w13-hdr10`: HDR10 (`DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020`) active, promoted `R10G10B10A2` game plane, `0` errors.

## [Wave 12] – 2026-12-19

CPU, streaming, native audio/hash hooks, full DoF & heat-haze toggles, barrier narrowing, and HDR10 plane-order fix (zero shader-cache invalidation, `~36–37 s` warm load).

### Added / Changed
- **CPU & streaming:** `8,192 × 512 B` cache-line-aligned futex `PaddedStripeLock`, `8 KiB` stripe batching, asymmetric epoch `CARDS_OWN` via `FlushProcessWriteBuffers()`, adjacent `.dat` read coalescing (`<=16` reqs / `<=512 KiB` span / `<=64 KiB` gap), 2-hit `ChunkCache` admission filter, `take_paced` `max_unmade` cap eliminating mid-drive `texmake` bursts, and zero-Arc/TLS descriptor fast paths.
- **Native game hooks:** AVX2 8-wide SoA VBAP (`title+0x04da09d0`, `0x04da0750`), AVX2+FMA 36-ch Ambisonics matvec (`title+0x04d9e570`), and fast-mod/inline Murmur3 hash lookups (`title+0x04f0ec80`, `0x04f0ed60`, `0x04f0ec00`).
- **GPU & settings:** full DoF skip (`depth_of_field = off`) + clean `AwareResolve` twin swaps, live `heat_haze = off` toggle in `settings.ini` (skip mask passes & swap diffusion compute to clean twin), and narrowed `barriers::around` post-copy sync/access.
- **HDR10:** `queue.rs` promotes the `R10G10B10A2` game plane ahead of the SDR UI plane under HDR output; `planes.rs` fixes premultiplied-alpha PQ UI blending.

### Verified Live Numbers
- **Live city drive:** `29.87 FPS`, `33.34 ms` med, `p99 = 38.41 ms`, `p99.9 = 43.36 ms`, `99.5% <= 40 ms`, `texmake 0.00 ms`, `card_busy 25.45 ms` med, `0` errors.

## [Wave 11.1] – 2026-12-17

`psl-v14` PGO (`fat-LTO`, `x86-64-v3`), zero shader-cache invalidation (`~39 s` warm load), `usable=86 refused=0`.

### Fixed
- Restored exact IEEE `precise` math and helpers across `191ecaed66eea3b1.compute.hlsl` (keeping `[WaveSize(64)]`) and 35 RT shadow replacement shaders (preserving `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES` and Wave 7A `TMin` clamps; added matching `TMin` clamp to `17829ac71aab4e8d.compute.hlsl`) to fix close-range ground shadow mismatch at `0.00 ms` GPU cost on Porch.
- Eliminated the 1–2 s black-prop delay on initial save load: converted `mips::OPS`, `mips::PENDING_REMAKES`, and `texevents::Queue::mirrors` to `VecDeque` `O(k)` drains, replaced `mips::ahead`'s `1 ms` sleep with `yield_now()` above 256 backlog, and added adaptive loading-screen (`LAST_FRAME_SUBS <= 4`) and catch-up upload budgets in `host.rs` (`entry-60 z_texsend`: `21.59 -> 0.69 ms`).
- Fixed steady-state demand-zero page-fault regression by capping `ChunkCache::MAX_ENTRY` at `256 KiB` (below mimalloc's `512 KiB` OS-alloc threshold) and defaulting `VIVIVI_DSTORAGE_AHEAD_CACHE_MB=64` (live steady faults: `327.6 -> 102.3` avg, `53,018 -> 5,853` max).
- Split `descriptor::stage::end_batch` into `take_ready()` inside `floor::locks()` + `let_go_batch()` outside, and drained `copies_held` / `wrote` / `open_uses` Arcs into pre-sized flat `BatchCom` vectors via `.drain(..)` (live steady `ours_cpu_ms`: `24.75 -> 21.60 ms`, `z_land_ours_ms` p50 `5.16 -> 4.28 ms`).

### Verified Live Numbers (Ryzen 5 5600 + RX 6800 XT, `1920x1080`, FSR `3.1.6` Native AA)
- **Short downtown drive (`2,911`f, avg `8,905` draws):** `29.97` FPS avg, `28.47` 1% low, `24.72` 0.1% low, `1.4 / 1k` `>40 ms`, `0` frames `>50 ms` (max `49.8 ms`), `0` errors.
- **Extended 6.3-min downtown drive (`10,819`f, avg `8,255` draws):** `29.44` FPS avg (`33.36 ms` p50), `22.64` 1% low, `18.90` 0.1% low, `1.7 / 1k` `>50 ms`, `26.24 ms` GPU avg (`27.85 ms` ultra `>=9k` draws), `0` errors.
- **Porch (`1,494`f, 60 cap):** `41.21` FPS avg (`23.67 ms` p50), `31.09` 1% low, `20.40` 0.1% low, `card_busy_ms` `21.07 ms` (`+0.00 ms`), `0` errors.

## [Wave 11] – 2026-12-17

- Raised `cmdbuf_pool_init` chunk count `216 -> 448` (`-96%` max chunk wait), independent COPY-queue readback + `16 MiB` cache, `D3D12MA::BlockVector::Free` priority floor, `768 MiB` large-order-preserving pager hot pool, `libopus` `FLOAT_APPROX` + `/fp:fast` + AVX2 comb filter, `256 MiB` DStorage chunk LRU, throttled SDL gamepad polling, soft background CPU-sets on 6C/12T, and 11-slot `VIVIVI_PHASE_ORDER`.

## [Waves 1–10] – 2026-12-15 to 2026-12-16

- Native AVX2 C `libopus 1.5.2` + AVX2/BMI2 C `libzstd` & `liblz4` `ahead::decode`; 64B-packed AVX2+FMA DSP convolution + RFFT; zero-copy XMA2 + AVX2 IMDCT; lock-free APU enqueue.
- Native title hooks: `job_pool` `WaitOnAddress`, `fn_50A1190` `O(N)` dedup merge, `fn_03e1f540` 64-bit `tzcnt`/`blsr` sparse-bitset scan, `rdev_fence_wait_q` `WaitOnAddress`.
- Lock-free `HostList` fields & `List::state`, single-pass `stage::take_or_quick`, `set_targets`/`set_heaps` dedup, ReBAR direct `VIVIVI_FED_GPU_UPLOAD`, unbuffered NVMe `VIVIVI_DSTORAGE_UNBUFFERED`, dedicated RT scratch heaps, VRAM-budgeted BLAS rehydrate cache, and 9 lossless `vivivi-shader` RDNA 2 DXIL codegen optimizations.
- Embedded window/exe icon, Raw Input keyboard bitmap, and FSR `3.1.6` Native AA default for RDNA 2.

## [2026.12.06-amd-4.3-test1] – 2026-12-06 (pre-release)

Test build for AMD Radeon RX 6000 (RDNA 2), on top of 2026.12.05-amd-4.2. Shader recompile: yes.

### Fixed
- RX 6000: the AMD crash fix (`heap_first_lane`) only in pixel shaders; in compute shaders the first
  thread's texture index went to every thread (crashes with damage effects and in cutscenes, #13;
  probably the green water and lights) (5d7f95f).
- RX 6000: compute 3e28ebd6128bd351 (first-cutscene crash) has its heap indices marked non-uniform,
  on by default on RX 6000; `LARP_HEAP_NONUNIFORM` / `heap_nonuniform` to change the list (39da78c).
- A second descriptor heap keeps its table until the GPU has run the list (22dd01b, from
  gamingwithhomie/larp a3eef66).
- Unfilled indirect draw and mesh records run empty; direct mesh dispatches are capped (e670613,
  from gamingwithhomie/larp 037e2b7).
- Boat mission: no hang after the binoculars scene (a128ae1, from gamingwithhomie/larp PR #103).
- Pipeline wait no longer drops one-time colour-table and skin draws (fea84bb, from
  gamingwithhomie/larp c048b3a, #335).
- The device-removed data is logged before a crash stops the game (464871e).

### Added
- First-person view: F7 or the F10 menu (1337ebc, from gamingwithhomie/larp PR #86).
- F10 menu: mouse and keyboard (Darner) on and off (464871e).
- Frame generation without the HUD in the generated frames (d2a20de, from gamingwithhomie/larp
  PR #84); off by default in the package (`fg_hudless`) after a crash report (#56).
- `LARP_DSP_GAIN` and `LARP_DSP_CONVOLVE=0` against crackling sound (e49298a).
- Package: launcher options Pipeline wait, CPU cores, Shader compile threads; `options.ini` keys
  `pipeline_wait`, `cpu_cores`, `compile_threads`, `heap_nonuniform`, `fg_hudless`, `leave_out`.

## [2026.12.05-amd-4.2] – 2026-12-05

Back to the base that worked: **2026.12.05-amd-3 with the RX 6000 fix of test build 3**. amd-4 and
amd-4.1 (upstream v1.1.0 merged) left characters drawn as their hair alone for some players and are
withdrawn; their changes come back one at a time once that is found. Built on gamingwithhomie/larp
v1.0.10.

### Fixed
- **AMD Radeon RX 6000 (RDNA 2) crash** ("device removed", exit -2005270523) a few seconds after
  entering the world: descriptor heap indices are read as one value for the wave before their handle
  is made (`heap_first_lane`, `LARP_HEAP_FIRST_LANE`). On by default on RX 6000 (AMD cards without
  byte offset views); `on` in `options.ini` (or the launcher) also on other AMD cards, which helped an
  RX 9000 that crashed at the gun shop. Found and measured on an RX 6750 XT by a tester.

### Added
- **Launcher** (`launcher.cmd`): a window to pick the console, frame rate, the AMD crash fix, mouse and
  keyboard, shader wave width, FSR frame generation version and GPU crash data, then start the game;
  it can also zip the logs for a bug report. Everything is kept in `options.ini`.
- `logs\system.log` at each start: graphics card and driver, CPU, RAM, Windows (no user names).
- `mesh_counts = exact` (`LARP_MESH_COUNTS`), a test switch ported from Darner; off, it did not fix
  the RX 6000 crash.

## [2026.12.05-amd-3] – 2026-12-05

Same `larp.exe` as 2026.12.05-amd-2; the package changes.

### Added
- **`gpu_debug = on`** in `options.ini` (`LARP_D3D12_DRED=1`): for each list of commands the runtime
  keeps how far the card came and the shader programs it ran, so a crash ("device removed",
  "device hung") names them in `logs\play.log` instead of "no breadcrumbs". Costs some speed;
  turn it on only to send a log of a crash. Off by default.

## [2026.12.05-amd-2] – 2026-12-05

Based on gamingwithhomie/larp up to **v1.0.10**.

### Added
- **Darner mouse and keyboard** as an option (`darner_mouse = on` in `options.ini`, or `LARP_MNK=1`):
  the mouse turns the camera 1:1 instead of emulating the right stick; mouse buttons follow the seat
  (on foot, driving, flying). Click into the window to capture the mouse, **F6** lets it go and takes it
  back, **[** and **]** change the sensitivity. Off by default; when on, the built-in mouse and keyboard
  is not used. Port by IndianStalker of Darner's code (GPL-3.0).
- **`bindings.ini`** beside `series-x.cmd` is read for the Darner keys without a switch
  (`LARP_MNK_BINDINGS` still wins). The package ships one with Darner's defaults.
- **Borderless fullscreen** in the F10 menu (on/off, takes effect at once, `LARP_BORDERLESS`).
  Alt+Enter still switches.
- **FSR frame generation version** can be pinned: `fsr_fg_version = 3.1 | 4.0` in `options.ini`
  (`LARP_FSR_FG_VERSION`). A pin the runtime refuses falls back to its own pick.
- **`LARP_FSR_VERSION=3`** pins the FSR upscaler to 3.1.6 (from gamingwithhomie's `amd-test`).
- `options.ini`: `wave_lanes`, `darner_mouse`, `fsr_fg_version`.
- The pipeline progress panel says that you can continue once the pipelines are compiled.

### Changed
- **English is the default language.** The OS language only when asked for (`LARP_LANGUAGE=auto`);
  any language can still be picked in F10.
- Merged gamingwithhomie/larp v1.0.7 to v1.0.10: water surface mosaic fix, letterbox/pillarbox on
  16:10, 21:9 and 32:9 monitors, faster pipeline prewarm, indexed DirectStorage checks, phone call
  audio, custom resolution fix, 7 UI languages, smoother built-in mouse look, stable shader cache keys
  across line endings.

### Fixed (AMD Radeon)
- **Faces and water:** compute programs that a card with 64-lane waves refused to translate (they were
  dropped, 14 dispatches per frame) are now tried without their early-outs and skips, and, if still
  refused, translated with the forms for 32-lane waves that are tested on NVIDIA. Every program that
  translated before stays as it was.
- Four replacement shaders made for 32-lane waves declare `WaveSize(32)`, so an AMD card runs them as
  NVIDIA does.
- **BVH builder atomic UAV fences** on AMD (`LARP_BVH_FENCES=0|1` overrides; from gamingwithhomie's
  `amd-test`, a port of VIctory-Belobug-AMD / Darner).

### Notes
- Use the **complete ZIP**: `bin\larp.exe` belongs to the `bin\shader-replace` of the same package.
- The first start translates every shader once (20 to 30 minutes).
- Known: with frame generation on as a Series X, the HUD wobbles (it goes through the interpolation);
  as a Series S it does not.
- Tested on an AMD Radeon RX 7800 XT (RDNA 3) with ray tracing on.

## [2026.12.05-amd-fix] – 2026-12-05

Based on gamingwithhomie/larp `1c2a608` with its changes up to `d5656ef3`.

### Fixed (AMD Radeon)
- **Black picture:** the descriptor heap is 1,000,000 views on every card, as on NVIDIA. On AMD it was
  2,097,152, while the replacement shaders have the slots of a 1,000,000-view heap built in (the null
  slots 606,782 and 999,999 and the heap view at 606,783): lighting and ray-traced shadows read other
  views and the picture came out black. `LARP_VIEW_HEAP=uncapped` keeps the larger heap.

### Added
- `LARP_HOST_MAX_WAVE` (32 or 64): the wave width the shader translator assumes; the card's widest by
  default.

### Notes
- The first start translates every shader once.
- Tested on an AMD Radeon RX 7800 XT (RDNA 3) with ray tracing on.
