//! Play's decode path, as `vivivi-hle` `modules::dstorage` runs it for a request: zlib-rs
//! inflate (`inflate_into`, copied here without its tracing line) and the BCPack decoder of
//! `vivivi-formats` (the same function play calls). zlib before BCPack when both are set.

use vivivi_formats::bcpack::{self, Tables};

/// `dstorage::inflate_into`: inflates a zlib stream into `out`, returning the bytes written.
pub fn inflate_into(source: &[u8], out: &mut [u8]) -> Result<usize, ()> {
    thread_local! {
        static INFLATE: std::cell::RefCell<zlib_rs::Inflate> =
            std::cell::RefCell::new(zlib_rs::Inflate::new(true, 15));
    }
    INFLATE.with_borrow_mut(|state| {
        state.reset(true);
        let out_len = out.len();
        let mut scratch = [0u8; 1];
        let dest = if out_len == 0 { &mut scratch[..] } else { out };
        let (mut in_pos, mut out_pos) = (0usize, 0usize);
        let status = loop {
            match state.decompress(&source[in_pos..], &mut dest[out_pos..], zlib_rs::InflateFlush::NoFlush) {
                Ok(zlib_rs::Status::StreamEnd) => break Ok(zlib_rs::Status::StreamEnd),
                Ok(zlib_rs::Status::Ok) => {
                    let next_in = state.total_in() as usize;
                    let next_out = state.total_out() as usize;
                    if next_in == in_pos && next_out == out_pos {
                        break Ok(zlib_rs::Status::BufError);
                    }
                    in_pos = next_in;
                    out_pos = next_out;
                }
                other => break other,
            }
        };
        let written = state.total_out() as usize;
        match status {
            Ok(zlib_rs::Status::StreamEnd) if written <= out_len => Ok(written),
            _ => Err(()),
        }
    })
}

/// A whole entry stored as one raw deflate stream (no zlib header).
pub fn inflate_raw(source: &[u8], out: &mut [u8]) -> Result<usize, ()> {
    let (got, rc) = zlib_rs::decompress_slice(out, source, zlib_rs::InflateConfig { window_bits: -15 });
    if rc != zlib_rs::ReturnCode::Ok {
        return Err(());
    }
    Ok(got.len())
}

/// What a chunk's request asks for.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum Codec {
    Stored,
    Zlib,
    /// One raw deflate stream (not a DirectStorage codec: the title inflates these itself).
    Deflate,
    /// BCPack of this BC number.
    BcPack(u8),
    /// zlib, then BCPack.
    ZlibBcPack(u8),
}

impl Codec {
    pub fn parse(s: &str) -> Option<Codec> {
        Some(match s {
            "s" => Codec::Stored,
            "z" => Codec::Zlib,
            "d" => Codec::Deflate,
            _ if s.starts_with("zb") => Codec::ZlibBcPack(s[2..].parse().ok()?),
            _ if s.starts_with('b') => Codec::BcPack(s[1..].parse().ok()?),
            _ => return None,
        })
    }

    pub fn name(self) -> String {
        match self {
            Codec::Stored => "s".into(),
            Codec::Zlib => "z".into(),
            Codec::Deflate => "d".into(),
            Codec::BcPack(n) => format!("b{n}"),
            Codec::ZlibBcPack(n) => format!("zb{n}"),
        }
    }
}

/// Decodes one chunk as play does into `out` (its decoded size); `stage` is the zlib stage's
/// buffer for zlib + BCPack. Returns the bytes produced.
pub fn decode(codec: Codec, source: &[u8], out: &mut [u8], stage: &mut Vec<u8>, tables: &Tables) -> Result<usize, ()> {
    match codec {
        Codec::Stored => {
            let n = source.len().min(out.len());
            out[..n].copy_from_slice(&source[..n]);
            Ok(n)
        }
        Codec::Zlib => inflate_into(source, out),
        Codec::Deflate => inflate_raw(source, out),
        Codec::BcPack(bc) => bcpack::decode(bc, source, out, tables).map(|()| out.len()).map_err(drop),
        Codec::ZlibBcPack(bc) => {
            if stage.len() < out.len() * 2 {
                stage.resize(out.len() * 2, 0);
            }
            let n = inflate_into(source, stage)?;
            bcpack::decode(bc, &stage[..n], out, tables).map(|()| out.len()).map_err(drop)
        }
    }
}
