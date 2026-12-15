//! Translated shaders kept on disk (decision 0003): under the configured
//! cache folder, keyed by the container's content, by the translator
//! that translated it (the BLAKE3 of its sources and settings, [`build`]),
//! and by the rules by hash that apply to the container's program
//! (`vivivi_shader::emit::rules_for`), so a changed translator never serves
//! an old translation, one that did not change keeps its translations
//! through a rebuild, and a rule by hash edited, added or removed translates
//! again only the programs it applies to. Entries go through
//! `vivivi-pipeline`'s content-addressed cache, which writes them
//! atomically; an entry that does not read back is translated again.
//!
//! The entry is our own encoding of [`HostShader`]: a field added to it
//! must be added to `encode` and `decode` too (entries of older builds
//! are ignored anyway).
//!
//! The translator part of the key ([`build`]) is what the check tool
//! verified it makes, where it verified this build for this host's settings
//! (`vivivi_shader::emit::key`, `shader_manifest`), for the programs of the
//! verified corpus with the rules by hash they were verified under: each
//! such program keys on what was made of it alone ([`program_key`]), so after
//! the check tool ran again only the programs that make something else
//! translate again. Else its sources ([`keyed_by`], [`translation`]): the
//! translator's core (`vivivi_shader::SOURCES`); its parts that run only for
//! some programs are in those programs' rules digest
//! (`vivivi_shader::emit::rules_for`, larpcity v1.3.0 scoped keys), so a
//! change to one translates again only those, before the check tool ran too. A translation the check tool never
//! makes keys on the sources too: a diagnostics build's own form of a program
//! and the learned form. Under the first some kept translations are made
//! again and compared ([`spot_check`]). A translation missing under the key
//! by what was verified is first looked for under this translator's own key
//! by the sources and copied from there if it is kept ([`Translate`]): the
//! first start after the check tool wrote the manifest translates nothing
//! that the start before it kept.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use vivivi_pipeline::{Cache, CacheKey, Converter};
use vivivi_shader::emit::key::Manifest;
use vivivi_shader::emit::{HostShader, StaticSampler, UserData};
use vivivi_shader::resource::RootIndexedView;
use vivivi_shader::{HwStage, RootType};

static CACHE: OnceLock<Cache> = OnceLock::new();
/// The cache's folder: where the stale mark goes ([`stale_mark`]).
static DIR: OnceLock<PathBuf> = OnceLock::new();
static HITS: AtomicU64 = AtomicU64::new(0);
static MISSES: AtomicU64 = AtomicU64::new(0);
/// Of the hits, those copied from the key by the sources ([`Translate`]).
static ADOPTED: AtomicU64 = AtomicU64::new(0);

/// Keeps translated shaders in `dir` from now on.
/// Where the pixel programs device removals were seen at are kept, beside the translations
/// (`vivivi_shader::emit::set_learned_no_live_quads`): one 16-digit hash a line.
const LEARNED_FILE: &str = "no-live-quads-learned.txt";
static LEARNED_PATH: OnceLock<PathBuf> = OnceLock::new();

pub fn use_shader_cache(dir: PathBuf) {
    let learned_path = dir.join(LEARNED_FILE);
    let learned: Vec<u64> = std::fs::read_to_string(&learned_path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| u64::from_str_radix(l.trim(), 16).ok().filter(|_| l.trim().len() == 16))
        .collect();
    if !learned.is_empty() {
        tracing::info!(
            programs = %learned.iter().map(|h| format!("{h:016x}")).collect::<Vec<_>>().join(","),
            "shader translation: pixel programs an earlier run removed the device at leave at the kill (AMD, {LEARNED_FILE})"
        );
    }
    vivivi_shader::emit::set_learned_no_live_quads(learned);
    let _ = LEARNED_PATH.set(learned_path);
    match Cache::open(dir.clone()) {
        Ok(cache) => {
            let _ = CACHE.set(cache);
            let _ = DIR.set(dir);
        }
        Err(e) => tracing::warn!(error = %e, "shader cache: cannot be opened, every shader is translated afresh"),
    }
}

/// Shaders found in the cache and translated since the start.
pub(crate) fn counts() -> (u64, u64) {
    (HITS.load(Ordering::Relaxed), MISSES.load(Ordering::Relaxed))
}

