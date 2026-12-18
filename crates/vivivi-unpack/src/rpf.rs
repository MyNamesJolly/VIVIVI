#![allow(dead_code, clippy::all)]
//! (Copied from victory-fork `crates/victory-formats/src/rpf.rs`, 6463f6f3 era, tests left out.)
//!
//! RPF9 archives: the packfiles of GTA VI's Xbox Series build (title
//! 7952987A, 1.0.2.1). `docs/rpf.md` has the format and the evidence.
//!
//! Pure: bytes in, structures out. A caller reads the 64-byte [`Header`],
//! then `Header::toc_len` bytes from the archive start, and hands them to
//! [`Toc::open`]. Entry data is read by the caller at the archive start plus
//! [`Location::offset`] and turned into file bytes with [`decode`]. Nested
//! archives are entries whose extension id is [`EXT_RPF`]; their offsets are
//! relative to their own start.
//!
//! The table of contents, and some files, are encrypted with AES-256 in a
//! table-driven form whose tables and key blobs live in the title's
//! executable. [`Keys::from_exe`] reads them from the user's own executable
//! at run time; no key material is part of this source.

use std::fmt;

/// `9FPR` on disk.
pub const MAGIC: u32 = 0x5250_4639;
/// Fixed header length.
pub const HEADER_LEN: usize = 0x40;
/// Extension id of a nested archive.
pub const EXT_RPF: u8 = 0;
/// Extension id of a plain file (its name keeps its own extension).
pub const EXT_NONE: u8 = 0xff;

/// Column type hashes (the TOC names its columns by these).
pub mod column {
    /// File location: offset, on-disk size, size, extension id (24 bytes).
    pub const FILE: u64 = 0x33f7_0dfa_f2c5_0989;
    /// Resource location: virtual and physical sizes (20 bytes).
    pub const RESOURCE: u64 = 0xba18_0afb_232d_1b4b;
    /// Compact location (16 bytes; not seen in 1.0.2.1).
    pub const COMPACT: u64 = 0x4eaa_16dd_8299_95bc;
    /// joaat of the path (4 bytes).
    pub const HASH32: u64 = 0xb707_6b62_45d3_5fb5;
    /// Murmur3 of the path (8 bytes).
    pub const HASH64: u64 = 0x73bc_b72d_ce74_f11f;
    /// Chunk table reference (8 bytes).
    pub const CHUNKS: u64 = 0xe0c1_2d7a_5d48_84c5;
    /// Per-file encryption (64 bytes).
    pub const CRYPT: u64 = 0x2860_30a3_58a7_89fb;
    /// Lookup-part column, unique per entry (meaning unknown).
    pub const LOOKUP64: u64 = 0xb6f5_bdb2_c66d_a2e9;
}

