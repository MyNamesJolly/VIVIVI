//! `VIVIVI_SHADER_SOURCES`: the digest of the translator's sources as the
//! shader cache keys on them (`src_hash.rs`, `vivivi_shader::SOURCES`):
//! every `.rs` file under `src`, without comments, doc comments and
//! `#[cfg(test)]` items, but the data files of the rules by hash
//! (`emit/by_hash/*.rs` and `emit/sites/table.rs`), which each program's
//! key takes what applies to it of (`emit::rules_for`), the optional parts
//! that run only for some programs (`src_hash::SCOPED`: each one's digest,
//! `VIVIVI_SHADER_SCOPED_<NAME>`, goes into the rules digest of the
//! programs that may run it) and the files no translation runs
//! (`src_hash::AUX`). With no `rerun-if-changed` line this runs again
//! whenever a file of the package changes.

#[path = "src_hash.rs"]
mod src_hash;

use std::path::{Path, PathBuf};

/// The sources under `dir` (relative to `root`), sorted, but the files left
/// out of them (`src_hash::left_out`).
fn sources(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(root.join(dir))
        .expect("vivivi-shader sources")
        .map(|e| e.expect("vivivi-shader source entry").path())
        .collect();
    entries.sort();
    for path in entries {
        let rel = path.strip_prefix(root).expect("under the root").to_path_buf();
        let name = rel.to_string_lossy().replace('\\', "/");
        if path.is_dir() {
            if name != "src/emit/by_hash" {
                sources(root, &rel, out);
            }
        } else if name.ends_with(".rs") && !src_hash::left_out(&name) {
            out.push(rel);
        }
    }
}

fn main() {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    sources(&root, Path::new("src"), &mut files);
    let digest = src_hash::digest(&root, &files).expect("vivivi-shader sources read");
    println!("cargo:rustc-env=VIVIVI_SHADER_SOURCES={digest}");
    println!("cargo:rustc-env=VIVIVI_SHADER_SOURCE_FILES={}", files.len());
    for &(name, file) in src_hash::SCOPED {
        let scoped = src_hash::digest(&root, &[PathBuf::from(file)]).expect("vivivi-shader scoped source read");
        println!("cargo:rustc-env=VIVIVI_SHADER_SCOPED_{name}={scoped}");
    }
    // The manifest verifies other sources (or none): the shader cache keys
    // on the sources then (`emit::key`), and every change to the code
    // translates every shader again until the check tool is run.
    let manifest = std::fs::read_to_string(root.join("translation-manifest.txt")).unwrap_or_default();
    let verified = manifest.lines().find_map(|l| l.strip_prefix("sources ")).map(str::trim);
    if verified != Some(digest.as_str()) {
        println!(
            "cargo:warning=vivivi-shader: translation-manifest.txt is not for these sources; the shader cache keys on the \
             sources (run the check tool, vivivi-gpu shader_manifest, before a release)"
        );
    }
}