/// The translation settings this host runs with, as both keys take them
/// ([`build`]): the loop limit, the view heap's null slot and the end of
/// the title's slots there (the caller probes them first), the wave forms,
/// the BVH fences, the heap index forms, the programs marked non-uniform,
/// every `VIVIVI_` switch a translation reads (`vivivi_shader::SWITCHES`)
/// and the clean-up passes. Not the package version (larpcity #3099, in
/// v1.3.0): a version bump changes no translation.
fn host_values(hash: &mut blake3::Hasher) {
    hash.update(&vivivi_shader::emit::loop_limit().to_le_bytes());
    // So are the view heap's null slot (it differs by host GPU) and the
    // null slot that ends the title's slots there (it follows from the
    // host's own regions, `descriptor/host.rs`): a translation cached
    // with another clamp must not be served.
    hash.update(&vivivi_shader::emit::view_heap_limit().to_le_bytes());
    hash.update(&vivivi_shader::emit::view_title_limit().to_le_bytes());
    // And whether the host runs waves of 32 (wave64 programs are made
    // for them then), whether AMD BVH atomic fences are active, and the
    // AMD compiler workaround whose default is the host's vendor (its
    // name in `SWITCHES` below sees only what the environment says).
    hash.update(&[
        u8::from(vivivi_shader::emit::host_uses_wave32()),
        u8::from(vivivi_shader::emit::bvh_fences_enabled()),
        u8::from(vivivi_shader::emit::heap_first_lane()),
        u8::from(vivivi_shader::emit::i64_compare_dwords()),
    ]);
    // And the widest waves the host runs: a host of 64-lane waves retries
    // with the 32-lane forms what does not translate for 64.
    hash.update(&vivivi_shader::emit::host_max_wave().to_le_bytes());
    // And the programs whose heap indices are marked non-uniform: their default list
    // depends on the host (RDNA 2), not only on VIVIVI_HEAP_NONUNIFORM.
    for program in vivivi_shader::emit::heap_nonuniform_programs() {
        hash.update(&program.to_le_bytes());
    }
    // So are the switches a translation reads: without them here a
    // run with a translator switch set is served the translations an
    // earlier run of the same executable cached with the switch unset.
    for name in vivivi_shader::SWITCHES {
        hash.update(name.as_bytes());
        hash.update(b"=");
        if let Some(value) = std::env::var_os(name) {
            hash.update(value.as_encoded_bytes());
        }
        hash.update(&[0]);
    }
    // And which clean-up passes ran over the translated code.
    // And `VIVIVI_NO_LIVE_QUADS` as it comes out on this host, an AMD card's default included
    // (the host device is made by now): nothing when it takes no program, so the keys of
    // other hosts stay as they were. The learned list is keyed per program (`cached`).
    if let Some(value) = vivivi_shader::emit::no_live_quads_key() {
        hash.update(b"VIVIVI_NO_LIVE_QUADS=");
        hash.update(value.as_bytes());
        hash.update(&[0]);
    }
    // And `VIVIVI_F16_SHORT` as it comes out (`vivivi_shader::emit::f16_short`), only where it
    // is on: nothing where it is off, so a host that leaves it off keeps the keys it had before
    // the switch came (a name in `SWITCHES` is hashed even where it is unset).
    if vivivi_shader::emit::f16_short() {
        hash.update(b"VIVIVI_F16_SHORT=1\0");
    }
    // `VIVIVI_F16_NATIVE` the same way (`vivivi_shader::emit::f16_native`).
    if vivivi_shader::emit::f16_native() {
        hash.update(b"VIVIVI_F16_NATIVE=1\0");
    }
    // The RDNA 2 path's exact forms the same way (`vivivi_shader::emit::f16_half_ops`,
    // `shader_sem`, `shader_satmul`): nothing where they are off.
    if let Some(v) = vivivi_shader::emit::f16_half_ops_value() {
        hash.update(b"VIVIVI_F16_HALF_OPS=");
        hash.update(v.as_bytes());
        hash.update(&[0]);
    }
    if let Some(v) = vivivi_shader::emit::shader_sem_value() {
        hash.update(b"VIVIVI_SHADER_SEM=");
        hash.update(v.as_bytes());
        hash.update(&[0]);
    }
    if vivivi_shader::emit::shader_satmul() {
        hash.update(b"VIVIVI_SHADER_SATMUL=1\0");
    }
    if vivivi_shader::emit::guard_quads() {
        hash.update(b"VIVIVI_SHADER_GUARD_QUADS=1\0");
    }
    hash.update(&vivivi_shader::emit::shader_opt().to_le_bytes());
}

/// The digest (hex) of this host's translation settings ([`host_values`]):
/// a profile of the check tool with the same verified the translator's
/// epoch and revisions for them (`vivivi_shader::emit::key`).
pub(crate) fn host_signature() -> String {
    let mut hash = blake3::Hasher::new();
    host_values(&mut hash);
    hash.finalize().to_hex().to_string()
}

