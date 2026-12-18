//! The check tool of the shader cache's key (`vivivi_shader::emit::key`):
//! translates every shader of a corpus with each host profile ([`HOSTS`])
//! and writes `crates/vivivi-shader/translation-manifest.txt` when, for every
//! profile, what is made changed only where the key changes too. Run it
//! before a release, in release mode (some minutes, every processor):
//!
//! ```text
//! set VIVIVI_CHECK_CORPUS=<a cache folder>\pipelines\created-shaders.bin   (the first run only)
//! cargo test -p vivivi-gpu --release --lib shader_manifest::translation_manifest -- --ignored --nocapture
//! ```
//!
//! The first run copies the corpus (every shader the title created, its
//! containers) into the tool's folder ([`check_dir`], not the tree: they are
//! the title's) and keeps it: every later run translates the same programs.
//! Each run keeps there, per profile, every program's rules digest and the
//! digest of its translations, with the sources they were made from.
//!
//! The cache keys on what a profile verified (`shader_cache::verified_key`:
//! the digest of every program's translations there, with the epoch,
//! revisions and settings), so every profile passes: where what it makes is
//! the same as at the last verification the key stays and nothing kept is
//! translated again; where it differs the key changes with it and those
//! hosts translate again. The run says which programs make something else
//! (from the per-program results of the last verification, when they are
//! here; the whole list goes to `<profile>.changed.txt` in the tool's
//! folder). Each profile runs in a process of its own (this test binary,
//! [`translation_profile`]): the settings are read once per process.
//!
//! Switches ([`switches`]):
//! - `VIVIVI_CHECK_PROFILES=a,b`: only these profiles of [`HOSTS`]; the
//!   manifest and the corpus table then hold only them, and every other
//!   host keys on the sources.
//! - `VIVIVI_CHECK_THREADS=n`: translate on n threads, not on every
//!   processor (each profile's process takes it).
//! - `VIVIVI_CHECK_DRY=1`: translate and say what changed, but write no
//!   manifest, no corpus table and no per-program results.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use vivivi_shader::emit::key::{Entry, Manifest, Profile, Table};

/// A host the check translates for: what the layer tells the translator
/// about the card, and the `VIVIVI_` switches the launcher's options set.
struct Host {
    name: &'static str,
    amd: bool,
    rdna2: bool,
    max_wave: u32,
    env: &'static [(&'static str, &'static str)],
}

/// The launcher's settings players run with: RX 7000/9000 (and RX 6000
/// told apart, `set_host_rdna2`) with the defaults and with the options
/// that reach the translator (`heap_first_lane`, `mesh_counts`,
/// `wave_lanes`), and a card of 32-lane waves. A host with other settings
/// keys on the sources (`shader_cache::keyed_by`).
const HOSTS: &[Host] = &[
    Host { name: "amd-wave64", amd: true, rdna2: false, max_wave: 64, env: &[] },
    Host { name: "amd-wave64-hfl-on", amd: true, rdna2: false, max_wave: 64, env: &[("VIVIVI_HEAP_FIRST_LANE", "1")] },
    Host { name: "amd-wave64-mesh-exact", amd: true, rdna2: false, max_wave: 64, env: &[("VIVIVI_MESH_COUNTS", "exact")] },
    Host { name: "amd-wave32", amd: true, rdna2: false, max_wave: 32, env: &[] },
    Host { name: "rdna2-wave64", amd: true, rdna2: true, max_wave: 64, env: &[] },
    Host { name: "rdna2-wave64-hfl-off", amd: true, rdna2: true, max_wave: 64, env: &[("VIVIVI_HEAP_FIRST_LANE", "0")] },
    Host { name: "other-wave32", amd: false, rdna2: false, max_wave: 32, env: &[] },
];

/// The tool's switches (module docs), as `translation_manifest` reads them.
struct Switches {
    /// `VIVIVI_CHECK_PROFILES`: the profiles to run, every one if unset.
    profiles: Option<Vec<String>>,
    /// `VIVIVI_CHECK_DRY`: write nothing but the lists of changed programs.
    dry: bool,
}

