# VIVIVI (MyNamesJolly Performance Fork — Wave 11.1)

A heavily optimized fork of [VIctory](https://github.com/Marvisak/VIctory) / [larp](https://github.com/gamingwithhomie/larp), a compatibility layer that runs an Xbox Series title natively on Windows from files the user supplies.

**This repository contains no game files, code, or assets.** You need your own copy of the game. It is not affiliated with or endorsed by the game's developer or publisher.

> **Current Build:** **Wave 11.1 (`psl-v14` PGO, fat-LTO, `x86-64-v3`)** — focused on 6C/12T + RDNA 2 (RX 6000) smoothness, locked 30 FPS city driving, accurate ray-traced shadows, fast save-load texture draining, native AVX2 audio/compression, and low frame-time variance.

---

## Measured Performance (Wave 11.1)

### Test Rig & Settings
| Component | Specification |
|---|---|
| **CPU** | AMD Ryzen 5 5600 (6C / 12T) |
| **GPU** | AMD Radeon RX 6800 XT (RDNA 2, 16 GB VRAM, ReBAR, driver `32.0.21045.29003`) |
| **RAM** | 32 GB DDR4 |
| **Display / Upscaler** | `1920x1080`, **FSR `3.1.6` Native AA** (`VIVIVI_FSR_VERSION=3.1`) |
| **Profile** | `series-x`, `release-max` + fat-LTO + PGO (`x86-64-v3`) |
| **Build Errors** | `0` errors, `86/86` replacement shaders active (`usable=86 refused=0`) |
| **Warm World Load** | `~39 s` (zero shader-cache invalidation from Wave 11) |

### Porch Benchmark (`1920x1080`, 60 FPS Cap, FSR 3.1.6 Native AA)
| Metric | Wave 11 (`1,904`f) | Wave 11.1 (`1,494`f) | Change |
|---|---:|---:|---|
| **Average FPS** | `43.05` (`23.23 ms`) | `41.21` (`24.26 ms`) | p50 `22.85 -> 23.67 ms` |
| **1% Low** | `33.32` (`30.02 ms`) | `31.09` (`32.16 ms`) | — |
| **0.1% Low** | `20.53` (`48.71 ms`) | `20.40` (`49.02 ms`) | — |
| **GPU `card_busy_ms`** | `21.07 ms` | **`21.07 ms`** | **`+0.00 ms`** (exact shadow math restored free) |
| **Layer CPU (`ours_cpu_ms`)** | `13.24 ms` (p50 `13.04`) | **`12.12 ms` (p50 `11.66`)** | **`-10.6%` p50** |
| **Landing (`z_land_ours_ms`)** | p50 `5.20 ms` | **p50 `4.62 ms`** | **`-0.58 ms` p50** |
| **Pre-world `z_texsend`** | `1.02 ms` | **`0.08 ms`** | Backlog drained before world entry |
| **Entry-60 `texmake_ours_ms`** | `0.82 ms` (max `30.6`) | **`0.17 ms` (max `5.1`)** | **`-79%` avg, `-83%` max** |

### Live City Driving (`1920x1080`, 30 FPS Cap, FSR 3.1.6 Native AA)
| Run | Steady Frames | Draws (Avg / Max) | Avg FPS (ms) | Median | 1% Low | 0.1% Low | `>40 ms` | `>50 ms` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| **Wave 11** (`prev`) | `6,481` | `9,278` / `28,160` | `29.77` (`33.59 ms`) | `33.33 ms` | `25.27` (`39.57 ms`) | `21.07` (`47.45 ms`) | `8.3 / 1k` | `3` (max `138.2 ms`) |
| **Wave 11.1 — Short Drive** | `2,911` | `8,905` / `17,088` | **`29.97` (`33.37 ms`)** | `33.33 ms` | **`28.47` (`35.13 ms`)** | **`24.72` (`40.46 ms`)** | **`1.4 / 1k`** | **`0`** (max `49.8 ms`) |
| **Wave 11.1 — 6.3-min Drive (All)** | `10,819` | `8,255` / `16,192` | **`29.44` (`33.96 ms`)** | `33.36 ms` | `22.64` (`44.17 ms`) | `18.90` (`52.92 ms`) | `27.9 / 1k` | `1.7 / 1k` (`18`f) |
| **Wave 11.1 — Heavy (`>=7k` draws)** | `8,747` | `8,813` / `16,192` | `29.44` (`33.97 ms`) | `33.37 ms` | `22.44` (`44.56 ms`) | `19.07` (`52.44 ms`) | `33.4 / 1k` | `1.7 / 1k` (`15`f) |
| **Wave 11.1 — Ultra (`>=9k` draws)** | `3,685` | `9,926` / `16,192` | `29.29` (`34.14 ms`) | `33.39 ms` | `22.24` (`44.95 ms`) | `19.20` (`52.07 ms`) | `39.3 / 1k` | `1.6 / 1k` (`6`f) |

**Key live-drive improvements (Wave 11 → Wave 11.1):**
- World-entry texture backlog (`entry-60 z_texsend`): **`21.59 ms` → `0.69 ms` (`31×` faster)** — eliminates the 1–2 s black-prop delay on initial save load.
- Steady page faults / frame: **`327.6` → `102.3` avg (`-69%`), `53,018` → `5,853` max (`-89%`)** (`1.0` median in the 6.3-min drive).
- Readback sync stalls (`card_ms`): **`0.00 ms` avg, `0.6 ms` max** across all `11,069` frames.
- GPU headroom under 30 FPS cap: **`26.24 ms` avg** (`27.85 ms` in ultra `>=9k`-draw scenes), leaving ~5–7 ms margin for streaming/encoding.
- CPU split on the 6.3-min drive: **`91.7%` title (`280.9 ms` across cores)** vs **`8.3%` translation layer (`25.5 ms` across cores)**.

*(Two one-time `pipewait` pipeline compiles occurred in the 6.3-min drive at `f=6208` / `f=12023` when visiting new areas; both are cached afterward. Note that the Porch average delta reflects run-to-run CPU/draw variance while median layer CPU and GPU time were flat/improved.)*

---

## Major Changes (Waves 1–11.1)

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

> **Note:** On **RDNA 2 (RX 6000)** GPUs, keep `VIVIVI_FSR_VERSION=3.1` (`FSR 3.1.6` Native AA). On newer GPUs with native FP8 support, you can remove that line to use FSR 4.1.2. Also make sure to copy **both** `vivivi.exe` **and** the compiled `shader-replace\*.dxil` files into `VIVIVI\bin\`.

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

Download the pre-built release archive from **[GitHub Releases (`VIVIVI-Wave11.1-win64.zip`)](https://github.com/MyNamesJolly/VIVIVI/releases/latest)** — it already includes `vivivi.exe`, all 86 compiled `shader-replace\` DXILs, FSR 3.1/4 DLLs, SDL3, D3D12 Agility SDK, and pre-tuned launchers.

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
