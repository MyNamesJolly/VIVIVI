//! What the shader cache keys a translation on in place of the translator's
//! sources ([`crate::SOURCES`]), on a host whose settings the check tool
//! verified (vivivi-gpu's `shader_manifest`, `translation-manifest.txt`):
//!
//! - [`EPOCH`]: raised by hand for a change to what the translation makes
//!   on every host.
//! - [`REVISIONS`]: one for each code path only some hosts take, raised by
//!   hand for a change to what that path makes. A revision goes into the
//!   key only on a host that takes its path ([`active`]): a change to the
//!   RDNA 2 path translates again on RDNA 2 hosts and nowhere else.
//! - The manifest ([`MANIFEST`]), which the check tool writes and nothing
//!   else: the sources it verified (a digest, [`crate::SOURCES`]), and for
//!   each host profile it translated every shader of a corpus with, the
//!   profile's settings ([`Profile::signature`]), the epoch and revisions
//!   in effect there ([`revisions_digest`]) and the digest of what was
//!   made ([`Profile::outputs`]), which the key takes too: two builds share
//!   kept translations only where they made the same bytes for every
//!   program of the corpus, whatever their epoch and revisions say.
//!
//! The cache keys on this only where the manifest is for these very
//! sources and names the host's settings among its profiles (vivivi-gpu
//! `shader_cache`); anywhere else, and after a kept translation was found
//! to differ from this translator's, it keys on the sources as before: a
//! change not verified translates everything again instead of serving an
//! old translation.
//!
//! Each program of the corpus keys on what was made of it alone (the
//! corpus table, [`Table`]: its rules and the digest of its translations),
//! not on the whole corpus's: after the check tool ran again only the
//! programs that make something else translate again, whatever part of the
//! translator changed. The sources are the translator's core
//! ([`crate::SOURCES`]); the parts that run only for some programs go into
//! those programs' rules digest (`crate::scoped`, `rules_for`), so before
//! the check tool ran a change to one translates again only those.

use std::sync::OnceLock;

/// Raised for a change to what the translation makes on every host.
pub const EPOCH: u32 = 2;

/// The code paths only some hosts take, each with its revision ([`active`]
/// says which a host takes). Raised for a change to what that path makes.
pub const REVISIONS: &[(&str, u32)] = &[
    // Programs lowered with the forms for 32-lane waves (`host_uses_wave32`).
    ("wave32", 1),
    // A host of 64-lane waves retrying with the 32-lane forms what does not
    // translate for 64 (`host_runs_wave64`).
    ("wave64_retry", 1),
    // Heap indices read as one value for the wave (`heap_first_lane`).
    ("heap_first_lane", 1),
    // Programs whose heap indices are marked non-uniform (`heap_nonuniform_programs`).
    ("heap_nonuniform", 1),
    // AMD BVH atomic fences (`bvh_fences_enabled`).
    ("bvh_fences", 1),
    // `VIVIVI_MESH_COUNTS=exact`.
    ("mesh_counts_exact", 1),
    // `VIVIVI_MESH_EDGE_FLAGS=1`.
    ("mesh_edge_flags", 1),
    // `VIVIVI_INTERP_HIGH_HALF`.
    ("interp_high_half", 1),
    // `VIVIVI_TILE_BALANCE_CLAMP`.
    ("tile_balance_clamp", 1),
    // `VIVIVI_LOOP_GUARD_BREAK`.
    ("loop_guard_break", 1),
    // `VIVIVI_BOUNDED_LOOPS`.
    ("bounded_loops", 1),
    // `VIVIVI_SHADER_STRUCTURAL`.
    ("shader_structural", 1),
    // `VIVIVI_SHADER_D2`.
    ("shader_d2", 1),
    // `VIVIVI_SHADER_REUSE`.
    ("shader_reuse", 1),
    // `VIVIVI_LOAD_VEC`.
    ("load_vec", 1),
    // `VIVIVI_PHI_FORWARDERS`.
    ("phi_forwarders", 1),
    // `VIVIVI_HALF_LANES`.
    ("half_lanes", 1),
    // `VIVIVI_ROUNDED_POINT_SAMPLES`.
    ("rounded_point_samples", 1),
    // `VIVIVI_CUBE_ARRAYS`.
    ("cube_arrays", 1),
    // `VIVIVI_SHADOW_ATLAS_LAYOUT`.
    ("shadow_atlas_layout", 1),
];

