//! v2diff: proves, program by program on the card, that two translations of
//! one console program give the same bits (ag-v2diff, 12 Dec 2026).
//!
//! ```text
//! v2diff emit --corpus <dir> --out <dir> [--list <file>] [--jobs N] [--host amd|nvidia] [--force]
//!     translate each console program as the game does on the 6800 XT (this build, this
//!     environment's switches) into a record folder (<hash>.<stage>.dxil + .meta, or .err)
//! v2diff run --a <dir> --b <dir> --corpus <dir> --out <dir> [--list <file>] [--seeds N] [--timeout S]
//!     compare the two record folders on the card, unattended (a worker process that is
//!     restarted after a device removal, a hang or a crash); results.tsv + diffs/
//!     --run-same: run programs whose two containers are the same bytes too (a control)
//! v2diff work ...   (the worker; same arguments plus --start K)
//! ```

mod card;
mod plan;
mod record;
mod rng;

use std::io::Write as _;
use std::path::{Path, PathBuf};

use vivivi_shader::emit::{self, HostShader};
use vivivi_shader::native::HwStage;
use windows::Win32::Graphics::Direct3D12::{ID3D12PipelineState, ID3D12RootSignature};

use card::{Card, Out};
use record::Loaded;

struct Args {
    cmd: String,
    corpus: PathBuf,
    out: PathBuf,
    a: PathBuf,
    b: PathBuf,
    list: Option<PathBuf>,
    jobs: usize,
    host: String,
    force: bool,
    run_same: bool,
    seeds: u64,
    seed_from: u64,
    start: usize,
    timeout: u64,
    raw: Vec<String>,
}

fn args() -> Result<Args, String> {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut it = raw.iter();
    let cmd = it.next().cloned().ok_or("usage: v2diff emit|run|work ...")?;
    let mut a = Args {
        cmd,
        corpus: PathBuf::from("E:/victory-agents/larp/shader-save-1210"),
        out: PathBuf::new(),
        a: PathBuf::new(),
        b: PathBuf::new(),
        list: None,
        jobs: 6,
        host: "amd".into(),
        force: false,
        run_same: false,
        seeds: 3,
        seed_from: 0,
        start: 0,
        timeout: 240,
        raw: raw[1..].to_vec(),
    };
    while let Some(k) = it.next() {
        let mut v = || it.next().cloned().ok_or_else(|| format!("{k} needs a value"));
        match k.as_str() {
            "--corpus" => a.corpus = v()?.into(),
            "--out" => a.out = v()?.into(),
            "--a" => a.a = v()?.into(),
            "--b" => a.b = v()?.into(),
            "--list" => a.list = Some(v()?.into()),
            "--jobs" => a.jobs = v()?.parse().map_err(|e| format!("--jobs: {e}"))?,
            "--host" => a.host = v()?,
            "--force" => a.force = true,
            "--run-same" => a.run_same = true,
            "--seeds" => a.seeds = v()?.parse().map_err(|e| format!("--seeds: {e}"))?,
            "--seed-from" => a.seed_from = v()?.parse().map_err(|e| format!("--seed-from: {e}"))?,
            "--start" => a.start = v()?.parse().map_err(|e| format!("--start: {e}"))?,
            "--timeout" => a.timeout = v()?.parse().map_err(|e| format!("--timeout: {e}"))?,
            o => return Err(format!("unknown argument {o}")),
        }
    }
    Ok(a)
}

fn main() {
    let a = match args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    let r = match a.cmd.as_str() {
        "emit" => emit_all(&a),
        "run" => run(&a),
        "work" => work(&a),
        "plan" => show_plan(&a),
        "nulls" => Card::new().map(|c| c.show_nulls()),
        o => Err(format!("unknown command {o}")),
    };
    if let Err(e) = r {
        eprintln!("v2diff: {e}");
        std::process::exit(1);
    }
}

/// The hashes a list file names (whitespace-separated; `#` comments), or none.
fn list_hashes(list: &Option<PathBuf>) -> Result<Option<Vec<String>>, String> {
    let Some(p) = list else { return Ok(None) };
    let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(Some(
        text.lines()
            .map(|l| l.split('#').next().unwrap_or(""))
            .flat_map(str::split_whitespace)
            .map(|h| h.split('.').next().unwrap_or(h).to_ascii_lowercase())
            .collect(),
    ))
}