#[derive(Debug)]
pub enum Error {
    Magic,
    Truncated(&'static str),
    Layout(&'static str),
    /// The archive is encrypted and no keys were given.
    NoKeys,
    /// The executable has no key with this id.
    MissingKey(u32),
    /// A cipher this reader does not implement.
    Cipher(u16),
    Exe(&'static str),
    Chunk(String),
    Inflate(i32),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Magic => write!(f, "not an RPF9 archive"),
            Error::Truncated(what) => write!(f, "truncated: {what}"),
            Error::Layout(what) => write!(f, "bad layout: {what}"),
            Error::NoKeys => write!(f, "archive is encrypted; keys from the title executable are needed"),
            Error::MissingKey(id) => write!(f, "executable has no key {id:#x}"),
            Error::Cipher(t) => write!(f, "cipher type {t:#x} not supported"),
            Error::Exe(what) => write!(f, "executable: {what}"),
            Error::Chunk(what) => write!(f, "chunk: {what}"),
            Error::Inflate(rc) => write!(f, "zlib stream failed ({rc})"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

fn u16_at(b: &[u8], o: usize) -> Result<u16> {
    b.get(o..o + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .ok_or(Error::Truncated("u16"))
}

fn u32_at(b: &[u8], o: usize) -> Result<u32> {
    b.get(o..o + 4)
        .map(|s| u32::from_le_bytes(s.try_into().unwrap()))
        .ok_or(Error::Truncated("u32"))
}

fn u64_at(b: &[u8], o: usize) -> Result<u64> {
    b.get(o..o + 8)
        .map(|s| u64::from_le_bytes(s.try_into().unwrap()))
        .ok_or(Error::Truncated("u64"))
}

const fn align(x: usize, a: usize) -> usize {
    (x + a - 1) & !(a - 1)
}

// --- header ---------------------------------------------------------------

/// The fixed 64-byte header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    /// End of header + TOC + lookup part; file data follows.
    pub toc_end: u32,
    /// End of the main TOC; `[main_end, toc_end)` is the lookup part.
    pub main_end: u32,
    pub unknown_0c: u32,
    pub salt: [u8; 8],
    pub unknown_18: u16,
    /// Records in section 1 (`{u32 id, u32 offset}`).
    pub records: u16,
    /// Size of section 2 (what section 1 points into).
    pub section2_len: u32,
    /// Column descriptors.
    pub columns: u16,
    /// Trailing columns whose index and rows live in the lookup part.
    pub lookup_columns: u16,
    pub entries: u32,
    pub group: u32,
    /// Bytes per row index (1 or 2); all-ones means "no row".
    pub index_width: u8,
    /// Bit 0: 16-byte section alignment.
    pub layout: u8,
    /// Bit 0: TOC encrypted; bits 1.. cipher slot.
    pub crypt: u8,
    /// Bytes at the end of section 2 that start the second cipher layer.
    pub lead_len: u32,
}

impl Header {
    pub fn parse(b: &[u8]) -> Result<Header> {
        if b.len() < HEADER_LEN {
            return Err(Error::Truncated("header"));
        }
        if u32_at(b, 0)? != MAGIC {
            return Err(Error::Magic);
        }
        let h = Header {
            toc_end: u32_at(b, 4)?,
            main_end: u32_at(b, 8)?,
            unknown_0c: u32_at(b, 0xc)?,
            salt: b[0x10..0x18].try_into().unwrap(),
            unknown_18: u16_at(b, 0x18)?,
            records: u16_at(b, 0x1a)?,
            section2_len: u32_at(b, 0x1c)?,
            columns: u16_at(b, 0x20)?,
            lookup_columns: u16_at(b, 0x22)?,
            entries: u32_at(b, 0x24)?,
            group: u32_at(b, 0x28)?,
            index_width: b[0x2c],
            layout: b[0x2d],
            crypt: b[0x2e],
            lead_len: u32_at(b, 0x30)?,
        };
        if !matches!(h.index_width, 1 | 2) {
            return Err(Error::Layout("index width"));
        }
        if h.main_end > h.toc_end || (h.main_end as usize) < HEADER_LEN {
            return Err(Error::Layout("toc sizes"));
        }
        if h.lookup_columns > h.columns {
            return Err(Error::Layout("lookup columns"));
        }
        Ok(h)
    }

    /// Bytes to read from the archive start to open the TOC.
    pub fn toc_len(&self) -> usize {
        self.toc_end as usize
    }

    pub fn encrypted(&self) -> bool {
        self.crypt & 1 != 0
    }

    pub fn cipher_slot(&self) -> u8 {
        self.crypt >> 1
    }

    fn section_align(&self) -> usize {
        if self.layout & 1 != 0 { 16 } else { 8 }
    }

    fn p1(&self) -> usize {
        align(HEADER_LEN, if self.layout & 1 != 0 { 16 } else { 4 })
    }

    fn p2(&self) -> usize {
        align(self.p1() + self.records as usize * 8, self.section_align())
    }

    fn p3(&self) -> usize {
        align(self.p2() + self.section2_len as usize, self.section_align())
    }
}

// --- ciphers --------------------------------------------------------------

/// Fixed tables of one direction of the table-driven AES.
#[derive(Clone)]
pub struct Rounds {
    /// Per-input-byte substitution applied before the first key add.
    pub input: Box<[[u8; 256]; 16]>,
    /// Round tables, indexed `4 * source word + byte position`.
    pub t: Box<[[u32; 256]; 16]>,
}

/// One key: 60 round-key words and 16 final-round tables.
#[derive(Clone)]
pub struct KeyBlob {
    pub magic: u32,
    pub rk: [u32; 60],
    pub fin: Box<[[u8; 256]; 16]>,
}

/// Key blob magics: CBC (decrypt tables) and CTR (encrypt tables).
pub const MAGIC_CBC: u32 = 0x4e3b_9b8e;
pub const MAGIC_CTR: u32 = 0x2718_ce5d;
/// Key blob length in the executable.
pub const KEY_BLOB_LEN: usize = 4 + 240 + 4096;

impl KeyBlob {
    pub fn parse(b: &[u8]) -> Result<KeyBlob> {
        if b.len() < KEY_BLOB_LEN {
            return Err(Error::Truncated("key blob"));
        }
        let magic = u32_at(b, 0)?;
        let mut rk = [0u32; 60];
        for (i, w) in rk.iter_mut().enumerate() {
            *w = u32_at(b, 4 + 4 * i)?;
        }
        let mut fin = Box::new([[0u8; 256]; 16]);
        for (i, t) in fin.iter_mut().enumerate() {
            t.copy_from_slice(&b[244 + 256 * i..244 + 256 * (i + 1)]);
        }
        Ok(KeyBlob { magic, rk, fin })
    }
}

#[inline]
fn byte_of(x: u32, pos: usize) -> usize {
    ((x >> (24 - 8 * pos)) & 0xff) as usize
}

/// One block through the table-driven AES-256 (13 table rounds plus the
/// final tables). `decrypt` selects the inverse ShiftRows wiring.
pub fn block(r: &Rounds, k: &KeyBlob, input: &[u8; 16], decrypt: bool) -> [u8; 16] {
    // Source word of byte position p feeding output word j.
    let src = |j: usize, p: usize| -> usize {
        if decrypt { (j + [0, 3, 2, 1][p]) & 3 } else { (j + p) & 3 }
    };
    let mut s = [0u32; 4];
    for (j, w) in s.iter_mut().enumerate() {
        let mut v = 0u32;
        for p in 0..4 {
            v = (v << 8) | r.input[4 * j + p][input[4 * j + p] as usize] as u32;
        }
        *w = v ^ k.rk[j];
    }
    for round in 0..13 {
        let mut t = [0u32; 4];
        for (j, o) in t.iter_mut().enumerate() {
            let mut v = k.rk[4 + 4 * round + j];
            for p in 0..4 {
                let sw = src(j, p);
                v ^= r.t[4 * sw + p][byte_of(s[sw], p)];
            }
            *o = v;
        }
        s = t;
    }
    let mut out = [0u8; 16];
    for j in 0..4 {
        for p in 0..4 {
            out[4 * j + p] = k.fin[4 * j + p][byte_of(s[src(j, p)], p)];
        }
    }
    out
}

/// A cipher descriptor as stored in the TOC: `{u32 key id, u16 type, iv}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CipherDesc {
    pub key_id: u32,
    pub kind: u16,
    pub iv: [u8; 16],
}

impl CipherDesc {
    pub fn parse(b: &[u8]) -> Result<CipherDesc> {
        Ok(CipherDesc {
            key_id: u32_at(b, 0)?,
            kind: u16_at(b, 4)?,
            iv: b.get(6..22).ok_or(Error::Truncated("cipher iv"))?.try_into().unwrap(),
        })
    }

    /// Algorithm of the cipher types this reader meets: 16 = CBC (types 3
    /// and 0x10), 17 = CTR (type 0x11). The title maps more types.
    pub fn algorithm(&self) -> Option<u8> {
        match self.kind {
            3 | 0x10 => Some(16),
            0x11 => Some(17),
            _ => None,
        }
    }

    /// Whether a list of regions is one stream (else each restarts the IV).
    fn chained(&self) -> bool {
        self.kind.wrapping_sub(3) >= 3
    }
}

/// CBC-decrypt `data` in place; `prev` is the IV and carries the chain.
fn cbc_decrypt(r: &Rounds, k: &KeyBlob, prev: &mut [u8; 16], data: &mut [u8]) -> Result<()> {
    if !data.len().is_multiple_of(16) {
        return Err(Error::Layout("cbc length"));
    }
    for blk in data.chunks_exact_mut(16) {
        let c: [u8; 16] = blk.try_into().unwrap();
        let p = block(r, k, &c, true);
        for i in 0..16 {
            blk[i] = p[i] ^ prev[i];
        }
        *prev = c;
    }
    Ok(())
}

/// XOR the CTR keystream over `data`, which starts at byte `pos` of the
/// stream (counter = IV + pos / 16, 128-bit big endian).
pub fn ctr_apply(r: &Rounds, k: &KeyBlob, iv: &[u8; 16], pos: u64, data: &mut [u8]) {
    let base = u128::from_be_bytes(*iv);
    let mut i = 0usize;
    while i < data.len() {
        let at = pos + i as u64;
        let ctr = base.wrapping_add((at / 16) as u128).to_be_bytes();
        let ks = block(r, k, &ctr, false);
        let skip = (at % 16) as usize;
        let n = (16 - skip).min(data.len() - i);
        for j in 0..n {
            data[i + j] ^= ks[skip + j];
        }
        i += n;
    }
}

/// Where the tables and keys live in one executable build.
#[derive(Clone, Copy, Debug)]
pub struct ExeLayout {
    pub name: &'static str,
    /// `{u32 mode << 24, u32 key id, u64 va, u64 len}` records.
    pub key_table: u64,
    pub key_count: usize,
    pub dec_input: u64,
    pub dec_t: u64,
    pub enc_input: u64,
    pub enc_t: u64,
    /// TOC cipher slots: (slot, key id, cipher type, IV va).
    pub toc_slots: [(u8, u32, u16, u64); 2],
    /// Extension names, read at run time: the name of id 0 (a string), the
    /// core table (pointers to strings for ids 1..), and the table the title
    /// registers at run time (ids 0x40..); (va, count).
    pub ext_id0: u64,
    pub ext_core: (u64, usize),
    pub ext_more: (u64, usize),
}

/// Build 1.0.2.1 (`game_scarlett_master.exe`, 114.6 MB).
pub const LAYOUT_1_0_2_1: ExeLayout = ExeLayout {
    name: "1.0.2.1",
    key_table: 0x1_466e_5900,
    key_count: 24,
    dec_input: 0x1_4603_6f30,
    dec_t: 0x1_4603_7f30,
    enc_input: 0x1_4604_0f30,
    enc_t: 0x1_4604_1f30,
    toc_slots: [(4, 0x1000_0001, 0x10, 0x1_462f_d470), (1, 1, 3, 0x1_462f_d460)],
    // Mapper 0x14056ee50 (ids 0..18) and the registered one 0x1455aa770.
    ext_id0: 0x1_4678_14a8,
    ext_core: (0x1_462f_cd38, 18),
    ext_more: (0x1_4618_d9e0, 52),
};

/// Minimal PE view: virtual address to file bytes.
struct Pe<'a> {
    file: &'a [u8],
    base: u64,
    sections: Vec<(u32, u32, u32, u32)>, // va, vsize, raw ptr, raw size
}

impl<'a> Pe<'a> {
    fn parse(file: &'a [u8]) -> Result<Pe<'a>> {
        if file.get(0..2) != Some(b"MZ") {
            return Err(Error::Exe("not a PE file"));
        }
        let pe = u32_at(file, 0x3c)? as usize;
        if file.get(pe..pe + 4) != Some(b"PE\0\0") {
            return Err(Error::Exe("no PE signature"));
        }
        let nsec = u16_at(file, pe + 6)? as usize;
        let opt_len = u16_at(file, pe + 20)? as usize;
        let opt = pe + 24;
        if u16_at(file, opt)? != 0x20b {
            return Err(Error::Exe("not PE32+"));
        }
        let base = u64_at(file, opt + 24)?;
        let mut sections = Vec::with_capacity(nsec);
        for i in 0..nsec {
            let s = opt + opt_len + 40 * i;
            sections.push((u32_at(file, s + 12)?, u32_at(file, s + 8)?, u32_at(file, s + 20)?, u32_at(file, s + 16)?));
        }
        Ok(Pe { file, base, sections })
    }

    fn read(&self, va: u64, len: usize) -> Result<&'a [u8]> {
        let rva = va.checked_sub(self.base).ok_or(Error::Exe("address below image"))?;
        for &(sva, vsize, raw, rsize) in &self.sections {
            let (sva, vsize) = (sva as u64, vsize.max(rsize) as u64);
            if rva >= sva && rva + len as u64 <= sva + vsize {
                let off = rva - sva;
                if off + len as u64 > rsize as u64 {
                    return Err(Error::Exe("address has no file bytes"));
                }
                let start = raw as usize + off as usize;
                return self.file.get(start..start + len).ok_or(Error::Exe("file too short"));
            }
        }
        Err(Error::Exe("address outside sections"))
    }
}

/// Tables and keys from the title's executable.
#[derive(Clone)]
pub struct Keys {
    pub dec: Rounds,
    pub enc: Rounds,
    /// (mode, key id, blob)
    blobs: Vec<(u8, u32, KeyBlob)>,
    slots: Vec<(u8, CipherDesc)>,
    /// Extension names by id, from the executable.
    exts: Vec<(u8, String)>,
}

impl Keys {
    /// Read everything from the executable's file bytes, checking the blob
    /// magics so a different build fails here rather than decrypting junk.
    pub fn from_exe(file: &[u8], layout: &ExeLayout) -> Result<Keys> {
        let pe = Pe::parse(file)?;
        let rounds = |input: u64, t: u64| -> Result<Rounds> {
            let mut r = Rounds {
                input: Box::new([[0u8; 256]; 16]),
                t: Box::new([[0u32; 256]; 16]),
            };
            for i in 0..16 {
                r.input[i].copy_from_slice(pe.read(input + 0x100 * i as u64, 0x100)?);
                let b = pe.read(t + 0x400 * i as u64, 0x400)?;
                for (x, w) in r.t[i].iter_mut().enumerate() {
                    *w = u32::from_le_bytes(b[4 * x..4 * x + 4].try_into().unwrap());
                }
            }
            Ok(r)
        };
        let dec = rounds(layout.dec_input, layout.dec_t)?;
        let enc = rounds(layout.enc_input, layout.enc_t)?;
        let table = pe.read(layout.key_table, 24 * layout.key_count)?;
        let mut blobs = Vec::new();
        for rec in table.chunks_exact(24) {
            let mode = (u32_at(rec, 0)? >> 24) as u8;
            let id = u32_at(rec, 4)?;
            let (va, len) = (u64_at(rec, 8)?, u64_at(rec, 16)? as usize);
            if len != KEY_BLOB_LEN {
                continue; // other key kinds (e.g. a 32-byte one); not ciphers we use
            }
            let blob = KeyBlob::parse(pe.read(va, len)?)?;
            blobs.push((mode, id, blob));
        }
        let mut slots = Vec::new();
        for &(slot, key_id, kind, iv) in &layout.toc_slots {
            let iv: [u8; 16] = pe.read(iv, 16)?.try_into().unwrap();
            slots.push((slot, CipherDesc { key_id, kind, iv }));
        }
        let cstr = |va: u64| -> Result<String> {
            let b = pe.read(va, 1)?;
            let start = b.as_ptr() as usize - pe.file.as_ptr() as usize;
            let rest = &pe.file[start..];
            let n = rest.iter().take(32).position(|&c| c == 0).ok_or(Error::Exe("extension name"))?;
            Ok(String::from_utf8_lossy(&rest[..n]).into_owned())
        };
        let mut exts = vec![(EXT_RPF, cstr(layout.ext_id0)?)];
        for (base, (va, n)) in [(1u8, layout.ext_core), (0x40u8, layout.ext_more)] {
            let ptrs = pe.read(va, 8 * n)?;
            for (i, p) in ptrs.chunks_exact(8).enumerate() {
                exts.push((base + i as u8, cstr(u64::from_le_bytes(p.try_into().unwrap()))?));
            }
        }
        let keys = Keys { dec, enc, blobs, slots, exts };
        let toc = keys.key(layout.toc_slots[0].1).ok_or(Error::Exe("TOC key missing (other build?)"))?;
        if toc.magic != MAGIC_CBC {
            return Err(Error::Exe("TOC key magic differs (other build?)"));
        }
        Ok(keys)
    }

    /// Name of an extension id (as the title spells it), if the executable
    /// has one.
    pub fn ext_name(&self, id: u8) -> Option<&str> {
        self.exts.iter().find(|(i, _)| *i == id).map(|(_, n)| n.as_str())
    }

    /// The decrypt-mode key with this id.
    pub fn key(&self, id: u32) -> Option<&KeyBlob> {
        self.blobs.iter().find(|(m, i, _)| *m == 2 && *i == id).map(|(_, _, b)| b)
    }

    pub fn key_ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.blobs.iter().filter(|(m, _, _)| *m == 2).map(|(_, i, _)| *i)
    }

    fn slot(&self, slot: u8) -> Option<CipherDesc> {
        self.slots.iter().find(|(s, _)| *s == slot).map(|(_, d)| *d)
    }

    /// CBC-decrypt regions (offset, len) of `buf` with a descriptor.
    fn cbc_regions(&self, d: &CipherDesc, buf: &mut [u8], regions: &[(usize, usize)]) -> Result<()> {
        if d.algorithm() != Some(16) {
            return Err(Error::Cipher(d.kind));
        }
        let k = self.key(d.key_id).ok_or(Error::MissingKey(d.key_id))?;
        if k.magic != MAGIC_CBC {
            return Err(Error::Cipher(d.kind));
        }
        let mut iv = d.iv;
        for &(o, n) in regions {
            if !d.chained() {
                iv = d.iv;
            }
            let s = buf.get_mut(o..o + n).ok_or(Error::Truncated("cipher region"))?;
            cbc_decrypt(&self.dec, k, &mut iv, s)?;
        }
        Ok(())
    }
}

// --- table of contents ----------------------------------------------------

/// One column descriptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Column {
    pub type_hash: u64,
    pub rows: u32,
    pub offset: u32,
    pub elem_size: u16,
    pub flags: u16,
}

impl Column {
    pub fn name(&self) -> Option<&'static str> {
        Some(match self.type_hash {
            column::FILE => "file",
            column::RESOURCE => "resource",
            column::COMPACT => "compact",
            column::HASH32 => "hash32",
            column::HASH64 => "hash64",
            column::CHUNKS => "chunks",
            column::CRYPT => "crypt",
            column::LOOKUP64 => "lookup64",
            _ => return None,
        })
    }
}

