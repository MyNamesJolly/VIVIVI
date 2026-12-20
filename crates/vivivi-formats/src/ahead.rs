//! The unpack-ahead store (native/unpack-ahead.md): every compressed chunk of an archive, decoded
//! offline by play's own decode and stored again in a codec that is quicker to decode (LZ4 for
//! zlib chunks, zstd for BCPack chunks, raw where neither is smaller), so that play serves a
//! storage request with a lookup, one read and that quick decode, and writes nothing.
//!
//! Two files per archive, at the archive's path under the game folder (lower case) plus a suffix:
//! - `.dat`: the stored chunks back to back;
//! - `.idx`: a [`HEADER`]-byte header (magic, format, the archive's size and modification time,
//!   the [`identity`] of the decoders that made the bytes), then one [`RECORD`]-byte record per
//!   chunk, sorted by the chunk's offset in the archive. A store being built is `.idx.part`; it is
//!   renamed `.idx` when every chunk is in, so an `.idx` is always whole.
//!
//! A record says what request it serves (source offset and size, decoded size, the request's codec
//! bits: zlib 1, BCPack format << 1) and where its bytes are (offset and size in `.dat`, store
//! codec, CRC-32 of the decoded bytes). Pure: bytes in, bytes out; the callers do the I/O.

/// `.idx` magic.
pub const MAGIC: [u8; 8] = *b"VVAHEAD\x01";
/// The layout of the two files and of a record.
pub const FORMAT: u32 = 1;
pub const HEADER: usize = 64;
pub const RECORD: usize = 40;

/// Store codecs.
pub const RAW: u8 = 0;
pub const LZ4: u8 = 1;
pub const ZSTD: u8 = 2;

/// What makes the stored bytes: the store's format and the BCPack decoder (its source and tables,
/// and its A/B switch). zlib output does not depend on a decoder version. A store made by another
/// identity serves no BCPack chunk.
pub fn identity() -> [u8; 32] {
    let mut hash = blake3::Hasher::new();
    hash.update(b"vivivi unpack-ahead");
    hash.update(&FORMAT.to_le_bytes());
    for part in crate::bcpack::IDENTITY {
        hash.update(&(part.len() as u64).to_le_bytes());
        hash.update(part);
    }
    hash.update(&[u8::from(crate::bcpack::old_bc7_reading())]);
    *hash.finalize().as_bytes()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub archive_size: u64,
    /// The archive's last-write time (Windows FILETIME).
    pub archive_time: u64,
    pub identity: [u8; 32],
}

impl Header {
    pub fn to_bytes(&self) -> [u8; HEADER] {
        let mut b = [0u8; HEADER];
        b[..8].copy_from_slice(&MAGIC);
        b[8..12].copy_from_slice(&FORMAT.to_le_bytes());
        b[16..24].copy_from_slice(&self.archive_size.to_le_bytes());
        b[24..32].copy_from_slice(&self.archive_time.to_le_bytes());
        b[32..64].copy_from_slice(&self.identity);
        b
    }

