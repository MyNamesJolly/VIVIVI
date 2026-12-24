//! Persistent + in-memory cache of console shader native metadata (`NativeMeta`),
//! keyed strictly by the BLAKE3 hash of the raw Xbox console shader container bytes.
//!
//! Why: `pipeline::translate` needs `(used, stores, stores_by_address, stores_images, threads)`
//! from the console shader container alongside `shader_cache::host_shader`. Without this cache,
//! every cold process startup (and every `quad_translated` variant) runs `Container::parse`,
//! `vivivi_shader::native_programs` (`zlib_rs::inflate`), and `program_stores` (`gfx10::decode`)
//! for thousands of already-cached shaders. Because `NativeMeta` is a pure function of the
//! console container bytes (independent of `vivivi-shader`, `shader_cache.rs`, host GPU, or env
//! flags), caching it here never affects shader cache keys or invalidates cached translations.
//!
//! Toggle: `VIVIVI_OPT_SHADER_META_CACHE` (default ON; `0`/`off`/`false`/`no` disables).

use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{OnceLock, RwLock};

use vivivi_shader::{ResourceType, RootType, UsedResource};

const MAGIC: &[u8; 4] = b"VNM1";
const VERSION: u32 = 1;
const FILE_NAME: &str = "native-meta-v1.bin";
const MAX_ENTRIES: usize = 250_000;
const MAX_USED_PER_SHADER: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct NativeMeta {
    pub(super) used: Vec<UsedResource>,
    pub(super) stores: bool,
    pub(super) stores_by_address: bool,
    pub(super) stores_images: bool,
    pub(super) threads: Option<[u32; 3]>,
    pub(super) is_builder: bool,
}

static STORE: OnceLock<RwLock<HashMap<[u8; 32], NativeMeta>>> = OnceLock::new();
static DIRTY: AtomicBool = AtomicBool::new(false);
static FLUSHING: AtomicBool = AtomicBool::new(false);
static HITS: AtomicU64 = AtomicU64::new(0);
static MISSES: AtomicU64 = AtomicU64::new(0);

pub(super) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = !std::env::var("VIVIVI_OPT_SHADER_META_CACHE").is_ok_and(|v| {
            matches!(
                v.trim().to_ascii_lowercase().as_str(),
                "0" | "off" | "false" | "no"
            )
        });
        tracing::info!(
            on,
            "pipeline: console shader native metadata cache (VIVIVI_OPT_SHADER_META_CACHE)"
        );
        on
    })
}

fn store() -> &'static RwLock<HashMap<[u8; 32], NativeMeta>> {
    STORE.get_or_init(|| RwLock::new(HashMap::new()))
}

fn cache_path() -> Option<PathBuf> {
    Some(super::blobs::dir()?.join(FILE_NAME))
}

/// Loads `native-meta-v1.bin` from the pipeline cache folder once at startup.
pub(super) fn load() {
    if !enabled() {
        return;
    }
    let Some(path) = cache_path() else {
        return;
    };
    let Ok(bytes) = std::fs::read(&path) else {
        return;
    };
    match decode_table(&bytes) {
        Some(entries) => {
            let count = entries.len();
            let mut map = store().write().unwrap_or_else(|e| e.into_inner());
            for (k, v) in entries {
                map.entry(k).or_insert(v);
            }
            tracing::info!(
                entries = count,
                path = %path.display(),
                "pipeline: loaded console shader native metadata cache"
            );
        }
        None => {
            tracing::debug!(
                path = %path.display(),
                "pipeline: native metadata cache unreadable or corrupt, rebuilding"
            );
        }
    }
}

pub(super) fn get(hash: &[u8; 32]) -> Option<NativeMeta> {
    if !enabled() {
        return None;
    }
    let map = store().read().unwrap_or_else(|e| e.into_inner());
    match map.get(hash) {
        Some(meta) => {
            HITS.fetch_add(1, Relaxed);
            Some(meta.clone())
        }
        None => {
            MISSES.fetch_add(1, Relaxed);
            None
        }
    }
}