fn switches() -> Switches {
    let profiles = std::env::var("VIVIVI_CHECK_PROFILES").ok().map(|list| {
        list.split(',').map(str::trim).filter(|p| !p.is_empty()).map(str::to_owned).collect::<Vec<_>>()
    });
    let dry = std::env::var("VIVIVI_CHECK_DRY").is_ok_and(|v| !v.is_empty() && v != "0");
    Switches { profiles, dry }
}

/// The hosts of [`HOSTS`] named in `profiles` (every one for `None`), in
/// [`HOSTS`]' order; a name that is none of theirs stops the tool.
fn selected<'a>(profiles: Option<&[String]>) -> Vec<&'a Host> {
    let Some(names) = profiles else { return HOSTS.iter().collect() };
    for name in names {
        assert!(HOSTS.iter().any(|h| h.name == name), "VIVIVI_CHECK_PROFILES: no profile {name}");
    }
    let hosts: Vec<&Host> = HOSTS.iter().filter(|h| names.iter().any(|n| n == h.name)).collect();
    assert!(!hosts.is_empty(), "VIVIVI_CHECK_PROFILES names no profile");
    hosts
}

/// `VIVIVI_CHECK_THREADS`, else as many threads as there are processors.
fn threads() -> usize {
    std::env::var("VIVIVI_CHECK_THREADS")
        .ok()
        .and_then(|n| n.trim().parse::<usize>().ok())
        .filter(|&n| n > 0)
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get()))
}

/// The tool's folder: `VIVIVI_CHECK_DIR`, else `vivivi-shader-check` in the
/// user's local application data.
fn check_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("VIVIVI_CHECK_DIR") {
        return PathBuf::from(dir);
    }
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    local.join("vivivi-shader-check")
}

fn manifest_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../vivivi-shader/translation-manifest.txt")
}

/// The corpus table written with the manifest (`vivivi_shader::emit::key::TABLE`).
fn table_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../vivivi-shader/translation-corpus.bin")
}

/// A profile's programs with the rules each was verified under and what
/// was made of each, as the corpus table holds them
/// (`vivivi_shader::emit::key::Table`): the cache keys each program on what
/// was made of it (`shader_cache::program_key`).
fn table_entries(programs: &BTreeMap<String, (String, String)>) -> Vec<Entry> {
    programs
        .iter()
        .map(|(program, (rules, made))| {
            let number = |hex: &str| u64::from_str_radix(hex, 16).unwrap_or_else(|e| panic!("{hex}: {e}"));
            Entry {
                program: number(program),
                rules: number(rules),
                made: vivivi_shader::emit::key::made_id(made).unwrap_or_else(|| panic!("{program}: made {made}")),
            }
        })
        .collect()
}

/// The corpus's containers by program (the first 16 hex digits of their
/// BLAKE3, as the log names programs), each once: `created-shaders.bin`'s
/// tag, then each container behind its length (`pipeline::created`).
fn corpus(path: &Path) -> BTreeMap<String, Vec<u8>> {
    const TAG: &[u8; 8] = b"VICPSHD1";
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("corpus {}: {e}", path.display()));
    assert!(bytes.starts_with(TAG), "{} is no created-shaders.bin", path.display());
    let mut at = TAG.len();
    let mut programs = BTreeMap::new();
    while at + 4 <= bytes.len() {
        let len = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        let Some(container) = bytes.get(at + 4..at + 4 + len) else { break };
        programs.entry(blake3::hash(container).to_hex()[..16].to_owned()).or_insert_with(|| container.to_vec());
        at += 4 + len;
    }
    programs
}

/// The corpus's identity: the digest of its programs, and how many.
fn corpus_id(corpus: &BTreeMap<String, Vec<u8>>) -> String {
    let mut hash = blake3::Hasher::new();
    for program in corpus.keys() {
        hash.update(program.as_bytes());
    }
    format!("{} {}", &hash.finalize().to_hex()[..32], corpus.len())
}