/// What the key stands for the translator's code by ([`build`]).
#[derive(Debug, PartialEq, Eq)]
enum Keyed {
    /// What the check tool verified this translator makes for the profile
    /// named: the digest of every corpus program's translations there
    /// (`outputs`), with the epoch and the revisions in effect
    /// (`vivivi_shader::emit::key`).
    Verified { profile: String, outputs: String },
    /// The translator's sources and this file's code, and why not by what
    /// was verified.
    Sources { why: &'static str },
}

/// Whether the key may stand for what the check tool verified this
/// translator makes: only where the manifest `m` is for these very sources
/// (`sources`, `cache_source`) and for the corpus table built in (`table`,
/// its digest; which programs that key serves, [`translation`]), names this
/// host's settings (`signature`)
/// among its profiles with this build's `revisions` there, and no kept
/// translation made under that profile's key was found to differ from this
/// translator's (`stale`, asked with the profile's `outputs`). Anywhere else
/// by the sources, as before the manifest: a change the check tool did not
/// verify translates everything again, never serves an old translation.
fn keyed_by(
    m: &Manifest,
    sources: &str,
    cache_source: &str,
    table: &str,
    signature: &str,
    revisions: &str,
    stale: &dyn Fn(&str) -> bool,
) -> Keyed {
    if m.sources != sources {
        return Keyed::Sources { why: "the manifest is for other sources (the check tool did not verify this build)" };
    }
    if m.cache_source != cache_source {
        return Keyed::Sources { why: "the manifest is for another shader_cache.rs (the entries' encoding)" };
    }
    if m.table != table {
        return Keyed::Sources { why: "the manifest is for another corpus table (translation-corpus.bin)" };
    }
    let Some(profile) = m.profiles.iter().find(|p| p.signature == signature) else {
        return Keyed::Sources { why: "this host's translation settings are none of the manifest's profiles" };
    };
    if profile.revisions != revisions {
        return Keyed::Sources { why: "the manifest's revisions for these settings are not this build's" };
    }
    if stale(&profile.outputs) {
        return Keyed::Sources { why: "a kept translation differed from this translator's (the stale mark in the cache)" };
    }
    Keyed::Verified { profile: profile.name.clone(), outputs: profile.outputs.clone() }
}

/// The key by what was verified ([`build`]): the digest of what the check tool
/// verified this translator makes for these settings (`outputs`), the epoch
/// and revisions in effect (`revisions`) and the settings ([`host_values`]).
/// Two builds share it only where they made the same bytes for every program
/// of the corpus: one whose code makes anything else there has another key,
/// whatever its epoch and revisions say (two worktrees that raised the same
/// revision, a revision put back without its code).
fn verified_key(outputs: &str, revisions: &str) -> [u8; 32] {
    let mut hash = blake3::Hasher::new();
    hash.update(b"translator by verified outputs\0");
    for part in [outputs, revisions] {
        hash.update(&(part.len() as u64).to_le_bytes());
        hash.update(part.as_bytes());
    }
    host_values(&mut hash);
    *hash.finalize().as_bytes()
}

/// The mark a kept translation that differed from this translator's
/// leaves for the key by what was verified, `key` ([`spot_check`]): with it
/// the next start keys on the sources ([`keyed_by`]).
fn stale_mark(key: &[u8; 32]) -> Option<PathBuf> {
    let hex = blake3::Hash::from_bytes(*key).to_hex();
    Some(DIR.get()?.join(format!("stale-translations-{}.txt", &hex[..16])))
}

/// The key by what was verified ([`build`]), for the stale mark.
static VERIFIED_KEY: OnceLock<[u8; 32]> = OnceLock::new();

/// What every program's key by what was verified starts from ([`program_key`]):
/// the epoch and revisions in effect (`revisions`) and the settings
/// ([`host_values`]).
fn verified_base(revisions: &str) -> [u8; 32] {
    let mut hash = blake3::Hasher::new();
    hash.update(b"translator by what was made of each program\0");
    hash.update(&(revisions.len() as u64).to_le_bytes());
    hash.update(revisions.as_bytes());
    host_values(&mut hash);
    *hash.finalize().as_bytes()
}

/// A program's key by what was verified: [`verified_base`] and what the check
/// tool made of the program (`made`, the corpus table's
/// `vivivi_shader::emit::key::made_id`). Two builds share a program's
/// translations where they made the same of it, whatever else they made:
/// after a change to the translator, core or scoped, and the check tool,
/// only the programs that make something else translate again.
fn program_key(base: &[u8; 32], made: u64) -> [u8; 32] {
    let mut hash = blake3::Hasher::new();
    hash.update(b"program by what was made\0");
    hash.update(base);
    hash.update(&made.to_le_bytes());
    *hash.finalize().as_bytes()
}

/// The translator's keys ([`build`]): by its sources, and, where the
/// verification may stand, the profile that verified it and every program's
/// key's base ([`verified_base`]).
struct Keys {
    sources: [u8; 32],
    verified: Option<(String, [u8; 32])>,
}

/// What identifies this translator: the translation settings it runs with
/// ([`host_values`]) and either what the check tool verified it makes for
/// these settings ([`verified_key`]), or its sources (`vivivi_shader::SOURCES`,
/// their code without comments, doc comments and tests: the rules by hash
/// are not among them, each program's key takes its own, [`cached`]) with
/// this file's code likewise (the entries' encoding,
/// `VIVIVI_SHADER_CACHE_SOURCE` from `build.rs`): [`keyed_by`]. The key by
/// the sources is always there: the programs the verification does not
/// stand for key on it ([`translation`]).
fn build() -> &'static Keys {
    static BUILD: OnceLock<Keys> = OnceLock::new();
    BUILD.get_or_init(|| {
        let limit = vivivi_shader::emit::loop_limit();
        if limit != vivivi_shader::emit::DEFAULT_LOOP_LIMIT {
            tracing::info!(
                limit,
                "VIVIVI_SHADER_LOOP_LIMIT: translated loops stop sooner"
            );
        }
        crate::descriptor::host::probe_view_limit();
        let revisions = vivivi_shader::emit::key::revisions_digest();
        let by_sources = {
            let mut hash = blake3::Hasher::new();
            hash.update(b"translator by sources\0");
            for source in [vivivi_shader::SOURCES, env!("VIVIVI_SHADER_CACHE_SOURCE")] {
                hash.update(&(source.len() as u64).to_le_bytes());
                hash.update(source.as_bytes());
            }
            host_values(&mut hash);
            *hash.finalize().as_bytes()
        };
        let stale = |outputs: &str| stale_mark(&verified_key(outputs, &revisions)).is_some_and(|p| p.exists());
        let keyed = keyed_by(
            vivivi_shader::emit::key::manifest(),
            vivivi_shader::SOURCES,
            env!("VIVIVI_SHADER_CACHE_SOURCE"),
            &vivivi_shader::emit::key::table_digest(vivivi_shader::emit::key::TABLE),
            &host_signature(),
            &revisions,
            &stale,
        );
        match keyed {
            Keyed::Verified { profile, outputs } => {
                let _ = VERIFIED_KEY.set(verified_key(&outputs, &revisions));
                let programs = vivivi_shader::emit::key::table()
                    .profiles
                    .iter()
                    .find(|(name, _)| *name == profile)
                    .map_or(0, |(_, entries)| entries.len());
                tracing::info!(
                    profile,
                    programs,
                    outputs = outputs.get(..16).unwrap_or(&outputs),
                    epoch = vivivi_shader::emit::key::EPOCH,
                    revisions = ?vivivi_shader::emit::key::active(),
                    "shader cache: keyed by what the check tool verified this translator makes for these settings, \
                     each program by what was made of it: a change to its code translates again only the programs \
                     it makes something else of (programs outside the verified corpus, or whose rules by hash \
                     changed since, key on the sources)"
                );
                Keys { sources: by_sources, verified: Some((profile, verified_base(&revisions))) }
            }
            Keyed::Sources { why } => {
                tracing::info!(
                    why,
                    "shader cache: keyed by the translator's sources: a change to its code translates every shader again"
                );
                Keys { sources: by_sources, verified: None }
            }
        }
    })
}