/// A decrypted table of contents.
pub struct Toc {
    pub header: Header,
    buf: Vec<u8>,
    columns: Vec<Column>,
    /// Section 1 records: (id, offset into section 2).
    pub records: Vec<(u32, u32)>,
    p4: usize,
    p5: usize,
    lk: usize,
    lk64: usize,
}

impl Toc {
    /// Open the first `header.toc_len()` bytes of an archive.
    pub fn open(mut raw: Vec<u8>, keys: Option<&Keys>) -> Result<Toc> {
        let header = Header::parse(&raw)?;
        let (toc_end, main_end) = (header.toc_end as usize, header.main_end as usize);
        if raw.len() < toc_end {
            return Err(Error::Truncated("toc"));
        }
        raw.truncate(toc_end);
        let (p1, p2, p3) = (header.p1(), header.p2(), header.p3());
        if p3 > main_end {
            return Err(Error::Layout("sections past main end"));
        }
        let lead = header.lead_len as usize;
        let sec2 = header.section2_len as usize;
        if lead > sec2 || !lead.is_multiple_of(16) {
            return Err(Error::Layout("lead block"));
        }
        if header.encrypted() {
            let keys = keys.ok_or(Error::NoKeys)?;
            let d1 = keys.slot(header.cipher_slot()).ok_or(Error::Cipher(header.cipher_slot() as u16))?;
            // Layer 1: section 1 and section 2 without its lead block.
            let n1 = align(header.records as usize * 8, 16);
            keys.cbc_regions(&d1, &mut raw, &[(p1, n1), (p2, sec2 - lead)])?;
        }
        let mut records = Vec::with_capacity(header.records as usize);
        for i in 0..header.records as usize {
            records.push((u32_at(&raw, p1 + 8 * i)?, u32_at(&raw, p1 + 8 * i + 4)?));
        }
        if header.encrypted() {
            let keys = keys.ok_or(Error::NoKeys)?;
            let at = records
                .iter()
                .find(|r| r.0 == 1)
                .map(|r| p2 + r.1 as usize)
                .ok_or(Error::Layout("no cipher record (wrong keys or build?)"))?;
            let d2 = CipherDesc::parse(raw.get(at..at + 24).ok_or(Error::Truncated("cipher record"))?)?;
            // Layer 2: from the lead block to the main end, then the lookup
            // part with a fresh IV.
            let start = p2 + sec2 - lead;
            let start = if lead == 0 { p3 } else { start };
            keys.cbc_regions(&d2, &mut raw, &[(start, main_end - start)])?;
            if toc_end > main_end {
                keys.cbc_regions(&d2, &mut raw, &[(main_end, toc_end - main_end)])?;
            }
        }
        let mut columns = Vec::with_capacity(header.columns as usize);
        for i in 0..header.columns as usize {
            let o = p3 + 24 * i;
            columns.push(Column {
                type_hash: u64_at(&raw, o)?,
                rows: u32_at(&raw, o + 8)?,
                offset: u32_at(&raw, o + 12)?,
                elem_size: u16_at(&raw, o + 16)?,
                flags: u16_at(&raw, o + 18)?,
            });
        }
        let w = header.index_width as usize;
        let count = header.entries as usize;
        let local = (header.columns - header.lookup_columns) as usize;
        let p4 = align(p3 + 24 * header.columns as usize, w);
        let p5 = align(p4 + local * count * w, 8);
        let lk = align(main_end, w);
        let lk64 = align(lk + header.lookup_columns as usize * count * w, 8);
        if p5 > main_end || (header.lookup_columns > 0 && lk64 > toc_end) {
            return Err(Error::Layout("index tables past their part"));
        }
        let toc = Toc { header, buf: raw, columns, records, p4, p5, lk, lk64 };
        // Every column's rows must fit in its part.
        for (c, col) in toc.columns.iter().enumerate() {
            let end = toc.base(c) + col.offset as usize + col.rows as usize * col.elem_size as usize;
            if end > toc.buf.len() {
                return Err(Error::Layout("column rows past the TOC (wrong keys?)"));
            }
        }
        Ok(toc)
    }