/// Program names (`<hash>.<stage>`) found in `dir` by any of the extensions.
fn names_in(dir: &Path, exts: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(Result::ok)
                .filter_map(|e| {
                    let n = e.file_name().to_string_lossy().into_owned();
                    exts.iter().find_map(|x| n.strip_suffix(x).map(str::to_owned))
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v.dedup();
    v
}

fn select(all: Vec<String>, only: Option<Vec<String>>) -> Vec<String> {
    match only {
        None => all,
        Some(hs) => hs.iter().flat_map(|h| all.iter().filter(move |n| n.split('.').next() == Some(h.as_str())).cloned()).collect(),
    }
}

/// The console container of a program: the `.cdxil` when it holds a console
/// program, else the `.dxil`.
fn container(corpus: &Path, name: &str) -> Result<Vec<u8>, String> {
    let mut last = String::from("no container");
    for ext in ["cdxil", "dxil"] {
        if let Ok(bytes) = std::fs::read(corpus.join(format!("{name}.{ext}"))) {
            match plan::native_of(&bytes) {
                Ok(_) => return Ok(bytes),
                Err(e) => last = e,
            }
        }
    }
    Err(last)
}

fn emit_all(a: &Args) -> Result<(), String> {
    std::fs::create_dir_all(&a.out).map_err(|e| e.to_string())?;
    card::translation_settings();
    if a.host == "nvidia" {
        emit::set_host_amd(false);
        emit::set_host_rdna2(false);
        emit::set_host_max_wave(32);
    }
    let names = select(names_in(&a.corpus, &[".cdxil", ".dxil"]), list_hashes(&a.list)?);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::atomic::AtomicUsize::new(0);
    let start = std::time::Instant::now();
    // Panics are caught per program and recorded; keep their messages off the screen.
    std::panic::set_hook(Box::new(|_| {}));
    std::thread::scope(|s| {
        for _ in 0..a.jobs.max(1) {
            s.spawn(|| {
                while let Some(name) = names.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let have = ["dxil", "err"].iter().any(|x| a.out.join(format!("{name}.{x}")).exists());
                    if have && !a.force {
                        continue;
                    }
                    let made = match container(&a.corpus, name) {
                        Ok(bytes) => match std::panic::catch_unwind(|| emit::translate(&bytes)) {
                            Ok(Ok(s)) => Ok(s),
                            Ok(Err(e)) => Err(format!("translation failed: {e}")),
                            Err(p) => Err(format!(
                                "translation panicked: {}",
                                p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()
                            )),
                        },
                        Err(e) => Err(format!("no console program: {e}")),
                    };
                    let _ = record::save(&a.out, name, &made);
                    let n = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                    if n % 500 == 0 {
                        eprintln!("emit: {n} of {} ({:.0} s)", names.len(), start.elapsed().as_secs_f64());
                    }
                }
            });
        }
    });
    println!("emit: {} programs into {} in {:.0} s", names.len(), a.out.display(), start.elapsed().as_secs_f64());
    Ok(())
}

/// The programs a run compares: the list's (found in A), or all of A's.
fn run_names(a: &Args) -> Result<Vec<String>, String> {
    Ok(select(names_in(&a.a, &[".meta", ".err"]), list_hashes(&a.list)?))
}

/// While the user plays VIVIVI from E:\VIVIVI-play or a timed batch runs, wait.
fn wait_quiet() {
    loop {
        let timing = std::fs::read_to_string("C:/Users/User/victory-fork/.batch-owner").is_ok_and(|s| s.contains("timing"));
        let playing = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", "Get-Process vivivi -ErrorAction SilentlyContinue | ForEach-Object { $_.Path }"])
            .output()
            .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).to_ascii_lowercase().contains("vivivi-play"));
        if !timing && !playing {
            return;
        }
        eprintln!("v2diff: waiting (timed batch or the user's play)");
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
}

