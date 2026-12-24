//! `vivivi`: the command-line front end.
//!
//! Every command reads the user's own files and writes only to stdout or to
//! the user's cache directory (outside the repository).

mod advisor;
mod agility;
mod census;
mod copyback;
mod discord;
mod heap_events;
mod hooks;
mod inspect;
mod jobpool;
mod joinwake;
mod mips;
mod model_times;
mod mods;
#[cfg(windows)]
mod nvprofile;
mod occlusion;
mod pieces;
mod poolfix;
mod poolfull;
mod rt_collector;
mod run;
mod shader;
mod shader_pack_mem;
mod subrender;
mod title_opt;
mod translate;
mod ziplogs;

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};

/// The process's Rust allocator. With the `mimalloc` feature (larpcity/larp
/// feb3edc): `vivivi_gpu::Heap`, mimalloc v3 where `VIVIVI_MIMALLOC` says
/// (every block of ours, only the shader translations' or none) and the
/// system's heap elsewhere, each block freed by the allocator it came from.
/// It replaces no `malloc`: only what goes through Rust's global allocator
/// can come from mimalloc (ours, and the blocks `XMemAllocDefault` takes
/// with `std::alloc::alloc`), while the title's CRT `malloc`,
/// `XMemVirtualAlloc`, the graphics runtime and the driver keep the
/// system's heaps and `VirtualAlloc`. Without the feature: the system's
/// heap, as before.
#[cfg(all(feature = "mimalloc", not(feature = "diagnostics")))]
#[global_allocator]
static HEAP: vivivi_gpu::Heap = vivivi_gpu::Heap;

/// In diagnostics builds every block of ours is counted on its way to the
/// allocator (`vivivi_gpu` `copystat`'s memory lines). Only this binary's
/// own `diagnostics` feature selects it: the tests, and a build that turns
/// on just `vivivi-gpu/diagnostics`, leave their allocator uncounted and
/// those counters at zero.
#[cfg(all(feature = "mimalloc", feature = "diagnostics"))]
#[global_allocator]
static HEAP: vivivi_gpu::Counting<vivivi_gpu::Heap> = vivivi_gpu::Counting(vivivi_gpu::Heap);

#[cfg(all(not(feature = "mimalloc"), feature = "diagnostics"))]
#[global_allocator]
static HEAP: vivivi_gpu::Counting<std::alloc::System> = vivivi_gpu::Counting(std::alloc::System);