    /// The decrypted TOC bytes (header included).
    pub fn plaintext(&self) -> &[u8] {
        &self.buf
    }

    pub fn columns(&self) -> &[Column] {
        &self.columns
    }

    pub fn len(&self) -> usize {
        self.header.entries as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn local_columns(&self) -> usize {
        (self.header.columns - self.header.lookup_columns) as usize
    }

    fn base(&self, c: usize) -> usize {
        if c < self.local_columns() { self.p5 } else { self.lk64 }
    }

    /// Row of entry `e` in column `c`, if it has one.
    pub fn row(&self, e: usize, c: usize) -> Option<usize> {
        let w = self.header.index_width as usize;
        let local = self.local_columns();
        let (table, j, n) = if c < local {
            (self.p4, c, local)
        } else {
            (self.lk, c - local, self.header.lookup_columns as usize)
        };
        let o = table + (e * n + j) * w;
        let v = match w {
            1 => *self.buf.get(o)? as usize,
            _ => u16::from_le_bytes(self.buf.get(o..o + 2)?.try_into().ok()?) as usize,
        };
        (v != (1usize << (8 * w)) - 1).then_some(v)
    }

    /// Entry `e`'s bytes in the column of this type, with their TOC offset.
    pub fn component(&self, e: usize, type_hash: u64) -> Option<(usize, &[u8])> {
        let c = self.columns.iter().position(|c| c.type_hash == type_hash)?;
        let col = self.columns[c];
        let r = self.row(e, c)?;
        let o = self.base(c) + col.offset as usize + r * col.elem_size as usize;
        Some((o, self.buf.get(o..o + col.elem_size as usize)?))
    }

    pub fn entry(&self, e: usize) -> Result<Entry> {
        if e >= self.len() {
            return Err(Error::Layout("entry index"));
        }
        let mut out = Entry {
            index: e,
            hash32: None,
            hash64: None,
            lookup64: None,
            location: None,
            chunks: None,
            crypt: None,
            other_columns: Vec::new(),
        };
        for (c, col) in self.columns.iter().enumerate() {
            if self.row(e, c).is_none() {
                continue;
            }
            let (at, b) = self.component(e, col.type_hash).ok_or(Error::Truncated("component"))?;
            match col.type_hash {
                column::FILE => {
                    let (a, d, s) = (u64_at(b, 0)?, u64_at(b, 8)?, u64_at(b, 16)?);
                    out.location = Some(Location {
                        kind: LocationKind::File,
                        offset: (a & 0xff_ffff_ffff) << 4,
                        disk_size: (d & 0xff_ffff_ffff) << 4,
                        size: s & ((1 << 44) - 1),
                        ext: b[5],
                        extra: b[6],
                    });
                }
                column::RESOURCE => {
                    let (virt, phys) = (u32_at(b, 0)?, u32_at(b, 4)?);
                    out.location = Some(Location {
                        kind: LocationKind::Resource { virt, phys },
                        offset: (u32_at(b, 12)? as u64) << 4,
                        disk_size: (u32_at(b, 8)? as u64) << 4,
                        size: (virt & 0x7fff_fff0) as u64 + (phys & 0xffff_fff0) as u64,
                        ext: b[0x10],
                        extra: b[0x11],
                    });
                }
                column::COMPACT => {
                    out.location = Some(Location {
                        kind: LocationKind::Compact,
                        offset: (u32_at(b, 4)? as u64) << 4,
                        disk_size: (u32_at(b, 0)? as u64) << 4,
                        size: u64_at(b, 8)? & ((1 << 48) - 1),
                        ext: b[0xe],
                        extra: b[0xf],
                    });
                }
                column::HASH32 => out.hash32 = Some(u32_at(b, 0)?),
                column::HASH64 => out.hash64 = Some(u64_at(b, 0)?),
                column::LOOKUP64 => out.lookup64 = Some(u64_at(b, 0)?),
                column::CHUNKS => {
                    let rel = u32_at(b, 0)? as usize;
                    let n = u16_at(b, 4)? as usize;
                    let at = at + rel;
                    let recs = self.buf.get(at..at + 8 * n).ok_or(Error::Truncated("chunk table"))?;
                    out.chunks = Some(ChunkTable {
                        shift: b[6],
                        kind: b[7],
                        records: recs.chunks_exact(8).map(|r| u64::from_le_bytes(r.try_into().unwrap())).collect(),
                    });
                }
                column::CRYPT => {
                    out.crypt = Some(FileCrypt {
                        cipher: CipherDesc::parse(b)?,
                        head: u64_at(b, 0x18)?,
                        stripe: u64_at(b, 0x20)?,
                        skip: u64_at(b, 0x28)?,
                        tail: u64_at(b, 0x30)?,
                        flags: u64_at(b, 0x38)?,
                    })
                }
                other => out.other_columns.push(other),
            }
        }
        Ok(out)
    }

    pub fn entries(&self) -> impl Iterator<Item = Result<Entry>> + '_ {
        (0..self.len()).map(|e| self.entry(e))
    }
}