pub(super) fn is_builder(hash: &[u8; 32]) -> Option<bool> {
    if !enabled() {
        return None;
    }
    let map = store().read().unwrap_or_else(|e| e.into_inner());
    map.get(hash).map(|m| m.is_builder)
}

pub(super) fn insert(hash: [u8; 32], meta: NativeMeta) {
    if !enabled() {
        return;
    }
    let mut map = store().write().unwrap_or_else(|e| e.into_inner());
    if map.insert(hash, meta).is_none() {
        DIRTY.store(true, Relaxed);
    }
}

/// Persists the metadata table synchronously if any new entries were added.
pub(super) fn flush() {
    if !enabled() || !DIRTY.swap(false, Relaxed) {
        return;
    }
    let Some(path) = cache_path() else {
        return;
    };
    let snapshot: Vec<([u8; 32], NativeMeta)> = {
        let map = store().read().unwrap_or_else(|e| e.into_inner());
        map.iter().map(|(k, v)| (*k, v.clone())).collect()
    };
    if snapshot.is_empty() {
        return;
    }
    let encoded = encode_table(&snapshot);
    let Some(parent) = path.parent() else {
        return;
    };
    let tmp = parent.join(format!(".tmp-{FILE_NAME}-{}", std::process::id()));
    let res = std::fs::File::create(&tmp)
        .and_then(|mut f| f.write_all(&encoded))
        .and_then(|()| std::fs::rename(&tmp, &path));
    match res {
        Ok(()) => {
            tracing::debug!(
                entries = snapshot.len(),
                bytes = encoded.len(),
                hits = HITS.load(Relaxed),
                misses = MISSES.load(Relaxed),
                "pipeline: saved console shader native metadata cache"
            );
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            DIRTY.store(true, Relaxed);
            tracing::debug!(error = %e, "pipeline: failed to save native metadata cache");
        }
    }
}