/// Adds the pixel programs of the commands lists stopped at in a device removal
/// (`host::in_flight`) to the learned list, for the next start; says which are new. Only
/// on AMD, where the safer form is what helps (0x887A0006 on entering the world).
pub(crate) fn learn_from_removal(programs: &[u64]) {
    if programs.is_empty() || !vivivi_shader::emit::host_is_amd_now() {
        return;
    }
    let Some(path) = LEARNED_PATH.get() else { return };
    let known: Vec<u64> = std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| u64::from_str_radix(l.trim(), 16).ok())
        .collect();
    let new: Vec<u64> = programs.iter().copied().filter(|h| !known.contains(h)).collect();
    if new.is_empty() {
        return;
    }
    let text: String = new.iter().map(|h| format!("{h:016x}
")).collect();
    let written = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut f| std::io::Write::write_all(&mut f, text.as_bytes()));
    let names = new.iter().map(|h| format!("{h:016x}")).collect::<Vec<_>>().join(",");
    match written {
        Ok(()) => tracing::error!(
            programs = %names,
            "device removal: the pixel programs of the stopped commands are noted; the next start translates them in the safer form ({LEARNED_FILE})"
        ),
        Err(e) => tracing::warn!(programs = %names, "device removal: the pixel programs could not be noted: {e}"),
    }
}



/// Kept translations checked against this translator in a run ([`spot_check`]).
const SPOT_CHECKS: u64 = 16;

/// Whether the cache's `hit`-th hit (from 1) is one to check: the 10th,
/// then every 1,000th, up to [`SPOT_CHECKS`].
fn spot_check_due(hit: u64) -> bool {
    hit >= 10 && (hit - 10) % 1000 == 0 && (hit - 10) / 1000 < SPOT_CHECKS
}

/// A kept translation to check: which converter made it, its container,
/// and the entry as it was read.
struct SpotCheck {
    id: &'static str,
    container: Vec<u8>,
    kept: Vec<u8>,
}

/// With the key by revisions ([`build`]), now and then a kept translation
/// ([`spot_check_due`]) is made again on a thread of its own at the lowest
/// priority and compared with the entry. One that differs means the check
/// tool's verification missed what this host makes: a warning, and the
/// stale mark ([`stale_mark`]), with which the next start keys on the
/// sources and translates every shader again. The run goes on with what it
/// has (an old translation was served already).
fn spot_check(id: &'static str, container: &[u8], kept: &[u8]) {
    static QUEUE: Mutex<Option<std::sync::mpsc::Sender<SpotCheck>>> = Mutex::new(None);
    let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    if queue.is_none() {
        let (send, receive) = std::sync::mpsc::channel::<SpotCheck>();
        let spawned = std::thread::Builder::new().name("vivivi-shader-check".into()).spawn(move || {
            // SAFETY: a plain call on our own thread.
            unsafe {
                use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_LOWEST};
                let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST);
            }
            let [mut checked, mut differing] = [0u64; 2];
            for job in receive {
                let made = match job.id {
                    "shader-quad-mask.dxil" => vivivi_shader::emit::translate_quad_masked(&job.container),
                    _ => vivivi_shader::emit::translate(&job.container),
                };
                checked += 1;
                if made.map(|s| encode(&s)).ok().as_deref() != Some(&job.kept[..]) {
                    differing += 1;
                    let program = blake3::hash(&job.container).to_hex();
                    tracing::warn!(
                        program = &program[..16],
                        entry = job.id,
                        "shader cache: a kept translation differs from this translator's; the next start keys on the \
                         sources and translates every shader again"
                    );
                    if let Some(mark) = VERIFIED_KEY.get().and_then(stale_mark) {
                        let _ = std::fs::write(&mark, format!("program {} entry {}\n", &program[..16], job.id));
                    }
                }
                if checked == SPOT_CHECKS {
                    tracing::info!(checked, differing, "shader cache: kept translations checked against this translator");
                }
            }
        });
        match spawned {
            Ok(_) => *queue = Some(send),
            Err(e) => {
                tracing::warn!(error = %e, "shader cache: no thread to check kept translations");
                return;
            }
        }
    }
    if let Some(send) = queue.as_ref() {
        let _ = send.send(SpotCheck { id, container: container.to_vec(), kept: kept.to_vec() });
    }
}

/// The translation of a console shader container, from the cache when
/// there is one.
pub(crate) fn host_shader(container: &[u8]) -> Result<HostShader, String> {
    let translate = |c: &[u8]| vivivi_shader::emit::translate(c).map_err(|e| e.to_string());
    translation(container, "shader.dxil", translate)
}

/// The quad mask variant of a pixel program's translation
/// (`vivivi_shader::emit::translate_quad_masked`), from the cache when there
/// is one: an entry of its own, beside the program's translation.
pub(crate) fn host_shader_quad_masked(container: &[u8]) -> Result<HostShader, String> {
    let translate = |c: &[u8]| vivivi_shader::emit::translate_quad_masked(c).map_err(|e| e.to_string());
    translation(container, "shader-quad-mask.dxil", translate)
}