/// Every program's rules digest (16 hex) and the digest of its two
/// translations (32 hex: the program's and its quad mask variant's, each
/// as the cache keeps it, or the error), made on [`threads`] threads.
fn translate_all(corpus: &BTreeMap<String, Vec<u8>>) -> BTreeMap<String, (String, String)> {
    let work: Vec<(&String, &Vec<u8>)> = corpus.iter().collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = threads();
    let made = std::sync::Mutex::new(BTreeMap::new());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                let mut mine = Vec::new();
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(&(program, container)) = work.get(i) else { break };
                    let rules = blake3::Hash::from_bytes(vivivi_shader::emit::rules_for(container)).to_hex();
                    let mut hash = blake3::Hasher::new();
                    for made in [vivivi_shader::emit::translate(container), vivivi_shader::emit::translate_quad_masked(container)] {
                        let bytes = match made {
                            Ok(shader) => super::shader_cache::encode_for_check(&shader),
                            Err(e) => format!("error: {e}").into_bytes(),
                        };
                        hash.update(&(bytes.len() as u64).to_le_bytes());
                        hash.update(&bytes);
                    }
                    mine.push((program.clone(), (rules[..16].to_owned(), hash.finalize().to_hex()[..32].to_owned())));
                }
                made.lock().unwrap().extend(mine);
            });
        }
    });
    made.into_inner().unwrap()
}

/// One profile's run: its settings' digest, its epoch and revisions, the
/// digest of everything made, every program's, and what it was made from.
#[derive(Debug, Default)]
struct Results {
    signature: String,
    revisions: String,
    outputs: String,
    stamp: String,
    corpus: String,
    programs: BTreeMap<String, (String, String)>,
}

fn outputs_of(programs: &BTreeMap<String, (String, String)>) -> String {
    let mut hash = blake3::Hasher::new();
    for (program, (rules, out)) in programs {
        hash.update(format!("{program} {rules} {out}\n").as_bytes());
    }
    hash.finalize().to_hex().to_string()
}

fn write_results(path: &Path, r: &Results) {
    let mut text = format!(
        "signature {}\nrevisions {}\noutputs {}\nstamp {}\ncorpus {}\n",
        r.signature, r.revisions, r.outputs, r.stamp, r.corpus
    );
    for (program, (rules, out)) in &r.programs {
        text.push_str(&format!("p {program} {rules} {out}\n"));
    }
    std::fs::write(path, text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

fn read_results(path: &Path) -> Option<Results> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut r = Results::default();
    for line in text.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            ["signature", v] => r.signature = (*v).to_owned(),
            ["revisions", v] => r.revisions = (*v).to_owned(),
            ["outputs", v] => r.outputs = (*v).to_owned(),
            ["stamp", v] => r.stamp = (*v).to_owned(),
            ["corpus", v @ ..] => r.corpus = v.join(" "),
            ["p", program, rules, out] => {
                r.programs.insert((*program).to_owned(), ((*rules).to_owned(), (*out).to_owned()));
            }
            _ => {}
        }
    }
    Some(r)
}

/// What the sources and the entries' encoding are, as the manifest names them.
fn stamp() -> String {
    format!("{}/{}", vivivi_shader::SOURCES, env!("VIVIVI_SHADER_CACHE_SOURCE"))
}