/// Spawns a non-blocking flush when the periodic pipeline list save runs and
/// new shader metadata entries have accumulated.
pub(super) fn flush_soon() {
    if !enabled() || !DIRTY.load(Relaxed) {
        return;
    }
    if FLUSHING.swap(true, Relaxed) {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("vivivi-meta-flush".into())
        .spawn(|| {
            flush();
            FLUSHING.store(false, Relaxed);
        });
}

fn encode_resource_type(out: &mut Vec<u8>, kind: ResourceType) {
    match kind {
        ResourceType::Srv => out.push(0),
        ResourceType::Sampler => out.push(1),
        ResourceType::Cbv => out.push(2),
        ResourceType::Uav => out.push(3),
        ResourceType::Other(x) => {
            out.push(4);
            out.push(x);
        }
    }
}

fn decode_resource_type(cur: &mut &[u8]) -> Option<ResourceType> {
    let tag = read_u8(cur)?;
    Some(match tag {
        0 => ResourceType::Srv,
        1 => ResourceType::Sampler,
        2 => ResourceType::Cbv,
        3 => ResourceType::Uav,
        4 => ResourceType::Other(read_u8(cur)?),
        _ => return None,
    })
}

fn encode_root_type(out: &mut Vec<u8>, root: RootType) {
    match root {
        RootType::Constants => out.push(0),
        RootType::Descriptor => out.push(1),
        RootType::Table => out.push(2),
        RootType::ImmediateSampler => out.push(3),
        RootType::ResourceHeap => out.push(4),
        RootType::SamplerHeap => out.push(5),
        RootType::Other(x) => {
            out.push(6);
            out.extend_from_slice(&x.to_le_bytes());
        }
    }
}

fn decode_root_type(cur: &mut &[u8]) -> Option<RootType> {
    let tag = read_u8(cur)?;
    Some(match tag {
        0 => RootType::Constants,
        1 => RootType::Descriptor,
        2 => RootType::Table,
        3 => RootType::ImmediateSampler,
        4 => RootType::ResourceHeap,
        5 => RootType::SamplerHeap,
        6 => RootType::Other(read_u32(cur)?),
        _ => return None,
    })
}

fn read_u8(cur: &mut &[u8]) -> Option<u8> {
    let (&b, rest) = cur.split_first()?;
    *cur = rest;
    Some(b)
}

fn read_u16(cur: &mut &[u8]) -> Option<u16> {
    if cur.len() < 2 {
        return None;
    }
    let (head, rest) = cur.split_at(2);
    *cur = rest;
    Some(u16::from_le_bytes([head[0], head[1]]))
}

fn read_u32(cur: &mut &[u8]) -> Option<u32> {
    if cur.len() < 4 {
        return None;
    }
    let (head, rest) = cur.split_at(4);
    *cur = rest;
    Some(u32::from_le_bytes([head[0], head[1], head[2], head[3]]))
}

fn encode_table(entries: &[([u8; 32], NativeMeta)]) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + entries.len() * 64 + 32);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    let valid_count = entries
        .iter()
        .filter(|(_, m)| m.used.len() <= MAX_USED_PER_SHADER)
        .count()
        .min(MAX_ENTRIES) as u32;
    out.extend_from_slice(&valid_count.to_le_bytes());
    let mut written = 0u32;
    for (hash, meta) in entries {
        if meta.used.len() > MAX_USED_PER_SHADER || written >= valid_count {
            continue;
        }
        written += 1;
        out.extend_from_slice(hash);
        let flags = (u8::from(meta.stores))
            | (u8::from(meta.stores_by_address) << 1)
            | (u8::from(meta.stores_images) << 2)
            | (u8::from(meta.threads.is_some()) << 3)
            | (u8::from(meta.is_builder) << 4);
        out.push(flags);
        if let Some([x, y, z]) = meta.threads {
            out.extend_from_slice(&x.to_le_bytes());
            out.extend_from_slice(&y.to_le_bytes());
            out.extend_from_slice(&z.to_le_bytes());
        }
        out.extend_from_slice(&(meta.used.len() as u16).to_le_bytes());
        for u in &meta.used {
            encode_resource_type(&mut out, u.kind);
            encode_root_type(&mut out, u.root);
            out.extend_from_slice(&u.table_offset_dwords.to_le_bytes());
            out.extend_from_slice(&u.lower_bound.to_le_bytes());
            out.extend_from_slice(&u.stride.to_le_bytes());
            out.push(u.dwords);
            out.push(u.user_data);
            out.push(u.slot);
        }
    }
    let checksum = blake3::hash(&out);
    out.extend_from_slice(checksum.as_bytes());
    out
}