fn translation(
    container: &[u8],
    id: &'static str,
    translate: impl Fn(&[u8]) -> Result<HostShader, String> + Send + Sync,
) -> Result<HostShader, String> {
    match CACHE.get() {
        Some(cache) => {
            let keys = build();
            let rules = vivivi_shader::emit::rules_for(container);
            let diagnostics = vivivi_shader::emit::differs_by_diagnostics(container);
            // And whether a device removal on this PC put the program on the learned list:
            // keyed per program, so a program learned later costs its own translation, not
            // every one's.
            let learned = vivivi_shader::emit::learned_takes(container);
            // What was verified stands for a program of the verified corpus whose rules by
            // hash are those it was verified under; any other keys on the sources. So does a
            // translation the check tool never makes: a diagnostics build's own form of the
            // program (the tool is built without that feature) and the learned form (it has no learned list).
            // Such a program keys on what was made of it ([`program_key`]).
            let verified = keys.verified.as_ref().and_then(|(profile, base)| {
                if diagnostics || learned {
                    return None;
                }
                let table = vivivi_shader::emit::key::table();
                let entry = table.entry(profile, vivivi_shader::emit::key::program_id(container))?;
                (entry.rules == vivivi_shader::emit::key::rules_id(&rules)).then(|| program_key(base, entry.made))
            });
            cached(
                cache,
                id,
                verified.as_ref().unwrap_or(&keys.sources),
                verified.is_some().then_some(&keys.sources),
                vivivi_shader::emit::host_uses_wave32(),
                diagnostics,
                &rules,
                learned,
                container,
                translate,
            )
        }
        None => translate(container),
    }
}

/// The cache entry's converter: the build, host wave mode, diagnostics mark,
/// rules and container in ([`KEYED`] bytes before the container), the encoded
/// translation out. `ran` tells a miss from a hit.
///
/// `seed`: under the key by what was verified, the cache and this
/// translator's key by the sources. An entry missing under the first is
/// first looked for under the second, with the rest of the input the same:
/// an entry there was made by a translator with these very sources and
/// settings, so it is what this one makes, and it is copied (`seeded`)
/// instead of translated again. One that does not read back is not.
struct Translate<'a, F> {
    /// The converter's name: the translation or its quad mask variant.
    id: &'static str,
    translate: F,
    ran: AtomicBool,
    seed: Option<(&'a Cache, &'a [u8; 32])>,
    seeded: AtomicBool,
}

impl<F: Fn(&[u8]) -> Result<HostShader, String> + Send + Sync> Translate<'_, F> {
    /// The entry kept for `input` under the key by the sources, if there is
    /// one that reads back ([`Translate`]'s `seed`).
    fn kept_by_sources(&self, input: &[u8]) -> Option<Vec<u8>> {
        let (cache, sources) = self.seed?;
        let mut by_sources = input.to_vec();
        by_sources[..32].copy_from_slice(sources);
        let bytes = std::fs::read(cache.path_for(&CacheKey::new(self, &by_sources))).ok()?;
        decode(&bytes).is_some().then_some(bytes)
    }
}

impl<F: Fn(&[u8]) -> Result<HostShader, String> + Send + Sync> Converter for Translate<'_, F> {
    fn id(&self) -> &'static str {
        self.id
    }
    fn version(&self) -> u32 {
        // Version 1 did not distinguish translations made for 32-lane hosts.
        2
    }
    fn convert(&self, input: &[u8]) -> anyhow::Result<Vec<u8>> {
        if let Some(bytes) = self.kept_by_sources(input) {
            self.seeded.store(true, Ordering::Relaxed);
            return Ok(bytes);
        }
        self.ran.store(true, Ordering::Relaxed);
        let shader = (self.translate)(&input[KEYED..]).map_err(anyhow::Error::msg)?;
        let _zone = vivivi_tracy::zone!("shader cache: encode");
        Ok(encode(&shader))
    }
}

/// The key's bytes before the container: the build, the host wave mode, the
/// diagnostics mark and the rules.
const KEYED: usize = 32 + 1 + 1 + 32 + 1;

