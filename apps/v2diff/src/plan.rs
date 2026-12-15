//! What a console program reads and writes through its root parameters, from
//! the console program itself (shared by both translations under test): for
//! each descriptor table, what kind of view each entry must show (buffer:
//! raw, structured or typed; texture and its dimension; read or written;
//! atomics; constants; samplers). The synthetic world (`world.rs`) is built
//! from this, so both sides get the same views in the same slots.

use std::collections::BTreeMap;

use vivivi_shader::dxbc::{Container, FourCC};
use vivivi_shader::gfx10::Fields;
use vivivi_shader::native::{HwStage, NativeProgram, ResourceType, RootType, StageIo};
use vivivi_shader::resource::{self, Role, Source};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Buf {
    Raw,
    Structured(u32),
    Typed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    /// Constants read by `s_buffer_load` (a raw view whose bytes hold them).
    Constants,
    Buffer { kind: Buf, uav: bool, atomic: bool },
    /// MIMG `dim`: 0 1D, 1 2D, 2 3D, 3 cube, 4 1D array, 5 2D array, 6 2D MSAA, 7 2D MSAA array.
    Texture { dim: u8, uav: bool, atomic: bool, compare: bool, wide_atomic: bool },
    Sampler { compare: bool },
}

impl Entry {
    /// Merges two uses of one entry (the stronger need wins).
    fn merge(self, o: Entry) -> Entry {
        use Entry::*;
        match (self, o) {
            (Buffer { kind: a, uav: ua, atomic: aa }, Buffer { kind: b, uav: ub, atomic: ab }) => Buffer {
                kind: match (a, b) {
                    (Buf::Typed, _) | (_, Buf::Typed) => Buf::Typed,
                    (Buf::Structured(s), _) | (_, Buf::Structured(s)) => Buf::Structured(s),
                    _ => Buf::Raw,
                },
                uav: ua || ub,
                atomic: aa || ab,
            },
            (Texture { dim, uav: ua, atomic: aa, compare: ca, wide_atomic: wa }, Texture { uav: ub, atomic: ab, compare: cb, wide_atomic: wb, .. }) => {
                Texture { dim, uav: ua || ub, atomic: aa || ab, compare: ca || cb, wide_atomic: wa || wb }
            }
            (Sampler { compare: a }, Sampler { compare: b }) => Sampler { compare: a || b },
            (Constants, b @ Buffer { .. }) | (b @ Buffer { .. }, Constants) => b,
            (a, _) => a,
        }
    }
}

/// One descriptor table root parameter.
#[derive(Debug, Clone, Default)]
pub struct Table {
    /// Root parameter index (what `UserData::slot` names).
    pub slot: u8,
    pub user_data: u8,
    pub sampler: bool,
    /// By entry (32 bytes a view, 16 a sampler): what it must show.
    pub entries: BTreeMap<u32, Entry>,
    /// Entries reached at an index the code computes: the kind spreads over
    /// the next [`SPREAD`] entries that have none.
    pub dynamic: Vec<u32>,
    /// The instructions that read each entry (for reports).
    pub uses: BTreeMap<u32, Vec<String>>,
}

pub const SPREAD: u32 = 32;

#[derive(Debug, Clone)]
pub struct Plan {
    pub stage: HwStage,
    pub threads: [u32; 3],
    pub tables: Vec<Table>,
    /// Root descriptors (root CBV/SRV/UAV) by root parameter index: written?
    pub root_views: BTreeMap<u8, bool>,
    /// Why the program cannot be tested yet, if it cannot.
    pub untestable: Option<String>,
    /// What every descriptor the program reads from the view heap at an index it computes
    /// (a `ResourceHeap` parameter) is, when they agree: the world fills the title's first
    /// slots with such views (`HEAP_FILL`); `None` leaves them null.
    pub heap_fill: Option<Entry>,
    pub heap_uses: Vec<Entry>,
    /// A resource descriptor that traces to neither a table nor the heap parameter
    /// (picked per lane from memory, say): it may index the heap too, so no fill.
    heap_unsure: bool,
    pub notes: Vec<String>,
}

/// The console program of a container (the first vertex, pixel, compute or
/// mesh program in it).
pub fn native_of(container: &[u8]) -> Result<NativeProgram, String> {
    let c = Container::parse(container).map_err(|e| e.to_string())?;
    let dxil = c.part(FourCC::DXIL).ok_or("no DXIL part")?;
    vivivi_shader::native_programs(dxil.data)
        .map_err(|e| e.to_string())?
        .into_iter()
        .find(|p| matches!(p.stage, HwStage::Vs | HwStage::Ps | HwStage::Cs | HwStage::Ms))
        .ok_or_else(|| "no vertex, pixel, compute or mesh program".to_owned())
}

