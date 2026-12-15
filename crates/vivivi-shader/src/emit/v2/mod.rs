//! Translator v2: the per-lane model (`E:\victory-agents\native\v2-architecture.md`).
//!
//! One host thread is one console lane. A lane mask (VCC, a compare's result, a saved EXEC) is, in each
//! lane, that lane's own bit (`i1`); EXEC is the bit "this lane is active". The console's control flow is
//! kept, each branch on a mask taken by the lane's own bit, each branch on a scalar by that (uniform)
//! value. The values of the instructions come from the semantics library both translators share
//! ([`super::sem`]), so v2 and today's lowering agree on every value by construction.
//!
//! v2 runs only where `VIVIVI_SHADER_V2` asks for it and every rule here accepts the program; any
//! refusal (a named reason) leaves today's translation unchanged.
//!
//! Stage S1 (now): compute programs without lane operations.
//! To do before play (S5): the choice must enter the program's rules digest (the cache key), so turning
//! v2 on retranslates only the programs it takes.

use super::lower::{Lowered, Parts};
use std::cell::Cell;

/// Why v2 left a program to today's lowering, and the console byte offset it stopped at (0: the
/// program as a whole).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refusal {
    pub reason: &'static str,
    pub at: usize,
}

thread_local! {
    static LAST: Cell<Option<Result<(), Refusal>>> = const { Cell::new(None) };
    /// What the lowering adds to a refusal for the log ([`detail`]).
    static DETAIL: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// Adds `what` to the log line of this program's refusal (only made where `VIVIVI_SHADER_V2_LOG` is set).
pub(super) fn detail(what: impl FnOnce() -> String) {
    if log_path().is_some() {
        let w = what();
        DETAIL.with(|d| {
            let mut d = d.borrow_mut();
            if d.len() < 400 {
                d.push_str(" | ");
                d.push_str(&w);
            }
        });
    }
}

fn log_path() -> Option<&'static String> {
    static PATH: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    PATH.get_or_init(|| std::env::var("VIVIVI_SHADER_V2_LOG").ok().filter(|p| !p.is_empty())).as_ref()
}

/// What v2 did with the last program emitted on this thread: `None` when it was not asked to,
/// `Some(Ok(()))` when it took the program, `Some(Err(r))` when it refused it. Taken once.
pub fn last() -> Option<Result<(), Refusal>> {
    LAST.take()
}

/// `VIVIVI_SHADER_V2=auto` (stage 5): v2 and the exact switches that go with it on for every program
/// ([`auto_on`]), less the per-program exceptions of [`AUTO_OFF`] (the static measures chose another set).
pub fn auto() -> bool {
    static A: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *A.get_or_init(|| setting().is_some_and(|v| v.eq_ignore_ascii_case("auto")))
}

/// `VIVIVI_SHADER_V2`'s value as v2 reads it: `None` where v2 is off (`0`, `off` or `false`); unset or empty
/// means `auto`, v2's default since 13 Dec (the user's choice, after the in-game check: same pictures, same
/// card time, translation 3.8 times faster).
fn setting() -> Option<String> {
    let v = std::env::var("VIVIVI_SHADER_V2").unwrap_or_default();
    let v = v.trim();
    if v.is_empty() {
        return Some("auto".to_owned());
    }
    if v == "0" || v.eq_ignore_ascii_case("off") || v.eq_ignore_ascii_case("false") {
        return None;
    }
    Some(v.to_owned())
}

/// The parts of the auto set, as bits of [`AUTO_OFF`].
pub mod part {
    pub const V2: u8 = 1;
    pub const NOCLAMP: u8 = 2;
    /// (not in the auto set since 13 Dec: not exact inside real programs; the bit is kept for the table's layout)
    pub const F16_NATIVE: u8 = 4;
    pub const BIT_LOOPS: u8 = 8;
    pub const LIMIT_LEAVES: u8 = 16;
    pub const HANDLES_ONCE: u8 = 32;
}

/// Per-program exceptions of the auto set: (program hash, parts turned off). Chosen per program by the
/// static measures (shtune: waves a SIMD holds, then scratch, then instructions; RGA gfx1030).
/// (13 Dec, shtune v2tune1 over the 55 heavy programs, with bit-walk loops and loop exits at the limit on: 49 keep the
/// whole set; these lose waves or gain scratch with a part of it.)
pub const AUTO_OFF: &[(u64, u8)] = &[
    (0x6697_dff1_5287_e544, part::V2 | part::NOCLAMP),
    (0x776d_835d_a5ff_a646, part::V2),
    (0xa0a6_aca8_ba3e_c7b4, part::V2),
    (0xa47d_0bb7_c7e1_e8ca, part::V2 | part::NOCLAMP),
    (0xa9a0_b814_cd93_8ec0, part::NOCLAMP),
    (0xe71c_92f2_a86c_8760, part::V2 | part::NOCLAMP),
];

/// Whether part `p` of the auto set is on for the program being translated ([`super::by_hash::current_hash`]).
pub fn auto_on(p: u8) -> bool {
    if !auto() {
        return false;
    }
    let h = super::by_hash::current_hash();
    !AUTO_OFF.iter().any(|&(q, off)| q == h && off & p != 0)
}