/// What to say of a profile's fresh run ([`translation_manifest`]), and the
/// programs that make something else, each as a line of its
/// `<profile>.changed.txt`: `<program> code` where its rules by hash are
/// those of the last verification, `<program> rules` where they changed.
/// Every run may stand (the key changes with what is made); `Err` is kept
/// for a run that must not, should one come back.
fn verdict(
    entry: Option<&Profile>,
    last: Option<&Results>,
    last_stamp: &str,
    corpus: &str,
    fresh: &Results,
) -> Result<(String, Vec<String>), String> {
    let Some(entry) = entry else { return Ok(("new profile".into(), Vec::new())) };
    if entry.signature != fresh.signature {
        return Ok(("its settings changed (the key changes there)".into(), Vec::new()));
    }
    if entry.revisions != fresh.revisions {
        return Ok(("its epoch or a revision in effect there changed (the key changes there)".into(), Vec::new()));
    }
    if entry.outputs == fresh.outputs {
        return Ok(("what it makes is unchanged".into(), Vec::new()));
    }
    let Some(last) = last.filter(|l| l.stamp == last_stamp && l.corpus == corpus && l.outputs == entry.outputs) else {
        return Ok((
            "what it makes changed (the key changes with it: those hosts translate again); the per-program \
             results of the last verification are not here to name the programs"
                .into(),
            Vec::new(),
        ));
    };
    let mut changed = Vec::new();
    let mut by_rules = Vec::new();
    for (program, (rules, out)) in &fresh.programs {
        match last.programs.get(program) {
            Some((was_rules, was_out)) if was_out != out => {
                if was_rules == rules {
                    changed.push(program.clone());
                } else {
                    by_rules.push(program.clone());
                }
            }
            _ => {}
        }
    }
    let lines = changed
        .iter()
        .map(|p| format!("{p} code"))
        .chain(by_rules.iter().map(|p| format!("{p} rules")))
        .collect();
    if changed.is_empty() {
        let said = format!("{} programs changed, each with its rules by hash (their key changes)", by_rules.len());
        return Ok((said, lines));
    }
    let shown: Vec<&str> = changed.iter().take(20).map(String::as_str).collect();
    let said = format!(
        "{} programs make something else, {} more with their rules by hash (the key changes with what is \
         made: those hosts translate again): {}",
        changed.len(),
        by_rules.len(),
        shown.join(" ")
    );
    Ok((said, lines))
}

/// One profile's run, in a process of its own (started by
/// [`translation_manifest`] with `VIVIVI_CHECK_PROFILE`, `VIVIVI_CHECK_CORPUS_FILE`
/// and `VIVIVI_CHECK_OUT`); without them it does nothing.
#[test]
#[ignore = "the check tool's own process for one profile"]
fn translation_profile() {
    let Ok(name) = std::env::var("VIVIVI_CHECK_PROFILE") else { return };
    let host = HOSTS.iter().find(|h| h.name == name).unwrap_or_else(|| panic!("no profile {name}"));
    let corpus_file = PathBuf::from(std::env::var_os("VIVIVI_CHECK_CORPUS_FILE").expect("VIVIVI_CHECK_CORPUS_FILE"));
    let out = PathBuf::from(std::env::var_os("VIVIVI_CHECK_OUT").expect("VIVIVI_CHECK_OUT"));
    // SAFETY: this process runs this one test on one thread, started so by
    // `translation_manifest`, before any translation reads a setting.
    unsafe {
        for (key, _) in std::env::vars_os() {
            let key = key.to_string_lossy().into_owned();
            if key.starts_with("VIVIVI_") && !key.starts_with("VIVIVI_CHECK_") {
                std::env::remove_var(&key);
            }
        }
        for (key, value) in host.env {
            std::env::set_var(key, value);
        }
    }
    vivivi_shader::emit::set_host_amd(host.amd);
    vivivi_shader::emit::set_host_rdna2(host.rdna2);
    vivivi_shader::emit::set_host_max_wave(host.max_wave);
    let (heap, title) = crate::descriptor::host::portable_view_limits();
    vivivi_shader::emit::set_view_heap_limit(heap);
    vivivi_shader::emit::set_view_title_limit(title);
    let corpus = corpus(&corpus_file);
    let began = std::time::Instant::now();
    let programs = translate_all(&corpus);
    let results = Results {
        signature: super::shader_cache::host_signature(),
        revisions: vivivi_shader::emit::key::revisions_digest(),
        outputs: outputs_of(&programs),
        stamp: stamp(),
        corpus: corpus_id(&corpus),
        programs,
    };
    write_results(&out, &results);
    eprintln!("{name}: {} programs in {:.0} s", corpus.len(), began.elapsed().as_secs_f64());
}

