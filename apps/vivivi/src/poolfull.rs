//! Turns the title's element-pool-full `int3` trap (title+0xC32642, inside
//! title+0xC32580) into its existing empty return (0), counting empty takes
//! at powers of two (1, 2, 4, 8, ...).
//!
//! Every caller already checks for 0 (`+0x665418`, `+0x6655F4`, `+0x1BD8CCD`,
//! `+0x549D228`, and `+0x1BD8C90`'s caller `+0x1BD8C2A`).
//!
//! Env var: `VIVIVI_POOLFULL_GUARD` (default ON; `0`/`off`/`false`/`no` disables).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

const TITLE_IMAGE_BLAKE3: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

const TAKE_RVA: usize = 0xC3_2580;
const TAKE_ENTRY: [u8; 8] = [0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53];

const TRAP_RVA: usize = 0xC3_263B;
const TRAP_OLD: [u8; 10] = [0x31, 0xFF, 0xE9, 0xA6, 0x00, 0x00, 0x00, 0xCC, 0x31, 0xFF];
const TRAP_NEW: [u8; 10] = [0x31, 0xFF, 0xE9, 0xA6, 0x00, 0x00, 0x00, 0xEB, 0xF7, 0xCC];

const POOL_RVA: usize = 0xA9E_C960;
const STORAGE_AT: usize = 0x0;
const COUNT_AT: usize = 0xC;
const IN_USE_AT: usize = 0x10;
const HEAD_AT: usize = 0x20;
const EMPTY_HEAD: u32 = 0x1_FFFE;

static BASE: OnceLock<usize> = OnceLock::new();
static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
static EMPTY_TAKES: AtomicU64 = AtomicU64::new(0);

type Take = extern "system" fn(u32, usize, *const usize, usize, u32) -> usize;

