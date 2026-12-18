//! Deterministic inputs: a small generator and the value mixes the seeds use.

#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed ^ 0x9e37_79b9_7f4a_7c15)
    }

    /// A generator for one named thing under one seed (the same for both sides).
    pub fn keyed(seed: u64, key: &[u64]) -> Self {
        let mut r = Rng::new(seed);
        for &k in key {
            r.0 ^= k.wrapping_mul(0xbf58_476d_1ce4_e5b9);
            r.next();
        }
        r
    }

    pub fn next(&mut self) -> u64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 { 0 } else { self.next() % n }
    }

    pub fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len() as u64) as usize]
    }
}

/// The value mix of a seed: 0 tame (small integers and plain floats, which
/// keep loops short and indices in range), 1 any bits, 2 edge values (NaN,
/// infinities, denormals, signed zeros, f16 specials) among tame ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mix {
    Tame,
    Bits,
    Edge,
}

impl Mix {
    /// `name` (tame, bits, edge) in place of `mix` when set: for finding which inputs a
    /// program's behaviour hangs on.
    pub fn over(name: &str, mix: Mix) -> Mix {
        match std::env::var(name).as_deref() {
            Ok("tame") => Mix::Tame,
            Ok("bits") => Mix::Bits,
            Ok("edge") => Mix::Edge,
            _ => mix,
        }
    }

    pub fn of_seed(seed: u64) -> Mix {
        match seed % 3 {
            0 => Mix::Tame,
            1 => Mix::Edge,
            _ => Mix::Bits,
        }
    }
}

pub const EDGE: [u32; 34] = [
    0x0000_0000, 0x8000_0000, 0x3f80_0000, 0xbf80_0000, 0x7f80_0000, 0xff80_0000, 0x7fc0_0000, 0xffc0_0000,
    0x7fa0_0000, // signalling NaN
    0x0000_0001, 0x8000_0001, 0x007f_ffff, 0x807f_ffff, 0x0080_0000, 0x7f7f_ffff, 0xff7f_ffff, 0x3f00_0000,
    0x4b00_0000, 0x4f00_0000, 0xcf00_0000, 0x0000_0001, 0x0000_0002, 0xffff_ffff, 0x7fff_ffff, 0x0000_ffff,
    0x3c00_3c00, // f16 1, 1
    0x7c00_fc00, // f16 +inf, -inf
    0x7e00_7e01, // f16 NaNs
    0x0001_8001, // f16 denormals
    0x8000_0000, 0x3380_0000, 0x477f_e000, 0x3eaa_aaab, 0x0000_0010,
];

pub fn word(r: &mut Rng, mix: Mix) -> u32 {
    let tame = |r: &mut Rng| -> u32 {
        match r.below(4) {
            0 => r.below(64) as u32,
            1 => ((r.below(4096) as f32) / 1024.0).to_bits(),
            2 => (-((r.below(4096) as f32) / 1024.0)).to_bits(),
            _ => (r.below(256) as f32 / 255.0).to_bits(),
        }
    };
    match mix {
        Mix::Tame => tame(r),
        Mix::Bits => r.next() as u32,
        Mix::Edge => {
            if r.below(2) == 0 {
                r.pick(&EDGE)
            } else {
                tame(r)
            }
        }
    }
}

pub fn fill(bytes: &mut [u8], r: &mut Rng, mix: Mix) {
    for c in bytes.chunks_mut(4) {
        let w = word(r, mix).to_le_bytes();
        c.copy_from_slice(&w[..c.len()]);
    }
}