fn decode_table(bytes: &[u8]) -> Option<Vec<([u8; 32], NativeMeta)>> {
    if bytes.len() < 12 + 32 {
        return None;
    }
    let (body, tail) = bytes.split_at(bytes.len() - 32);
    if blake3::hash(body).as_bytes() != tail {
        return None;
    }
    let mut cur = body;
    if cur.len() < 12 || &cur[..4] != MAGIC {
        return None;
    }
    cur = &cur[4..];
    if read_u32(&mut cur)? != VERSION {
        return None;
    }
    let count = read_u32(&mut cur)? as usize;
    if count > MAX_ENTRIES {
        return None;
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        if cur.len() < 32 {
            return None;
        }
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&cur[..32]);
        cur = &cur[32..];
        let flags = read_u8(&mut cur)?;
        let stores = flags & 1 != 0;
        let stores_by_address = flags & 2 != 0;
        let stores_images = flags & 4 != 0;
        let has_threads = flags & 8 != 0;
        let is_builder = flags & 16 != 0;
        let threads = if has_threads {
            Some([read_u32(&mut cur)?, read_u32(&mut cur)?, read_u32(&mut cur)?])
        } else {
            None
        };
        let used_len = read_u16(&mut cur)? as usize;
        if used_len > MAX_USED_PER_SHADER {
            return None;
        }
        let mut used = Vec::with_capacity(used_len);
        for _ in 0..used_len {
            let kind = decode_resource_type(&mut cur)?;
            let root = decode_root_type(&mut cur)?;
            let table_offset_dwords = read_u32(&mut cur)?;
            let lower_bound = read_u32(&mut cur)?;
            let stride = read_u32(&mut cur)?;
            let dwords = read_u8(&mut cur)?;
            let user_data = read_u8(&mut cur)?;
            let slot = read_u8(&mut cur)?;
            used.push(UsedResource {
                kind,
                root,
                table_offset_dwords,
                lower_bound,
                stride,
                dwords,
                user_data,
                slot,
            });
        }
        out.push((
            hash,
            NativeMeta {
                used,
                stores,
                stores_by_address,
                stores_images,
                threads,
                is_builder,
            },
        ));
    }
    if !cur.is_empty() {
        return None;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_all_variants_and_reject_corrupt() {
        let entries = vec![
            (
                [0x11u8; 32],
                NativeMeta {
                    used: vec![
                        UsedResource {
                            kind: ResourceType::Srv,
                            root: RootType::Constants,
                            table_offset_dwords: 0,
                            lower_bound: 1,
                            stride: 4,
                            dwords: 8,
                            user_data: 2,
                            slot: 3,
                        },
                        UsedResource {
                            kind: ResourceType::Sampler,
                            root: RootType::Descriptor,
                            table_offset_dwords: 8,
                            lower_bound: 0,
                            stride: 4,
                            dwords: 4,
                            user_data: 1,
                            slot: 0,
                        },
                        UsedResource {
                            kind: ResourceType::Cbv,
                            root: RootType::Table,
                            table_offset_dwords: 16,
                            lower_bound: 2,
                            stride: 4,
                            dwords: 4,
                            user_data: 5,
                            slot: 6,
                        },
                        UsedResource {
                            kind: ResourceType::Uav,
                            root: RootType::ImmediateSampler,
                            table_offset_dwords: 24,
                            lower_bound: 7,
                            stride: 8,
                            dwords: 8,
                            user_data: 9,
                            slot: 10,
                        },
                        UsedResource {
                            kind: ResourceType::Other(0x5a),
                            root: RootType::ResourceHeap,
                            table_offset_dwords: 32,
                            lower_bound: 11,
                            stride: 12,
                            dwords: 4,
                            user_data: 13,
                            slot: 14,
                        },
                        UsedResource {
                            kind: ResourceType::Srv,
                            root: RootType::SamplerHeap,
                            table_offset_dwords: 40,
                            lower_bound: 15,
                            stride: 16,
                            dwords: 8,
                            user_data: 17,
                            slot: 18,
                        },
                        UsedResource {
                            kind: ResourceType::Uav,
                            root: RootType::Other(0x1234_5678),
                            table_offset_dwords: 48,
                            lower_bound: 19,
                            stride: 20,
                            dwords: 8,
                            user_data: 21,
                            slot: 22,
                        },
                    ],
                    stores: true,
                    stores_by_address: false,
                    stores_images: true,
                    threads: Some([8, 8, 1]),
                    is_builder: true,
                },
            ),
            (
                [0x22u8; 32],
                NativeMeta {
                    used: Vec::new(),
                    stores: false,
                    stores_by_address: true,
                    stores_images: false,
                    threads: None,
                    is_builder: false,
                },
            ),
        ];

        let encoded = encode_table(&entries);
        let decoded = decode_table(&encoded).expect("valid table should decode");
        assert_eq!(decoded, entries);

        // Bit-flip invalidates checksum.
        let mut flipped = encoded.clone();
        flipped[15] ^= 0x01;
        assert!(decode_table(&flipped).is_none());

        // Truncated input rejected.
        assert!(decode_table(&encoded[..encoded.len() - 1]).is_none());
        assert!(decode_table(&encoded[..10]).is_none());
    }
}