#[derive(Parser)]
#[command(
    name = "vivivi",
    version = option_env!("VIVIVI_VERSION").unwrap_or(env!("CARGO_PKG_VERSION")),
    about = "Run an Xbox Series title natively on Windows"
)]
struct Cli {
    /// Display language (e.g. en, de, fr, pl, tr, zh-CN, zh-TW, auto).
    #[arg(long, global = true, value_name = "TAG")]
    lang: Option<String>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Summarise one PE image: headers, sections, imports, TLS, build id.
    Inspect {
        file: PathBuf,
        /// List every imported function.
        #[arg(long)]
        imports: bool,
        /// List every exported function.
        #[arg(long)]
        exports: bool,
    },
    /// Aggregate the imports of every PE image under the given paths and
    /// show which ones our runtime covers. Defaults to the game directory
    /// (`VIVIVI_GAME_DIR`).
    Census {
        paths: Vec<PathBuf>,
        /// Do not count host pass-through as covered.
        #[arg(long)]
        strict: bool,
        /// List every missing `dll!function`, most used first.
        #[arg(long)]
        missing: bool,
    },
    /// List the `dll!export` pairs an import library describes.
    LibExports {
        lib: PathBuf,
        /// List every export, not just per-DLL counts.
        #[arg(long)]
        list: bool,
    },
    /// Find shader containers in files or directories (also inside engine
    /// archives, if uncompressed) and report their layout.
    ShaderInfo {
        paths: Vec<PathBuf>,
        /// Print one line per container found.
        #[arg(long)]
        verbose: bool,
        /// Also list the decoded native instructions (implies --verbose).
        #[arg(long)]
        disasm: bool,
    },
    /// Run every shader found (containers, SGD5 files) through the
    /// translator and report what it cannot handle yet.
    Translate {
        paths: Vec<PathBuf>,
        /// Check emitted DXIL with dxil.dll's validator (`VIVIVI_DXIL`,
        /// else the newest Windows SDK's).
        #[arg(long)]
        validate: bool,
        /// Also create a host D3D12 pipeline for each emitted shader.
        #[arg(long)]
        pipelines: bool,
        /// Print one line per program and outcome.
        #[arg(long)]
        list: bool,
        /// Worker threads (default: every logical core).
        #[arg(long)]
        jobs: Option<usize>,
    },
    /// Prepare, map and bind a title executable; with --execute, run it.
    Run {
        exe: PathBuf,
        /// What unimplemented imports do when called.
        #[arg(long, value_enum, default_value_t = Unimplemented::Trap)]
        unimplemented: Unimplemented,
        /// Disable host pass-through (everything must be implemented by us).
        #[arg(long)]
        strict: bool,
        /// Actually start the title. Without it, stop after binding.
        #[arg(long)]
        execute: bool,
        /// The console model the title sees (device type, memory).
        #[arg(long, value_enum, default_value_t = Console::SeriesX)]
        console: Console,
        /// The title's budget for streamed memory (texture levels and
        /// geometry) in MB, in place of the one it sets for the console it
        /// sees: for a card with less memory than that console. Lower
        /// only; the title drops levels to fit.
        #[arg(long, value_name = "MB")]
        stream_budget: Option<u64>,
        /// The budget of the card's memory the layer goes by, in MB, in
        /// place of the system's where it is lower: for a card other
        /// programs share, or to run as a smaller card.
        #[arg(long, value_name = "MB")]
        card_budget: Option<u64>,
        /// Arguments for the title, after `--` (it reads the whole command
        /// line; a title that relaunches itself passes some).
        #[arg(last = true)]
        title_args: Vec<String>,
    },
    /// Show the paths the environment gives (`VIVIVI_GAME_DIR`,
    /// `VIVIVI_CACHE_DIR`, `VIVIVI_DATA_DIR`) and check them.
    Config,
    /// Bundle the latest logs and settings into a `.zip` with the Windows
    /// username stripped out for safe bug reports.
    ZipLogs,
    /// Inspect or set NVIDIA's shader heap (driver setting `0x001ABC0F`) to
    /// 1024 or 2048 MiB to prevent `0x887A0005` Device Lost crashes.
    #[cfg(windows)]
    NvProfile {
        /// Set the shader heap to 1024 or 2048 MiB (requires Administrator).
        #[arg(long, value_name = "MB")]
        mb: Option<u32>,
        /// Remove the "VIVIVI (shader heap)" profile (requires Administrator).
        #[arg(long)]
        remove: bool,
        /// Extra executable names to include alongside `vivivi.exe`.
        #[arg(long = "exe", value_name = "EXE")]
        exes: Vec<String>,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Unimplemented {
    Trap,
    Zero,
}

#[derive(Clone, Copy, ValueEnum)]
enum Console {
    SeriesX,
    SeriesS,
}

/// The instrumented build of a profile-guided one only
/// (`RUSTFLAGS="-Cprofile-generate=<dir> --cfg vivivi_pgo"`): the timed runs
/// end the process by killing it, so the counters never reach a file at
/// exit. A thread zeroes them 5 s after the world is first seen, so that
/// the menu and the loading weigh nothing, and then writes them every 60 s,
/// or every `VIVIVI_PGO_EVERY` seconds (each write merges the counts since the
/// write before into the file and resets them; `LLVM_PROFILE_FILE` names the file). A write is a hitch of 0.15 to
/// 0.35 s in play (w36-pgogen-chk-p, every 20 s then): once a minute for a
/// drive that trains the profile.
#[cfg(vivivi_pgo)]
fn pgo_dumps() {
    unsafe extern "C" {
        fn __llvm_profile_write_file() -> i32;
        fn __llvm_profile_reset_counters();
    }
    let _ = std::thread::Builder::new().name("vivivi-pgo".into()).spawn(move || {
        while !vivivi_gpu::harness::world_seen() {
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        std::thread::sleep(std::time::Duration::from_secs(5));
        // SAFETY: the profiling runtime's own entry points (an instrumented build).
        unsafe { __llvm_profile_reset_counters() };
        let every = std::env::var("VIVIVI_PGO_EVERY").ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|s| *s >= 5).unwrap_or(60);
        eprintln!("PGO counters reset; written every {every} s from now");
        loop {
            std::thread::sleep(std::time::Duration::from_secs(every));
            // SAFETY: as above.
            let r = unsafe { __llvm_profile_write_file() };
            // The file's name merges (`%m`): a write adds what the file held to the counters
            // and writes the sum. Without a reset the next write added the file to counters
            // that already held it, so each minute before weighed twice the one after it (the
            // drive of 12 December: the first minute after the world was half of the profile).
            // SAFETY: as above.
            unsafe { __llvm_profile_reset_counters() };
            eprintln!("PGO counters written ({r}) and reset");
        }
    });
}

fn main() -> Result<()> {
    // The switches' old names (LARP_*) first: logging reads VIVIVI_LOG.
    vivivi_core::oldnames::adopt_old_switches();
    vivivi_core::logging::init();
    #[cfg(vivivi_pgo)]
    pgo_dumps();
    // `VIVIVI_MIMALLOC` / `VIVIVI_MIMALLOC_LEAN`: before any thread of ours.
    vivivi_gpu::heap::configure();
    vivivi_tracy::thread_name("vivivi-main");
    vivivi_tracy::wait_for_profiler();
    let cli = Cli::parse();
    vivivi_core::i18n::initialize(cli.lang.as_deref());
    match cli.command {
        Command::Inspect {
            file,
            imports,
            exports,
        } => inspect::run(&file, imports, exports),
        Command::Census {
            paths,
            strict,
            missing,
        } => census::run(paths, strict, missing),
        Command::LibExports { lib, list } => inspect::lib_exports(&lib, list),
        Command::ShaderInfo {
            paths,
            verbose,
            disasm,
        } => shader::run(paths, verbose || disasm, disasm),
        Command::Translate {
            paths,
            validate,
            pipelines,
            list,
            jobs,
        } => {
            // `VIVIVI_VIEW_LIMIT=<null slot>`: translate as on a host whose view heap is capped
            // there, with the end of the title's slots that follows from it.
            if let Some(n) = view_limit_from_env(std::env::var("VIVIVI_VIEW_LIMIT").ok().as_deref()) {
                vivivi_hle::translate_as_host(n);
            }
            translate::run(paths, validate, pipelines, list, jobs)
        }
        Command::Run {
            exe,
            unimplemented,
            strict,
            execute,
            console,
            stream_budget,
            card_budget,
            title_args,
        } => {
            if execute {
                advisor::check();
                mods::load_mfg();
                mods::load_mods();
                discord::start();
            }
            run::run(
                &exe,
                unimplemented,
                strict,
                execute,
                console,
                stream_budget,
                card_budget,
                &title_args,
            )
        }
        Command::Config => show_config(),
        Command::ZipLogs => ziplogs::run(),
        #[cfg(windows)]
        Command::NvProfile { mb, remove, exes } => {
            let own = std::env::current_exe()
                .ok()
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()));
            let names = nvprofile::exe_names(own.as_deref(), &exes);
            if remove {
                nvprofile::remove()
            } else if let Some(mb) = mb {
                nvprofile::install(mb, &names)
            } else {
                nvprofile::status(&names)
            }
        }
    }
}