fn run(a: &Args) -> Result<(), String> {
    let names = run_names(a)?;
    std::fs::create_dir_all(a.out.join("diffs")).map_err(|e| e.to_string())?;
    let results = a.out.join("results.tsv");
    let progress = a.out.join("progress.txt");
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    // Resume after the last program with a result.
    let done: std::collections::HashSet<String> = std::fs::read_to_string(&results)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split('\t').next().map(str::to_owned))
        .collect();
    let mut start = names.iter().position(|n| !done.contains(n)).unwrap_or(names.len());
    let began = std::time::Instant::now();
    let mut cold = 0;
    while start < names.len() {
        wait_quiet();
        let _ = std::fs::remove_file(&progress);
        let mut child = std::process::Command::new(&exe)
            .arg("work")
            .args(&a.raw)
            .args(["--start", &start.to_string()])
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        let stderr = child.stderr.take();
        let tail = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let t2 = tail.clone();
        let reader = std::thread::spawn(move || {
            use std::io::BufRead;
            if let Some(e) = stderr {
                for l in std::io::BufReader::new(e).lines().map_while(Result::ok) {
                    let mut t = t2.lock().unwrap();
                    t.push(l);
                    if t.len() > 20 {
                        t.remove(0);
                    }
                }
            }
        });
        let mut last = (usize::MAX, std::time::Instant::now());
        let status = loop {
            if let Ok(Some(st)) = child.try_wait() {
                break Some(st);
            }
            let at = std::fs::read_to_string(&progress).ok().and_then(|s| s.split_whitespace().next().and_then(|k| k.parse::<usize>().ok()));
            if let Some(k) = at
                && k != last.0
            {
                last = (k, std::time::Instant::now());
            }
            if last.0 != usize::MAX && last.1.elapsed().as_secs() > a.timeout {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            std::thread::sleep(std::time::Duration::from_millis(500));
        };
        let _ = reader.join();
        let at: Option<(usize, Option<u64>)> = std::fs::read_to_string(&progress).ok().and_then(|s| {
            let mut w = s.split_whitespace();
            let k = w.next()?.parse::<usize>().ok()?;
            let _name = w.next();
            Some((k, w.next().and_then(|x| x.parse::<u64>().ok())))
        });
        match (status, at) {
            (Some(st), _) if st.success() => break,
            (Some(st), Some((k, _))) if st.code() == Some(3) => {
                cold = 0;
                start = k;
            }
            (st, Some((k, seed))) => {
                let why = match st {
                    None => format!("TIMEOUT: over {} s on the card or in the driver", a.timeout),
                    Some(st) => format!("worker ended ({st}): {}", tail.lock().unwrap().join(" | ").chars().take(300).collect::<String>()),
                };
                cold = 0;
                eprintln!("{} seed {seed:?}: {why}", names[k]);
                match seed {
                    Some(seed) => {
                        append(&a.out.join("crashes.txt"), &format!("{}\t{seed}\t{}\n", names[k], why.replace(['\t', '\n'], " ")));
                        start = k;
                    }
                    None => {
                        append(&results, &format!("{}\tnot-testable\t0\t0\t0\t0\t0\t{why}\n", names[k]));
                        start = k + 1;
                    }
                }
            }
            (_, None) => {
                // After a removal the adapter can refuse a new device for a while.
                cold += 1;
                let why = tail.lock().unwrap().join(" | ");
                if cold > 10 {
                    return Err(format!("the worker failed before any program, {cold} times: {why}"));
                }
                eprintln!("v2diff: the worker failed before any program ({why}); again in 20 s");
                std::thread::sleep(std::time::Duration::from_secs(20));
                continue;
            }
        }
    }
    summarize(&results, &names, began.elapsed().as_secs_f64())
}

fn append(path: &Path, line: &str) {
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(line.as_bytes());
    }
}

fn summarize(results: &Path, names: &[String], secs: f64) -> Result<(), String> {
    let text = std::fs::read_to_string(results).unwrap_or_default();
    let mut by: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let mut seen = std::collections::HashSet::new();
    for l in text.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() > 1 && names.iter().any(|n| n == f[0]) && seen.insert(f[0].to_owned()) {
            *by.entry(f[1].to_owned()).or_default() += 1;
        }
    }
    let mut s = format!("v2diff: {} programs, {:.0} s:", seen.len(), secs);
    for (k, n) in &by {
        s.push_str(&format!(" {k} {n};"));
    }
    println!("{s}");
    append(&results.with_file_name("summary.txt"), &format!("{s}\n"));
    Ok(())
}