fn env_default_on(name: &str) -> bool {
    !matches!(
        std::env::var(name).ok().as_deref().map(str::trim).map(str::to_ascii_lowercase).as_deref(),
        Some("0" | "false" | "off" | "no")
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Header {
    storage: usize,
    count: u32,
    in_use: u32,
    head: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Why {
    Full { count: u32, in_use: u32 },
    Unbacked { count: u32 },
}

impl Why {
    fn of(h: Header, empty: u32) -> Option<Self> {
        if h.storage == 0 {
            Some(Self::Unbacked { count: h.count })
        } else if h.head == empty {
            Some(Self::Full { count: h.count, in_use: h.in_use })
        } else {
            None
        }
    }

    fn text(self) -> String {
        match self {
            Self::Full { count, in_use } => format!("every element taken ({in_use} in use of {count})"),
            Self::Unbacked { count } => format!("the pool's storage for {count} elements was never made"),
        }
    }
}

fn said(n: u64) -> bool {
    n.is_power_of_two()
}

unsafe fn header(global: usize) -> Option<Header> {
    let pool = unsafe { (global as *const usize).read_volatile() };
    if pool == 0 {
        return None;
    }
    let u32_at = |offset: usize| unsafe { ((pool + offset) as *const u32).read_volatile() };
    Some(Header {
        storage: unsafe { ((pool + STORAGE_AT) as *const usize).read_volatile() },
        count: u32_at(COUNT_AT),
        in_use: u32_at(IN_USE_AT),
        head: u32_at(HEAD_AT),
    })
}

fn note_empty() {
    let Some(&base) = BASE.get() else { return };
    let Some(h) = (unsafe { header(base + POOL_RVA) }) else { return };
    let Some(why) = Why::of(h, EMPTY_HEAD) else { return };
    let n = EMPTY_TAKES.fetch_add(1, Ordering::Relaxed) + 1;
    if said(n) {
        tracing::warn!(
            "poolfull: take from pool title+{POOL_RVA:#x} returned empty instead of trapping at title+{:#x}: {}; {n} so far",
            TRAP_RVA + 7,
            why.text(),
        );
    }
}

extern "system" fn take(kind: u32, source: usize, key: *const usize, flag: usize, extra: u32) -> usize {
    let original: Take = unsafe { std::mem::transmute(ORIGINAL.load(Ordering::Acquire)) };
    let got = original(kind, source, key, flag, extra);
    if got == 0 && !key.is_null() && unsafe { key.read() } != 0 {
        note_empty();
    }
    got
}

#[derive(Debug, PartialEq, Eq)]
enum Placed {
    Nothing(String),
    TrapOnly(String),
    TrapAndCount,
}

fn place(
    take_bytes: &[u8],
    trap_bytes: &[u8],
    publish: impl FnOnce(),
    turn_trap: impl FnOnce() -> Result<(), String>,
    detour_take: impl FnOnce() -> Result<(), String>,
) -> Placed {
    if take_bytes != TAKE_ENTRY {
        return Placed::Nothing(format!("title+{TAKE_RVA:#x} (take) byte mismatch"));
    }
    if trap_bytes != TRAP_OLD {
        return Placed::Nothing(format!("title+{TRAP_RVA:#x} (trap) byte mismatch"));
    }
    publish();
    if let Err(e) = turn_trap() {
        return Placed::Nothing(format!("trap at title+{:#x} not patched: {e}", TRAP_RVA + 7));
    }
    match detour_take() {
        Ok(()) => Placed::TrapAndCount,
        Err(e) => Placed::TrapOnly(format!("take at title+{TAKE_RVA:#x} not detoured: {e}")),
    }
}

pub fn install(blake3_hex: &str, base: usize) {
    if !env_default_on("VIVIVI_POOLFULL_GUARD") {
        tracing::info!("poolfull: disabled (VIVIVI_POOLFULL_GUARD=0)");
        return;
    }
    if blake3_hex != TITLE_IMAGE_BLAKE3 {
        tracing::debug!("poolfull: unknown title build; skipped");
        return;
    }
    let take_bytes = unsafe { std::slice::from_raw_parts((base + TAKE_RVA) as *const u8, TAKE_ENTRY.len()) };
    let trap_bytes = unsafe { std::slice::from_raw_parts((base + TRAP_RVA) as *const u8, TRAP_OLD.len()) };
    let placed = place(
        take_bytes,
        trap_bytes,
        || {
            let _ = BASE.set(base);
        },
        || unsafe { vivivi_loader::patch(base + TRAP_RVA, &TRAP_OLD, &TRAP_NEW) }.map_err(|e| e.to_string()),
        || {
            unsafe { vivivi_loader::detour(base + TAKE_RVA, &TAKE_ENTRY, &[], take as *const () as usize, &ORIGINAL) }
                .map_err(|e| e.to_string())
        },
    );
    match placed {
        Placed::TrapAndCount => tracing::info!(
            "poolfull: empty return installed at title+{:#x} with counter (VIVIVI_POOLFULL_GUARD=1)",
            TRAP_RVA + 7
        ),
        Placed::TrapOnly(why) => tracing::warn!(
            "poolfull: empty return installed at title+{:#x} without counter ({why})",
            TRAP_RVA + 7
        ),
        Placed::Nothing(why) => tracing::warn!("poolfull: skipped ({why})"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn said_at_powers_of_two() {
        let out: Vec<u64> = (1..=32).filter(|&n| said(n)).collect();
        assert_eq!(out, [1, 2, 4, 8, 16, 32]);
        assert!(!said(0));
    }

    #[test]
    fn why_classification() {
        let h = Header { storage: 0x1000, count: 8, in_use: 8, head: EMPTY_HEAD };
        assert_eq!(Why::of(h, EMPTY_HEAD), Some(Why::Full { count: 8, in_use: 8 }));
        assert_eq!(Why::of(Header { storage: 0, ..h }, EMPTY_HEAD), Some(Why::Unbacked { count: 8 }));
        assert_eq!(Why::of(Header { head: 2, ..h }, EMPTY_HEAD), None);
    }

    #[test]
    fn place_verifies_bytes_and_orders_publish_trap_detour() {
        let steps = std::cell::RefCell::new(Vec::new());
        let p = place(
            &TAKE_ENTRY,
            &TRAP_OLD,
            || steps.borrow_mut().push("publish"),
            || {
                steps.borrow_mut().push("trap");
                Ok(())
            },
            || {
                steps.borrow_mut().push("detour");
                Ok(())
            },
        );
        assert_eq!(p, Placed::TrapAndCount);
        assert_eq!(*steps.borrow(), ["publish", "trap", "detour"]);

        let mut bad_trap = TRAP_OLD;
        bad_trap[7] = 0x90;
        assert!(matches!(place(&TAKE_ENTRY, &bad_trap, || {}, || Ok(()), || Ok(())), Placed::Nothing(_)));
    }
}
