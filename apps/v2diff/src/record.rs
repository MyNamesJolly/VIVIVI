//! A translation as files: `<name>.dxil` (the container) and `<name>.meta`
//! (every other field of the `HostShader`, one line each), or `<name>.err`
//! when the program did not translate. Any build (today's, a switch, v2)
//! writes the same form with `v2diff emit`; `v2diff run` reads two folders.

use std::fmt::Write as _;
use std::path::Path;

use vivivi_shader::emit::{HostShader, StaticSampler, UserData};
use vivivi_shader::native::{HwStage, RootType};
use vivivi_shader::resource::RootIndexedView;

pub fn stage_name(s: HwStage) -> &'static str {
    match s {
        HwStage::Vs => "vertex",
        HwStage::Ps => "pixel",
        HwStage::Cs => "compute",
        HwStage::Ms => "mesh",
        HwStage::Ls => "ls",
        HwStage::Hs => "hs",
        HwStage::Es => "es",
        HwStage::Gs => "gs",
    }
}

fn stage_of(name: &str) -> Option<HwStage> {
    Some(match name {
        "vertex" => HwStage::Vs,
        "pixel" => HwStage::Ps,
        "compute" => HwStage::Cs,
        "mesh" => HwStage::Ms,
        _ => return None,
    })
}

fn root_name(r: RootType) -> String {
    match r {
        RootType::Constants => "C".into(),
        RootType::Descriptor => "D".into(),
        RootType::Table => "T".into(),
        RootType::ImmediateSampler => "I".into(),
        RootType::ResourceHeap => "RH".into(),
        RootType::SamplerHeap => "SH".into(),
        RootType::Other(n) => format!("O{n}"),
    }
}

fn root_of(s: &str) -> Option<RootType> {
    Some(match s {
        "C" => RootType::Constants,
        "D" => RootType::Descriptor,
        "T" => RootType::Table,
        "I" => RootType::ImmediateSampler,
        "RH" => RootType::ResourceHeap,
        "SH" => RootType::SamplerHeap,
        o => RootType::Other(o.strip_prefix('O')?.parse().ok()?),
    })
}

/// The `.meta` text of `s` (all but the DXIL).
pub fn meta(s: &HostShader) -> String {
    let mut t = String::from("v2diff-meta 1\n");
    let _ = writeln!(t, "stage {}", stage_name(s.stage));
    for u in &s.user_data {
        let _ = writeln!(t, "ud {} {} {} {}", u.index, u.slot, root_name(u.root), u.dword);
    }
    for w in &s.samplers {
        let _ = writeln!(t, "sampler {:#x} {:#x} {:#x} {:#x}", w[0], w[1], w[2], w[3]);
    }
    for d in &s.static_samplers {
        let _ = writeln!(
            t,
            "static {} {} {} {} {:#x} {} {} {} {:#x} {:#x}",
            d.filter,
            d.address[0],
            d.address[1],
            d.address[2],
            d.mip_lod_bias.to_bits(),
            d.max_anisotropy,
            d.comparison,
            d.border,
            d.min_lod.to_bits(),
            d.max_lod.to_bits()
        );
    }
    for r in &s.root_cbvs {
        let _ = writeln!(t, "cbv {r}");
    }
    for r in &s.root_srvs {
        let _ = writeln!(t, "srv {r}");
    }
    for r in &s.root_uavs {
        let _ = writeln!(t, "uav {r}");
    }
    for v in &s.root_indexed_views {
        let _ = writeln!(
            t,
            "riv {} {} {} {} {}",
            v.table_slot, v.constant_slot, v.constant_dword, v.byte_offset, v.shift
        );
    }
    for (a, b) in &s.half_views {
        let _ = writeln!(t, "half {a} {b}");
    }
    let _ = writeln!(t, "half_accesses {}", s.half_accesses);
    let _ = writeln!(t, "lds {} {}", s.lds_meetings[0], s.lds_meetings[1]);
    for (a, b, c, d) in &s.constant_reads {
        let _ = writeln!(t, "cread {a} {b} {c} {d}");
    }
    for (a, b) in &s.slot_views {
        let _ = writeln!(t, "slotview {a} {b}");
    }
    t
}

fn num(s: &str) -> Result<u64, String> {
    match s.strip_prefix("0x") {
        Some(h) => u64::from_str_radix(h, 16),
        None => s.parse(),
    }
    .map_err(|e| format!("{s}: {e}"))
}