/// `by_sources`: where `build` is the key by what was verified ([`translation`]),
/// whose kept translations are checked now and then ([`spot_check`]), the key
/// by the sources, whose entries a missing one is copied from ([`Translate`]).
/// `diagnostics`: whether this build's translation of the container is one a
/// build without the diagnostics feature does not make
/// (`vivivi_shader::emit::differs_by_diagnostics`). Only those entries are
/// kept apart: every other translation is the same in both builds, which
/// share them. `rules`: the digest of the rules by hash that apply to the
/// container's program (`vivivi_shader::emit::rules_for`). `learned`: whether
/// the program is translated in the learned form
/// (`vivivi_shader::emit::learned_takes`).
fn cached(
    cache: &Cache,
    id: &'static str,
    build: &[u8; 32],
    by_sources: Option<&[u8; 32]>,
    wave32: bool,
    diagnostics: bool,
    rules: &[u8; 32],
    learned: bool,
    container: &[u8],
    translate: impl Fn(&[u8]) -> Result<HostShader, String> + Send + Sync,
) -> Result<HostShader, String> {
    let input = [&build[..], &[u8::from(wave32)], &[u8::from(diagnostics)], &rules[..], &[u8::from(learned)], container].concat();
    debug_assert_eq!(input.len(), KEYED + container.len());
    let converter = Translate {
        id,
        translate,
        ran: AtomicBool::new(false),
        seed: by_sources.map(|sources| (cache, sources)),
        seeded: AtomicBool::new(false),
    };
    for _ in 0..2 {
        let path = cache
            .get_or_convert(&converter, &input)
            .map_err(|e| format!("{e:#}"))?;
        let bytes = {
            let _zone = vivivi_tracy::zone!("shader cache: read");
            std::fs::read(&path).ok()
        };
        if let Some(shader) = bytes.as_deref().and_then(decode) {
            let ran = converter.ran.load(Ordering::Relaxed);
            let seeded = converter.seeded.load(Ordering::Relaxed);
            let (counter, what) = if ran {
                (&MISSES, "translated and cached")
            } else if seeded {
                (&HITS, "copied from the key by the sources")
            } else {
                (&HITS, "from the cache")
            };
            let count = counter.fetch_add(1, Ordering::Relaxed) + 1;
            if seeded && ADOPTED.fetch_add(1, Ordering::Relaxed) == 0 {
                tracing::info!(
                    "shader cache: translations this translator kept under its key by the sources are copied \
                     to the key by what was verified, not translated again"
                );
            }
            if !ran && !seeded && by_sources.is_some() && spot_check_due(count) {
                spot_check(id, container, bytes.as_deref().unwrap_or_default());
            }
            tracing::trace!(path = %path.display(), "shader cache: {what}");
            return Ok(shader);
        }
        tracing::debug!(path = %path.display(), "shader cache: entry unreadable, translated again");
        let _ = std::fs::remove_file(&path);
    }
    MISSES.fetch_add(1, Ordering::Relaxed);
    (converter.translate)(container)
}

const MAGIC: &[u8; 4] = b"VSH1";
const STAGES: [HwStage; 8] = [
    HwStage::Ls,
    HwStage::Hs,
    HwStage::Es,
    HwStage::Gs,
    HwStage::Vs,
    HwStage::Ps,
    HwStage::Ms,
    HwStage::Cs,
];

fn root_code(r: RootType) -> u32 {
    match r {
        RootType::Constants => 0,
        RootType::Descriptor => 1,
        RootType::Table => 2,
        RootType::ImmediateSampler => 3,
        RootType::ResourceHeap => 4,
        RootType::SamplerHeap => 5,
        RootType::Other(x) => 6 + x,
    }
}

fn root_type(code: u32) -> RootType {
    match code {
        0 => RootType::Constants,
        1 => RootType::Descriptor,
        2 => RootType::Table,
        3 => RootType::ImmediateSampler,
        4 => RootType::ResourceHeap,
        5 => RootType::SamplerHeap,
        x => RootType::Other(x - 6),
    }
}

/// [`encode`], for the check tool (`shader_manifest`): what it compares is
/// what the cache keeps.
#[cfg(test)]
pub(crate) fn encode_for_check(s: &HostShader) -> Vec<u8> {
    encode(s)
}

/// Little-endian words and length-prefixed lists.
fn encode(s: &HostShader) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    let word = |out: &mut Vec<u8>, v: u32| out.extend(v.to_le_bytes());
    let stage = STAGES.iter().position(|&x| x == s.stage).unwrap_or(0) as u32;
    word(&mut out, stage);
    word(&mut out, s.dxil.len() as u32);
    out.extend(&s.dxil);
    word(&mut out, s.user_data.len() as u32);
    for u in &s.user_data {
        for v in [u.index, u32::from(u.slot), root_code(u.root), u.dword] {
            word(&mut out, v);
        }
    }
    word(&mut out, s.samplers.len() as u32);
    for sampler in &s.samplers {
        for &v in sampler {
            word(&mut out, v);
        }
    }
    word(&mut out, s.static_samplers.len() as u32);
    for t in &s.static_samplers {
        let [u, v, w] = t.address;
        let words = [
            t.filter,
            u,
            v,
            w,
            t.mip_lod_bias.to_bits(),
            t.max_anisotropy,
            t.comparison,
            t.border,
            t.min_lod.to_bits(),
            t.max_lod.to_bits(),
        ];
        for v in words {
            word(&mut out, v);
        }
    }
    for slots in [&s.root_cbvs, &s.root_srvs, &s.root_uavs] {
        word(&mut out, slots.len() as u32);
        out.extend(slots);
    }
    word(&mut out, s.root_indexed_views.len() as u32);
    for view in &s.root_indexed_views {
        for value in [
            u32::from(view.table_slot),
            u32::from(view.constant_slot),
            view.constant_dword,
            view.byte_offset,
            u32::from(view.shift),
        ] {
            word(&mut out, value);
        }
    }
    word(&mut out, s.half_views.len() as u32);
    for &(slot, dword) in &s.half_views {
        word(&mut out, u32::from(slot));
        word(&mut out, dword);
    }
    word(&mut out, s.half_accesses);
    for n in s.lds_meetings {
        word(&mut out, n);
    }
    word(&mut out, s.constant_reads.len() as u32);
    for &(slot, dword, end, computed) in &s.constant_reads {
        for value in [u32::from(slot), dword, end, computed] {
            word(&mut out, value);
        }
    }
    word(&mut out, s.slot_views.len() as u32);
    for &(slot, entry) in &s.slot_views {
        word(&mut out, u32::from(slot));
        word(&mut out, entry);
    }
    out
}