// --- entries --------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocationKind {
    File,
    Resource { virt: u32, phys: u32 },
    Compact,
}

/// Where an entry's bytes are, relative to its archive's start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Location {
    pub kind: LocationKind,
    pub offset: u64,
    /// Bytes on disk (16-byte aligned).
    pub disk_size: u64,
    /// Bytes after decoding.
    pub size: u64,
    /// Extension id ([`Keys::ext_name`]).
    pub ext: u8,
    /// A byte next to the extension id: 1 = the whole entry is one raw
    /// deflate stream with no chunk table (161 entries in 1.0.2.1, all
    /// files), 0 = otherwise.
    pub extra: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChunkTable {
    /// Record layout (2, 3 or 4).
    pub kind: u8,
    /// 8 everywhere (meaning unknown; 64 KB chunks are 1 << (8 + 8)).
    pub shift: u8,
    pub records: Vec<u64>,
}

/// One compressed chunk, relative to the entry's data start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chunk {
    pub offset: u64,
    pub compressed: u32,
    /// Alignment padding after the compressed bytes.
    pub pad: u32,
    pub size: u32,
    /// 0 = stored, 3 = zlib.
    pub method: u8,
}

/// Decode one chunk record (code at 0x14550db40 in 1.0.2.1).
pub fn chunk_record(kind: u8, v: u64) -> Result<Chunk> {
    Ok(match kind {
        2 => {
            let pad = ((v >> 58) & 0xf) as u32;
            let aligned = (((v >> 32) & 0xff_ffff) << 4) as u32;
            Chunk {
                offset: 0,
                compressed: aligned.wrapping_sub(pad),
                pad,
                size: ((v & 0xff_ffff) << 4) as u32,
                method: (v >> 62) as u8,
            }
        }
        3 => {
            let w1 = ((v >> 16) & 0xffff) as u32;
            let w0 = (v & 0xffff) as u32;
            Chunk {
                offset: ((v >> 32) & 0x0fff_ffff) << 4,
                compressed: 0x10000 - w1,
                pad: w1 & 0xf,
                size: 0x10000 - w0,
                method: ((v >> 60) & 3) as u8,
            }
        }
        4 => {
            let pad = ((v >> 52) & 0xf) as u32;
            let aligned = (((v >> 28) & 0xff_ffff) << 4) as u32;
            Chunk {
                offset: 0,
                compressed: aligned.wrapping_sub(pad),
                pad,
                size: (v & 0x0fff_ffff) as u32,
                method: ((v >> 56) & 3) as u8,
            }
        }
        k => return Err(Error::Chunk(format!("record kind {k}"))),
    })
}

