//! The storage-format study (native/unpack-ahead.md): per stratum (archive group x codec), a
//! random sample of real chunks from `enumerate`'s list, decoded with play's own path and timed,
//! then each candidate's stored size and its decode time on one thread. Every candidate's decode
//! is compared with play's decode, byte for byte, before it is timed.
//!
//! Times are the best of [`PASSES`] passes over the whole stratum sample, each chunk decoded into
//! a rolling 64 MiB destination (larger than the L3, as title memory is cold), sources held in
//! memory (the disk read is not in these times).

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use vivivi_formats::bcpack::Tables;

use crate::read_at;
use crate::today::{self, Codec};

const PASSES: usize = 5;
const POOL: usize = 64 << 20;
/// Chunks up to this decoded size are compressed with the stratum's trained dictionary.
const DICT_MAX_CHUNK: u64 = 64 << 10;
const DICT_SIZE: usize = 112_640;
const TRAIN_BYTES: u64 = 16 << 20;

#[derive(Clone)]
struct Chunk {
    archive: u32,
    offset: u64,
    comp: u64,
    dec: u64,
}

#[derive(Default)]
struct Population {
    chunks: u64,
    comp: u64,
    dec: u64,
    enc_chunks: u64,
    enc_dec: u64,
    small_dec: u64,
}

fn group_of(archive: &str) -> String {
    if archive.ends_with(".ttpf") {
        "ttpf".into()
    } else {
        archive.rsplit('\\').next().unwrap_or(archive).to_string()
    }
}

fn target(group: &str, codec: Codec) -> u64 {
    const MB: u64 = 1 << 20;
    match (group, codec) {
        ("ttpf", Codec::Zlib) => 400 * MB,
        ("ttpf", Codec::BcPack(1)) => 200 * MB,
        ("ttpf", Codec::BcPack(7)) => 100 * MB,
        ("ttpf", _) => 25 * MB,
        ("levels.rpf", Codec::Zlib) => 400 * MB,
        (_, Codec::Deflate) => 10 * MB,
        _ => 30 * MB,
    }
}

struct Rng(u64);

impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

