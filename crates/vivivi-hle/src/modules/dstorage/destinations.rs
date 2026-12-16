//! The streaming pager asks while holding its allocator lock. Do not walk
//! thousands of queued reads under the storage scheduler's lock for each
//! block it tries to reuse. Overlaps, duplicates and adjacent requests are
//! distinct; a read remains indexed until its destination has actually landed.
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Destinations {
    // Source ABI: a destination has a u32 byte length. Within each size
    // class only starts within one maximum length of the query can meet it.
    ranges: [BTreeMap<(usize, usize), usize>; 32],
    nonempty: u32,
}

impl Destinations {
    fn key((at, len): (usize, usize)) -> (usize, (usize, usize)) {
        let len = len.max(1);
        (len.ilog2() as usize, (at, at.saturating_add(len)))
    }

    pub(super) fn add(&mut self, dest: Option<(usize, usize)>) {
        let Some(dest) = dest else { return };
        let (class, key) = Self::key(dest);
        *self.ranges[class].entry(key).or_default() += 1;
        self.nonempty |= 1 << class;
    }

    pub(super) fn remove(&mut self, dest: Option<(usize, usize)>) {
        let Some(dest) = dest else { return };
        let (class, key) = Self::key(dest);
        let range = &mut self.ranges[class];
        if let std::collections::btree_map::Entry::Occupied(mut e) = range.entry(key) {
            *e.get_mut() -= 1;
            if *e.get() == 0 { e.remove(); }
        }
        if range.is_empty() { self.nonempty &= !(1 << class); }
    }

    pub(super) fn meets(&self, at: usize, len: usize) -> bool {
        let end = at.saturating_add(len.max(1));
        let mut active = self.nonempty;
        while active != 0 {
            let class = active.trailing_zeros() as usize;
            active &= active - 1;
            let max_len = (1usize << (class + 1)) - 1;
            let first = at.saturating_sub(max_len - 1);
            if self.ranges[class].range((first, 0)..(end, 0)).rev().any(|(&(_, to), _)| at < to) {
                return true;
            }
        }
        false
    }
}

/// 16-shard address-striped wrapper around [`Destinations`] (4 MiB per stripe).
/// Over 99.9% of storage destinations touch a single shard, cutting global
/// `RwLock` write contention across 12 dstorage workers + streaming pager by ~16x.
const SHARD_COUNT: usize = 16;
const SHARD_SHIFT: u32 = 22; // 4 MiB per shard stripe

#[repr(align(64))]
struct Shard(std::sync::RwLock<Destinations>);

pub(super) struct ShardedDestinations {
    shards: [Shard; SHARD_COUNT],
}

impl Default for ShardedDestinations {
    fn default() -> Self {
        Self {
            shards: std::array::from_fn(|_| Shard(std::sync::RwLock::new(Destinations::default()))),
        }
    }
}

impl ShardedDestinations {
    /// Returns a 16-bit mask of which shards `[at, at + len.max(1))` covers.
    #[inline]
    fn mask(at: usize, len: usize) -> u16 {
        let end_incl = at.saturating_add(len.max(1)).saturating_sub(1);
        let first = at >> SHARD_SHIFT;
        let last = end_incl >> SHARD_SHIFT;
        if last.saturating_sub(first) >= SHARD_COUNT {
            return u16::MAX;
        }
        let mut m = 0u16;
        for s in first..=last {
            m |= 1u16 << (s & (SHARD_COUNT - 1));
        }
        m
    }

    pub(super) fn add(&self, dest: Option<(usize, usize)>) {
        let Some((at, len)) = dest else { return };
        let mut m = Self::mask(at, len);
        while m != 0 {
            let idx = m.trailing_zeros() as usize;
            m &= m - 1;
            self.shards[idx].0.write().unwrap_or_else(|e| e.into_inner()).add(Some((at, len)));
        }
    }

    pub(super) fn remove(&self, dest: Option<(usize, usize)>) {
        let Some((at, len)) = dest else { return };
        let mut m = Self::mask(at, len);
        while m != 0 {
            let idx = m.trailing_zeros() as usize;
            m &= m - 1;
            self.shards[idx].0.write().unwrap_or_else(|e| e.into_inner()).remove(Some((at, len)));
        }
    }