fn decode(bytes: &[u8]) -> Option<HostShader> {
    struct Reader<'a>(&'a [u8]);
    impl<'a> Reader<'a> {
        fn take(&mut self, n: usize) -> Option<&'a [u8]> {
            let (head, rest) = self.0.split_at_checked(n)?;
            self.0 = rest;
            Some(head)
        }
        fn word(&mut self) -> Option<u32> {
            Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
        }
        fn list(&mut self) -> Option<Vec<u8>> {
            let n = self.word()? as usize;
            Some(self.take(n)?.to_vec())
        }
    }
    let mut r = Reader(bytes);
    if r.take(4)? != MAGIC {
        return None;
    }
    let stage = *STAGES.get(r.word()? as usize)?;
    let dxil = r.list()?;
    let n = r.word()? as usize;
    let mut user_data = Vec::with_capacity(n.min(256));
    for _ in 0..n {
        user_data.push(UserData {
            index: r.word()?,
            slot: u8::try_from(r.word()?).ok()?,
            root: root_type(r.word()?),
            dword: r.word()?,
        });
    }
    let n = r.word()? as usize;
    let mut samplers = Vec::with_capacity(n.min(256));
    for _ in 0..n {
        samplers.push([r.word()?, r.word()?, r.word()?, r.word()?]);
    }
    let n = r.word()? as usize;
    let mut static_samplers = Vec::with_capacity(n.min(256));
    for _ in 0..n {
        static_samplers.push(StaticSampler {
            filter: r.word()?,
            address: [r.word()?, r.word()?, r.word()?],
            mip_lod_bias: f32::from_bits(r.word()?),
            max_anisotropy: r.word()?,
            comparison: r.word()?,
            border: r.word()?,
            min_lod: f32::from_bits(r.word()?),
            max_lod: f32::from_bits(r.word()?),
        });
    }
    let root_cbvs = r.list()?;
    let root_srvs = r.list()?;
    let root_uavs = r.list()?;
    let n = r.word()? as usize;
    let mut root_indexed_views = Vec::with_capacity(n.min(256));
    for _ in 0..n {
        root_indexed_views.push(RootIndexedView {
            table_slot: u8::try_from(r.word()?).ok()?,
            constant_slot: u8::try_from(r.word()?).ok()?,
            constant_dword: r.word()?,
            byte_offset: r.word()?,
            shift: u8::try_from(r.word()?).ok().filter(|&s| s < 32)?,
        });
    }
    let n = r.word()? as usize;
    let mut half_views = Vec::with_capacity(n.min(256));
    for _ in 0..n {
        half_views.push((u8::try_from(r.word()?).ok()?, r.word()?));
    }
    let half_accesses = r.word()?;
    let lds_meetings = [r.word()?, r.word()?];
    let n = r.word()? as usize;
    let mut constant_reads = Vec::with_capacity(n.min(256));
    for _ in 0..n {
        constant_reads.push((u8::try_from(r.word()?).ok()?, r.word()?, r.word()?, r.word()?));
    }
    let n = r.word()? as usize;
    let mut slot_views = Vec::with_capacity(n.min(256));
    for _ in 0..n {
        slot_views.push((u8::try_from(r.word()?).ok()?, r.word()?));
    }
    r.0.is_empty().then_some(HostShader {
        stage,
        dxil,
        user_data,
        samplers,
        static_samplers,
        root_cbvs,
        root_srvs,
        root_uavs,
        root_indexed_views,
        half_views,
        half_accesses,
        lds_meetings,
        constant_reads,
        slot_views,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use vivivi_shader::emit::key::Profile;

    fn manifest() -> Manifest {
        Manifest {
            sources: "src".into(),
            cache_source: "cache".into(),
            corpus: "corpus 1".into(),
            table: "table".into(),
            profiles: vec![Profile {
                name: "amd-wave64".into(),
                signature: "sig".into(),
                revisions: "rev".into(),
                outputs: "out".into(),
            }],
        }
    }

    #[test]
    fn keyed_by_what_was_verified_only_where_the_manifest_verified_these_sources_and_settings() {
        let m = manifest();
        let fresh = |_: &str| false;
        let marked = |outputs: &str| outputs == "out";
        assert_eq!(
            keyed_by(&m, "src", "cache", "table", "sig", "rev", &fresh),
            Keyed::Verified { profile: "amd-wave64".into(), outputs: "out".into() }
        );
        // Anything else keys on the sources.
        for (sources, cache, table, sig, rev, stale) in [
            ("other", "cache", "table", "sig", "rev", false),
            ("src", "other", "table", "sig", "rev", false),
            ("src", "cache", "other", "sig", "rev", false),
            ("src", "cache", "table", "other", "rev", false),
            ("src", "cache", "table", "sig", "other", false),
            ("src", "cache", "table", "sig", "rev", true),
        ] {
            let stale: &dyn Fn(&str) -> bool = if stale { &marked } else { &fresh };
            assert!(
                matches!(keyed_by(&m, sources, cache, table, sig, rev, stale), Keyed::Sources { .. }),
                "{sources} {cache} {table} {sig} {rev}"
            );
        }
        // An empty manifest verifies nothing.
        assert!(matches!(keyed_by(&Manifest::default(), "", "", "", "sig", "rev", &fresh), Keyed::Sources { .. }));
    }

    #[test]
    fn builds_share_the_key_by_what_was_verified_only_where_they_made_the_same() {
        // Same outputs and revisions: the same key; other outputs (another
        // worktree's code under the same revisions) or other revisions: another.
        assert_eq!(verified_key("o1", "r1"), verified_key("o1", "r1"));
        assert_ne!(verified_key("o1", "r1"), verified_key("o2", "r1"));
        assert_ne!(verified_key("o1", "r1"), verified_key("o1", "r2"));
        // (each part behind its length: no two splits of one text alike)
        assert_ne!(verified_key("ab", "c"), verified_key("a", "bc"));
    }

    #[test]
    fn a_missing_entry_under_the_verified_key_is_copied_from_the_key_by_the_sources() {
        let dir = std::env::temp_dir().join(format!("vivivi-shader-cache-seed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let cache = Cache::open(dir.clone()).unwrap();
        let (sources, verified, rules) = ([1u8; 32], [2u8; 32], [0u8; 32]);
        // A made-up translation (the entry's encoding is all that matters here).
        let stub = HostShader {
            stage: HwStage::Ps,
            dxil: b"DXBC made up".to_vec(),
            user_data: Vec::new(),
            samplers: Vec::new(),
            static_samplers: Vec::new(),
            root_cbvs: vec![1],
            root_srvs: Vec::new(),
            root_uavs: Vec::new(),
            root_indexed_views: Vec::new(),
            half_views: Vec::new(),
            half_accesses: 0,
            lds_meetings: [0; 2],
            constant_reads: Vec::new(),
            slot_views: Vec::new(),
        };
        let made = AtomicU64::new(0);
        let translate = |_: &[u8]| -> Result<HostShader, String> {
            made.fetch_add(1, Ordering::Relaxed);
            Ok(stub.clone())
        };
        let get = |build: &[u8; 32], by_sources: Option<&[u8; 32]>, container: &[u8]| {
            cached(&cache, "test", build, by_sources, false, false, &rules, false, container, &translate).unwrap()
        };
        // Kept under the sources key, then copied, not translated, under the verified key.
        assert_eq!(get(&sources, None, b"one"), stub);
        assert_eq!(made.load(Ordering::Relaxed), 1);
        assert_eq!(get(&verified, Some(&sources), b"one"), stub);
        assert_eq!(made.load(Ordering::Relaxed), 1);
        // Now kept under the verified key itself.
        assert_eq!(get(&verified, Some(&sources), b"one"), stub);
        assert_eq!(made.load(Ordering::Relaxed), 1);
        // Nothing kept under the sources key: translated.
        assert_eq!(get(&verified, Some(&sources), b"two"), stub);
        assert_eq!(made.load(Ordering::Relaxed), 2);
        // An entry under the sources key that does not read back is not copied.
        let converter = Translate {
            id: "test",
            translate: &translate,
            ran: AtomicBool::new(false),
            seed: None,
            seeded: AtomicBool::new(false),
        };
        let input = [&sources[..], &[0, 0], &rules[..], &[0], b"three"].concat();
        let path = cache.path_for(&CacheKey::new(&converter, &input));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"not an entry").unwrap();
        assert_eq!(get(&verified, Some(&sources), b"three"), stub);
        assert_eq!(made.load(Ordering::Relaxed), 3);
        // And with no sources key given, nothing is looked for there.
        assert_eq!(get(&[3u8; 32], None, b"one"), stub);
        assert_eq!(made.load(Ordering::Relaxed), 4);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn programs_key_on_what_was_made_of_each() {
        let base = verified_base("r1");
        assert_eq!(program_key(&base, 7), program_key(&base, 7));
        assert_ne!(program_key(&base, 7), program_key(&base, 8));
        assert_ne!(program_key(&base, 7), program_key(&verified_base("r2"), 7));
    }

    /// Two verified builds (other sources keys, no entries under either's sources key to copy
    /// from) whose corpus tables differ in what was made of one program: the second
    /// translates that program alone.
    #[test]
    fn after_a_change_only_the_programs_made_otherwise_translate_again() {
        let dir = std::env::temp_dir().join(format!("vivivi-shader-cache-made-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let cache = Cache::open(dir.clone()).unwrap();
        let rules = [0u8; 32];
        let stub = HostShader {
            stage: HwStage::Cs,
            dxil: b"DXBC made up".to_vec(),
            user_data: Vec::new(),
            samplers: Vec::new(),
            static_samplers: Vec::new(),
            root_cbvs: Vec::new(),
            root_srvs: Vec::new(),
            root_uavs: Vec::new(),
            root_indexed_views: Vec::new(),
            half_views: Vec::new(),
            half_accesses: 0,
            lds_meetings: [0; 2],
            constant_reads: Vec::new(),
            slot_views: Vec::new(),
        };
        let made = AtomicU64::new(0);
        let translate = |_: &[u8]| -> Result<HostShader, String> {
            made.fetch_add(1, Ordering::Relaxed);
            Ok(stub.clone())
        };
        let base = verified_base("rev");
        let programs: [&[u8]; 4] = [b"p0", b"p1", b"p2", b"p3"];
        let start = |sources: &[u8; 32], made_of: &[u64; 4]| {
            for (program, &m) in programs.iter().zip(made_of) {
                cached(&cache, "test", &program_key(&base, m), Some(sources), false, false, &rules, false, program, &translate)
                    .unwrap();
            }
        };
        start(&[1; 32], &[10, 11, 12, 13]);
        assert_eq!(made.load(Ordering::Relaxed), 4);
        // Another build (other sources), the check tool made the same of all but p2.
        start(&[2; 32], &[10, 11, 99, 13]);
        assert_eq!(made.load(Ordering::Relaxed), 5);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn spot_checks_are_the_10th_hit_then_every_1000th_up_to_16() {
        let due: Vec<u64> = (1..40_000).filter(|&n| spot_check_due(n)).collect();
        assert_eq!(due.len() as u64, SPOT_CHECKS);
        assert_eq!(due[..3], [10, 1010, 2010]);
        assert_eq!(*due.last().unwrap(), 15_010);
    }
}