/// Whether this host takes the path of the revision named `name`; one not
/// known here is taken everywhere.
fn takes(name: &str) -> bool {
    use super::lower;
    match name {
        "wave32" => lower::host_uses_wave32(),
        "wave64_retry" => lower::host_runs_wave64() && !lower::host_uses_wave32(),
        "heap_first_lane" => lower::heap_first_lane(),
        "heap_nonuniform" => !lower::heap_nonuniform_programs().is_empty(),
        "bvh_fences" => lower::bvh_fences_enabled(),
        "mesh_counts_exact" => lower::mesh_counts_exact(),
        "mesh_edge_flags" => super::mesh_edge_flags(),
        "interp_high_half" => super::interphigh::interp_high_half() == super::interphigh::InterpHigh::Live,
        "tile_balance_clamp" => super::tile_balance::clamp_on(),
        "loop_guard_break" => super::loop_guard_break_on(),
        "bounded_loops" => super::bounded_loops_on(),
        "shader_structural" => super::shader_structural_on(),
        "shader_d2" => super::shader_d2_on(),
        "shader_reuse" => super::shader_reuse_on(),
        "load_vec" => super::load_vec_on(),
        "phi_forwarders" => super::phi_forwarders_on(),
        "half_lanes" => super::half_lanes_on(),
        "rounded_point_samples" => super::by_hash::rounded_point_samples_key(),
        "cube_arrays" => super::by_hash::cube_arrays_key(),
        "shadow_atlas_layout" => super::by_hash::shadow_atlas_layout_key(),
        _ => true,
    }
}

/// The revisions of the paths this host takes, in [`REVISIONS`]' order.
pub fn active() -> Vec<(&'static str, u32)> {
    let mut a: Vec<_> = REVISIONS.iter().copied().filter(|&(name, _)| takes(name)).collect();
    // Translator v2 where it is asked for: its settings as a revision of their own, so that a run with
    // v2 keeps its translations apart from one without (and from one with other v2 settings).
    if let Some(n) = super::v2::key_part() {
        a.push(("v2", n));
    }
    a
}

/// The epoch and the revisions in effect on this host ([`active`]), as one
/// digest (hex): the part of the key that stands for the translator's code.
pub fn revisions_digest() -> String {
    digest_of(EPOCH, &active())
}

fn digest_of(epoch: u32, active: &[(&str, u32)]) -> String {
    let mut hash = blake3::Hasher::new();
    hash.update(b"vivivi-shader epoch and revisions\0");
    hash.update(&epoch.to_le_bytes());
    for (name, revision) in active {
        hash.update(name.as_bytes());
        hash.update(&[0]);
        hash.update(&revision.to_le_bytes());
    }
    hash.finalize().to_hex().to_string()
}

/// The manifest as the check tool last wrote it.
pub const MANIFEST: &str = include_str!("../../translation-manifest.txt");

/// What [`MANIFEST`] says.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Manifest {
    /// The [`crate::SOURCES`] it verified.
    pub sources: String,
    /// vivivi-gpu's `shader_cache.rs` digest it verified (the entries' encoding).
    pub cache_source: String,
    /// The corpus's digest and its programs' count.
    pub corpus: String,
    /// The digest of the corpus table it wrote beside it ([`TABLE`], [`table_digest`]).
    pub table: String,
    pub profiles: Vec<Profile>,
}

/// One host profile the check tool translated the corpus with.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Profile {
    pub name: String,
    /// The digest of the settings the translation read there (vivivi-gpu
    /// `shader_cache::host_signature`): a host with the same uses this
    /// profile's verification.
    pub signature: String,
    /// [`revisions_digest`] there.
    pub revisions: String,
    /// The digest of every program's translations there.
    pub outputs: String,
}

impl Manifest {
    /// Reads a manifest's text; lines it does not know and `#` comments are
    /// passed over, so a damaged one verifies nothing.
    pub fn parse(text: &str) -> Manifest {
        let mut m = Manifest::default();
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let words: Vec<&str> = line.split_whitespace().collect();
            match words.as_slice() {
                ["sources", v] => m.sources = (*v).to_owned(),
                ["cache_source", v] => m.cache_source = (*v).to_owned(),
                ["corpus", v @ ..] => m.corpus = v.join(" "),
                ["table", v] => m.table = (*v).to_owned(),
                ["profile", name, "signature", s, "revisions", r, "outputs", o] => m.profiles.push(Profile {
                    name: (*name).to_owned(),
                    signature: (*s).to_owned(),
                    revisions: (*r).to_owned(),
                    outputs: (*o).to_owned(),
                }),
                _ => {}
            }
        }
        m
    }

    /// The manifest's text ([`Manifest::parse`] reads it back).
    pub fn render(&self) -> String {
        let mut out = String::from(
            "# The shader cache's translation manifest (vivivi-shader emit::key). Written by the check tool\n\
             # (cargo test -p vivivi-gpu --release --lib shader_manifest::translation_manifest -- --ignored --nocapture),\n\
             # never by hand: an edit makes the cache key on the sources again.\n",
        );
        out.push_str(&format!("sources {}\n", self.sources));
        out.push_str(&format!("cache_source {}\n", self.cache_source));
        out.push_str(&format!("corpus {}\n", self.corpus));
        out.push_str(&format!("table {}\n", self.table));
        for p in &self.profiles {
            out.push_str(&format!(
                "profile {} signature {} revisions {} outputs {}\n",
                p.name, p.signature, p.revisions, p.outputs
            ));
        }
        out
    }
}