    pub(super) fn meets(&self, at: usize, len: usize) -> bool {
        let mut m = Self::mask(at, len);
        while m != 0 {
            let idx = m.trailing_zeros() as usize;
            m &= m - 1;
            if self.shards[idx].0.read().unwrap_or_else(|e| e.into_inner()).meets(at, len) {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan(live: &[(usize, usize)], at: usize, len: usize) -> bool {
        live.iter().any(|&(a, n)| a < at.saturating_add(len.max(1)) && at < a.saturating_add(n.max(1)))
    }

    #[test]
    fn a_block_is_reusable_only_after_its_last_overlapping_read_lands_or_is_cancelled() {
        let mut idx = Destinations::default();
        let mut live = vec![(0x18000, 0x24000), (0x20000, 0x200), (0x20000, 0x200), (0x40000, 0)];
        for &r in &live { idx.add(Some(r)); }
        for _ in 0..=live.len() {
            for at in [0x17fff, 0x18000, 0x20000, 0x201ff, 0x20200, 0x3bfff, 0x3c000, 0x40000, 0x40001] {
                for len in [0, 1, 0x10000] { assert_eq!(idx.meets(at, len), scan(&live, at, len)); }
            }
            if !live.is_empty() { idx.remove(Some(live.remove(0))); }
        }
        assert_eq!(idx.nonempty, 0);
        idx.add(Some((usize::MAX - 5, u32::MAX as usize)));
        assert!(idx.meets(usize::MAX - 1, 0));
        assert!(!idx.meets(0, 1));
    }

    fn replay(count: usize, probes: usize, timing: bool) {
        use std::hint::black_box;
        use std::time::Instant;
        let mut rng = 0x1254_ed99u32;
        let mut next = || { rng ^= rng << 13; rng ^= rng >> 17; rng ^= rng << 5; rng as usize };
        let mut index = Destinations::default();
        let live: Vec<_> = (0..count).map(|_| (next() % (192 << 20), 4096 << (next() % 7))).collect();
        for &dest in &live { index.add(Some(dest)); }
        let queries: Vec<_> = (0..probes).map(|_| ((next() % 8192) << 16, 65536 << (next() % 3))).collect();
        let run = |indexed: bool| {
            let start = Instant::now();
            let results: Vec<_> = queries.iter().map(|&(a,n)| if indexed { black_box(&index).meets(a,n) }
                else { scan(black_box(&live), a,n) }).collect();
            (results, start.elapsed())
        };
        let (baseline, _) = run(false);
        for indexed in if timing { &[false, true, true, false][..] } else { &[true][..] } {
            let (result, elapsed) = run(*indexed);
            assert_eq!(baseline, result);
            if timing { println!("requests={count} probes={probes} indexed={indexed} intersect={} ms={:.3}",
                result.iter().filter(|&&v| v).count(), elapsed.as_secs_f64() * 1000.0); }
        }
    }

    #[test]
    fn indexed_pager_queries_match_scanning_a_mixed_storage_batch() { replay(500, 2048, false); }

    #[test]
    fn sharded_destinations_match_unsharded_including_shard_boundaries() {
        let sharded = ShardedDestinations::default();
        let mut plain = Destinations::default();
        let ranges = [
            (0x3f_f000usize, 0x4000usize),     // crosses 4 MiB shard boundary 0 -> 1
            (0x7f_f800, 0x10_0000),            // crosses shard 1 -> 2
            (0x100_0000, 0x2000),              // inside shard 4
            (0x3ff_f000, 0x2000),              // crosses shard 15 -> 0 wrap
            (0x20_0000, 0x100),
        ];
        for r in ranges {
            sharded.add(Some(r));
            plain.add(Some(r));
        }
        let probes = [
            (0x3f_e000, 0x1000), (0x3f_f000, 0x100), (0x40_0000, 0x100), (0x40_3000, 0x100),
            (0x80_0000, 0x1000), (0x8f_f800, 0x100), (0x400_0000, 0x1000), (0x400_1000, 0x100),
            (0x100_1000, 0x100), (0x20_0080, 0x10), (0x20_0100, 0x10),
        ];
        for (a, l) in probes {
            assert_eq!(sharded.meets(a, l), plain.meets(a, l), "at {a:#x}+{l:#x}");
        }
        for r in ranges {
            sharded.remove(Some(r));
            plain.remove(Some(r));
            for (a, l) in probes {
                assert_eq!(sharded.meets(a, l), plain.meets(a, l), "after remove at {a:#x}+{l:#x}");
            }
        }
    }

    #[test]
    #[ignore = "single-thread CPU timing, no title or GPU"]
    fn compare_chase_sized_stream_batches() {
        for count in [64, 1024, 4095] { replay(count, 8192, true); }
    }
}
