//! Compiles D3D12 Memory Allocator and the layer's two C functions over it (`d3d12ma/`), for
//! `src/texheap.rs`. Only a Windows target has D3D12.
//!
//! And `VIVIVI_SHADER_CACHE_SOURCE`: the digest of `src/shader_cache.rs`'s code without
//! comments, doc comments and tests (`../vivivi-shader/src_hash.rs`), part of the shader cache's
//! key (the entries' encoding).

#[path = "../vivivi-shader/src_hash.rs"]
mod src_hash;

fn main() {
    println!("cargo:rerun-if-changed=d3d12ma");
    // (and the files compiled below and their header: an edit of one reruns the build even where
    // a directory timestamp would not; larpcity #3755, in v1.3.0)
    println!("cargo:rerun-if-changed=d3d12ma/D3D12MemAlloc.cpp");
    println!("cargo:rerun-if-changed=d3d12ma/D3D12MemAlloc.h");
    println!("cargo:rerun-if-changed=d3d12ma/shim.cpp");
    println!("cargo:rerun-if-changed=d3d12ma/seh_guard.c");
    println!("cargo:rerun-if-changed=src/shader_cache.rs");
    println!("cargo:rerun-if-changed=../vivivi-shader/src_hash.rs");
    let root = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let digest = src_hash::digest(&root, &[std::path::PathBuf::from("src/shader_cache.rs")])
        .expect("src/shader_cache.rs read");
    println!("cargo:rustc-env=VIVIVI_SHADER_CACHE_SOURCE={digest}");
    // The translation manifest verifies another shader_cache.rs: the shader
    // cache keys on the sources then (`shader_cache::keyed_by`).
    println!("cargo:rerun-if-changed=../vivivi-shader/translation-manifest.txt");
    let manifest = std::fs::read_to_string(root.join("../vivivi-shader/translation-manifest.txt")).unwrap_or_default();
    if manifest.lines().find_map(|l| l.strip_prefix("cache_source ")).map(str::trim) != Some(digest.as_str()) {
        println!(
            "cargo:warning=vivivi-gpu: the translation manifest is not for this shader_cache.rs; the shader cache keys on \
             the sources (run the check tool, shader_manifest, before a release)"
        );
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    cc::Build::new()
        .cpp(true)
        .std("c++17")
        .include("d3d12ma")
        .file("d3d12ma/D3D12MemAlloc.cpp")
        .file("d3d12ma/shim.cpp")
        .warnings(false)
        .compile("vivivi_d3d12ma");
    // The SEH guard around host Create*PipelineState (`src/pipeline/blobs.rs`),
    // plain C for MSVC `__try`/`__except` (larp-amd fdfe2bd).
    cc::Build::new().file("d3d12ma/seh_guard.c").warnings(false).compile("vivivi_seh_guard");
}