pub fn plan(container: &[u8]) -> Result<Plan, String> {
    let native = native_of(container)?;
    let threads = match &native.io {
        StageIo::Cs(c) => c.threads,
        StageIo::Ms(m) => [m.threads, 1, 1],
        _ => [1, 1, 1],
    };
    let p = vivivi_shader::spill::build(&native).map_err(|e| e.to_string())?;
    let st = vivivi_shader::structure::structure(&p);
    let res = resource::track(&p, &native.layout, native.stage, st.as_ref().ok()).map_err(|e| e.to_string())?;
    let mut plan = Plan {
        stage: native.stage,
        threads,
        tables: Vec::new(),
        root_views: BTreeMap::new(),
        untestable: None,
        heap_fill: None,
        heap_uses: Vec::new(),
        heap_unsure: false,
        notes: Vec::new(),
    };
    for rp in &native.layout {
        match rp.root {
            RootType::Table => {
                let sampler = native
                    .used
                    .iter()
                    .any(|u| u.root == RootType::Table && u.user_data == rp.user_data && u.kind == ResourceType::Sampler);
                if !plan.tables.iter().any(|t| t.slot == rp.slot) {
                    plan.tables.push(Table { slot: rp.slot, user_data: rp.user_data, sampler, ..Table::default() });
                }
            }
            RootType::Descriptor => {
                let uav = native.used.iter().any(|u| u.user_data == rp.user_data && u.kind == ResourceType::Uav);
                plan.root_views.insert(rp.slot, uav);
            }
            _ => {}
        }
    }
    if !res.bvh.is_empty() {
        plan.untestable = Some("ray-tracing node tests (image_bvh_intersect_ray)".into());
    }
    if std::env::var_os("V2DIFF_PLAN_DEBUG").is_some() {
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for d in &res.descriptors {
            if let Some(i) = p.blocks.get(d.site.0).and_then(|b| b.insts.get(d.site.1)) {
                *seen.entry(format!("{} {:?}", i.name(), d.role)).or_default() += 1;
            }
        }
        let stores = p.blocks.iter().flat_map(|b| &b.insts).filter(|i| i.name().contains("store") || i.name().contains("atomic")).count();
        plan.notes.push(format!("descriptors by instruction: {seen:?}; store/atomic instructions in the program: {stores}"));
    }
    for d in &res.descriptors {
        let Some(inst) = p.blocks.get(d.site.0).and_then(|b| b.insts.get(d.site.1)) else { continue };
        let name = inst.name();
        let entry = match (d.role, &inst.fields) {
            (Role::Sampler, _) => Entry::Sampler { compare: name.contains("_c") },
            (Role::Resource, Fields::Image { dim, dmask, .. }) => {
                let store = name.starts_with("image_store");
                let atomic = name.starts_with("image_atomic");
                // 64-bit atomics move two dwords (four for a compare-swap).
                let wide = atomic && if name.contains("cmpswap") { *dmask == 0xF } else { *dmask == 0x3 };
                Entry::Texture {
                    dim: *dim & 7,
                    uav: store || atomic,
                    atomic,
                    compare: name.contains("_c"),
                    wide_atomic: wide,
                }
            }
            (Role::Resource, Fields::Buffer { idxen, format, .. }) => {
                let store = name.starts_with("buffer_store") || name.starts_with("tbuffer_store");
                let atomic = name.starts_with("buffer_atomic");
                let typed = format.is_some() || name.contains("_format_");
                Entry::Buffer {
                    kind: if typed {
                        Buf::Typed
                    } else if *idxen {
                        Buf::Structured(0)
                    } else {
                        Buf::Raw
                    },
                    uav: store || atomic,
                    atomic,
                }
            }
            (Role::Resource, Fields::Smem { .. }) => Entry::Constants,
            (r, f) => {
                plan.notes.push(format!("{name} at {:?}: role {r:?}, fields {}", d.site, format!("{f:?}").chars().take(40).collect::<String>()));
                continue;
            }
        };
        for leaf in d.source.leaves() {
            let (Source::Loaded { load, first } | Source::Fetched { load, first }) = leaf else {
                if !matches!(entry, Entry::Sampler { .. } | Entry::Constants) && !matches!(leaf, Source::Constant(_)) {
                    plan.heap_unsure = true;
                }
                plan.notes.push(format!("{name} at {:?}: a descriptor {}", d.site, match leaf {
                    Source::Built { .. } => "built around a root view".to_owned(),
                    Source::Constant(_) => "fixed in the code".to_owned(),
                    o => format!("{o:?}").chars().take(60).collect(),
                }));
                continue;
            };
            let Some((_, a)) = res.scalar.iter().find(|(s, _)| s == load) else {
                if !matches!(entry, Entry::Sampler { .. } | Entry::Constants) && !matches!(leaf, Source::Constant(_)) {
                    plan.heap_unsure = true;
                }
                plan.notes.push(format!("{name} at {:?}: no address for its load", d.site));
                continue;
            };
            let Some(rp) = native.layout.get(a.param) else {
                if !matches!(entry, Entry::Sampler { .. } | Entry::Constants) && !matches!(leaf, Source::Constant(_)) {
                    plan.heap_unsure = true;
                }
                plan.notes.push(format!("{name} at {:?}: loaded from param {} (code or memory)", d.site, a.param));
                continue;
            };
            if rp.root == RootType::ResourceHeap && !matches!(entry, Entry::Sampler { .. }) {
                plan.heap_uses.push(entry);
                continue;
            }
            if rp.root != RootType::Table {
                plan.notes.push(format!("{name} at {:?}: loaded from a {:?} parameter", d.site, rp.root));
                continue;
            }
            let byte = a.offset.wrapping_add(u32::from(*first) * 4);
            let sampler = matches!(entry, Entry::Sampler { .. });
            let index = byte / if sampler { 16 } else { 32 };
            let dword = byte / 4;
            let used = native
                .used
                .iter()
                .filter(|u| u.root == RootType::Table && u.user_data == rp.user_data && u.table_offset_dwords <= dword)
                .max_by_key(|u| u.table_offset_dwords);
            let mut e = entry;
            // Read or written as the code does (the translation reads a view the program
            // never writes as a shader resource, whatever the title's view is).
            if let Some(u) = used {
                if let Entry::Buffer { kind: Buf::Structured(s), .. } = &mut e {
                    *s = u.stride.max(4);
                }
            }
            if let Entry::Buffer { kind: Buf::Structured(s), .. } = &mut e
                && *s == 0
            {
                *s = 16;
            }
            let Some(t) = plan.tables.iter_mut().find(|t| t.slot == rp.slot) else { continue };
            if let Some(old) = t.entries.get(&index)
                && std::mem::discriminant(old) != std::mem::discriminant(&e)
            {
                plan.notes.push(format!("table {} entry {index}: {old:?} and {e:?} (site {:?} {name})", t.slot, d.site));
            }
            let u = t.uses.entry(index).or_default();
            let tag = format!("{name}{}", if a.dynamic.is_some() { "(dyn)" } else { "" });
            if !u.contains(&tag) {
                u.push(tag);
            }
            let merged = t.entries.get(&index).map_or(e, |old| old.merge(e));
            t.entries.insert(index, merged);
            if a.dynamic.is_some() && !t.dynamic.contains(&index) {
                t.dynamic.push(index);
            }
        }
    }
    for t in &mut plan.tables {
        for &d in &t.dynamic.clone() {
            let Some(&kind) = t.entries.get(&d) else { continue };
            for k in d + 1..d + SPREAD {
                t.entries.entry(k).or_insert(kind);
            }
        }
    }
    if let Some((&first, rest)) = plan.heap_uses.split_first() {
        let same = rest.iter().all(|e| match (first, e) {
            (Entry::Texture { dim: a, .. }, Entry::Texture { dim: b, .. }) => a == *b,
            (Entry::Buffer { kind: Buf::Typed, .. }, Entry::Buffer { kind: Buf::Typed, .. }) => true,
            (Entry::Buffer { kind: a, .. }, Entry::Buffer { kind: b, .. }) => a != Buf::Typed && *b != Buf::Typed,
            _ => false,
        });
        if same && !plan.heap_unsure {
            plan.heap_fill = Some(rest.iter().fold(first, |a, &b| a.merge(b)));
        } else {
            plan.notes.push(format!("heap descriptors of mixed kinds {:?}: the title's slots stay null", plan.heap_uses));
        }
    }
    // MSAA textures are not made yet.
    if plan.tables.iter().flat_map(|t| t.entries.values()).any(|e| matches!(e, Entry::Texture { dim: 6 | 7, .. })) {
        plan.untestable.get_or_insert("an MSAA texture".into());
    }
    Ok(plan)
}