/// The check tool (module docs): every profile in a process of its own,
/// then the manifest, if every profile passes.
#[test]
#[ignore = "the shader cache's check tool: some minutes on every processor"]
fn translation_manifest() {
    // What a build that counts sites makes of a program with candidate bodies is
    // never verified: the cache keys those on the sources (`shader_cache::translation`),
    // and a manifest made so would stand for a form release hosts do not make.
    assert!(
        !vivivi_shader::emit::sites::counted(),
        "the check tool runs without vivivi-shader's diagnostics feature"
    );
    let switches = switches();
    let hosts = selected(switches.profiles.as_deref());
    let dir = check_dir();
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    let frozen = dir.join("corpus.bin");
    if !frozen.exists() {
        let from = std::env::var_os("VIVIVI_CHECK_CORPUS")
            .expect("the first run needs VIVIVI_CHECK_CORPUS: a cache folder's pipelines\\created-shaders.bin");
        std::fs::copy(&from, &frozen).unwrap_or_else(|e| panic!("copying the corpus: {e}"));
    }
    let corpus = corpus_id(&corpus(&frozen));
    let old = Manifest::parse(&std::fs::read_to_string(manifest_path()).unwrap_or_default());
    let last_stamp = format!("{}/{}", old.sources, old.cache_source);
    let exe = std::env::current_exe().expect("the test binary");
    let mut new = Manifest {
        sources: vivivi_shader::SOURCES.to_owned(),
        cache_source: env!("VIVIVI_SHADER_CACHE_SOURCE").to_owned(),
        corpus: corpus.clone(),
        table: String::new(),
        profiles: Vec::new(),
    };
    let mut table = Table::default();
    let mut failed = Vec::new();
    for host in &hosts {
        let out = dir.join(format!("{}.new", host.name));
        let _ = std::fs::remove_file(&out);
        let status = std::process::Command::new(&exe)
            .args(["shader_manifest::translation_profile", "--exact", "--ignored", "--nocapture", "--test-threads=1"])
            .env("VIVIVI_CHECK_PROFILE", host.name)
            .env("VIVIVI_CHECK_CORPUS_FILE", &frozen)
            .env("VIVIVI_CHECK_OUT", &out)
            .status()
            .expect("the profile's process");
        assert!(status.success(), "profile {} failed: {status}", host.name);
        let fresh = read_results(&out).unwrap_or_else(|| panic!("profile {} wrote no results", host.name));
        let entry = old.profiles.iter().find(|p| p.name == host.name);
        let last = read_results(&dir.join(format!("{}.detail", host.name)));
        match verdict(entry, last.as_ref(), &last_stamp, &corpus, &fresh) {
            Ok((said, changed)) => {
                eprintln!("{}: passes, {said}", host.name);
                let list = dir.join(format!("{}.changed.txt", host.name));
                let text: String = changed.iter().map(|line| format!("{line}\n")).collect();
                std::fs::write(&list, text).unwrap_or_else(|e| panic!("{}: {e}", list.display()));
                if !changed.is_empty() {
                    eprintln!("{}: {} programs listed in {}", host.name, changed.len(), list.display());
                }
            }
            Err(why) => {
                eprintln!("{}: FAILS, {why}", host.name);
                failed.push(host.name);
            }
        }
        table.profiles.push((host.name.to_owned(), table_entries(&fresh.programs)));
        new.profiles.push(Profile {
            name: host.name.to_owned(),
            signature: fresh.signature,
            revisions: fresh.revisions,
            outputs: fresh.outputs,
        });
    }
    assert!(failed.is_empty(), "the manifest is not written; profiles failing: {failed:?}");
    if switches.dry {
        eprintln!("VIVIVI_CHECK_DRY: no manifest, corpus table or per-program results written");
        return;
    }
    // The table first: a manifest names the table it goes with by its digest, so
    // one written without its table verifies nothing.
    let table = table.render();
    new.table = vivivi_shader::emit::key::table_digest(&table);
    std::fs::write(table_path(), &table).expect("writing the corpus table");
    std::fs::write(manifest_path(), new.render()).expect("writing the manifest");
    for host in &hosts {
        let _ = std::fs::rename(dir.join(format!("{}.new", host.name)), dir.join(format!("{}.detail", host.name)));
    }
    eprintln!("manifest written: {}", manifest_path().display());
}