/// A `HostShader` from its `.meta` text and container.
pub fn parse(text: &str, dxil: Vec<u8>) -> Result<HostShader, String> {
    let mut s = HostShader {
        stage: HwStage::Cs,
        dxil,
        user_data: Vec::new(),
        samplers: Vec::new(),
        static_samplers: Vec::new(),
        root_cbvs: Vec::new(),
        root_srvs: Vec::new(),
        root_uavs: Vec::new(),
        root_indexed_views: Vec::new(),
        half_views: Vec::new(),
        half_accesses: 0,
        lds_meetings: [0; 2],
        constant_reads: Vec::new(),
        slot_views: Vec::new(),
    };
    for line in text.lines().skip(1) {
        let w: Vec<&str> = line.split_whitespace().collect();
        let Some((&k, rest)) = w.split_first() else { continue };
        let n = |i: usize| -> Result<u64, String> { num(rest.get(i).ok_or_else(|| format!("short line: {line}"))?) };
        match k {
            "stage" => s.stage = stage_of(rest.first().copied().unwrap_or("")).ok_or_else(|| format!("stage: {line}"))?,
            "ud" => s.user_data.push(UserData {
                index: n(0)? as u32,
                slot: n(1)? as u8,
                root: root_of(rest.get(2).copied().unwrap_or("")).ok_or_else(|| format!("root: {line}"))?,
                dword: n(3)? as u32,
            }),
            "sampler" => s.samplers.push([n(0)? as u32, n(1)? as u32, n(2)? as u32, n(3)? as u32]),
            "static" => s.static_samplers.push(StaticSampler {
                filter: n(0)? as u32,
                address: [n(1)? as u32, n(2)? as u32, n(3)? as u32],
                mip_lod_bias: f32::from_bits(n(4)? as u32),
                max_anisotropy: n(5)? as u32,
                comparison: n(6)? as u32,
                border: n(7)? as u32,
                min_lod: f32::from_bits(n(8)? as u32),
                max_lod: f32::from_bits(n(9)? as u32),
            }),
            "cbv" => s.root_cbvs.push(n(0)? as u8),
            "srv" => s.root_srvs.push(n(0)? as u8),
            "uav" => s.root_uavs.push(n(0)? as u8),
            "riv" => s.root_indexed_views.push(RootIndexedView {
                table_slot: n(0)? as u8,
                constant_slot: n(1)? as u8,
                constant_dword: n(2)? as u32,
                byte_offset: n(3)? as u32,
                shift: n(4)? as u8,
            }),
            "half" => s.half_views.push((n(0)? as u8, n(1)? as u32)),
            "half_accesses" => s.half_accesses = n(0)? as u32,
            "lds" => s.lds_meetings = [n(0)? as u32, n(1)? as u32],
            "cread" => s.constant_reads.push((n(0)? as u8, n(1)? as u32, n(2)? as u32, n(3)? as u32)),
            "slotview" => s.slot_views.push((n(0)? as u8, n(1)? as u32)),
            _ => {}
        }
    }
    Ok(s)
}

/// What a record folder holds for one program.
pub enum Loaded {
    Shader(HostShader),
    /// The DXIL alone (no `.meta`): it takes the other side's binding.
    Dxil(Vec<u8>),
    Failed(String),
    Missing,
}

pub fn load(dir: &Path, name: &str) -> Loaded {
    let dxil = std::fs::read(dir.join(format!("{name}.dxil")));
    let meta = std::fs::read_to_string(dir.join(format!("{name}.meta")));
    match (dxil, meta) {
        (Ok(d), Ok(m)) => match parse(&m, d) {
            Ok(s) => Loaded::Shader(s),
            Err(e) => Loaded::Failed(format!("unreadable record: {e}")),
        },
        (Ok(d), Err(_)) => Loaded::Dxil(d),
        _ => match std::fs::read_to_string(dir.join(format!("{name}.err"))) {
            Ok(e) => Loaded::Failed(e.trim().to_owned()),
            Err(_) => Loaded::Missing,
        },
    }
}

pub fn save(dir: &Path, name: &str, made: &Result<HostShader, String>) -> std::io::Result<()> {
    match made {
        Ok(s) => {
            std::fs::write(dir.join(format!("{name}.dxil")), &s.dxil)?;
            std::fs::write(dir.join(format!("{name}.meta")), meta(s))
        }
        Err(e) => std::fs::write(dir.join(format!("{name}.err")), e),
    }
}

/// Whether two translations ask the host for the same binding (everything but
/// the DXIL and the log-only counts).
pub fn same_binding(a: &HostShader, b: &HostShader) -> Result<(), String> {
    let strip = |s: &HostShader| {
        let mut m = meta(s);
        m = m.lines().filter(|l| !l.starts_with("half_accesses") && !l.starts_with("lds ") && !l.starts_with("cread ")).collect::<Vec<_>>().join("\n");
        m
    };
    let (ma, mb) = (strip(a), strip(b));
    if ma == mb {
        return Ok(());
    }
    let la: Vec<&str> = ma.lines().collect();
    let lb: Vec<&str> = mb.lines().collect();
    let only_a: Vec<&&str> = la.iter().filter(|l| !lb.contains(l)).take(4).collect();
    let only_b: Vec<&&str> = lb.iter().filter(|l| !la.contains(l)).take(4).collect();
    Err(format!("binding differs: A only {only_a:?}, B only {only_b:?}"))
}