/// `VIVIVI_SHADER_V2` ([`setting`]): `0`/`off` off; `1` (or `all`) every program; unset or `auto` every program but those
/// [`AUTO_OFF`] takes v2 away from; otherwise the programs whose 16-hex-digit hashes it lists
/// (separated by commas or spaces).
fn wanted(hash: u64) -> bool {
    if auto() {
        return !AUTO_OFF.iter().any(|&(q, off)| q == hash && off & part::V2 != 0);
    }
    static SET: std::sync::OnceLock<Option<Vec<u64>>> = std::sync::OnceLock::new();
    let set = SET.get_or_init(|| {
        let v = setting()?;
        let v = v.as_str();
        if v == "1" || v.eq_ignore_ascii_case("all") {
            return Some(Vec::new());
        }
        Some(
            v.split([',', ' ', ';'])
                .filter_map(|h| u64::from_str_radix(h.trim(), 16).ok())
                .collect(),
        )
    });
    match set {
        None => false,
        Some(list) => list.is_empty() || list.contains(&hash),
    }
}

/// Today's emission asks here first: v2's lowering of the program where it is wanted and takes it.
pub(super) fn try_lower(parts: &Parts, hash: u64) -> Option<Lowered> {
    if !wanted(hash) {
        LAST.set(None);
        return None;
    }
    DETAIL.with(|d| d.borrow_mut().clear());
    let r = lower(parts);
    log(hash, parts, r.as_ref().map(|_| ()).map_err(|r| *r));
    match r {
        Ok(l) => {
            LAST.set(Some(Ok(())));
            Some(l)
        }
        Err(r) => {
            LAST.set(Some(Err(r)));
            None
        }
    }
}

/// `VIVIVI_SHADER_V2_LOG=<path>` (measuring, off by default): one line per program v2 was asked to
/// take, `<hash> <stage> taken` or `<hash> <stage> refused @<offset> <reason>`, appended to
/// `<path>.<process id>`.
fn log(hash: u64, parts: &Parts, r: Result<(), Refusal>) {
    let Some(path) = log_path() else {
        return;
    };
    let stage = format!("{:?}", parts.native.stage);
    let detail = DETAIL.with(|d| std::mem::take(&mut *d.borrow_mut()));
    let line = match r {
        Ok(()) => format!("{hash:016x} {stage} taken{detail}\n"),
        Err(r) => format!("{hash:016x} {stage} refused @{:#x} {}{detail}\n", r.at, r.reason),
    };
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(format!("{path}.{}", std::process::id()))
    {
        let _ = f.write_all(line.as_bytes());
    }
}

/// `VIVIVI_SHADER_V2_STAGES` (default `cs,ps,vs`, each checked on the card against today's translation, 13 Dec):
/// the stages v2 is tried on, of `cs`, `ps`, `vs`, `ms` (mesh: no card check yet).
fn stage_wanted(stage: crate::native::HwStage) -> bool {
    use crate::native::HwStage;
    static S: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let s = S.get_or_init(|| std::env::var("VIVIVI_SHADER_V2_STAGES").unwrap_or_else(|_| "cs,ps,vs".into()).to_ascii_lowercase());
    let name = match stage {
        HwStage::Cs => "cs",
        HwStage::Ps => "ps",
        HwStage::Vs => "vs",
        HwStage::Ms => "ms",
        _ => return false,
    };
    s.split([',', ' ']).any(|p| p.trim() == name)
}

/// The lane model runs inside the shared lowering ([`super::lower::with_v2`]): the structurisation
/// still decides which way each lane goes and which instructions need a guard; v2 makes the lane
/// masks, EXEC, the guards and the branch conditions as each lane's own bit, as the program makes
/// them, where today's lowering rebuilds them from the structurisation's table of lane conditions.
fn lower(parts: &Parts) -> Result<Lowered, Refusal> {
    if !stage_wanted(parts.native.stage) {
        return Err(Refusal { reason: "v2: a stage v2 does not take yet", at: 0 });
    }
    // (Until 13 Dec v2 first asked today's lowering to take the same form: a second lowering of every
    // program, removed at the user's word to halve the translation time with v2 on.)
    super::lower::with_v2(|| super::lower::lower(parts)).map_err(|e| match e {
        crate::ShaderError::Unsupported { offset, what } => Refusal { reason: what, at: offset },
        _ => Refusal { reason: "v2: another error", at: 0 },
    })
}

/// The part of the shader cache key that stands for v2's settings ([`super::key::active`]): `None` where
/// v2 is off ([`setting`]); else a number made of its value and of the stage and debugging
/// switches (FNV-1a), which changes with any of them.
pub(super) fn key_part() -> Option<u32> {
    let v = setting()?;
    let mut text = format!("v2={v}");
    for name in [
        "VIVIVI_SHADER_V2_STAGES",
        "VIVIVI_SHADER_V2_HANDLES",
        "VIVIVI_SHADER_V2_DEBUG",
        "VIVIVI_SHADER_V2_DEBUG_EXITS",
        "VIVIVI_SHADER_V2_DEBUG_MASKS",
    ] {
        if let Ok(x) = std::env::var(name) {
            text.push_str(&format!(";{name}={x}"));
        }
    }
    // (a revision raised by hand for a change to what v2 makes)
    text.push_str(";revision=4");
    if auto() {
        for (h, off) in AUTO_OFF {
            text.push_str(&format!(";{h:016x}:{off}"));
        }
    }
    let mut h: u32 = 0x811c_9dc5;
    for b in text.bytes() {
        h = (h ^ u32::from(b)).wrapping_mul(0x0100_0193);
    }
    Some(h)
}
