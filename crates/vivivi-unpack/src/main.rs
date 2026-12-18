//! `vivivi-unpack`: offline tools for unpacking the title's archives ahead of play
//! (native/unpack-ahead.md).
//!
//!     vivivi-unpack enumerate <game dir> <chunks.csv>
//!     vivivi-unpack bench <game dir> <chunks.csv> <out.csv> [--scale F] [--threads N] [--seed S]
//!
//! `enumerate` lists every chunk a DirectStorage request can name: every chunk of every entry
//! of every `.rpf` archive (nested archives walked, offsets absolute in the top-level file) and
//! every chunk of every `.ttpf` texture database (RDS5 chunk table). A request names exactly one
//! chunk (docs/rpf.md, docs/ttpf.md cross-checks), so this is the whole set of request keys.
//!
//! `bench` is the storage-format study: a stratified sample of real chunks, decoded with play's
//! own path (zlib-rs inflate as `dstorage::inflate_into`, `vivivi_formats::bcpack::decode`), then
//! stored as each candidate (raw, zstd, zstd with a dictionary, LZ4, LZ4-HC) and decoded again on
//! one thread, every candidate checked byte for byte against play's decode.

mod bench;
mod build;
mod enumerate;
mod levels;
mod rpf;
mod today;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("enumerate") if args.len() == 3 => enumerate::run(&args[1], &args[2]),
        Some("bench") if args.len() >= 4 => bench::run(&args[1], &args[2], &args[3], &args[4..]),
        Some("build") if args.len() >= 3 => build::run(&args[1], &args[2], &args[3..]),
        Some("levels") if args.len() == 4 => levels::run(&args[1], &args[2], &args[3]),
        Some("check") if args.len() >= 3 => build::check(&args[1], &args[2], &args[3..]),
        _ => Err("usage: vivivi-unpack enumerate <game dir> <chunks.csv> | build|check <game dir> <store dir> [options] | bench <game dir> <chunks.csv> <out.csv> \
                  [--scale F] [--threads N] [--seed S]"
            .into()),
    };
    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

/// Reads `out.len()` bytes at `at`.
pub(crate) fn read_at(file: &std::fs::File, out: &mut [u8], mut at: u64) -> std::io::Result<()> {
    use std::os::windows::fs::FileExt;
    let mut done = 0;
    while done < out.len() {
        match file.seek_read(&mut out[done..], at)? {
            0 => return Err(std::io::ErrorKind::UnexpectedEof.into()),
            n => {
                done += n;
                at += n as u64;
            }
        }
    }
    Ok(())
}

/// Holds heavy work while `C:\Users\User\victory-fork\.batch-owner` names a timed batch.
pub(crate) fn wait_for_quiet() {
    let path = std::path::Path::new(r"C:\Users\User\victory-fork\.batch-owner");
    let mut said = false;
    loop {
        let owner = std::fs::read_to_string(path).unwrap_or_default().to_ascii_lowercase();
        if !(owner.contains("timing") || owner.contains("timed")) {
            if said {
                eprintln!("batch owner quiet again; going on");
            }
            return;
        }
        if !said {
            eprintln!("a timed batch owns the machine ({}); holding", owner.trim());
            said = true;
        }
        std::thread::sleep(std::time::Duration::from_secs(20));
    }
}