/// [`MANIFEST`], read once.
pub fn manifest() -> &'static Manifest {
    static READ: OnceLock<Manifest> = OnceLock::new();
    READ.get_or_init(|| Manifest::parse(MANIFEST))
}

/// The corpus table the check tool wrote with [`MANIFEST`]: for each profile
/// it verified, the programs of its corpus with the rules by hash each was
/// verified under and what was made of it ([`Table`]). Only a program found
/// there, with the rules it has now, is served what the profile verified,
/// keyed on what was made of it (vivivi-gpu `shader_cache`): one outside the
/// corpus, or whose rules changed since, keys on the sources.
pub const TABLE: &[u8] = include_bytes!("../../translation-corpus.bin");

/// The digest (hex) of a corpus table's bytes, as the manifest names it.
pub fn table_digest(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

/// A program as the table names it: the first 8 bytes of its container's
/// BLAKE3, as a number (the 16 hex digits the log names programs by).
pub fn program_id(container: &[u8]) -> u64 {
    let hash = blake3::hash(container);
    u64::from_be_bytes(hash.as_bytes()[..8].try_into().expect("8 bytes"))
}

/// The rules by hash that apply to a program as the table names them: the
/// first 8 bytes of `super::rules_for`'s digest, as a number.
pub fn rules_id(rules: &[u8; 32]) -> u64 {
    u64::from_be_bytes(rules[..8].try_into().expect("8 bytes"))
}

/// What was made of a program as the table names it: the first 8 bytes of
/// the digest of its translations (the check tool's per-program digest, 32
/// hex digits), as a number.
pub fn made_id(made_hex: &str) -> Option<u64> {
    u64::from_str_radix(made_hex.get(..16)?, 16).ok()
}

/// One program of a profile's corpus in the table: the program ([`program_id`]),
/// the rules it was verified under ([`rules_id`]) and what was made of it
/// ([`made_id`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entry {
    pub program: u64,
    pub rules: u64,
    pub made: u64,
}

/// The corpus table ([`TABLE`]): by profile name, its programs ([`Entry`]),
/// sorted by program.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    pub profiles: Vec<(String, Vec<Entry>)>,
}

/// Version 2 adds what was made of each program (version 1, `VVCORP01`, had
/// the program and its rules only, and reads as no table).
const TABLE_TAG: &[u8; 8] = b"VVCORP02";

impl Table {
    /// Reads a table's bytes: the tag, the profile count, then for each its
    /// name behind its length and its entries behind their count (all
    /// little-endian). `None` for anything else, an empty file included.
    pub fn parse(bytes: &[u8]) -> Option<Table> {
        struct Reader<'a>(&'a [u8]);
        impl<'a> Reader<'a> {
            fn take(&mut self, n: usize) -> Option<&'a [u8]> {
                let (head, rest) = self.0.split_at_checked(n)?;
                self.0 = rest;
                Some(head)
            }
            fn u32(&mut self) -> Option<u32> {
                Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
            }
            fn u64(&mut self) -> Option<u64> {
                Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
            }
        }
        let mut r = Reader(bytes);
        if r.take(8)? != TABLE_TAG {
            return None;
        }
        let mut t = Table::default();
        for _ in 0..r.u32()? {
            let len = r.u32()? as usize;
            let name = String::from_utf8(r.take(len)?.to_vec()).ok()?;
            let n = r.u32()? as usize;
            let mut entries = Vec::with_capacity(n.min(1 << 20));
            for _ in 0..n {
                entries.push(Entry { program: r.u64()?, rules: r.u64()?, made: r.u64()? });
            }
            if !entries.is_sorted_by(|a, b| a.program < b.program) {
                return None;
            }
            t.profiles.push((name, entries));
        }
        r.0.is_empty().then_some(t)
    }

    /// The table's bytes ([`Table::parse`] reads them back); each profile's
    /// entries sorted by program here.
    pub fn render(&self) -> Vec<u8> {
        let mut out = TABLE_TAG.to_vec();
        out.extend((self.profiles.len() as u32).to_le_bytes());
        for (name, entries) in &self.profiles {
            out.extend((name.len() as u32).to_le_bytes());
            out.extend(name.as_bytes());
            let mut entries = entries.clone();
            entries.sort_unstable();
            entries.dedup_by_key(|e| e.program);
            out.extend((entries.len() as u32).to_le_bytes());
            for Entry { program, rules, made } in entries {
                out.extend(program.to_le_bytes());
                out.extend(rules.to_le_bytes());
                out.extend(made.to_le_bytes());
            }
        }
        out
    }

    /// The program's entry in the corpus of the profile named, if it is
    /// there: the rules it was verified under and what was made of it.
    pub fn entry(&self, profile: &str, program: u64) -> Option<Entry> {
        let (_, entries) = self.profiles.iter().find(|(name, _)| name == profile)?;
        let at = entries.binary_search_by_key(&program, |e| e.program).ok()?;
        Some(entries[at])
    }

    /// The rules the profile named verified the program under, if the
    /// program is in its corpus.
    pub fn rules(&self, profile: &str, program: u64) -> Option<u64> {
        self.entry(profile, program).map(|e| e.rules)
    }
}