/// Prints the world plan of each listed program.
fn show_plan(a: &Args) -> Result<(), String> {
    let names = select(names_in(&a.corpus, &[".cdxil"]), list_hashes(&a.list)?);
    for n in names {
        let bytes = container(&a.corpus, &n)?;
        match plan::plan(&bytes) {
            Ok(p) => {
                println!("{n}: {:?} threads {:?} untestable {:?} root views {:?}", p.stage, p.threads, p.untestable, p.root_views);
                println!("  heap fill {:?} from {:?}", p.heap_fill, p.heap_uses);
                for n in &p.notes {
                    println!("  note: {n}");
                }
                for t in &p.tables {
                    println!("  table slot {} ud {} sampler {} dynamic {:?}", t.slot, t.user_data, t.sampler, t.dynamic);
                    for (e, k) in &t.entries {
                        println!("    {e}: {k:?} {:?}", t.uses.get(e).cloned().unwrap_or_default());
                    }
                }
            }
            Err(e) => println!("{n}: {e}"),
        }
    }
    Ok(())
}

/// The worker: compares programs from `--start` on, one line each in results.tsv.
fn work(a: &Args) -> Result<(), String> {
    let names = run_names(a)?;
    let results = a.out.join("results.tsv");
    let progress = a.out.join("progress.txt");
    card::translation_settings();
    let mut card = Card::new()?;
    eprintln!("v2diff worker on {}", card.adapter);
    let mut quiet_at = std::time::Instant::now() - std::time::Duration::from_secs(3600);
    let crashes = a.out.join("crashes.txt");
    let lost: Vec<(String, u64, String)> = std::fs::read_to_string(&crashes)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.splitn(3, '\t').collect();
            Some((f.first()?.to_string(), f.get(1)?.parse().ok()?, f.get(2).unwrap_or(&"").to_string()))
        })
        .collect();
    for (k, name) in names.iter().enumerate().skip(a.start) {
        if quiet_at.elapsed().as_secs() > 15 {
            wait_quiet();
            quiet_at = std::time::Instant::now();
        }
        let _ = std::fs::write(&progress, format!("{k} {name}\n"));
        let t0 = std::time::Instant::now();
        let v = compare_one(a, &mut card, name, k, &progress, &lost);
        if let Some((seed, why)) = &v.lost {
            // The device is gone: note the seed and let the parent start a new worker here.
            append(&crashes, &format!("{name}\t{seed}\t{}\n", why.replace(['\t', '\n'], " ")));
            eprintln!("{name} seed {seed}: {why}");
            std::process::exit(3);
        }
        let ms = t0.elapsed().as_millis();
        let line = format!(
            "{name}\t{}\t{}\t{}\t{}\t{}\t{ms}\t{}\n",
            v.verdict,
            v.seeds,
            v.written,
            v.diffs,
            v.racy,
            v.detail.replace(['\t', '\n'], " ")
        );
        append(&results, &line);
        if !v.report.is_empty() {
            let _ = std::fs::write(a.out.join("diffs").join(format!("{name}.txt")), &v.report);
        }
        if let Some(e) = card.device_removed() {
            eprintln!("{e}");
            std::process::exit(3);
        }
    }
    Ok(())
}

#[derive(Default)]
struct Verdict {
    /// A seed during which the device was removed or hung (the worker must end).
    lost: Option<(u64, String)>,
    verdict: String,
    seeds: u64,
    written: u64,
    diffs: u64,
    racy: u64,
    /// Dwords where A and B are both NaN (as f32) with other bits: not counted in `diffs` (the RDNA2 ISA
    /// leaves which NaN an operation passes on to the implementation; the host's compiler orders operands
    /// as it likes). Lead, 13 Dec.
    nans: u64,
    detail: String,
    report: String,
}

fn not_testable(why: impl Into<String>) -> Verdict {
    Verdict { verdict: "not-testable".into(), detail: why.into(), ..Verdict::default() }
}

fn pipelines(card: &Card, s: &HostShader, vs: Option<&HostShader>) -> Result<(ID3D12RootSignature, ID3D12PipelineState), String> {
    match (vs, s.stage) {
        (Some(vs), _) => card.host.pipeline(vs, s),
        (None, HwStage::Vs) => card.vertex_pipeline(s),
        (None, _) => card.host.compute_pipeline(s),
    }
}

fn trace(what: &str) {
    static ON: std::sync::OnceLock<Option<std::time::Instant>> = std::sync::OnceLock::new();
    if let Some(t0) = ON.get_or_init(|| std::env::var_os("V2DIFF_TRACE").map(|_| std::time::Instant::now())) {
        eprintln!("[{:8.3}] {what}", t0.elapsed().as_secs_f64());
    }
}