fn show_config() -> Result<()> {
    let cfg = vivivi_core::Config::load()?;
    let game = match &cfg.game_dir {
        Some(p) if p.exists() => format!("{}", p.display()),
        Some(p) => format!("{}  (does not exist)", p.display()),
        None => "(not set)".to_owned(),
    };
    let tag = vivivi_core::i18n::language();
    let lang_name = vivivi_core::i18n::language_name(tag).unwrap_or(tag);
    println!("language    : {tag} ({lang_name})");
    println!("game_dir    : {game}");
    println!("cache_dir   : {}", cfg.cache_dir.display());
    println!("data_dir    : {}", cfg.data_dir.display());
    for p in cfg.game_dir.iter().chain([&cfg.cache_dir, &cfg.data_dir]) {
        if let Err(e) = vivivi_core::ensure_outside_repo(p) {
            println!("POLICY VIOLATION: {e}");
        }
    }
    Ok(())
}

/// Paths given on the command line, or the game directory (`VIVIVI_GAME_DIR`).
pub(crate) fn default_paths(paths: Vec<PathBuf>) -> Result<Vec<PathBuf>> {
    if !paths.is_empty() {
        return Ok(paths);
    }
    let game = vivivi_core::Config::load()?.game_dir;
    anyhow::ensure!(game.is_some(), "no paths given and VIVIVI_GAME_DIR is not set");
    Ok(game.into_iter().collect())
}

/// Parses the diagnostic null-slot override. Trim shell-added whitespace, as other VIVIVI switches do.
fn view_limit_from_env(value: Option<&str>) -> Option<u32> {
    value.and_then(|value| value.trim().parse().ok())
}

#[cfg(test)]
mod view_limit_tests {
    use super::view_limit_from_env;

    #[test]
    fn view_limit_accepts_shell_whitespace() {
        assert_eq!(view_limit_from_env(Some(" 1024 ")), Some(1024));
        assert_eq!(view_limit_from_env(Some("1024 ")), Some(1024));
        assert_eq!(view_limit_from_env(Some("\t1024\n")), Some(1024));
    }

    #[test]
    fn view_limit_ignores_missing_or_invalid_values() {
        for value in [None, Some(""), Some("   "), Some("abc"), Some("4294967296")] {
            assert_eq!(view_limit_from_env(value), None, "{value:?}");
        }
    }
}