impl ChunkTable {
    /// The chunks with their offsets (explicit for kind 3, running sums of
    /// the aligned sizes otherwise).
    pub fn chunks(&self) -> Result<Vec<Chunk>> {
        let mut out = Vec::with_capacity(self.records.len());
        let mut at = 0u64;
        for &v in &self.records {
            let mut c = chunk_record(self.kind, v)?;
            if self.kind != 3 {
                c.offset = at;
            }
            at = c.offset + c.compressed as u64 + c.pad as u64;
            out.push(c);
        }
        Ok(out)
    }

    /// Bytes the chunks span (compressed plus padding).
    pub fn span(&self) -> Result<u64> {
        Ok(self.chunks()?.last().map_or(0, |c| c.offset + c.compressed as u64 + c.pad as u64))
    }
}

/// Per-file encryption: CTR over some byte ranges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileCrypt {
    pub cipher: CipherDesc,
    /// Leading bytes always encrypted.
    pub head: u64,
    /// After the head: `stripe` bytes encrypted, `skip` bytes clear, repeating.
    pub stripe: u64,
    pub skip: u64,
    /// Trailing bytes always encrypted.
    pub tail: u64,
    /// Bit 2: ranges are over the on-disk bytes (else over decoded bytes).
    pub flags: u64,
}

