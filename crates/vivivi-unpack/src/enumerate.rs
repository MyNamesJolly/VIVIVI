//! Every chunk of every archive: `archive,offset,compressed,decoded,codec,encrypted,ext`, with
//! `archive` the path under the game folder (lower case), `offset` absolute in that file, and
//! `codec` as `today::Codec::name` (s stored, z zlib, d one raw deflate stream, bN BCPack,
//! zbN zlib then BCPack). Nested archives are walked; their own header and TOC reads (plain)
//! are not listed. Encrypted entries are listed (the title decrypts them on the processor and
//! inflates from memory: such requests have a memory source).

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::read_at;
use crate::rpf;
use crate::today::Codec;

pub fn run(game: &str, out: &str) -> Result<(), String> {
    let game = Path::new(game);
    let exe = std::fs::read(game.join("game_scarlett_master.exe")).map_err(|e| format!("the title's exe: {e}"))?;
    let keys = rpf::Keys::from_exe(&exe, &rpf::LAYOUT_1_0_2_1).map_err(|e| e.to_string())?;
    drop(exe);
    let mut files = Vec::new();
    walk_dir(game, &mut files).map_err(|e| e.to_string())?;
    files.sort();
    let mut w = std::io::BufWriter::new(File::create(out).map_err(|e| e.to_string())?);
    writeln!(w, "archive,offset,compressed,decoded,codec,encrypted,ext").map_err(|e| e.to_string())?;
    let (mut total_rows, mut nested) = (0u64, 0u64);
    for path in files {
        let rel = path.strip_prefix(game).unwrap_or(&path).to_string_lossy().to_lowercase();
        let file = File::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let size = file.metadata().map_err(|e| e.to_string())?.len();
        let mut rows = Vec::new();
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        let result = if ext == "ttpf" {
            ttpf_chunks(&file, size, &mut rows)
        } else {
            rpf_chunks(&file, 0, &keys, &mut rows, &mut nested, 0)
        };
        if let Err(e) = result {
            eprintln!("{rel}: {e}");
            continue;
        }
        let (mut comp, mut dec) = (0u64, 0u64);
        for r in &rows {
            comp += r.compressed;
            dec += r.decoded;
            writeln!(w, "{rel},{},{},{},{},{},{}", r.offset, r.compressed, r.decoded, r.codec.name(), u8::from(r.encrypted), r.ext)
                .map_err(|e| e.to_string())?;
        }
        total_rows += rows.len() as u64;
        eprintln!("{rel}: {} chunks, {:.2} GB on disk -> {:.2} GB", rows.len(), comp as f64 / 1e9, dec as f64 / 1e9);
    }
    eprintln!("{total_rows} chunks; {nested} nested archives");
    Ok(())
}

pub(crate) fn walk_dir(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            walk_dir(&path, out)?;
        } else if path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("rpf") || e.eq_ignore_ascii_case("ttpf")) {
            out.push(path);
        }
    }
    Ok(())
}

pub struct Row {
    pub offset: u64,
    pub compressed: u64,
    pub decoded: u64,
    pub codec: Codec,
    pub encrypted: bool,
    pub ext: u8,
}

/// The RDS5 chunk table (docs/ttpf.md 2.1).
pub(crate) fn ttpf_chunks(file: &File, size: u64, rows: &mut Vec<Row>) -> Result<(), String> {
    let mut head = [0u8; 16];
    read_at(file, &mut head, 0).map_err(|e| e.to_string())?;
    if &head[..4] != b"RDS5" {
        return Err("not RDS5".into());
    }
    let n = u32::from_le_bytes(head[4..8].try_into().unwrap()) as usize;
    let mut table = vec![0u8; n * 8];
    read_at(file, &mut table, 16).map_err(|e| e.to_string())?;
    let v: Vec<u64> = table.chunks_exact(8).map(|b| u64::from_le_bytes(b.try_into().unwrap())).collect();
    let off = |x: u64| (x & 0xff_ffff) << 8;
    let page = |x: u64| (x >> 30) & ((1 << 22) - 1);
    let last = *v.last().ok_or("empty table")?;
    if off(last) != size {
        return Err(format!("sentinel offset {} != file size {size}", off(last)));
    }
    for w in v.windows(2) {
        let (a, b) = (w[0], w[1]);
        let bc = ((a >> 26) & 7) as u8;
        let zlib = a >> 29 & 1 != 0;
        let pad = a >> 52;
        let codec = match (zlib, bc) {
            (false, 0) => Codec::Stored,
            (true, 0) => Codec::Zlib,
            (false, bc) => Codec::BcPack(bc),
            (true, bc) => Codec::ZlibBcPack(bc),
        };
        rows.push(Row {
            offset: off(a),
            compressed: off(b) - off(a) - pad,
            decoded: (page(b) - page(a)) << 12,
            codec,
            encrypted: false,
            ext: 0xff,
        });
    }
    Ok(())
}

/// One archive at `base` of `file`, nested ones walked.
pub(crate) fn rpf_chunks(file: &File, base: u64, keys: &rpf::Keys, rows: &mut Vec<Row>, nested: &mut u64, depth: u32) -> Result<(), String> {
    if depth > 4 {
        return Err("nested too deep".into());
    }
    let mut head = vec![0u8; rpf::HEADER_LEN];
    read_at(file, &mut head, base).map_err(|e| e.to_string())?;
    let header = rpf::Header::parse(&head).map_err(|e| e.to_string())?;
    let mut raw = vec![0u8; header.toc_len()];
    read_at(file, &mut raw, base).map_err(|e| e.to_string())?;
    let toc = rpf::Toc::open(raw, Some(keys)).map_err(|e| e.to_string())?;
    for entry in toc.entries() {
        let entry = entry.map_err(|e| e.to_string())?;
        let Some(loc) = entry.location else { continue };
        let at = base + loc.offset;
        if entry.is_archive() {
            *nested += 1;
            rpf_chunks(file, at, keys, rows, nested, depth + 1)?;
            continue;
        }
        let encrypted = entry.crypt.is_some();
        let ext = loc.ext;
        match &entry.chunks {
            Some(t) => {
                let prefix = rpf::prefix_len(&entry).map_err(|e| e.to_string())?;
                for c in t.chunks().map_err(|e| e.to_string())? {
                    let codec = match c.method {
                        0 => Codec::Stored,
                        3 => Codec::Zlib,
                        m => return Err(format!("chunk method {m}")),
                    };
                    rows.push(Row { offset: at + prefix + c.offset, compressed: c.compressed as u64, decoded: c.size as u64, codec, encrypted, ext });
                }
            }
            None if loc.extra == 1 => {
                rows.push(Row { offset: at, compressed: loc.disk_size, decoded: loc.size, codec: Codec::Deflate, encrypted, ext })
            }
            None => rows.push(Row { offset: at, compressed: loc.size, decoded: loc.size, codec: Codec::Stored, encrypted, ext }),
        }
    }
    Ok(())
}