#[test]
fn the_table_holds_each_program_with_the_rules_it_was_verified_under() {
    let programs: BTreeMap<String, (String, String)> = [
        ("00000000000000ff".to_owned(), ("0000000000000001".to_owned(), "000000000000000a0123456789abcdef".to_owned())),
        ("8000000000000000".to_owned(), ("ffffffffffffffff".to_owned(), "ffffffffffffffff0123456789abcdef".to_owned())),
    ]
    .into_iter()
    .collect();
    let table = Table { profiles: vec![("p".into(), table_entries(&programs))] };
    let back = Table::parse(&table.render()).unwrap();
    assert_eq!(back.rules("p", 0xff), Some(1));
    assert_eq!(back.rules("p", 1 << 63), Some(u64::MAX));
    assert_eq!(back.entry("p", 0xff).map(|e| e.made), Some(10));
    assert_eq!(back.entry("p", 1 << 63).map(|e| e.made), Some(u64::MAX));
}

#[test]
fn every_profile_passes_and_says_what_changed() {
    let profile = |sig: &str, rev: &str, out: &str| Profile {
        name: "p".into(),
        signature: sig.into(),
        revisions: rev.into(),
        outputs: out.into(),
    };
    let results = |out: &str, programs: &[(&str, &str, &str)]| Results {
        signature: "s".into(),
        revisions: "r".into(),
        outputs: out.into(),
        stamp: "stamp".into(),
        corpus: "c".into(),
        programs: programs.iter().map(|&(p, r, o)| (p.to_owned(), (r.to_owned(), o.to_owned()))).collect(),
    };
    let last = results("o1", &[("a", "r0", "x"), ("b", "r0", "y")]);
    // New, other settings, other revisions, unchanged: pass.
    assert!(verdict(None, None, "stamp", "c", &results("o2", &[])).is_ok());
    assert!(verdict(Some(&profile("other", "r", "o1")), None, "stamp", "c", &results("o2", &[])).is_ok());
    assert!(verdict(Some(&profile("s", "other", "o1")), None, "stamp", "c", &results("o2", &[])).is_ok());
    assert!(verdict(Some(&profile("s", "r", "o1")), None, "stamp", "c", &results("o1", &[])).is_ok());
    // Changed with the same epoch and revisions: passes (the key takes what is
    // made), naming the programs where the last results tell them.
    assert!(verdict(Some(&profile("s", "r", "o1")), None, "stamp", "c", &results("o2", &[])).is_ok());
    let code = results("o2", &[("a", "r0", "x2"), ("b", "r0", "y")]);
    let (said, changed) = verdict(Some(&profile("s", "r", "o1")), Some(&last), "stamp", "c", &code).unwrap();
    let names_a = |said: &str| said.split_whitespace().any(|w| w == "a");
    assert!(names_a(&said));
    assert_eq!(changed, ["a code"]);
    // Changed only where the rules changed: passes, and the list says so.
    let rules = results("o2", &[("a", "r1", "x2"), ("b", "r0", "y")]);
    let (_, changed) = verdict(Some(&profile("s", "r", "o1")), Some(&last), "stamp", "c", &rules).unwrap();
    assert_eq!(changed, ["a rules"]);
    // The last results of another verification or corpus name nothing.
    let (said, changed) = verdict(Some(&profile("s", "r", "o1")), Some(&last), "other", "c", &rules).unwrap();
    assert!(!names_a(&said) && changed.is_empty());
    let (said, changed) = verdict(Some(&profile("s", "r", "o1")), Some(&last), "stamp", "other", &rules).unwrap();
    assert!(!names_a(&said) && changed.is_empty());
}

#[test]
fn the_profiles_switch_picks_hosts_in_their_order() {
    assert_eq!(selected(None).len(), HOSTS.len());
    let names = ["other-wave32".to_owned(), "rdna2-wave64".to_owned()];
    let picked: Vec<&str> = selected(Some(&names)).iter().map(|h| h.name).collect();
    assert_eq!(picked, ["rdna2-wave64", "other-wave32"]);
}

#[test]
#[should_panic(expected = "no profile")]
fn the_profiles_switch_refuses_an_unknown_name() {
    selected(Some(&["rdna2".to_owned()]));
}