impl FileCrypt {
    pub fn on_disk(&self) -> bool {
        self.flags & 4 != 0
    }

    /// Encrypted byte ranges of an `n`-byte stream.
    pub fn ranges(&self, n: u64) -> Vec<(u64, u64)> {
        let head = self.head.min(n);
        let tail = n.saturating_sub(self.tail).max(head);
        let mut out = vec![(0, head)];
        if self.stripe > 0 {
            let mut p = head;
            while p < tail {
                out.push((p, (p + self.stripe).min(tail)));
                p += self.stripe + self.skip;
            }
        }
        if tail < n {
            out.push((tail, n));
        }
        out.retain(|r| r.1 > r.0);
        out
    }

    /// Decrypt the encrypted ranges of `data` (a whole stream) in place.
    pub fn apply(&self, keys: &Keys, data: &mut [u8]) -> Result<()> {
        let n = data.len() as u64;
        self.apply_at(keys, data, 0, n)
    }

    /// Decrypt `data`, the bytes at `pos..` of a `total`-byte stream.
    pub fn apply_at(&self, keys: &Keys, data: &mut [u8], pos: u64, total: u64) -> Result<()> {
        if self.cipher.algorithm() != Some(17) {
            return Err(Error::Cipher(self.cipher.kind));
        }
        let k = keys.key(self.cipher.key_id).ok_or(Error::MissingKey(self.cipher.key_id))?;
        if k.magic != MAGIC_CTR {
            return Err(Error::Cipher(self.cipher.kind));
        }
        let end = pos + data.len() as u64;
        for (s, e) in self.ranges(total) {
            let (s, e) = (s.max(pos), e.min(end));
            if s < e {
                let w = &mut data[(s - pos) as usize..(e - pos) as usize];
                ctr_apply(&keys.enc, k, &self.cipher.iv, s, w);
            }
        }
        Ok(())
    }
}

/// One table-of-contents entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub index: usize,
    pub hash32: Option<u32>,
    pub hash64: Option<u64>,
    pub lookup64: Option<u64>,
    pub location: Option<Location>,
    pub chunks: Option<ChunkTable>,
    pub crypt: Option<FileCrypt>,
    /// Type hashes of columns this reader does not know.
    pub other_columns: Vec<u64>,
}

impl Entry {
    pub fn ext(&self) -> u8 {
        self.location.map_or(EXT_NONE, |l| l.ext)
    }

    pub fn is_archive(&self) -> bool {
        self.ext() == EXT_RPF
    }
}

/// Bytes before the first chunk: resources start with a 16-byte prefix
/// (every resource in 1.0.2.1), files with none. It is what the chunks do not
/// span of the on-disk size.
pub fn prefix_len(entry: &Entry) -> Result<u64> {
    let loc = entry.location.ok_or(Error::Layout("entry has no location"))?;
    Ok(match (&entry.chunks, loc.kind) {
        (Some(t), LocationKind::Resource { .. }) => loc.disk_size.saturating_sub(t.span()?).min(0x1000),
        _ => 0,
    })
}

/// Inflate a whole entry stored as one raw deflate stream.
fn inflate_raw(src: &[u8], size: usize) -> Result<Vec<u8>> {
    let mut out = vec![0u8; size];
    let (got, rc) = zlib_rs::decompress_slice(&mut out, src, zlib_rs::InflateConfig { window_bits: -15 });
    if rc != zlib_rs::ReturnCode::Ok {
        return Err(Error::Inflate(rc as i32));
    }
    if got.len() != size {
        return Err(Error::Chunk(format!("deflate stream gave {} of {size} bytes", got.len())));
    }
    Ok(out)
}

/// Inflate `chunks` whose offsets count from `disk[start..]`.
fn inflate_chunks(chunks: &[Chunk], disk: &[u8], start: usize, size_hint: usize) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(size_hint);
    for c in chunks {
        let at = start + c.offset as usize;
        let src = disk
            .get(at..at + c.compressed as usize)
            .ok_or_else(|| Error::Chunk(format!("chunk at {at:#x} past the data")))?;
        let before = out.len();
        out.resize(before + c.size as usize, 0);
        match c.method {
            0 => {
                if src.len() != c.size as usize {
                    return Err(Error::Chunk("stored chunk size".into()));
                }
                out[before..].copy_from_slice(src);
            }
            3 => {
                let (got, rc) =
                    zlib_rs::decompress_slice(&mut out[before..], src, zlib_rs::InflateConfig { window_bits: 15 });
                if rc != zlib_rs::ReturnCode::Ok {
                    return Err(Error::Inflate(rc as i32));
                }
                if got.len() != c.size as usize {
                    return Err(Error::Chunk(format!("inflated {} of {}", got.len(), c.size)));
                }
            }
            m => return Err(Error::Chunk(format!("method {m}"))),
        }
    }
    Ok(out)
}