fn compare_one(a: &Args, card: &mut Card, name: &str, k: usize, progress: &Path, lost: &[(String, u64, String)]) -> Verdict {
    trace(name);
    let sa = match record::load(&a.a, name) {
        Loaded::Shader(s) => s,
        Loaded::Failed(e) => return Verdict { verdict: "a-failed".into(), detail: e, ..Verdict::default() },
        Loaded::Dxil(_) => return not_testable("A has no .meta"),
        Loaded::Missing => return not_testable("A has no record"),
    };
    let sb = match record::load(&a.b, name) {
        Loaded::Shader(s) => s,
        Loaded::Dxil(d) => HostShader { dxil: d, ..sa.clone() },
        Loaded::Failed(e) => return Verdict { verdict: "b-failed".into(), detail: e, ..Verdict::default() },
        Loaded::Missing => return Verdict { verdict: "b-missing".into(), ..Verdict::default() },
    };
    if let Err(e) = record::same_binding(&sa, &sb) {
        return Verdict { verdict: "binding-differs".into(), detail: e, ..Verdict::default() };
    }
    if sa.dxil == sb.dxil && !a.run_same {
        return Verdict { verdict: "same-bytes".into(), ..Verdict::default() };
    }
    if !matches!(sa.stage, HwStage::Cs | HwStage::Ps | HwStage::Vs) {
        return not_testable(format!("stage {} not run yet", record::stage_name(sa.stage)));
    }
    let bytes = match container(&a.corpus, name) {
        Ok(b) => b,
        Err(e) => return not_testable(format!("no console program: {e}")),
    };
    let plan = match plan::plan(&bytes) {
        Ok(p) => p,
        Err(e) => return not_testable(format!("plan: {e}")),
    };
    if let Some(why) = &plan.untestable {
        return not_testable(why.clone());
    }
    let (vs, vs_outs) = if sa.stage == HwStage::Ps {
        match emit::host::passthrough_vs(&sa) {
            Ok((vs, _)) => {
                let outs = emit::host::signature_info(&vs.dxil, true).unwrap_or_default();
                (Some(vs), Some(outs))
            }
            Err(e) => return not_testable(format!("vertex stage: {e}")),
        }
    } else {
        (None, None)
    };
    trace("plan made");
    let (ra, pa) = match pipelines(card, &sa, vs.as_ref()) {
        Ok(p) => p,
        Err(e) => return Verdict { verdict: "a-pipeline".into(), detail: e, ..Verdict::default() },
    };
    trace("pipeline A made");
    let (rb, pb) = match pipelines(card, &sb, vs.as_ref()) {
        Ok(p) => p,
        Err(e) => return Verdict { verdict: "b-pipeline".into(), detail: e, ..Verdict::default() },
    };
    trace("pipeline B made");
    let mut v = Verdict::default();
    let mut report = String::new();
    let mut per_out: std::collections::BTreeMap<String, (u64, u64, u64)> = std::collections::BTreeMap::new();
    let mut skipped = Vec::new();
    for seed in a.seed_from..a.seed_from + a.seeds + 6 {
        if v.seeds >= a.seeds {
            break;
        }
        if let Some((_, _, why)) = lost.iter().find(|l| l.0 == name && l.1 == seed) {
            skipped.push(format!("{seed}: {}", why.chars().take(60).collect::<String>()));
            continue;
        }
        let _ = std::fs::write(progress, format!("{k} {name} {seed}\n"));
        let world = match card.world(&plan, &sa, vs_outs.as_deref(), seed) {
            Ok(w) => w,
            Err(e) => {
                if card.device_removed().is_some() {
                    return Verdict { lost: Some((seed, format!("{e} (seen while making the world)"))), ..Verdict::default() };
                }
                return not_testable(format!("world: {e}"));
            }
        };
        trace(&format!("world made: {}", card.describe(&world)));
        let mut runs = Vec::new();
        for (s, r, p) in [(&sa, &ra, &pa), (&sa, &ra, &pa), (&sb, &rb, &pb), (&sb, &rb, &pb)] {
            match card.run(&world, s, r, p) {
                Ok(o) => {
                    trace("ran");
                    runs.push(o)
                }
                Err(e) => {
                    if e.starts_with("TIMEOUT") || card.device_removed().is_some() {
                        return Verdict { lost: Some((seed, e)), ..Verdict::default() };
                    }
                    card.clear(&world);
                    return not_testable(e);
                }
            }
        }
        v.seeds += 1;
        for (i, o) in world.outs.iter().enumerate() {
            let (w, d, r, nn) = compare_out(o, &runs[0][i], &runs[1][i], &runs[2][i], &runs[3][i], seed, &mut report);
            v.written += w;
            v.diffs += d;
            v.racy += r;
            v.nans += nn;
            let e = per_out.entry(o.name.clone()).or_default();
            e.0 += w;
            e.1 += d;
            e.2 += r;
        }
        card.clear(&world);
    }
    let outs: Vec<String> = per_out.iter().filter(|(_, c)| c.0 + c.1 + c.2 > 0).map(|(n, c)| format!("{n}:w{}/d{}/r{}", c.0, c.1, c.2)).collect();
    // A difference only in an output that also has racy dwords (A against A, or B against B,
    // differ somewhere in it) is not judged: two runs a side do not show every race.
    let clean_diffs = per_out.values().any(|c| c.1 > 0 && c.2 == 0);
    v.verdict = if clean_diffs {
        "DIFFERS"
    } else if v.diffs > 0 {
        "racy-differs"
    } else if v.nans > 0 {
        "equal-nan"
    } else if v.racy > 0 {
        "equal-racy"
    } else if v.written == 0 {
        "equal-weak"
    } else {
        "equal"
    }
    .into();
    v.detail = outs.join(" ");
    if v.nans > 0 {
        v.detail.push_str(&format!(" nan-encodings:{}", v.nans));
    }
    if !skipped.is_empty() {
        v.detail.push_str(&format!(" lost seeds [{}]", skipped.join("; ")));
    }
    if v.seeds == 0 {
        return not_testable(format!("no seed ran: {}", skipped.join("; ")));
    }
    if v.diffs > 0 {
        v.report = format!("{name}: A {} vs B {}\n{report}", a.a.display(), a.b.display());
    }
    v
}

