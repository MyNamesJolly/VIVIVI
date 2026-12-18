# Changelog

Changes of this fork (`MyNamesJolly/VIVIVI`) on top of [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp) / `larp-amd`.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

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