    pub fn parse(b: &[u8]) -> Option<Header> {
        if b.len() < HEADER || b[..8] != MAGIC || b[8..12] != FORMAT.to_le_bytes() {
            return None;
        }
        Some(Header {
            archive_size: u64::from_le_bytes(b[16..24].try_into().ok()?),
            archive_time: u64::from_le_bytes(b[24..32].try_into().ok()?),
            identity: b[32..64].try_into().ok()?,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record {
    /// The chunk's offset in the archive (the request's source offset).
    pub offset: u64,
    /// Where its stored bytes start in `.dat`.
    pub at: u64,
    pub source_size: u32,
    pub decoded_size: u32,
    pub stored_size: u32,
    /// The request's codec bits (zlib 1, BCPack format << 1).
    pub codec: u8,
    /// [`RAW`], [`LZ4`] or [`ZSTD`].
    pub store: u8,
    /// CRC-32 of the decoded bytes.
    pub crc: u32,
}

impl Record {
    pub fn to_bytes(&self) -> [u8; RECORD] {
        let mut b = [0u8; RECORD];
        b[..8].copy_from_slice(&self.offset.to_le_bytes());
        b[8..16].copy_from_slice(&self.at.to_le_bytes());
        b[16..20].copy_from_slice(&self.source_size.to_le_bytes());
        b[20..24].copy_from_slice(&self.decoded_size.to_le_bytes());
        b[24..28].copy_from_slice(&self.stored_size.to_le_bytes());
        b[28] = self.codec;
        b[29] = self.store;
        b[32..36].copy_from_slice(&self.crc.to_le_bytes());
        // 36..40: CRC-32 of the record's first 36 bytes.
        let own = zlib_rs::crc32::crc32(0, &b[..36]);
        b[36..40].copy_from_slice(&own.to_le_bytes());
        b
    }

    /// Parses a record without recomputing its CRC-32 (hot path; caller falls back to
    /// [`Self::parse`] if downstream decode fails or verification is requested).
    #[inline]
    pub fn parse_unchecked(b: &[u8]) -> Option<Record> {
        let b = b.get(..RECORD)?;
        let word = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap_or_default());
        Some(Record {
            offset: u64::from_le_bytes(b[..8].try_into().ok()?),
            at: u64::from_le_bytes(b[8..16].try_into().ok()?),
            source_size: word(16),
            decoded_size: word(20),
            stored_size: word(24),
            codec: b[28],
            store: b[29],
            crc: word(32),
        })
    }

    /// `None` if the record's own CRC fails.
    pub fn parse(b: &[u8]) -> Option<Record> {
        let b = b.get(..RECORD)?;
        let word = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap_or_default());
        if zlib_rs::crc32::crc32(0, &b[..36]) != word(36) {
            return None;
        }
        Self::parse_unchecked(b)
    }
}

/// Stride of the compact in-memory offset directory built by [`build_dir`].
/// 256 records × 40 bytes = 10,240 bytes (~2.5 pages), narrowing every lookup
/// to a single L1/L2 search plus <= 8 probes inside one tight page span.
pub const DIR_STRIDE: usize = 256;

/// Builds a compact stride-[`DIR_STRIDE`] offset directory from an `.idx` slice.
pub fn build_dir(idx: &[u8]) -> Vec<u64> {
    let Some(records) = idx.get(HEADER..) else {
        return Vec::new();
    };
    let n = records.len() / RECORD;
    let count = n.div_ceil(DIR_STRIDE);
    let mut dir = Vec::with_capacity(count);
    let mut i = 0usize;
    while i < n {
        let off = u64::from_le_bytes(records[i * RECORD..i * RECORD + 8].try_into().unwrap_or_default());
        dir.push(off);
        i += DIR_STRIDE;
    }
    dir
}

/// Like [`find`], accelerated by a [`build_dir`] coarse directory and optional
/// per-hit CRC-32 check (`verify_crc = false` skips per-hit CRC on the hot path).
pub fn find_with_dir(idx: &[u8], dir: &[u64], offset: u64, verify_crc: bool) -> Option<Record> {
    let records = idx.get(HEADER..)?;
    let n = records.len() / RECORD;
    if n == 0 {
        return None;
    }
    let (mut lo, mut hi) = if !dir.is_empty() {
        let bucket = dir.partition_point(|&first| first <= offset);
        if bucket == 0 {
            return None;
        }
        let start = (bucket - 1) * DIR_STRIDE;
        (start, (start + DIR_STRIDE).min(n))
    } else {
        (0usize, n)
    };
    let at = |i: usize| u64::from_le_bytes(records[i * RECORD..i * RECORD + 8].try_into().unwrap_or_default());
    while lo < hi {
        let mid = (lo + hi) / 2;
        match at(mid).cmp(&offset) {
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
            std::cmp::Ordering::Equal => {
                let slice = &records[mid * RECORD..];
                return if verify_crc { Record::parse(slice) } else { Record::parse_unchecked(slice) };
            }
        }
    }
    None
}

/// The record of the chunk at `offset` in an `.idx` file's bytes (header included), by binary
/// search on the sorted records.
pub fn find(idx: &[u8], offset: u64) -> Option<Record> {
    let records = idx.get(HEADER..)?;
    let n = records.len() / RECORD;
    let at = |i: usize| u64::from_le_bytes(records[i * RECORD..i * RECORD + 8].try_into().unwrap_or_default());
    let (mut lo, mut hi) = (0usize, n);
    while lo < hi {
        let mid = (lo + hi) / 2;
        match at(mid).cmp(&offset) {
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
            std::cmp::Ordering::Equal => return Record::parse(&records[mid * RECORD..]),
        }
    }
    None
}

/// Decodes stored bytes into `out` (the decoded size); the bytes written.
pub fn decode(store: u8, stored: &[u8], out: &mut [u8]) -> Result<usize, ()> {
    match store {
        RAW => {
            if stored.len() != out.len() {
                return Err(());
            }
            out.copy_from_slice(stored);
            Ok(out.len())
        }
        LZ4 => {
            let Ok(max_out) = i32::try_from(out.len()) else {
                return Err(());
            };
            lz4::block::decompress_to_buffer(stored, Some(max_out), out)
                .map_err(drop)
                .and_then(|n| if n == out.len() { Ok(n) } else { Err(()) })
        }
        ZSTD => {
            thread_local! {
                static ZD: std::cell::RefCell<zstd::bulk::Decompressor<'static>> =
                    std::cell::RefCell::new(zstd::bulk::Decompressor::new().expect("zstd DCtx"));
            }
            ZD.with_borrow_mut(|zd| zd.decompress_to_buffer(stored, out).map_err(drop))
        }
        _ => Err(()),
    }
}

/// Encodes with a quick encoder (LZ4's fast one; zstd at `level`): for tests and small tools.
/// The offline builder uses LZ4-HC, whose output the same decoder reads.
pub fn encode_simple(store: u8, decoded: &[u8], level: i32) -> Vec<u8> {
    match store {
        LZ4 => lz4_flex::block::compress(decoded),
        ZSTD => zstd::bulk::compress(decoded, level).unwrap_or_default(),
        _ => decoded.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_round_trip_and_are_found_by_offset() {
        let h = Header { archive_size: 123, archive_time: 456, identity: identity() };
        let mut idx = h.to_bytes().to_vec();
        let recs: Vec<Record> = (0..100u64)
            .map(|i| Record { offset: i * 4096 + 16, at: i * 10, source_size: 7, decoded_size: 9, stored_size: 3, codec: 1, store: LZ4, crc: i as u32 })
            .collect();
        for r in &recs {
            idx.extend_from_slice(&r.to_bytes());
        }
        assert_eq!(Header::parse(&idx), Some(h));
        let dir = build_dir(&idx);
        for r in &recs {
            assert_eq!(find(&idx, r.offset), Some(*r));
            assert_eq!(find_with_dir(&idx, &dir, r.offset, false), Some(*r));
            assert_eq!(find_with_dir(&idx, &dir, r.offset, true), Some(*r));
        }
        assert_eq!(find(&idx, 17), None);
        assert_eq!(find_with_dir(&idx, &dir, 17, false), None);
        let mut bad = idx.clone();
        bad[HEADER + 3] ^= 1;
        assert_eq!(find(&bad, recs[0].offset), None, "a damaged record is not served");
    }

    #[test]
    fn every_store_codec_decodes_to_the_bytes() {
        let data: Vec<u8> = (0..200_000u32).map(|i| ((i / 7) % 251) as u8).collect();
        for store in [RAW, LZ4, ZSTD] {
            let enc = encode_simple(store, &data, 3);
            let mut out = vec![0u8; data.len()];
            assert_eq!(decode(store, &enc, &mut out), Ok(data.len()));
            assert_eq!(out, data);
        }
    }
}