fn f32s(w: u32) -> String {
    let f = f32::from_bits(w);
    let h = |x: u16| {
        let s = if x >> 15 != 0 { -1.0 } else { 1.0 };
        let e = (x >> 10) & 31;
        let m = f32::from(x & 1023);
        if e == 0 {
            s * m * 2f32.powi(-24)
        } else if e == 31 {
            if m == 0.0 { s * f32::INFINITY } else { f32::NAN }
        } else {
            s * (1.0 + m / 1024.0) * 2f32.powi(i32::from(e) - 15)
        }
    };
    format!("{w:#010x} (f32 {f:e}, i32 {}, f16 {} {})", w as i32, h(w as u16), h((w >> 16) as u16))
}

/// Written, differing and racy dwords of one output across the four runs.
fn compare_out(o: &Out, a1: &[u8], a2: &[u8], b1: &[u8], b2: &[u8], seed: u64, report: &mut String) -> (u64, u64, u64, u64) {
    let (mut written, mut diffs, mut racy, mut nans) = (0u64, 0u64, 0u64, 0u64);
    let nan = |x: u32| x & 0x7F80_0000 == 0x7F80_0000 && x & 0x007F_FFFF != 0;
    let mut shown = 0;
    let dw = |s: &[u8], i: usize| u32::from_le_bytes(s[i..i + 4].try_into().unwrap_or_default());
    let n = a1.len().min(a2.len()).min(b1.len()).min(b2.len()) / 4 * 4;
    for i in (0..n).step_by(4) {
        if o.padding(i) {
            continue;
        }
        let (x1, x2, y1, y2) = (dw(a1, i), dw(a2, i), dw(b1, i), dw(b2, i));
        let init = if o.init.len() >= i + 4 { Some(dw(&o.init, i)) } else { None };
        if init != Some(x1) {
            written += 1;
        }
        if x1 != x2 || y1 != y2 {
            racy += 1;
            continue;
        }
        if x1 != y1 && nan(x1) && nan(y1) {
            nans += 1;
            continue;
        }
        if x1 != y1 {
            diffs += 1;
            if shown < 12 {
                shown += 1;
                let _ = std::fmt::Write::write_fmt(
                    report,
                    format_args!(
                        "seed {seed} {} {}: A {}  B {}  before {}\n",
                        o.name,
                        o.place(i),
                        f32s(x1),
                        f32s(y1),
                        init.map_or("cleared".into(), f32s)
                    ),
                );
            }
        }
    }
    if diffs > 0 {
        let _ = std::fmt::Write::write_fmt(report, format_args!("seed {seed} {}: {diffs} dwords differ, {racy} racy, {written} written\n", o.name));
    }
    (written, diffs, racy, nans)
}