/// [`TABLE`], read once (empty if it does not read).
pub fn table() -> &'static Table {
    static READ: OnceLock<Table> = OnceLock::new();
    READ.get_or_init(|| Table::parse(TABLE).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manifest_reads_back_what_it_wrote() {
        let m = Manifest {
            sources: "aa".into(),
            cache_source: "bb".into(),
            corpus: "cc 3".into(),
            table: "dd".into(),
            profiles: vec![
                Profile { name: "one".into(), signature: "s1".into(), revisions: "r1".into(), outputs: "o1".into() },
                Profile { name: "two".into(), signature: "s2".into(), revisions: "r2".into(), outputs: "o2".into() },
            ],
        };
        assert_eq!(Manifest::parse(&m.render()), m);
        // A line it does not know verifies nothing more.
        assert_eq!(Manifest::parse("profile x signature y\nsources z").profiles, vec![]);
    }

    #[test]
    fn a_revision_goes_in_only_where_its_path_is_taken() {
        let none = digest_of(1, &[]);
        assert_ne!(digest_of(2, &[]), none);
        assert_ne!(digest_of(1, &[("wave32", 1)]), none);
        assert_ne!(digest_of(1, &[("wave32", 2)]), digest_of(1, &[("wave32", 1)]));
        assert_ne!(digest_of(1, &[("wave32", 1)]), digest_of(1, &[("heap_first_lane", 1)]));
        // Every revision is of a path [`takes`] knows.
        for (name, _) in REVISIONS {
            assert_ne!(*name, "", "unnamed revision");
        }
        let names: std::collections::HashSet<_> = REVISIONS.iter().map(|(n, _)| n).collect();
        assert_eq!(names.len(), REVISIONS.len(), "a revision named twice");
    }

    #[test]
    fn a_table_reads_back_what_it_wrote_and_finds_its_programs() {
        let e = |program, rules, made| Entry { program, rules, made };
        let t = Table {
            profiles: vec![
                ("one".into(), vec![e(9, 90, 900), e(3, 30, 300), e(5, 50, 500)]),
                ("two".into(), vec![]),
            ],
        };
        let bytes = t.render();
        let back = Table::parse(&bytes).expect("reads back");
        assert_eq!(back.profiles[0].1, vec![e(3, 30, 300), e(5, 50, 500), e(9, 90, 900)]);
        assert_eq!(back.rules("one", 5), Some(50));
        assert_eq!(back.entry("one", 5), Some(e(5, 50, 500)));
        assert_eq!(made_id("00000000000001f4ffffffffffffffff"), Some(500));
        assert_eq!(made_id("short"), None);
        assert_eq!(back.rules("one", 4), None);
        assert_eq!(back.rules("two", 5), None);
        assert_eq!(back.rules("three", 5), None);
        // Damaged or empty: nothing.
        assert_eq!(Table::parse(&bytes[..bytes.len() - 1]), None);
        assert_eq!(Table::parse(&[]), None);
        // The program as the log names it: its container's BLAKE3, first 16 hex digits.
        let hex = blake3::hash(b"container").to_hex();
        assert_eq!(format!("{:016x}", program_id(b"container")), &hex[..16]);
    }

    #[test]
    fn the_manifest_in_the_tree_parses() {
        let m = Manifest::parse(MANIFEST);
        for p in &m.profiles {
            assert!(!p.signature.is_empty() && !p.revisions.is_empty() && !p.outputs.is_empty(), "{p:?}");
        }
    }
}