pub fn run(game: &str, list: &str, out: &str, rest: &[String]) -> Result<(), String> {
    let mut scale = 1.0f64;
    let mut threads = 4usize;
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut only: Option<String> = None;
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--scale" => scale = val()?.parse().map_err(|_| "--scale")?,
            "--threads" => threads = val()?.parse().map_err(|_| "--threads")?,
            "--seed" => seed = val()?.parse().map_err(|_| "--seed")?,
            "--only" => only = Some(val()?.clone()),
            other => return Err(format!("unknown option {other}")),
        }
    }
    let tables = Tables::builtin().map_err(|e| e.to_string())?;
    // Pass 1: the population per stratum.
    let mut names: Vec<String> = Vec::new();
    let mut name_ix: BTreeMap<String, u32> = BTreeMap::new();
    let mut rows: Vec<(u32, u64, u64, u64, Codec, bool)> = Vec::new();
    let reader = std::io::BufReader::new(File::open(list).map_err(|e| e.to_string())?);
    for line in reader.lines().skip(1) {
        let line = line.map_err(|e| e.to_string())?;
        let f: Vec<&str> = line.split(',').collect();
        if f.len() < 7 {
            continue;
        }
        let ix = *name_ix.entry(f[0].to_string()).or_insert_with(|| {
            names.push(f[0].to_string());
            (names.len() - 1) as u32
        });
        let codec = Codec::parse(f[4]).ok_or("codec")?;
        let p = |s: &str| s.parse::<u64>().map_err(|_| format!("bad number {s}"));
        rows.push((ix, p(f[1])?, p(f[2])?, p(f[3])?, codec, f[5] == "1"));
    }
    let groups: Vec<String> = names.iter().map(|n| group_of(n)).collect();
    let mut pop: BTreeMap<(String, Codec), Population> = BTreeMap::new();
    for &(ix, _, comp, dec, codec, enc) in &rows {
        let p = pop.entry((groups[ix as usize].clone(), codec)).or_default();
        p.chunks += 1;
        p.comp += comp;
        p.dec += dec;
        if enc {
            p.enc_chunks += 1;
            p.enc_dec += dec;
        } else if dec <= DICT_MAX_CHUNK {
            p.small_dec += dec;
        }
    }
    // Pass 2: the sample (encrypted entries left out: their requests have a memory source).
    let mut rng = Rng(seed);
    let mut eval: BTreeMap<(String, Codec), Vec<Chunk>> = BTreeMap::new();
    let mut train: BTreeMap<(String, Codec), Vec<Chunk>> = BTreeMap::new();
    for &(ix, offset, comp, dec, codec, enc) in &rows {
        if enc || codec == Codec::Stored {
            continue;
        }
        let key = (groups[ix as usize].clone(), codec);
        if only.as_ref().is_some_and(|o| *o != key.0) {
            continue;
        }
        let p = &pop[&key];
        let rate = (target(&key.0, codec) as f64 * scale / (p.dec - p.enc_dec).max(1) as f64).min(1.0);
        let c = Chunk { archive: ix, offset, comp, dec };
        if rng.unit() < rate {
            eval.entry(key).or_default().push(c);
        } else if dec <= DICT_MAX_CHUNK && rng.unit() < (TRAIN_BYTES as f64 / p.small_dec.max(1) as f64).min(1.0) {
            train.entry(key).or_default().push(c);
        }
    }
    drop(rows);
    let mut w = std::io::BufWriter::new(File::create(out).map_err(|e| e.to_string())?);
    writeln!(
        w,
        "group,codec,pop_chunks,pop_comp,pop_dec,pop_enc_chunks,pop_enc_dec,sample_chunks,sample_comp,sample_dec,median_dec,\
         today_ns,raw_ns,zstd19_size,zstd19_ns,zstd22_size,zstd22_ns,zstd19d_size,zstd19d_ns,lz4_size,lz4_ns,lz4hc_size,lz4hc_ns,\
         dict_chunks,dict_dec,mismatches,compress_s"
    )
    .map_err(|e| e.to_string())?;
    let mut files: BTreeMap<u32, File> = BTreeMap::new();
    let game = Path::new(game);
    for ((group, codec), chunks) in &eval {
        crate::wait_for_quiet();
        let p = &pop[&(group.clone(), *codec)];
        let started = Instant::now();
        let mut read = |chunks: &[Chunk]| -> Result<Vec<Vec<u8>>, String> {
            let mut order: Vec<usize> = (0..chunks.len()).collect();
            order.sort_by_key(|&i| (chunks[i].archive, chunks[i].offset));
            let mut out = vec![Vec::new(); chunks.len()];
            for i in order {
                let c = &chunks[i];
                if !files.contains_key(&c.archive) {
                    let f = File::open(game.join(&names[c.archive as usize])).map_err(|e| e.to_string())?;
                    files.insert(c.archive, f);
                }
                let mut b = vec![0u8; c.comp as usize];
                read_at(&files[&c.archive], &mut b, c.offset).map_err(|e| format!("{}: {e}", names[c.archive as usize]))?;
                out[i] = b;
            }
            Ok(out)
        };
        let sources = read(chunks)?;
        // Play's decode, once, as the reference.
        let mut stage = Vec::new();
        let mut mismatches = 0u64;
        let mut decoded: Vec<Vec<u8>> = Vec::with_capacity(chunks.len());
        for (c, s) in chunks.iter().zip(&sources) {
            let mut d = vec![0u8; c.dec as usize];
            match today::decode(*codec, s, &mut d, &mut stage, &tables) {
                Ok(n) if n == d.len() => {}
                _ => mismatches += 1,
            }
            decoded.push(d);
        }
        // The dictionary, from chunks not in the sample.
        let dict = train.get(&(group.clone(), *codec)).and_then(|t| {
            let src = read(t).ok()?;
            let samples: Vec<Vec<u8>> = t
                .iter()
                .zip(&src)
                .filter_map(|(c, s)| {
                    let mut d = vec![0u8; c.dec as usize];
                    let mut st = Vec::new();
                    today::decode(*codec, s, &mut d, &mut st, &tables).ok().map(|_| d)
                })
                .collect();
            if samples.len() < 64 {
                return None;
            }
            zstd::dict::from_samples(&samples, DICT_SIZE).ok()
        });
        let small = |i: usize| chunks[i].dec <= DICT_MAX_CHUNK;
        let t_comp = Instant::now();
        let z19 = compress_all(&decoded, threads, |_, d| zstd::bulk::compress(d, 19).expect("zstd 19"));
        let z22 = compress_all(&decoded, threads, |_, d| zstd::bulk::compress(d, 22).expect("zstd 22"));
        let z19d: Option<Vec<Vec<u8>>> = dict.as_ref().map(|dict| {
            compress_all(&decoded, threads, |i, d| {
                if small(i) {
                    zstd::bulk::Compressor::with_dictionary(19, dict).and_then(|mut c| c.compress(d)).expect("zstd dict")
                } else {
                    z19[i].clone()
                }
            })
        });
        let l4 = compress_all(&decoded, threads, |_, d| lz4_flex::block::compress(d));
        let l4hc = compress_all(&decoded, threads, |_, d| {
            lz4::block::compress(d, Some(lz4::block::CompressionMode::HIGHCOMPRESSION(12)), false).expect("lz4hc")
        });
        let compress_s = t_comp.elapsed().as_secs_f64();
        // Check each candidate against play's decode, then time it.
        let mut zd = zstd::bulk::Decompressor::new().map_err(|e| e.to_string())?;
        let check = |name: &str, f: &mut dyn FnMut(usize, &mut [u8]) -> usize| {
            let mut bad = 0;
            for (i, d) in decoded.iter().enumerate() {
                let mut out = vec![0u8; d.len()];
                if f(i, &mut out) != d.len() || out != *d {
                    bad += 1;
                }
            }
            if bad > 0 {
                eprintln!("  {name}: {bad} chunks differ");
            }
            bad
        };
        mismatches += check("zstd19", &mut |i, o| zd.decompress_to_buffer(&z19[i], o).unwrap_or(usize::MAX));
        mismatches += check("zstd22", &mut |i, o| zd.decompress_to_buffer(&z22[i], o).unwrap_or(usize::MAX));
        mismatches += check("lz4", &mut |i, o| lz4_flex::block::decompress_into(&l4[i], o).unwrap_or(usize::MAX));
        mismatches += check("lz4hc", &mut |i, o| lz4_flex::block::decompress_into(&l4hc[i], o).unwrap_or(usize::MAX));
        let (mut z19d_size, mut z19d_ns, mut dict_chunks, mut dict_dec) = (0u64, 0u64, 0u64, 0u64);
        if let (Some(dict), Some(z19d)) = (&dict, &z19d) {
            let prepared = zstd::dict::DecoderDictionary::copy(dict);
            let mut zdd = zstd::bulk::Decompressor::with_prepared_dictionary(&prepared).map_err(|e| e.to_string())?;
            mismatches += check("zstd19d", &mut |i, o| {
                if small(i) { zdd.decompress_to_buffer(&z19d[i], o) } else { zd.decompress_to_buffer(&z19d[i], o) }.unwrap_or(usize::MAX)
            });
            z19d_size = z19d.iter().map(|v| v.len() as u64).sum::<u64>() + dict.len() as u64;
            for (i, c) in chunks.iter().enumerate() {
                if small(i) {
                    dict_chunks += 1;
                    dict_dec += c.dec;
                }
            }
        }
        // Timing: rounds, each one pass of every candidate in turn (noise from other work on the
        // machine falls on all of them alike); the best pass of each.
        let prepared = dict.as_ref().map(|d| zstd::dict::DecoderDictionary::copy(d));
        let mut zdd = match &prepared {
            Some(p) => Some(zstd::bulk::Decompressor::with_prepared_dictionary(p).map_err(|e| e.to_string())?),
            None => None,
        };
        let mut pool = vec![0u8; POOL];
        let mut best = [u64::MAX; 7];
        for _ in 0..PASSES {
            for (k, slot) in best.iter_mut().enumerate() {
                if k == 4 && z19d.is_none() {
                    continue;
                }
                let mut at = 0usize;
                let t = Instant::now();
                for (i, c) in chunks.iter().enumerate() {
                    let n = c.dec as usize;
                    if at + n > POOL {
                        at = 0;
                    }
                    let o = &mut pool[at..at + n];
                    match k {
                        0 => drop(today::decode(*codec, &sources[i], o, &mut stage, &tables)),
                        1 => o.copy_from_slice(&decoded[i]),
                        2 => drop(zd.decompress_to_buffer(&z19[i], o)),
                        3 => drop(zd.decompress_to_buffer(&z22[i], o)),
                        4 => {
                            let z = &z19d.as_ref().expect("dict")[i];
                            match (&mut zdd, small(i)) {
                                (Some(zdd), true) => drop(zdd.decompress_to_buffer(z, o)),
                                _ => drop(zd.decompress_to_buffer(z, o)),
                            }
                        }
                        5 => drop(lz4_flex::block::decompress_into(&l4[i], o)),
                        _ => drop(lz4_flex::block::decompress_into(&l4hc[i], o)),
                    }
                    at += n;
                }
                *slot = (*slot).min(t.elapsed().as_nanos() as u64);
            }
        }
        let [today_ns, raw_ns, z19_ns, z22_ns, z19d_best, l4_ns, l4hc_ns] = best;
        if z19d.is_some() {
            z19d_ns = z19d_best;
        }
        drop(sources);
        let size = |v: &[Vec<u8>]| v.iter().map(|x| x.len() as u64).sum::<u64>();
        let sample_comp: u64 = chunks.iter().map(|c| c.comp).sum();
        let sample_dec: u64 = chunks.iter().map(|c| c.dec).sum();
        let mut decs: Vec<u64> = chunks.iter().map(|c| c.dec).collect();
        decs.sort_unstable();
        let median = decs[decs.len() / 2];
        writeln!(
            w,
            "{group},{},{},{},{},{},{},{},{sample_comp},{sample_dec},{median},{today_ns},{raw_ns},{},{z19_ns},{},{z22_ns},{z19d_size},{z19d_ns},{},{l4_ns},{},{l4hc_ns},{dict_chunks},{dict_dec},{mismatches},{compress_s:.1}",
            codec.name(),
            p.chunks,
            p.comp,
            p.dec,
            p.enc_chunks,
            p.enc_dec,
            chunks.len(),
            size(&z19),
            size(&z22),
            size(&l4),
            size(&l4hc),
        )
        .map_err(|e| e.to_string())?;
        w.flush().map_err(|e| e.to_string())?;
        let nsb = |ns: u64| ns as f64 / sample_dec as f64;
        eprintln!(
            "{group} {}: {} chunks, {:.0} MB decoded (comp {:.3}); ns/B today {:.3} raw {:.3} z19 {:.3} ({:.3}) z22 {:.3} ({:.3}) lz4 {:.3} ({:.3}) lz4hc {:.3} ({:.3}); {mismatches} mismatches; {:.0} s",
            codec.name(),
            chunks.len(),
            sample_dec as f64 / 1e6,
            sample_comp as f64 / sample_dec as f64,
            nsb(today_ns),
            nsb(raw_ns),
            nsb(z19_ns),
            size(&z19) as f64 / sample_dec as f64,
            nsb(z22_ns),
            size(&z22) as f64 / sample_dec as f64,
            nsb(l4_ns),
            size(&l4) as f64 / sample_dec as f64,
            nsb(l4hc_ns),
            size(&l4hc) as f64 / sample_dec as f64,
            started.elapsed().as_secs_f64()
        );
    }
    Ok(())
}

/// Compresses every chunk on `threads` threads (offline: the time is not the study's point).
fn compress_all(decoded: &[Vec<u8>], threads: usize, f: impl Fn(usize, &[u8]) -> Vec<u8> + Sync) -> Vec<Vec<u8>> {
    let next = AtomicUsize::new(0);
    let out = Mutex::new(vec![Vec::new(); decoded.len()]);
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= decoded.len() {
                        break;
                    }
                    let v = f(i, &decoded[i]);
                    out.lock().unwrap()[i] = v;
                }
            });
        }
    });
    out.into_inner().unwrap()
}
