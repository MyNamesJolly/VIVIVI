//! Xbox Series shaders to host shaders.
//!
//! An Xbox Series shader is a standard DXBC container ([`dxbc`]). Its `DXIL`
//! part ([`dxil`]) may carry Xbox additions around the LLVM bitcode: an
//! `XDAT` table before it indexing blobs after it, among them `xbop`
//! (compiler options) and the zlib-compressed GFX10 code. The bitcode may use
//! console-only intrinsics, so the GFX10 code is translated in general.

pub mod bvh;
pub mod dxbc;
pub mod dxil;
pub mod emit;
pub mod gfx10;
pub mod io;
pub mod ir;
pub mod native;
pub mod resource;
pub mod spill;
pub mod structure;

pub use dxbc::{Container, FourCC, Part};
pub use dxil::{DxilProgram, ShaderKind, XboxExtras};
pub use native::{
    HwStage, NativeProgram, ResourceType, RootParam, RootType, UsedResource, native_programs,
};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ShaderError {
    #[error("not a DXBC container")]
    NotDxbc,
    #[error("malformed shader: {0}")]
    Malformed(&'static str),
    #[error("GFX10 code at {offset:#x}: {reason}")]
    Isa { offset: usize, reason: &'static str },
    /// Valid code the translator cannot handle yet: an opcode name or a construct.
    #[error("GFX10 code at {offset:#x}: {what} is not supported")]
    Unsupported { offset: usize, what: &'static str },
}

/// The translator's own sources, by which translations kept on disk tell
/// whether this translator made them (`vivivi-gpu` `shader_cache`): the
/// BLAKE3 (hex) of every source file of the crate but the data files of
/// the rules by hash (`emit/by_hash/*.rs` and `emit/sites/table.rs`, the
/// tables read by the code of `emit::by_hash` and `emit::sites`: each
/// translation is kept by what of them applies to its program instead,
/// [`emit::rules_for`]), the optional parts that run only for some programs
/// (`src_hash::SCOPED`, [`scoped`]: their digests go into those programs'
/// rules instead) and the files no translation runs (`src_hash::AUX`), each
/// as its tokens without comments, doc comments and `#[cfg(test)]` items
/// (`build.rs`, `src_hash.rs`). A rebuild that changed no token of the code
/// keeps them (the fork larp-amd, 4436f8f1); a change to comments,
/// documentation or tests alone does too.
pub const SOURCES: &str = env!("VIVIVI_SHADER_SOURCES");

/// How many files [`SOURCES`] is the digest of.
pub const SOURCE_FILES: &str = env!("VIVIVI_SHADER_SOURCE_FILES");

/// The digests of the optional parts of the translator that run only for some programs
/// (`src_hash::SCOPED`, larpcity v1.3.0 scoped keys): not in [`SOURCES`]; each goes into the
/// rules digest of the programs whose translation may run it (`emit::rules_for`), so a
/// change to one translates again only those, verified or not.
pub(crate) mod scoped {
    /// `emit/alike.rs`: programs listed `alike` (`by_hash::ALIKE`).
    pub const ALIKE: &str = env!("VIVIVI_SHADER_SCOPED_ALIKE");
    /// `emit/own_bits.rs`: wave64 compute programs of more than 32 threads.
    pub const OWN_BITS: &str = env!("VIVIVI_SHADER_SCOPED_OWN_BITS");
    /// `emit/rayquery.rs`: programs with sites (`emit::sites`' table).
    pub const RAYQUERY: &str = env!("VIVIVI_SHADER_SCOPED_RAYQUERY");
    /// `emit/bitcode/pairs.rs`: wave64 compute programs listed `LanePairs`.
    pub const PAIRS: &str = env!("VIVIVI_SHADER_SCOPED_PAIRS");
    /// `emit/intersect.rs`: programs whose code has a BVH instruction.
    pub const INTERSECT: &str = env!("VIVIVI_SHADER_SCOPED_INTERSECT");
    /// `emit/counted.rs`: programs whose code branches backwards, or with sites.
    pub const COUNTED: &str = env!("VIVIVI_SHADER_SCOPED_COUNTED");
}

/// The switches the translation of a shader reads (`VIVIVI_...`): part of
/// what a kept translation was made with. Not `VIVIVI_F16_SHORT` (nor `VIVIVI_F16_NATIVE`,
/// `VIVIVI_F16_HALF_OPS`, `VIVIVI_SHADER_SEM`, `VIVIVI_SHADER_SATMUL`): the
/// shader cache keys on it only where it is on (`emit::f16_short`), so a
/// host that leaves it off keeps the keys it had before the switch came.
pub const SWITCHES: &[&str] = &[
    "VIVIVI_BIND_KEEP_DEFAULT_LISTED",
    "VIVIVI_BIND_LISTED",
    "VIVIVI_BIND_NOCLAMP",
    "VIVIVI_BOUNDED_LOOPS",
    "VIVIVI_BVH_FENCES",
    "VIVIVI_CUBE_ARRAYS",
    "VIVIVI_DEFER_DISCARDS",
    "VIVIVI_HALF_LANES",
    "VIVIVI_HEAP_FIRST_LANE",
    "VIVIVI_HEAP_NONUNIFORM",
    "VIVIVI_HOST_WAVE",
    "VIVIVI_I64_COMPARE_DWORDS",
    "VIVIVI_INTERP_HIGH_HALF",
    "VIVIVI_LOAD_VEC",
    "VIVIVI_LOOP_GUARD_BREAK",
    "VIVIVI_LOOP_REPORT",
    "VIVIVI_MESH_COUNTS",
    "VIVIVI_MESH_EDGE_FLAGS",
    "VIVIVI_MUL_LEGACY_MIN",
    "VIVIVI_PHI_FORWARDERS",
    "VIVIVI_ROUNDED_POINT_SAMPLES",
    "VIVIVI_SHADER_BIT_LOOPS",
    "VIVIVI_SHADER_D2",
    "VIVIVI_SHADER_LIMIT_LEAVES",
    "VIVIVI_SHADER_LOOP_LIMIT",
    "VIVIVI_SHADER_OPT",
    "VIVIVI_SHADER_REUSE",
    "VIVIVI_SHADER_STRUCTURAL",
    "VIVIVI_SHADOW_ATLAS_LAYOUT",
    "VIVIVI_TILE_BALANCE_CLAMP",
];

#[cfg(test)]
#[path = "../src_hash.rs"]
mod src_hash;

#[cfg(test)]
mod src_hash_tests {
    use super::src_hash::{canonical, digest};

    /// The files build.rs keys on, in its order: sorted in each folder,
    /// folders where they sort, without the rules' data files, the scoped
    /// parts and the files no translation runs (`src_hash::left_out`).
    fn keyed(root: &std::path::Path, dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        let mut entries: Vec<_> = std::fs::read_dir(root.join(dir)).unwrap().map(|e| e.unwrap().path()).collect();
        entries.sort();
        for path in entries {
            let rel = path.strip_prefix(root).unwrap().to_path_buf();
            let name = rel.to_string_lossy().replace('\\', "/");
            if path.is_dir() {
                if name != "src/emit/by_hash" {
                    keyed(root, &rel, out);
                }
            } else if name.ends_with(".rs") && !super::src_hash::left_out(&name) {
                out.push(rel);
            }
        }
    }

    /// Every `.rs` file under `src`.
    fn every_file(root: &std::path::Path, dir: &std::path::Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(root.join(dir)).unwrap() {
            let path = e.unwrap().path();
            let rel = path.strip_prefix(root).unwrap().to_path_buf();
            if path.is_dir() {
                every_file(root, &rel, out);
            } else if rel.extension().is_some_and(|x| x == "rs") {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }

    /// Each file under `src` is in exactly one place: the sources, a scoped part, a file no
    /// translation runs, or a rule data file; every scoped part and aux file exists, and each
    /// scoped part's digest is that of its file as it is.
    #[test]
    fn the_sources_the_scoped_parts_and_the_rest_cover_every_file_once() {
        use super::src_hash::{AUX, SCOPED};
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut all = Vec::new();
        every_file(root, std::path::Path::new("src"), &mut all);
        let mut core = Vec::new();
        keyed(root, std::path::Path::new("src"), &mut core);
        let core: Vec<String> = core.iter().map(|f| f.to_string_lossy().replace('\\', "/")).collect();
        for file in &all {
            let places = [
                core.contains(file),
                SCOPED.iter().any(|&(_, f)| f == file),
                AUX.contains(&file.as_str()),
                file.starts_with("src/emit/by_hash/") || file == "src/emit/sites/table.rs",
            ];
            assert_eq!(places.iter().filter(|&&p| p).count(), 1, "{file}: {places:?}");
        }
        for &(_, f) in SCOPED {
            assert!(all.iter().any(|a| a == f), "scoped part {f} is not there");
        }
        for f in AUX {
            assert!(all.iter().any(|a| a == f), "aux file {f} is not there");
        }
        let scoped = [
            super::scoped::ALIKE,
            super::scoped::OWN_BITS,
            super::scoped::RAYQUERY,
            super::scoped::PAIRS,
            super::scoped::INTERSECT,
            super::scoped::COUNTED,
        ];
        assert_eq!(scoped.len(), SCOPED.len());
        for (&(_, f), d) in SCOPED.iter().zip(scoped) {
            assert_eq!(digest(root, &[std::path::PathBuf::from(f)]).unwrap(), d, "{f}");
        }
    }

    #[test]
    fn the_key_is_the_digest_of_the_sources_as_they_are() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files = Vec::new();
        keyed(root, std::path::Path::new("src"), &mut files);
        assert!(files.iter().any(|f| f.ends_with("emit/lower.rs")));
        assert!(!files.iter().any(|f| f.to_string_lossy().replace('\\', "/").contains("emit/by_hash/")));
        assert_eq!(digest(root, &files).unwrap(), super::SOURCES);
    }

    const CODE: &str = "pub fn f(a: u32) -> u32 {\n    a + 1\n}\n";

    #[test]
    fn comments_doc_comments_and_layout_do_not_count() {
        let commented = "//! The module.\n\n/// Adds one.\npub fn f(a: u32) -> u32 { // here\n    /* the sum */ a\n        + 1\n}\n";
        assert_eq!(canonical(commented).unwrap(), canonical(CODE).unwrap());
    }

    #[test]
    fn test_only_items_do_not_count() {
        let tested = format!(
            "{CODE}#[cfg(test)]\nmod tests {{\n    #[test]\n    fn t() {{ assert_eq!(super::f(1), 2); }}\n}}\n\
             #[cfg(test)]\nconst N: usize = 3;\nstruct S;\nimpl S {{\n    #[cfg(test)]\n    fn only_in_tests() {{}}\n}}\n"
        );
        let plain = format!("{CODE}struct S;\nimpl S {{}}\n");
        assert_eq!(canonical(&tested).unwrap(), canonical(&plain).unwrap());
    }

    #[test]
    fn code_counts() {
        let base = canonical(CODE).unwrap();
        assert_ne!(canonical("pub fn f(a: u32) -> u32 {\n    a + 2\n}\n").unwrap(), base);
        assert_ne!(canonical("pub fn f(a: u32) -> u32 {\n    a - 1\n}\n").unwrap(), base);
        assert_ne!(canonical("pub fn g(a: u32) -> u32 {\n    a + 1\n}\n").unwrap(), base);
        assert_ne!(canonical("fn h(a: &mut u32) { *a += 1; }").unwrap(), canonical("fn h(a: &mut u32) { *a -= 1; }").unwrap());
        // A string's contents count, a doc comment's do not.
        assert_ne!(canonical("const S: &str = \"a\";").unwrap(), canonical("const S: &str = \"b\";").unwrap());
        assert_eq!(canonical("/// a\nconst S: u8 = 1;").unwrap(), canonical("/// b\nconst S: u8 = 1;").unwrap());
    }

    #[test]
    fn other_conditions_than_test_count() {
        let plain = canonical("fn f() {}\n").unwrap();
        assert_ne!(canonical("fn f() {}\n#[cfg(not(test))]\nfn g() {}\n").unwrap(), plain);
        assert_ne!(canonical("fn f() {}\n#[cfg(all(test, windows))]\nfn g() {}\n").unwrap(), plain);
        assert_ne!(canonical("fn f() {}\n#[cfg_attr(test, allow(dead_code))]\nfn g() {}\n").unwrap(), plain);
    }

    /// Every file the key is made of parses (one that did not would go in
    /// as its text, `digest`, and a comment in it would count). The rules'
    /// data files are expressions `include!`d where they are read, not files.
    #[test]
    fn every_keyed_file_parses() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files = Vec::new();
        keyed(root, std::path::Path::new("src"), &mut files);
        for file in &files {
            let text = std::fs::read_to_string(root.join(file)).unwrap();
            assert!(canonical(&text).is_ok(), "{} does not parse", file.display());
        }
        // (28 since the scoped parts and the aux files left the sources)
        assert!(files.len() > 20, "{} files", files.len());
        assert_eq!(super::SOURCES.len(), 64);
        assert_eq!(super::SOURCE_FILES.parse::<usize>().unwrap(), files.len());
    }
}

