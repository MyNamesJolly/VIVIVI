//! `levels`: compression speed and size of LZ4-HC and zstd levels on a sample of one archive's
//! chunks (one thread), to pick the builder's levels. Decode speed does not depend on the level.
//!
//!     vivivi-unpack levels <game dir> <archive rel path> <MB of decoded sample>

use std::fs::File;
use std::path::Path;
use std::time::Instant;

use vivivi_formats::bcpack::Tables;

use crate::read_at;
use crate::today::{self, Codec};

pub fn run(game: &str, rel: &str, mb: &str) -> Result<(), String> {
    let game = Path::new(game);
    let want: u64 = mb.parse::<u64>().map_err(|_| "MB")? << 20;
    let exe = std::fs::read(game.join("game_scarlett_master.exe")).map_err(|e| e.to_string())?;
    let keys = crate::rpf::Keys::from_exe(&exe, &crate::rpf::LAYOUT_1_0_2_1).map_err(|e| e.to_string())?;
    let path = game.join(rel);
    let file = File::open(&path).map_err(|e| e.to_string())?;
    let size = file.metadata().map_err(|e| e.to_string())?.len();
    let mut rows = Vec::new();
    if rel.ends_with(".ttpf") {
        crate::enumerate::ttpf_chunks(&file, size, &mut rows)?;
    } else {
        let mut n = 0;
        crate::enumerate::rpf_chunks(&file, 0, &keys, &mut rows, &mut n, 0)?;
    }
    rows.retain(|r| !r.encrypted && matches!(r.codec, Codec::Zlib | Codec::BcPack(_)));
    let total: u64 = rows.iter().map(|r| r.decoded).sum();
    let step = (total / want.max(1)).max(1) as usize;
    let tables = Tables::builtin().map_err(|e| e.to_string())?;
    let mut sets: Vec<(bool, Vec<Vec<u8>>)> = vec![(false, Vec::new()), (true, Vec::new())];
    // Every step-th chunk.
    for r in rows.iter().step_by(step.min(rows.len().max(1))) {
        let mut src = vec![0u8; r.compressed as usize];
        read_at(&file, &mut src, r.offset).map_err(|e| e.to_string())?;
        let mut d = vec![0u8; r.decoded as usize];
        let mut st = Vec::new();
        if today::decode(r.codec, &src, &mut d, &mut st, &tables).is_ok() {
            sets[usize::from(matches!(r.codec, Codec::BcPack(_)))].1.push(d);
        }
    }
    for (bc, set) in &sets {
        let bytes: u64 = set.iter().map(|v| v.len() as u64).sum();
        if bytes == 0 {
            continue;
        }
        println!("{rel} {}: {} chunks, {:.0} MB", if *bc { "BCPack" } else { "zlib" }, set.len(), bytes as f64 / 1e6);
        let run = |name: String, f: &dyn Fn(&[u8]) -> usize| {
            let t = Instant::now();
            let out: u64 = set.iter().map(|d| f(d) as u64).sum();
            let s = t.elapsed().as_secs_f64();
            println!("  {name:10} size {:.4}  compress {:.1} MB/s", out as f64 / bytes as f64, bytes as f64 / 1e6 / s);
        };
        for l in [9, 10, 11, 12] {
            run(format!("lz4hc {l}"), &|d| lz4::block::compress(d, Some(lz4::block::CompressionMode::HIGHCOMPRESSION(l)), false).map_or(0, |v| v.len()));
        }
        for l in [12, 15, 17, 19] {
            run(format!("zstd {l}"), &|d| zstd::bulk::compress(d, l).map_or(0, |v| v.len()));
        }
    }
    Ok(())
}