/// Turn an entry's on-disk bytes (`location.disk_size` bytes read at the
/// archive start + `location.offset`) into its file bytes.
///
/// Per-file encryption covers the stream after the prefix, its ranges
/// counted from there (checked on encrypted files and resources).
pub fn decode(entry: &Entry, disk: &mut [u8], keys: Option<&Keys>) -> Result<Vec<u8>> {
    let loc = entry.location.ok_or(Error::Layout("entry has no location"))?;
    let prefix = (prefix_len(entry)? as usize).min(disk.len());
    if let Some(c) = entry.crypt.filter(|c| c.on_disk()) {
        c.apply(keys.ok_or(Error::NoKeys)?, &mut disk[prefix..])?;
    }
    let mut out = match &entry.chunks {
        None if loc.extra == 1 => inflate_raw(disk, loc.size as usize)?,
        None => disk.get(..loc.size as usize).ok_or(Error::Truncated("stored entry"))?.to_vec(),
        Some(t) => inflate_chunks(&t.chunks()?, disk, prefix, loc.size as usize)?,
    };
    if out.len() as u64 != loc.size {
        return Err(Error::Chunk(format!("decoded {} bytes, the TOC says {}", out.len(), loc.size)));
    }
    if let Some(c) = entry.crypt.filter(|c| !c.on_disk()) {
        c.apply(keys.ok_or(Error::NoKeys)?, &mut out)?;
    }
    Ok(out)
}

/// Bytes from the entry's start needed to decode its first chunk (or the
/// first `want` bytes of an unchunked entry).
pub fn head_len(entry: &Entry, want: u64) -> Result<u64> {
    let loc = entry.location.ok_or(Error::Layout("entry has no location"))?;
    Ok(match &entry.chunks {
        None if loc.extra == 1 => loc.disk_size,
        None => want.min(loc.disk_size),
        Some(t) => {
            let chunks = t.chunks()?;
            let Some(c) = chunks.first() else { return Ok(0) };
            (prefix_len(entry)? + c.offset + c.compressed as u64 + c.pad as u64).min(loc.disk_size)
        }
    })
}

/// Decode the start of an entry from the `head_len` bytes at its start.
pub fn decode_head(entry: &Entry, window: &mut [u8], keys: Option<&Keys>) -> Result<Vec<u8>> {
    let loc = entry.location.ok_or(Error::Layout("entry has no location"))?;
    let prefix = prefix_len(entry)?;
    let p = (prefix as usize).min(window.len());
    if let Some(c) = entry.crypt.filter(|c| c.on_disk()) {
        c.apply_at(keys.ok_or(Error::NoKeys)?, &mut window[p..], 0, loc.disk_size - prefix)?;
    }
    let mut out = match &entry.chunks {
        None if loc.extra == 1 => inflate_raw(window, loc.size as usize)?,
        None => window[..window.len().min(loc.size as usize)].to_vec(),
        Some(t) => match t.chunks()?.first() {
            Some(first) => inflate_chunks(std::slice::from_ref(first), window, p, first.size as usize)?,
            None => Vec::new(),
        },
    };
    if let Some(c) = entry.crypt.filter(|c| !c.on_disk()) {
        c.apply_at(keys.ok_or(Error::NoKeys)?, &mut out, 0, loc.size)?;
    }
    Ok(out)
}

// --- names ----------------------------------------------------------------

#[inline]
fn norm(b: u8) -> u8 {
    match b {
        b'A'..=b'Z' => b + 32,
        b'\\' => b'/',
        _ => b,
    }
}

/// joaat of a path relative to the archive mount (lowercase, `\` as `/`).
pub fn path_hash32(path: &str) -> u32 {
    let mut h = 0u32;
    for &b in path.as_bytes() {
        h = h.wrapping_add(norm(b) as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

fn fmix(mut k: u64) -> u64 {
    k ^= k >> 33;
    k = k.wrapping_mul(0xff51_afd7_ed55_8ccd);
    k ^= k >> 33;
    k = k.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    k ^ (k >> 33)
}

/// MurmurHash3_x64_128 (seed 0), first half, of raw bytes.
pub fn murmur3_64(data: &[u8]) -> u64 {
    const C1: u64 = 0x87c3_7b91_1142_53d5;
    const C2: u64 = 0x4cf5_ad43_2745_937f;
    let (mut h1, mut h2) = (0u64, 0u64);
    let blocks = data.chunks_exact(16);
    let tail = blocks.remainder();
    for b in blocks {
        let k1 = u64::from_le_bytes(b[..8].try_into().unwrap());
        let k2 = u64::from_le_bytes(b[8..].try_into().unwrap());
        h1 ^= k1.wrapping_mul(C1).rotate_left(31).wrapping_mul(C2);
        h1 = h1.rotate_left(27).wrapping_add(h2).wrapping_mul(5).wrapping_add(0x52dc_e729);
        h2 ^= k2.wrapping_mul(C2).rotate_left(33).wrapping_mul(C1);
        h2 = h2.rotate_left(31).wrapping_add(h1).wrapping_mul(5).wrapping_add(0x3849_5ab5);
    }
    let (mut k1, mut k2) = (0u64, 0u64);
    for (i, &b) in tail.iter().enumerate() {
        if i >= 8 {
            k2 |= (b as u64) << (8 * (i - 8));
        } else {
            k1 |= (b as u64) << (8 * i);
        }
    }
    if tail.len() > 8 {
        h2 ^= k2.wrapping_mul(C2).rotate_left(33).wrapping_mul(C1);
    }
    if !tail.is_empty() {
        h1 ^= k1.wrapping_mul(C1).rotate_left(31).wrapping_mul(C2);
    }
    h1 ^= data.len() as u64;
    h2 ^= data.len() as u64;
    h1 = h1.wrapping_add(h2);
    h2 = h2.wrapping_add(h1);
    h1 = fmix(h1);
    h2 = fmix(h2);
    h1.wrapping_add(h2)
}

/// Murmur3 of a path relative to the archive mount (lowercase, `\` as `/`).
pub fn path_hash64(path: &str) -> u64 {
    let b: Vec<u8> = path.bytes().map(norm).collect();
    murmur3_64(&b)
}
