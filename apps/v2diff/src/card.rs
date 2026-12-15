//! The card side: one device, the host's view heap laid out as the game's
//! (1,000,000 views, the title's slots null up to 606,782, then the title
//! memory view and the loop report), a synthetic world per program and seed,
//! and runs of a translation in it whose writable outputs come back as bytes.

use std::collections::BTreeMap;

use vivivi_shader::emit::host::{Host, SigInfo};
use vivivi_shader::emit::{
    self, HostShader, SLOT_FAULTS, SLOT_MEMORY, SLOT_SHIFTS, SLOT_STRIDES, SLOT_TABLES, USER_GROUP_BASE, USER_MEMORY_BASE,
    USER_QUAD_MASK, USER_VIEW_ADDRESS, USER_VIEW_BIAS, VIEW_INTEGER, VIEW_SIGNED,
};
use vivivi_shader::native::{HwStage, RootType};
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::Interface;

use crate::plan::{Buf, Entry, Plan};
use crate::rng::{self, Mix, Rng};

/// The game's heap (`vivivi-gpu` `descriptor::host::portable_view_limits`).
pub const VIEWS: u32 = 1_000_000;
pub const TITLE_END: u32 = VIEWS - 2 - (1 << 17) - (1 << 18);
/// Where this harness's own views begin (in the game's single-slot region).
const FIRST_SLOT: u32 = TITLE_END + 8;
const SAMPLERS: u32 = 2048;
/// Vertices and instances of a vertex program's draw (points, captured by stream output).
pub const VS_VERTICES: u32 = 192;
pub const VS_INSTANCES: u32 = 2;
/// Title slots a uniform heap fill covers (`Plan::heap_fill`).
const HEAP_FILL: u32 = 4096;
const TABLE_BYTES: u64 = 4096;
const TABLES_BYTES: u64 = 1 << 20;
const STRIDES_BYTES: u64 = 4 << 21;
const MEMDIR_BYTES: u64 = 8 << 21;
pub const RT_SIZE: u32 = 64;

/// What the translations were made under (the emit step sets the same).
pub fn translation_settings() {
    emit::set_host_amd(true);
    emit::set_host_rdna2(true);
    emit::set_host_max_wave(64);
    emit::set_view_heap_limit(VIEWS - 1);
    emit::set_view_title_limit(TITLE_END);
}

fn err(e: windows::core::Error) -> String {
    e.message().to_string()
}

fn transition(r: &ID3D12Resource, from: D3D12_RESOURCE_STATES, to: D3D12_RESOURCE_STATES) -> D3D12_RESOURCE_BARRIER {
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                // SAFETY: a borrowed pointer the barrier never releases.
                pResource: unsafe { std::mem::transmute_copy(r) },
                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: from,
                StateAfter: to,
            }),
        },
    }
}

fn uav_barrier() -> D3D12_RESOURCE_BARRIER {
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            UAV: std::mem::ManuallyDrop::new(D3D12_RESOURCE_UAV_BARRIER { pResource: std::mem::ManuallyDrop::new(None) }),
        },
    }
}

const SRV_STATE: D3D12_RESOURCE_STATES =
    D3D12_RESOURCE_STATES(D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE.0 | D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE.0);

/// How the bytes of a resource are laid out for copies.
#[derive(Clone)]
pub enum Layout {
    Buffer(u64),
    Texture { foot: Vec<D3D12_PLACED_SUBRESOURCE_FOOTPRINT>, rows: Vec<u32>, row_bytes: Vec<u64>, total: u64, texel: u32 },
}

impl Layout {
    pub fn bytes(&self) -> u64 {
        match self {
            Layout::Buffer(n) => *n,
            Layout::Texture { total, .. } => *total,
        }
    }
}

/// A writable thing compared after each run.
pub struct Out {
    pub name: String,
    res: ID3D12Resource,
    upload: Option<ID3D12Resource>,
    readback: ID3D12Resource,
    pub layout: Layout,
    run_state: D3D12_RESOURCE_STATES,
    /// A depth target: cleared, not copied, before a run.
    depth: Option<(f32, u8)>,
    pub init: Vec<u8>,
}

pub struct Card {
    pub host: Host,
    queue: ID3D12CommandQueue,
    alloc: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    fence: ID3D12Fence,
    fence_value: u64,
    heap: ID3D12DescriptorHeap,
    cpu_null: ID3D12DescriptorHeap,
    samplers: ID3D12DescriptorHeap,
    rtv: ID3D12DescriptorHeap,
    dsv: ID3D12DescriptorHeap,
    step: usize,
    sstep: usize,
    rstep: usize,
    /// Staging (upload) copies of the four table buffers the root SRVs show.
    tables: ID3D12Resource,
    shifts: ID3D12Resource,
    memdir: ID3D12Resource,
    strides: ID3D12Resource,
    zeros: ID3D12Resource,
    /// The root SRVs t252..t255 themselves: reserved 4 GiB buffers whose first bytes
    /// are mapped (a root view has no bounds: t252 offsets reach 2 GiB).
    tables_r: ID3D12Resource,
    shifts_r: ID3D12Resource,
    memdir_r: ID3D12Resource,
    strides_r: ID3D12Resource,
    /// Heaps behind the card's own reserved buffers.
    card_heaps: Vec<ID3D12Heap>,
    /// The heaps behind root views' reserved buffers (dropped with the world's buffers).
    root_heaps: std::cell::RefCell<Vec<ID3D12Heap>>,
    /// The world's own slots, made null again after it.
    pub adapter: String,
}

/// One program's world under one seed.
pub struct World {
    keep: Vec<ID3D12Resource>,
    pub outs: Vec<Out>,
    slots: Vec<u32>,
    sampler_slots: Vec<u32>,
    /// Root views by (title root parameter, kind 0 CBV 1 SRV 2 UAV).
    root_views: BTreeMap<(u8, u8), u64>,
    /// User-data values by (root parameter, root type code, dword).
    tables_ud: BTreeMap<u8, u32>,
    seed: u64,
    mix: Mix,
    vertices: Option<(ID3D12Resource, u32, u32)>,
    /// A vertex program's stream-output buffer and its data bytes (the filled-size counter after).
    stream_out: Option<(ID3D12Resource, u32)>,
    rt_formats: Vec<(usize, DXGI_FORMAT)>,
    has_depth: bool,
    stencil: bool,
    pub groups: [u32; 3],
    pub notes: Vec<String>,
}

impl Card {
    pub fn new() -> Result<Card, String> {
        if std::env::var_os("V2DIFF_DRED").is_some() {
            // SAFETY: plain debug-interface calls before the device is made.
            unsafe {
                let mut d: Option<ID3D12DeviceRemovedExtendedDataSettings> = None;
                if D3D12GetDebugInterface(&mut d).is_ok()
                    && let Some(d) = d
                {
                    d.SetAutoBreadcrumbsEnablement(D3D12_DRED_ENABLEMENT_FORCED_ON);
                    d.SetPageFaultEnablement(D3D12_DRED_ENABLEMENT_FORCED_ON);
                }
            }
        }
        if std::env::var_os("V2DIFF_GBV").is_some() {
            // SAFETY: plain debug-interface calls before the device is made.
            unsafe {
                let mut d: Option<ID3D12Debug1> = None;
                if D3D12GetDebugInterface(&mut d).is_ok()
                    && let Some(d) = d
                {
                    d.EnableDebugLayer();
                    d.SetEnableGPUBasedValidation(true);
                }
            }
        }
        let host = Host::new()?;
        let device = host.device.clone();
        // SAFETY: plain D3D12 calls with valid descriptions.
        unsafe {
            let queue: ID3D12CommandQueue = device
                .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_DIRECT, ..Default::default() })
                .map_err(err)?;
            let alloc: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).map_err(err)?;
            let list: ID3D12GraphicsCommandList =
                device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &alloc, None).map_err(err)?;
            list.Close().map_err(err)?;
            let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).map_err(err)?;
            let heap_of = |kind, n, visible: bool| -> Result<ID3D12DescriptorHeap, String> {
                device
                    .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                        Type: kind,
                        NumDescriptors: n,
                        Flags: if visible { D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE } else { D3D12_DESCRIPTOR_HEAP_FLAG_NONE },
                        NodeMask: 0,
                    })
                    .map_err(err)
            };
            let heap = heap_of(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, VIEWS, true)?;
            let cpu_null = heap_of(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, VIEWS, false)?;
            let samplers = heap_of(D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER, SAMPLERS, true)?;
            let rtv = heap_of(D3D12_DESCRIPTOR_HEAP_TYPE_RTV, 8, false)?;
            let dsv = heap_of(D3D12_DESCRIPTOR_HEAP_TYPE_DSV, 1, false)?;
            let step = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) as usize;
            let sstep = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER) as usize;
            let rstep = device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV) as usize;
            // Every slot null: one null view, doubled through the CPU heap, then copied.
            let base = cpu_null.GetCPUDescriptorHandleForHeapStart();
            let null = match std::env::var("V2DIFF_NULL").as_deref() {
                Ok("2d") => D3D12_SHADER_RESOURCE_VIEW_DESC {
                    Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                    ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                    Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                    Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() } },
                },
                Ok("cube") => D3D12_SHADER_RESOURCE_VIEW_DESC {
                    Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                    ViewDimension: D3D12_SRV_DIMENSION_TEXTURECUBE,
                    Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                    Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 { TextureCube: D3D12_TEXCUBE_SRV { MipLevels: 1, ..Default::default() } },
                },
                _ => D3D12_SHADER_RESOURCE_VIEW_DESC {
                    Format: DXGI_FORMAT_R32_TYPELESS,
                    ViewDimension: D3D12_SRV_DIMENSION_BUFFER,
                    Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                    Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                        Buffer: D3D12_BUFFER_SRV { FirstElement: 0, NumElements: 0, StructureByteStride: 0, Flags: D3D12_BUFFER_SRV_FLAG_RAW },
                    },
                },
            };
            device.CreateShaderResourceView(None, Some(&null), base);
            let mut have = 1u32;
            while have < VIEWS {
                let n = have.min(VIEWS - have);
                device.CopyDescriptorsSimple(
                    n,
                    D3D12_CPU_DESCRIPTOR_HANDLE { ptr: base.ptr + have as usize * step },
                    base,
                    D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                );
                have += n;
            }
            device.CopyDescriptorsSimple(VIEWS, heap.GetCPUDescriptorHandleForHeapStart(), base, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV);
            let mut card = Card {
                adapter: String::new(),
                tables: upload(&device, TABLES_BYTES)?,
                shifts: upload(&device, STRIDES_BYTES)?,
                memdir: upload(&device, MEMDIR_BYTES)?,
                strides: upload(&device, STRIDES_BYTES)?,
                zeros: upload(&device, 1 << 16)?,
                tables_r: upload(&device, 256)?,
                shifts_r: upload(&device, 256)?,
                memdir_r: upload(&device, 256)?,
                strides_r: upload(&device, 256)?,
                card_heaps: Vec::new(),
                root_heaps: std::cell::RefCell::new(Vec::new()),
                host,
                queue,
                alloc,
                list,
                fence,
                fence_value: 0,
                heap,
                cpu_null,
                samplers,
                rtv,
                dsv,
                step,
                sstep,
                rstep,
            };
            for r in [&card.tables, &card.shifts, &card.memdir, &card.strides, &card.zeros] {
                write(r, 0, &vec![0u8; r.GetDesc().Width as usize])?;
            }
            for i in 0..SAMPLERS {
                card.sampler(i, &point_sampler());
            }
            card.tables_r = card.root_buffer(TABLES_BYTES)?;
            card.shifts_r = card.root_buffer(STRIDES_BYTES)?;
            card.memdir_r = card.root_buffer(MEMDIR_BYTES)?;
            card.strides_r = card.root_buffer(STRIDES_BYTES)?;
            card.card_heaps = card.root_heaps.borrow_mut().drain(..).collect();
            card.stage_tables(true)?;
            if let Ok(factory) = windows::Win32::Graphics::Dxgi::CreateDXGIFactory2::<windows::Win32::Graphics::Dxgi::IDXGIFactory4>(
                windows::Win32::Graphics::Dxgi::DXGI_CREATE_FACTORY_FLAGS(0),
            ) && let Ok(a) = factory.EnumAdapterByLuid::<windows::Win32::Graphics::Dxgi::IDXGIAdapter1>(device.GetAdapterLuid())
                && let Ok(d) = a.GetDesc1()
            {
                let n = d.Description.iter().position(|&c| c == 0).unwrap_or(d.Description.len());
                card.adapter = String::from_utf16_lossy(&d.Description[..n]);
            }
            Ok(card)
        }
    }

    fn device(&self) -> &ID3D12Device {
        &self.host.device
    }

    fn cpu(&self, slot: u32) -> D3D12_CPU_DESCRIPTOR_HANDLE {
        // SAFETY: a live heap.
        let b = unsafe { self.heap.GetCPUDescriptorHandleForHeapStart() };
        D3D12_CPU_DESCRIPTOR_HANDLE { ptr: b.ptr + slot as usize * self.step }
    }

    fn sampler(&self, slot: u32, d: &D3D12_SAMPLER_DESC) {
        // SAFETY: a live heap and a valid description.
        unsafe {
            let b = self.samplers.GetCPUDescriptorHandleForHeapStart();
            self.device().CreateSampler(d, D3D12_CPU_DESCRIPTOR_HANDLE { ptr: b.ptr + slot as usize * self.sstep });
        }
    }

    fn null_slot(&self, slot: u32) {
        // SAFETY: both heaps live; the CPU heap holds nulls everywhere.
        unsafe {
            let src = self.cpu_null.GetCPUDescriptorHandleForHeapStart();
            self.device().CopyDescriptorsSimple(1, self.cpu(slot), src, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV);
        }
    }

    pub fn device_removed(&self) -> Option<String> {
        // SAFETY: plain queries.
        let e = unsafe { self.device().GetDeviceRemovedReason() }.err()?;
        let mut why = format!("device removed: {}", err(e));
        unsafe {
            if let Ok(dred) = self.device().cast::<ID3D12DeviceRemovedExtendedData>() {
                if let Ok(pf) = dred.GetPageFaultAllocationOutput() {
                    why.push_str(&format!("; page fault at {:#x}", pf.PageFaultVA));
                    for (label, mut n) in [("existing", pf.pHeadExistingAllocationNode), ("freed", pf.pHeadRecentFreedAllocationNode)] {
                        let mut k = 0;
                        while !n.is_null() && k < 8 {
                            let node = &*n;
                            let name = if node.ObjectNameA.is_null() { String::new() } else { std::ffi::CStr::from_ptr(node.ObjectNameA.cast()).to_string_lossy().into_owned() };
                            why.push_str(&format!("; {label} allocation type {} {name}", node.AllocationType.0));
                            n = node.pNext;
                            k += 1;
                        }
                    }
                }
            }
        }
        Some(why)
    }

    /// The debug layer's messages since the last call (with `VIVIVI_D3D12_DEBUG`).
    pub fn debug_messages(&self) -> Vec<String> {
        let mut out = Vec::new();
        let Ok(queue) = self.device().cast::<ID3D12InfoQueue>() else { return out };
        // SAFETY: each message is read into a buffer of the size the queue asks for.
        unsafe {
            for i in 0..queue.GetNumStoredMessages() {
                let mut len = 0usize;
                let _ = queue.GetMessage(i, None, &mut len);
                let mut buffer = vec![0u64; len.div_ceil(8)];
                let m = buffer.as_mut_ptr().cast::<D3D12_MESSAGE>();
                if queue.GetMessage(i, Some(m), &mut len).is_ok() {
                    let m = &*m;
                    let bytes = std::slice::from_raw_parts(m.pDescription, m.DescriptionByteLength.saturating_sub(1));
                    out.push(String::from_utf8_lossy(bytes).into_owned());
                }
            }
            queue.ClearStoredMessages();
        }
        out
    }

    /// Records with `f` into the list and runs it; waits at most `secs`.
    fn submit(&mut self, secs: u64, f: impl FnOnce(&ID3D12GraphicsCommandList) -> Result<(), String>) -> Result<(), String> {
        // SAFETY: the allocator's last list has completed (waited below every time).
        unsafe {
            self.alloc.Reset().map_err(err)?;
            self.list.Reset(&self.alloc, None).map_err(err)?;
            f(&self.list)?;
            let closed = self.list.Close().map_err(err);
            for m in self.debug_messages() {
                eprintln!("d3d12: {m}");
            }
            closed?;
            self.queue.ExecuteCommandLists(&[Some(self.list.cast().map_err(err)?)]);
            self.fence_value += 1;
            self.queue.Signal(&self.fence, self.fence_value).map_err(err)?;
            let start = std::time::Instant::now();
            while self.fence.GetCompletedValue() < self.fence_value {
                if let Some(e) = self.device_removed() {
                    for m in self.debug_messages() {
                        eprintln!("d3d12: {m}");
                    }
                    return Err(e);
                }
                if start.elapsed().as_secs() > secs {
                    return Err(format!("TIMEOUT: the card did not finish in {secs} s"));
                }
                std::thread::sleep(std::time::Duration::from_micros(200));
            }
            for m in self.debug_messages() {
                eprintln!("d3d12: {m}");
            }
            if let Some(e) = self.device_removed() {
                return Err(e);
            }
        }
        Ok(())
    }

    /// Makes the world for `plan` and the shader `s` (side A's binding) under `seed`.
    pub fn world(&mut self, plan: &Plan, s: &HostShader, ps_inputs: Option<&[SigInfo]>, seed: u64) -> Result<World, String> {
        let mix = Mix::of_seed(seed);
        let mut w = World {
            keep: Vec::new(),
            outs: Vec::new(),
            slots: Vec::new(),
            sampler_slots: Vec::new(),
            root_views: BTreeMap::new(),
            tables_ud: BTreeMap::new(),
            seed,
            mix,
            vertices: None,
            stream_out: None,
            rt_formats: Vec::new(),
            has_depth: false,
            stencil: false,
            groups: [8, 4, 1],
            notes: Vec::new(),
        };
        let device = self.device().clone();
        let mut next = FIRST_SLOT;
        let mut inits: Vec<(ID3D12Resource, ID3D12Resource, Layout, D3D12_RESOURCE_STATES)> = Vec::new();
        let mut lists = vec![0u8; TABLES_BYTES as usize];
        let mut strides: Vec<(u32, u32)> = Vec::new();
        // Samplers the program picks from the heap at an index it computes: each slot its
        // own state under the seed (table entries below take theirs over).
        for i in 0..SAMPLERS {
            let mut r = Rng::keyed(seed, &[11, u64::from(i)]);
            self.sampler(i, &random_sampler(&mut r, false));
        }
        let mut sampler_base = 1u32;
        for (k, t) in plan.tables.iter().enumerate() {
            if t.sampler {
                w.tables_ud.insert(t.slot, sampler_base * 16);
                for (&e, &kind) in &t.entries {
                    if e >= 256 {
                        return Err(format!("sampler entry {e} past 256"));
                    }
                    let mut r = Rng::keyed(seed, &[1, u64::from(t.slot), u64::from(e)]);
                    let compare = matches!(kind, Entry::Sampler { compare: true });
                    self.sampler(sampler_base + e, &random_sampler(&mut r, compare));
                    w.sampler_slots.push(sampler_base + e);
                }
                sampler_base += 256;
                continue;
            }
            let list_at = (k as u64 + 1) * TABLE_BYTES;
            if list_at + TABLE_BYTES > TABLES_BYTES {
                return Err("too many tables".into());
            }
            w.tables_ud.insert(t.slot, (list_at * 8) as u32);
            for (&e, &kind) in &t.entries {
                if u64::from(e) * 4 >= TABLE_BYTES {
                    return Err(format!("table entry {e} past {}", TABLE_BYTES / 4));
                }
                let mut r = Rng::keyed(seed, &[2, u64::from(t.slot), u64::from(e)]);
                let slot = next;
                next += 1;
                let name = format!("t{}[{}]", t.slot, e);
                match kind {
                    Entry::Sampler { .. } => continue,
                    Entry::Constants => {
                        let buf = upload(&device, 1 << 16)?;
                        let mut bytes = vec![0u8; 1 << 16];
                        rng::fill(&mut bytes, &mut r, Mix::over("V2DIFF_MIX_CB", mix));
                        write(&buf, 0, &bytes)?;
                        self.raw_srv(&buf, 1 << 16, slot);
                        strides.push((slot, 1));
                        w.keep.push(buf);
                    }
                    Entry::Buffer { kind: b, uav, atomic } => {
                        let bytes = 1u64 << 18;
                        let (desc_fmt, stride) = match b {
                            Buf::Raw => (DXGI_FORMAT_R32_TYPELESS, 1),
                            // Today's translation reads table buffers raw (ByteAddressBuffer) and
                            // multiplies the index itself: the view must be raw. A structured view
                            // there is not bounds-checked by byte offset on RDNA2 (the V#'s stride is
                            // set, the access has no index): an offset near 2 GiB faulted.
                            Buf::Structured(_) => (DXGI_FORMAT_R32_TYPELESS, 1),
                            Buf::Typed => {
                                let f = if atomic {
                                    DXGI_FORMAT_R32_UINT
                                } else if uav {
                                    r.pick(&[DXGI_FORMAT_R32_FLOAT, DXGI_FORMAT_R32_UINT, DXGI_FORMAT_R32G32B32A32_FLOAT, DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R8G8B8A8_UNORM])
                                } else {
                                    r.pick(&[
                                        DXGI_FORMAT_R32G32B32A32_FLOAT,
                                        DXGI_FORMAT_R16G16B16A16_FLOAT,
                                        DXGI_FORMAT_R8G8B8A8_UNORM,
                                        DXGI_FORMAT_R32_FLOAT,
                                        DXGI_FORMAT_R32_UINT,
                                        DXGI_FORMAT_R16G16_UNORM,
                                        DXGI_FORMAT_R16G16B16A16_UINT,
                                        DXGI_FORMAT_R32G32_FLOAT,
                                    ])
                                };
                                (f, format_bytes(f))
                            }
                        };
                        let mut data = vec![0u8; bytes as usize];
                        rng::fill(&mut data, &mut r, Mix::over("V2DIFF_MIX_BUF", mix));
                        let flags = view_flags(desc_fmt);
                        if uav {
                            let res = default_buffer(&device, bytes)?;
                            self.buffer_uav(&res, bytes, desc_fmt, stride, slot);
                            w.outs.push(Out::buffer(&device, name, res, data)?);
                        } else {
                            let res = upload(&device, bytes)?;
                            write(&res, 0, &data)?;
                            self.buffer_srv(&res, bytes, desc_fmt, stride, slot);
                            w.keep.push(res);
                        }
                        let element = if let Buf::Structured(s) = b { s } else { stride };
                        strides.push((slot, element | flags));
                    }
                    Entry::Texture { dim, uav, atomic, compare, wide_atomic } => {
                        let format = if wide_atomic {
                            DXGI_FORMAT_R32G32_UINT
                        } else if atomic {
                            DXGI_FORMAT_R32_UINT
                        } else if compare {
                            DXGI_FORMAT_R32_FLOAT
                        } else if uav {
                            r.pick(&[DXGI_FORMAT_R32_FLOAT, DXGI_FORMAT_R32G32B32A32_FLOAT, DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R32_UINT])
                        } else {
                            r.pick(&[
                                DXGI_FORMAT_R8G8B8A8_UNORM,
                                DXGI_FORMAT_R16G16B16A16_FLOAT,
                                DXGI_FORMAT_R32G32B32A32_FLOAT,
                                DXGI_FORMAT_R11G11B10_FLOAT,
                                DXGI_FORMAT_R10G10B10A2_UNORM,
                                DXGI_FORMAT_R16G16_FLOAT,
                                DXGI_FORMAT_R32_FLOAT,
                                DXGI_FORMAT_R8_UNORM,
                            ])
                        };
                        let format = if std::env::var_os("V2DIFF_TEX_RGBA8").is_some() && !compare && !atomic { DXGI_FORMAT_R8G8B8A8_UNORM } else { format };
                        let (res, layout) = texture(&device, dim, format, uav)?;
                        let mut data = vec![0u8; layout.bytes() as usize];
                        rng::fill(&mut data, &mut r, Mix::over("V2DIFF_MIX_TEX", mix));
                        if uav {
                            if !(wide_atomic && std::env::var_os("V2DIFF_NO_WIDE").is_some()) && std::env::var("V2DIFF_UAV_ENTRIES").map_or(true, |d| d.split(",").any(|x| x == e.to_string())) { self.texture_uav(&res, dim, format, slot); }
                            let up = upload(&device, layout.bytes())?;
                            write(&up, 0, &data)?;
                            let rb = readback(&device, layout.bytes())?;
                            w.outs.push(Out {
                                name,
                                res,
                                upload: Some(up),
                                readback: rb,
                                layout,
                                run_state: D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                                depth: None,
                                init: data,
                            });
                        } else {
                            let keep = std::env::var("V2DIFF_TEX_DIMS").map_or(true, |d| d.split(",").any(|x| x == dim.to_string())) && std::env::var("V2DIFF_TEX_ENTRIES").map_or(true, |d| d.split(",").any(|x| x == e.to_string()));
                            if keep { self.texture_srv(&res, dim, format, slot); }
                            let up = upload(&device, layout.bytes())?;
                            write(&up, 0, &data)?;
                            inits.push((res.clone(), up.clone(), layout, SRV_STATE));
                            w.keep.push(res);
                            w.keep.push(up);
                        }
                    }
                }
                w.slots.push(slot);
                lists[(list_at + u64::from(e) * 4) as usize..][..4].copy_from_slice(&slot.to_le_bytes());
            }
        }
        write(&self.tables, 0, &lists)?;
        for &(slot, v) in &strides {
            write(&self.strides, u64::from(slot) * 4, &v.to_le_bytes())?;
        }
        self.stage_tables(false)?;
        // Descriptors the program reads from the heap at indices it computes: the title's
        // first slots all show one view of the kind they agree on.
        if let Some(kind) = plan.heap_fill.filter(|_| std::env::var_os("V2DIFF_HEAP_FILL").is_some()) {
            let mut r = Rng::keyed(seed, &[10]);
            match kind {
                Entry::Texture { dim, uav, atomic, compare, wide_atomic } => {
                    let format = if wide_atomic {
                        DXGI_FORMAT_R32G32_UINT
                    } else if atomic {
                        DXGI_FORMAT_R32_UINT
                    } else if compare {
                        DXGI_FORMAT_R32_FLOAT
                    } else if uav {
                        DXGI_FORMAT_R32G32B32A32_FLOAT
                    } else {
                        r.pick(&[DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R32G32B32A32_FLOAT, DXGI_FORMAT_R11G11B10_FLOAT])
                    };
                    let (res, layout) = texture(&device, dim, format, uav)?;
                    let mut data = vec![0u8; layout.bytes() as usize];
                    rng::fill(&mut data, &mut r, Mix::over("V2DIFF_MIX_TEX", mix));
                    let up = upload(&device, layout.bytes())?;
                    write(&up, 0, &data)?;
                    for slot in 0..HEAP_FILL {
                        if uav {
                            self.texture_uav(&res, dim, format, slot);
                        } else {
                            self.texture_srv(&res, dim, format, slot);
                        }
                        w.slots.push(slot);
                    }
                    if uav {
                        let rb = readback(&device, layout.bytes())?;
                        w.outs.push(Out { name: "heap-texture".into(), res, upload: Some(up), readback: rb, layout, run_state: D3D12_RESOURCE_STATE_UNORDERED_ACCESS, depth: None, init: data });
                    } else {
                        inits.push((res.clone(), up.clone(), layout, SRV_STATE));
                        w.keep.push(up);
                    }
                }
                Entry::Buffer { kind: b, uav, atomic } => {
                    let bytes = 1u64 << 18;
                    let f = match b {
                        Buf::Typed if atomic => DXGI_FORMAT_R32_UINT,
                        Buf::Typed => DXGI_FORMAT_R32G32B32A32_FLOAT,
                        _ => DXGI_FORMAT_R32_TYPELESS,
                    };
                    let stride = if f == DXGI_FORMAT_R32_TYPELESS { 1 } else { format_bytes(f) };
                    let mut data = vec![0u8; bytes as usize];
                    rng::fill(&mut data, &mut r, Mix::over("V2DIFF_MIX_BUF", mix));
                    let res = if uav { default_buffer(&device, bytes)? } else { upload(&device, bytes)? };
                    if !uav {
                        write(&res, 0, &data)?;
                    }
                    for slot in 0..HEAP_FILL {
                        if uav {
                            self.buffer_uav(&res, bytes, f, stride, slot);
                        } else {
                            self.buffer_srv(&res, bytes, f, stride, slot);
                        }
                        strides.push((slot, stride | view_flags(f)));
                        w.slots.push(slot);
                    }
                    if uav {
                        w.outs.push(Out::buffer(&device, "heap-buffer".into(), res, data)?);
                    } else {
                        w.keep.push(res);
                    }
                }
                _ => {}
            }
            write(&self.strides, 0, &vec![0u8; (HEAP_FILL * 4) as usize])?;
            for &(slot, v) in strides.iter().filter(|s| s.0 < HEAP_FILL) {
                write(&self.strides, u64::from(slot) * 4, &v.to_le_bytes())?;
            }
            self.stage_tables(false)?;
        }
        // The title memory view at heap_view_slot and the loop report after it.
        {
            let mut r = Rng::keyed(seed, &[3]);
            let mem = upload(&device, 1 << 20)?;
            let mut bytes = vec![0u8; 1 << 20];
            rng::fill(&mut bytes, &mut r, Mix::over("V2DIFF_MIX_MEM", mix));
            write(&mem, 0, &bytes)?;
            self.raw_srv(&mem, 1 << 20, emit::heap_view_slot());
            w.slots.push(emit::heap_view_slot());
            w.keep.push(mem);
            let report = default_buffer(&device, 1 << 20)?;
            self.buffer_uav(&report, 1 << 20, DXGI_FORMAT_R32_TYPELESS, 1, emit::loop_report_slot());
            w.slots.push(emit::loop_report_slot());
            w.outs.push(Out::buffer(&device, "loop-report".into(), report, vec![0u8; 1 << 20])?);
        }
        // Root views.
        let mut views: Vec<(u8, u8)> =
            s.root_cbvs.iter().map(|&r| (r, 0)).chain(s.root_srvs.iter().map(|&r| (r, 1))).chain(s.root_uavs.iter().map(|&r| (r, 2))).collect();
        views.sort_unstable();
        views.dedup();
        for (slot, kind) in views {
            let va = match (kind, slot) {
                (1, SLOT_TABLES) => gpu_va(&self.tables_r),
                (1, SLOT_SHIFTS) => gpu_va(&self.shifts_r),
                (1, SLOT_MEMORY) => gpu_va(&self.memdir_r),
                (1, SLOT_STRIDES) => gpu_va(&self.strides_r),
                (2, SLOT_FAULTS) => {
                    let res = default_buffer(&device, 1 << 14)?;
                    let va = gpu_va(&res);
                    w.outs.push(Out::buffer(&device, "faults".into(), res, vec![0u8; 1 << 14])?);
                    va
                }
                (2, _) => {
                    let mut r = Rng::keyed(seed, &[4, u64::from(slot)]);
                    let mut data = vec![0u8; ROOT_MAPPED as usize];
                    rng::fill(&mut data, &mut r, Mix::over("V2DIFF_MIX_ROOT", mix));
                    let res = self.root_buffer(ROOT_MAPPED)?;
                    let va = gpu_va(&res);
                    w.outs.push(Out::buffer(&device, format!("root-uav{slot}"), res, data)?);
                    va
                }
                _ => {
                    let mut r = Rng::keyed(seed, &[5, u64::from(slot)]);
                    let mut data = vec![0u8; ROOT_MAPPED as usize];
                    rng::fill(&mut data, &mut r, Mix::over("V2DIFF_MIX_ROOT", mix));
                    let res = self.root_buffer(ROOT_MAPPED)?;
                    let up = upload(&device, ROOT_MAPPED)?;
                    write(&up, 0, &data)?;
                    inits.push((res.clone(), up.clone(), Layout::Buffer(ROOT_MAPPED), SRV_STATE));
                    let va = gpu_va(&res);
                    w.keep.push(up);
                    va
                }
            };
            w.root_views.insert((slot, kind), va);
        }
        // Pixel programs: targets, depth and the vertices.
        if s.stage == HwStage::Vs {
            let outs = emit::host::signature_info(&s.dxil, true)?;
            let stride: u32 = outs.iter().map(|o| u32::from(o.cols) * 4).sum();
            let data = (stride * VS_VERTICES * VS_INSTANCES).max(4);
            let res = default_buffer(&device, u64::from(data) + 16)?;
            let mut init = vec![0xA5u8; data as usize + 16];
            init[data as usize..].fill(0);
            let mut o = Out::buffer(&device, "stream-out".into(), res.clone(), init)?;
            o.run_state = D3D12_RESOURCE_STATE_STREAM_OUT;
            w.outs.push(o);
            w.stream_out = Some((res, data));
            let ins: Vec<SigInfo> = emit::host::signature_info(&s.dxil, false)?.into_iter().filter(|e| e.kind == 0).collect();
            if !ins.is_empty() {
                w.vertices = Some(vertices_raw(&device, &ins, seed, Mix::over("V2DIFF_MIX_VTX", mix))?);
            }
        }
        if s.stage == HwStage::Ps {
            let outs = emit::host::signature_info(&s.dxil, true)?;
            let (rstart, dstart) = unsafe { (self.rtv.GetCPUDescriptorHandleForHeapStart(), self.dsv.GetCPUDescriptorHandleForHeapStart()) };
            for n in 0..8usize {
                let null = D3D12_RENDER_TARGET_VIEW_DESC {
                    Format: DXGI_FORMAT_R32G32B32A32_FLOAT,
                    ViewDimension: D3D12_RTV_DIMENSION_TEXTURE2D,
                    Anonymous: D3D12_RENDER_TARGET_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_RTV::default() },
                };
                // SAFETY: a null view in a live heap slot.
                unsafe { device.CreateRenderTargetView(None, Some(&null), D3D12_CPU_DESCRIPTOR_HANDLE { ptr: rstart.ptr + n * self.rstep }) };
            }
            for o in outs.iter().filter(|o| o.kind == 16) {
                let n = o.row.unwrap_or(0) as usize;
                let format = match o.comp {
                    9 => DXGI_FORMAT_R32G32B32A32_FLOAT,
                    4 => DXGI_FORMAT_R32G32B32A32_SINT,
                    _ => DXGI_FORMAT_R32G32B32A32_UINT,
                };
                let res = target(&device, format, false)?;
                // SAFETY: a live resource and heap slot.
                unsafe { device.CreateRenderTargetView(&res, None, D3D12_CPU_DESCRIPTOR_HANDLE { ptr: rstart.ptr + n * self.rstep }) };
                let layout = tex_layout(&device, &res, 16);
                let data: Vec<u8> = std::iter::repeat_n(0xA5u8, layout.bytes() as usize).collect();
                let up = upload(&device, layout.bytes())?;
                write(&up, 0, &data)?;
                let rb = readback(&device, layout.bytes())?;
                w.outs.push(Out { name: format!("target{n}"), res, upload: Some(up), readback: rb, layout, run_state: D3D12_RESOURCE_STATE_RENDER_TARGET, depth: None, init: data });
                w.rt_formats.push((n, format));
            }
            let stencil = outs.iter().any(|o| o.kind == 20);
            if stencil || outs.iter().any(|o| matches!(o.kind, 17..=19)) {
                let format = if stencil { DXGI_FORMAT_D32_FLOAT_S8X24_UINT } else { DXGI_FORMAT_D32_FLOAT };
                let res = target(&device, format, true)?;
                // SAFETY: a live resource and heap slot.
                unsafe { device.CreateDepthStencilView(&res, None, dstart) };
                let layout = tex_layout(&device, &res, if stencil { 8 } else { 4 });
                let rb = readback(&device, layout.bytes())?;
                w.outs.push(Out { name: "depth".into(), res, upload: None, readback: rb, layout, run_state: D3D12_RESOURCE_STATE_DEPTH_WRITE, depth: Some((0.25, 0x5a)), init: Vec::new() });
                w.has_depth = true;
                w.stencil = stencil;
            }
            let inputs = ps_inputs.ok_or("no vertex inputs")?;
            w.vertices = Some(vertices(&device, inputs, seed, Mix::over("V2DIFF_MIX_VTX", mix))?);
        }
        // Input textures: copied in once.
        if !inits.is_empty() {
            self.submit(30, |l| {
                for (res, up, layout, state) in &inits {
                    // SAFETY: recording copies and a barrier on live resources.
                    unsafe {
                        l.ResourceBarrier(&[transition(res, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_COPY_DEST)]);
                        copy_in(l, res, up, layout);
                        l.ResourceBarrier(&[transition(res, D3D12_RESOURCE_STATE_COPY_DEST, *state)]);
                    }
                }
                Ok(())
            })?;
        }
        w.keep.extend(inits.into_iter().map(|i| i.0));
        Ok(w)
    }

    /// Prints the bytes of null descriptors of several kinds (CPU heap memory).
    pub fn show_nulls(&self) {
        // SAFETY: the CPU heap's handles are pointers into its memory on this driver; slots
        // 0..8 are rewritten and read back.
        unsafe {
            let base = self.cpu_null.GetCPUDescriptorHandleForHeapStart();
            let at = |k: usize| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: base.ptr + k * self.step };
            let dev = self.device();
            let srv = |vd, a| D3D12_SHADER_RESOURCE_VIEW_DESC { Format: DXGI_FORMAT_R8G8B8A8_UNORM, ViewDimension: vd, Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING, Anonymous: a };
            dev.CreateShaderResourceView(None, Some(&srv(D3D12_SRV_DIMENSION_TEXTURE2D, D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() } })), at(1));
            dev.CreateShaderResourceView(None, Some(&srv(D3D12_SRV_DIMENSION_TEXTURECUBE, D3D12_SHADER_RESOURCE_VIEW_DESC_0 { TextureCube: D3D12_TEXCUBE_SRV { MipLevels: 1, ..Default::default() } })), at(2));
            dev.CreateShaderResourceView(None, Some(&srv(D3D12_SRV_DIMENSION_TEXTURE3D, D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture3D: D3D12_TEX3D_SRV { MipLevels: 1, ..Default::default() } })), at(3));
            let uav = D3D12_UNORDERED_ACCESS_VIEW_DESC { Format: DXGI_FORMAT_R32_TYPELESS, ViewDimension: D3D12_UAV_DIMENSION_BUFFER, Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Buffer: D3D12_BUFFER_UAV { Flags: D3D12_BUFFER_UAV_FLAG_RAW, ..Default::default() } } };
            dev.CreateUnorderedAccessView(None, None, Some(&uav), at(4));
            let tuav = D3D12_UNORDERED_ACCESS_VIEW_DESC { Format: DXGI_FORMAT_R32_FLOAT, ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D, Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_UAV::default() } };
            dev.CreateUnorderedAccessView(None, None, Some(&tuav), at(5));
            println!("descriptor size {}", self.step);
            for (k, n) in [(0, "raw buffer SRV"), (1, "Texture2D SRV"), (2, "TextureCube SRV"), (3, "Texture3D SRV"), (4, "raw buffer UAV"), (5, "Texture2D UAV")] {
                let p = at(k).ptr as *const u32;
                let words: Vec<String> = (0..self.step / 4).map(|i| format!("{:08x}", *p.add(i))).collect();
                println!("{n}: {}", words.join(" "));
            }
            let src = at(8);
            dev.CopyDescriptorsSimple(6, at(0), src, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV);
        }
    }

    /// Where things are, for device-removed reports.
    pub fn describe(&self, w: &World) -> String {
        // SAFETY: plain queries on live heaps.
        let mut t = unsafe {
            format!(
                "view heap {:#x}..{:#x}; sampler heap {:#x}; ",
                self.heap.GetGPUDescriptorHandleForHeapStart().ptr,
                self.heap.GetGPUDescriptorHandleForHeapStart().ptr + u64::from(VIEWS) * self.step as u64,
                self.samplers.GetGPUDescriptorHandleForHeapStart().ptr
            )
        };
        for ((slot, kind), va) in &w.root_views {
            t.push_str(&format!("root {slot}/{kind} {va:#x}; "));
        }
        for o in &w.outs {
            t.push_str(&format!("{} {:#x}; ", o.name, gpu_va(&o.res)));
        }
        t
    }

    /// Undoes what `w` set in the shared heaps and tables.
    pub fn clear(&mut self, w: &World) {
        for &s in &w.slots {
            self.null_slot(s);
        }
        for &s in &w.sampler_slots {
            self.sampler(s, &point_sampler());
        }
        self.root_heaps.borrow_mut().clear();
        // The card is idle (every submission is waited for).
        let _ = write(&self.strides, 0, &vec![0u8; STRIDES_BYTES as usize]);
        let _ = write(&self.tables, 0, &vec![0u8; TABLES_BYTES as usize]);
    }

    /// The user-data dwords of `s` in `w`.
    pub fn user_data(&self, w: &World, s: &HostShader) -> Result<Vec<u32>, String> {
        let mut ud = vec![0u32; s.user_data_dwords().max(1) as usize];
        for u in &s.user_data {
            let v = match u.root {
                RootType::Constants => {
                    let mut r = Rng::keyed(w.seed, &[6, u64::from(u.slot), u64::from(u.dword)]);
                    rng::word(&mut r, Mix::over("V2DIFF_MIX_UD", w.mix))
                }
                RootType::Table => *w.tables_ud.get(&u.slot).unwrap_or(&0),
                RootType::ResourceHeap | RootType::SamplerHeap | RootType::ImmediateSampler | RootType::Descriptor => 0,
                RootType::Other(USER_MEMORY_BASE) => 1,
                RootType::Other(c) if c == USER_VIEW_ADDRESS || c == USER_VIEW_ADDRESS + 1 => {
                    let mut r = Rng::keyed(w.seed, &[7, u64::from(c), u64::from(u.slot), u64::from(u.dword)]);
                    if c == USER_VIEW_ADDRESS { (r.next() as u32) & !15 } else { (r.next() as u32) & 0xff }
                }
                RootType::Other(USER_VIEW_BIAS) | RootType::Other(USER_GROUP_BASE) => 0,
                RootType::Other(USER_QUAD_MASK) => 0xf,
                RootType::Other(c) => return Err(format!("a host user-data word the harness does not make ({c:#x})")),
            };
            ud[u.index as usize] = v;
        }
        Ok(ud)
    }

    /// Runs `s` (made into `pso` under `root`) in `w`; every output's bytes.
    pub fn run(&mut self, w: &World, s: &HostShader, root: &ID3D12RootSignature, pso: &ID3D12PipelineState) -> Result<Vec<Vec<u8>>, String> {
        let ud = self.user_data(w, s)?;
        let heaps = [Some(self.heap.clone()), Some(self.samplers.clone())];
        let (rstart, dstart) = unsafe { (self.rtv.GetCPUDescriptorHandleForHeapStart(), self.dsv.GetCPUDescriptorHandleForHeapStart()) };
        let rstep = self.rstep;
        self.submit(20, |l| {
            // SAFETY: recording on a reset list; every resource lives in `w` or the card.
            unsafe {
                for o in &w.outs {
                    o.reset(l);
                }
                l.SetDescriptorHeaps(&heaps);
                let compute = s.stage == HwStage::Cs;
                let vertex = s.stage == HwStage::Vs;
                let base = if compute {
                    l.SetComputeRootSignature(root);
                    l.SetComputeRoot32BitConstants(0, ud.len() as u32, ud.as_ptr().cast(), 0);
                    1
                } else if vertex {
                    l.SetGraphicsRootSignature(root);
                    l.SetGraphicsRoot32BitConstants(0, ud.len() as u32, ud.as_ptr().cast(), 0);
                    1
                } else {
                    l.SetGraphicsRootSignature(root);
                    let one = 0u32;
                    l.SetGraphicsRoot32BitConstants(0, 1, (&raw const one).cast(), 0);
                    l.SetGraphicsRoot32BitConstants(1, ud.len() as u32, ud.as_ptr().cast(), 0);
                    2
                };
                l.SetPipelineState(pso);
                for (k, (&(_, kind), &va)) in w.root_views.iter().enumerate() {
                    let p = base + k as u32;
                    match (compute, kind) {
                        (true, 0) => l.SetComputeRootConstantBufferView(p, va),
                        (true, 1) => l.SetComputeRootShaderResourceView(p, va),
                        (true, _) => l.SetComputeRootUnorderedAccessView(p, va),
                        (false, 0) => l.SetGraphicsRootConstantBufferView(p, va),
                        (false, 1) => l.SetGraphicsRootShaderResourceView(p, va),
                        (false, _) => l.SetGraphicsRootUnorderedAccessView(p, va),
                    }
                }
                if compute {
                    l.Dispatch(w.groups[0], w.groups[1], w.groups[2]);
                } else if vertex {
                    let (so, data) = w.stream_out.as_ref().ok_or("no stream-out buffer")?;
                    let va = gpu_va(so);
                    l.SOSetTargets(0, Some(&[D3D12_STREAM_OUTPUT_BUFFER_VIEW { BufferLocation: va, SizeInBytes: u64::from(*data), BufferFilledSizeLocation: va + u64::from(*data) }]));
                    l.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_POINTLIST);
                    if let Some((vb, stride, count)) = w.vertices.as_ref() {
                        l.IASetVertexBuffers(0, Some(&[D3D12_VERTEX_BUFFER_VIEW { BufferLocation: gpu_va(vb), SizeInBytes: stride * count, StrideInBytes: *stride }]));
                    }
                    l.DrawInstanced(VS_VERTICES, VS_INSTANCES, 0, 0);
                } else {
                    let rts: Vec<D3D12_CPU_DESCRIPTOR_HANDLE> = (0..w.rt_formats.iter().map(|r| r.0 + 1).max().unwrap_or(0))
                        .map(|n| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: rstart.ptr + n * rstep })
                        .collect();
                    l.OMSetRenderTargets(rts.len() as u32, (!rts.is_empty()).then_some(rts.as_ptr()), false, w.has_depth.then_some(&raw const dstart));
                    if let Some(o) = w.outs.iter().find(|o| o.depth.is_some()) {
                        let (d, st) = o.depth.unwrap_or_default();
                        let flags = if w.stencil { D3D12_CLEAR_FLAG_DEPTH | D3D12_CLEAR_FLAG_STENCIL } else { D3D12_CLEAR_FLAG_DEPTH };
                        l.ClearDepthStencilView(dstart, flags, d, st, None);
                    }
                    l.OMSetStencilRef(0x33);
                    l.RSSetViewports(&[D3D12_VIEWPORT { TopLeftX: 0.0, TopLeftY: 0.0, Width: RT_SIZE as f32, Height: RT_SIZE as f32, MinDepth: 0.0, MaxDepth: 1.0 }]);
                    l.RSSetScissorRects(&[windows::Win32::Foundation::RECT { left: 0, top: 0, right: RT_SIZE as i32, bottom: RT_SIZE as i32 }]);
                    l.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
                    let (vb, stride, count) = w.vertices.as_ref().ok_or("no vertices")?;
                    l.IASetVertexBuffers(0, Some(&[D3D12_VERTEX_BUFFER_VIEW { BufferLocation: gpu_va(vb), SizeInBytes: stride * count, StrideInBytes: *stride }]));
                    l.DrawInstanced(*count, 1, 0, 0);
                }
                l.ResourceBarrier(&[uav_barrier()]);
                for o in &w.outs {
                    o.read_out(l);
                }
            }
            Ok(())
        })?;
        w.outs.iter().map(|o| o.bytes()).collect()
    }

    fn raw_srv(&self, res: &ID3D12Resource, bytes: u64, slot: u32) {
        self.buffer_srv(res, bytes, DXGI_FORMAT_R32_TYPELESS, 1, slot);
    }

    fn buffer_srv(&self, res: &ID3D12Resource, bytes: u64, format: DXGI_FORMAT, stride: u32, slot: u32) {
        let raw = format == DXGI_FORMAT_R32_TYPELESS;
        let (n, s) = if raw { (bytes / 4, 0) } else if format == DXGI_FORMAT_UNKNOWN { (bytes / u64::from(stride), stride) } else { (bytes / u64::from(stride), 0) };
        let d = D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: format,
            ViewDimension: D3D12_SRV_DIMENSION_BUFFER,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Buffer: D3D12_BUFFER_SRV {
                    FirstElement: 0,
                    NumElements: n as u32,
                    StructureByteStride: s,
                    Flags: if raw { D3D12_BUFFER_SRV_FLAG_RAW } else { D3D12_BUFFER_SRV_FLAG_NONE },
                },
            },
        };
        // SAFETY: a live resource, a valid description and heap slot.
        unsafe { self.device().CreateShaderResourceView(res, Some(&d), self.cpu(slot)) };
    }

    fn buffer_uav(&self, res: &ID3D12Resource, bytes: u64, format: DXGI_FORMAT, stride: u32, slot: u32) {
        let raw = format == DXGI_FORMAT_R32_TYPELESS;
        let (n, s) = if raw { (bytes / 4, 0) } else if format == DXGI_FORMAT_UNKNOWN { (bytes / u64::from(stride), stride) } else { (bytes / u64::from(stride), 0) };
        let d = D3D12_UNORDERED_ACCESS_VIEW_DESC {
            Format: format,
            ViewDimension: D3D12_UAV_DIMENSION_BUFFER,
            Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 {
                Buffer: D3D12_BUFFER_UAV {
                    FirstElement: 0,
                    NumElements: n as u32,
                    StructureByteStride: s,
                    CounterOffsetInBytes: 0,
                    Flags: if raw { D3D12_BUFFER_UAV_FLAG_RAW } else { D3D12_BUFFER_UAV_FLAG_NONE },
                },
            },
        };
        // SAFETY: a live resource, a valid description and heap slot.
        unsafe { self.device().CreateUnorderedAccessView(res, None, Some(&d), self.cpu(slot)) };
    }

    fn texture_srv(&self, res: &ID3D12Resource, dim: u8, format: DXGI_FORMAT, slot: u32) {
        // SAFETY: a plain query.
        let desc = unsafe { res.GetDesc() };
        let mips = u32::from(desc.MipLevels);
        let arr = u32::from(desc.DepthOrArraySize);
        let (vd, a) = match dim {
            0 => (D3D12_SRV_DIMENSION_TEXTURE1D, D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture1D: D3D12_TEX1D_SRV { MipLevels: mips, ..Default::default() } }),
            2 => (D3D12_SRV_DIMENSION_TEXTURE3D, D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture3D: D3D12_TEX3D_SRV { MipLevels: mips, ..Default::default() } }),
            3 => (D3D12_SRV_DIMENSION_TEXTURECUBE, D3D12_SHADER_RESOURCE_VIEW_DESC_0 { TextureCube: D3D12_TEXCUBE_SRV { MipLevels: mips, ..Default::default() } }),
            4 => (
                D3D12_SRV_DIMENSION_TEXTURE1DARRAY,
                D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture1DArray: D3D12_TEX1D_ARRAY_SRV { MipLevels: mips, ArraySize: arr, ..Default::default() } },
            ),
            5 => (
                D3D12_SRV_DIMENSION_TEXTURE2DARRAY,
                D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture2DArray: D3D12_TEX2D_ARRAY_SRV { MipLevels: mips, ArraySize: arr, ..Default::default() } },
            ),
            _ => (D3D12_SRV_DIMENSION_TEXTURE2D, D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_SRV { MipLevels: mips, ..Default::default() } }),
        };
        let d = D3D12_SHADER_RESOURCE_VIEW_DESC { Format: format, ViewDimension: vd, Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING, Anonymous: a };
        // SAFETY: a live resource, a valid description and heap slot.
        unsafe { self.device().CreateShaderResourceView(res, Some(&d), self.cpu(slot)) };
    }

    fn texture_uav(&self, res: &ID3D12Resource, dim: u8, format: DXGI_FORMAT, slot: u32) {
        // SAFETY: a plain query.
        let desc = unsafe { res.GetDesc() };
        let arr = u32::from(desc.DepthOrArraySize);
        let (vd, a) = match dim {
            0 => (D3D12_UAV_DIMENSION_TEXTURE1D, D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Texture1D: D3D12_TEX1D_UAV { MipSlice: 0 } }),
            2 => (D3D12_UAV_DIMENSION_TEXTURE3D, D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Texture3D: D3D12_TEX3D_UAV { MipSlice: 0, FirstWSlice: 0, WSize: arr } }),
            4 => (D3D12_UAV_DIMENSION_TEXTURE1DARRAY, D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Texture1DArray: D3D12_TEX1D_ARRAY_UAV { MipSlice: 0, FirstArraySlice: 0, ArraySize: arr } }),
            3 | 5 => (
                D3D12_UAV_DIMENSION_TEXTURE2DARRAY,
                D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Texture2DArray: D3D12_TEX2D_ARRAY_UAV { MipSlice: 0, FirstArraySlice: 0, ArraySize: arr, PlaneSlice: 0 } },
            ),
            _ => (D3D12_UAV_DIMENSION_TEXTURE2D, D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_UAV { MipSlice: 0, PlaneSlice: 0 } }),
        };
        let d = D3D12_UNORDERED_ACCESS_VIEW_DESC { Format: format, ViewDimension: vd, Anonymous: a };
        // SAFETY: a live resource, a valid description and heap slot.
        unsafe { self.device().CreateUnorderedAccessView(res, None, Some(&d), self.cpu(slot)) };
    }
}

impl Out {
    fn buffer(device: &ID3D12Device, name: String, res: ID3D12Resource, init: Vec<u8>) -> Result<Out, String> {
        let n = init.len() as u64;
        let up = upload(device, n)?;
        write(&up, 0, &init)?;
        Ok(Out { name, res, upload: Some(up), readback: readback(device, n)?, layout: Layout::Buffer(n), run_state: D3D12_RESOURCE_STATE_UNORDERED_ACCESS, depth: None, init })
    }

    /// Records the copy of the first bytes in and the move to the run state.
    unsafe fn reset(&self, l: &ID3D12GraphicsCommandList) {
        // SAFETY: recording on a live list (the caller's contract).
        unsafe {
            if self.depth.is_some() {
                l.ResourceBarrier(&[transition(&self.res, D3D12_RESOURCE_STATE_COMMON, self.run_state)]);
                return;
            }
            l.ResourceBarrier(&[transition(&self.res, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_COPY_DEST)]);
            if let Some(up) = &self.upload {
                copy_in(l, &self.res, up, &self.layout);
            }
            l.ResourceBarrier(&[transition(&self.res, D3D12_RESOURCE_STATE_COPY_DEST, self.run_state)]);
        }
    }

    unsafe fn read_out(&self, l: &ID3D12GraphicsCommandList) {
        // SAFETY: recording on a live list (the caller's contract).
        unsafe {
            l.ResourceBarrier(&[transition(&self.res, self.run_state, D3D12_RESOURCE_STATE_COPY_SOURCE)]);
            match &self.layout {
                Layout::Buffer(n) => l.CopyBufferRegion(&self.readback, 0, &self.res, 0, *n),
                Layout::Texture { foot, .. } => {
                    for (i, f) in foot.iter().enumerate() {
                        let dst = D3D12_TEXTURE_COPY_LOCATION {
                            pResource: std::mem::transmute_copy(&self.readback),
                            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: *f },
                        };
                        let src = D3D12_TEXTURE_COPY_LOCATION {
                            pResource: std::mem::transmute_copy(&self.res),
                            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: i as u32 },
                        };
                        l.CopyTextureRegion(&dst, 0, 0, 0, &src, None);
                    }
                }
            }
            l.ResourceBarrier(&[transition(&self.res, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_COMMON)]);
        }
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        let n = self.layout.bytes() as usize;
        // SAFETY: a readback buffer of at least `n` bytes, idle.
        unsafe {
            let mut p = std::ptr::null_mut();
            self.readback.Map(0, None, Some(&mut p)).map_err(err)?;
            let v = std::slice::from_raw_parts(p.cast::<u8>(), n).to_vec();
            self.readback.Unmap(0, None);
            Ok(v)
        }
    }

    /// Where byte `at` lies, in words a reader can follow.
    pub fn place(&self, at: usize) -> String {
        match &self.layout {
            Layout::Buffer(_) => format!("dword {}", at / 4),
            Layout::Texture { foot, rows, texel, .. } => {
                let at = at as u64;
                let i = foot.iter().rposition(|f| f.Offset <= at).unwrap_or(0);
                let f = &foot[i];
                let rel = at - f.Offset;
                let pitch = u64::from(f.Footprint.RowPitch);
                let row = rel / pitch;
                let (y, z) = (row % u64::from(rows[i].max(1)), row / u64::from(rows[i].max(1)));
                let x = (rel % pitch) / u64::from((*texel).max(1));
                let byte = (rel % pitch) % u64::from((*texel).max(1));
                format!("subresource {i} x {x} y {y} z {z} byte {byte}")
            }
        }
    }

    /// Whether byte `at` is padding (not a texel) in the copied layout.
    pub fn padding(&self, at: usize) -> bool {
        match &self.layout {
            Layout::Buffer(_) => false,
            Layout::Texture { foot, row_bytes, .. } => {
                let at = at as u64;
                let Some(i) = foot.iter().rposition(|f| f.Offset <= at) else { return true };
                let rel = at - foot[i].Offset;
                rel % u64::from(foot[i].Footprint.RowPitch) >= row_bytes[i]
            }
        }
    }
}

unsafe fn copy_in(l: &ID3D12GraphicsCommandList, res: &ID3D12Resource, up: &ID3D12Resource, layout: &Layout) {
    // SAFETY: recording on a live list (the caller's contract).
    unsafe {
        match layout {
            Layout::Buffer(n) => l.CopyBufferRegion(res, 0, up, 0, *n),
            Layout::Texture { foot, .. } => {
                for (i, f) in foot.iter().enumerate() {
                    let src = D3D12_TEXTURE_COPY_LOCATION {
                        pResource: std::mem::transmute_copy(up),
                        Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: *f },
                    };
                    let dst = D3D12_TEXTURE_COPY_LOCATION {
                        pResource: std::mem::transmute_copy(res),
                        Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                        Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: i as u32 },
                    };
                    l.CopyTextureRegion(&dst, 0, 0, 0, &src, None);
                }
            }
        }
    }
}

impl Card {
    /// A vertex program alone, its outputs captured by stream output (no rasterizer).
    pub fn vertex_pipeline(&self, vs: &HostShader) -> Result<(ID3D12RootSignature, ID3D12PipelineState), String> {
        let root = self.host.root_signature_with(&[(vs, D3D12_SHADER_VISIBILITY_VERTEX)], D3D12_ROOT_SIGNATURE_FLAG_ALLOW_STREAM_OUTPUT)?;
        let outs = emit::host::signature_info(&vs.dxil, true)?;
        let ins: Vec<SigInfo> = emit::host::signature_info(&vs.dxil, false)?.into_iter().filter(|e| e.kind == 0).collect();
        let names: Vec<std::ffi::CString> = outs.iter().chain(&ins).map(|e| std::ffi::CString::new(e.name.clone()).unwrap_or_default()).collect();
        let so: Vec<D3D12_SO_DECLARATION_ENTRY> = outs
            .iter()
            .zip(&names)
            .map(|(e, n)| D3D12_SO_DECLARATION_ENTRY {
                Stream: 0,
                SemanticName: windows::core::PCSTR(n.as_ptr().cast()),
                SemanticIndex: e.index,
                StartComponent: if std::env::var_os("V2DIFF_SO_ABS").is_some() { e.col } else { 0 },
                ComponentCount: e.cols,
                OutputSlot: 0,
            })
            .collect();
        let stride: u32 = outs.iter().map(|o| u32::from(o.cols) * 4).sum();
        let layout: Vec<D3D12_INPUT_ELEMENT_DESC> = ins
            .iter()
            .zip(&names[outs.len()..])
            .map(|(e, n)| D3D12_INPUT_ELEMENT_DESC {
                SemanticName: windows::core::PCSTR(n.as_ptr().cast()),
                SemanticIndex: e.index,
                Format: input_format(e),
                InputSlot: 0,
                AlignedByteOffset: D3D12_APPEND_ALIGNED_ELEMENT,
                InputSlotClass: D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA,
                InstanceDataStepRate: 0,
            })
            .collect();
        let desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
            // SAFETY: a borrowed pointer the description never releases.
            pRootSignature: unsafe { std::mem::transmute_copy(&root) },
            VS: D3D12_SHADER_BYTECODE { pShaderBytecode: vs.dxil.as_ptr().cast(), BytecodeLength: vs.dxil.len() },
            StreamOutput: D3D12_STREAM_OUTPUT_DESC {
                pSODeclaration: so.as_ptr(),
                NumEntries: so.len() as u32,
                pBufferStrides: &stride,
                NumStrides: 1,
                RasterizedStream: D3D12_SO_NO_RASTERIZED_STREAM,
            },
            SampleMask: u32::MAX,
            RasterizerState: D3D12_RASTERIZER_DESC { FillMode: D3D12_FILL_MODE_SOLID, CullMode: D3D12_CULL_MODE_NONE, DepthClipEnable: true.into(), ..Default::default() },
            InputLayout: D3D12_INPUT_LAYOUT_DESC { pInputElementDescs: layout.as_ptr(), NumElements: layout.len() as u32 },
            PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            ..Default::default()
        };
        // SAFETY: the description points at live data.
        let pso = unsafe { self.device().CreateGraphicsPipelineState(&desc) }.map_err(err)?;
        Ok((root, pso))
    }
}

fn input_format(e: &SigInfo) -> DXGI_FORMAT {
    let i = usize::from(e.cols.clamp(1, 4)) - 1;
    match e.comp {
        9 => [DXGI_FORMAT_R32_FLOAT, DXGI_FORMAT_R32G32_FLOAT, DXGI_FORMAT_R32G32B32_FLOAT, DXGI_FORMAT_R32G32B32A32_FLOAT][i],
        4 => [DXGI_FORMAT_R32_SINT, DXGI_FORMAT_R32G32_SINT, DXGI_FORMAT_R32G32B32_SINT, DXGI_FORMAT_R32G32B32A32_SINT][i],
        _ => [DXGI_FORMAT_R32_UINT, DXGI_FORMAT_R32G32_UINT, DXGI_FORMAT_R32G32B32_UINT, DXGI_FORMAT_R32G32B32A32_UINT][i],
    }
}

/// Vertex data for a vertex program's own inputs (any it takes from the input
/// assembler): every dword from the seed's mix.
fn vertices_raw(device: &ID3D12Device, inputs: &[SigInfo], seed: u64, mix: Mix) -> Result<(ID3D12Resource, u32, u32), String> {
    let stride: u32 = inputs.iter().map(|e| u32::from(e.cols) * 4).sum::<u32>().max(4);
    let mut data = vec![0u8; (stride * VS_VERTICES) as usize];
    let mut r = Rng::keyed(seed, &[12]);
    rng::fill(&mut data, &mut r, mix);
    let buf = upload(device, u64::from(stride * VS_VERTICES))?;
    write(&buf, 0, &data)?;
    Ok((buf, stride, VS_VERTICES))
}

/// Bytes of a root view's buffer that hold data; the rest of its 4 GiB reach
/// is reserved and unmapped (reads give 0, writes do nothing), since a root
/// view has no bounds and a program's offsets from synthetic inputs go anywhere.
pub const ROOT_MAPPED: u64 = 1 << 20;
const ROOT_RESERVED: u64 = (4 << 30) + (16 << 20);

impl Card {
    /// Copies the staged tables (and with `all` the shifts and the memory directory)
    /// into the root SRVs' buffers.
    fn stage_tables(&mut self, all: bool) -> Result<(), String> {
        let mut pairs = vec![(self.tables_r.clone(), self.tables.clone(), TABLES_BYTES), (self.strides_r.clone(), self.strides.clone(), STRIDES_BYTES)];
        if all {
            pairs.push((self.shifts_r.clone(), self.shifts.clone(), STRIDES_BYTES));
            pairs.push((self.memdir_r.clone(), self.memdir.clone(), MEMDIR_BYTES));
        }
        self.submit(30, |l| {
            for (r, up, n) in &pairs {
                // SAFETY: recording on a live list; buffers in COMMON (they decay there).
                unsafe {
                    l.ResourceBarrier(&[transition(r, D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_COPY_DEST)]);
                    l.CopyBufferRegion(r, 0, up, 0, *n);
                    l.ResourceBarrier(&[transition(r, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_COMMON)]);
                }
            }
            Ok(())
        })
    }

    /// A reserved buffer of [`ROOT_RESERVED`] bytes whose first `mapped` are mapped.
    fn root_buffer(&self, mapped: u64) -> Result<ID3D12Resource, String> {
        let device = self.device();
        // SAFETY: valid descriptions; the heap is kept alive by the resource's mapping
        // (and in `keep` by the caller through the returned pair).
        unsafe {
            let desc = buffer_desc(ROOT_RESERVED, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
            let mut r: Option<ID3D12Resource> = None;
            device.CreateReservedResource(&desc, D3D12_RESOURCE_STATE_COMMON, None, &mut r).map_err(err)?;
            let r = r.ok_or("no reserved buffer")?;
            let mut heap: Option<ID3D12Heap> = None;
            device
                .CreateHeap(
                    &D3D12_HEAP_DESC {
                        SizeInBytes: mapped,
                        Properties: D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
                        Alignment: 0,
                        Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
                    },
                    &mut heap,
                )
                .map_err(err)?;
            let heap = heap.ok_or("no heap")?;
            let tiles = mapped.div_ceil(65536) as u32;
            let start = D3D12_TILED_RESOURCE_COORDINATE::default();
            let size = D3D12_TILE_REGION_SIZE { NumTiles: tiles, UseBox: false.into(), Width: tiles, Height: 1, Depth: 1 };
            let flags = D3D12_TILE_RANGE_FLAG_NONE;
            let offset = 0u32;
            self.queue.UpdateTileMappings(&r, 1, Some(&start), Some(&size), &heap, 1, Some(&flags), Some(&offset), Some(&tiles), D3D12_TILE_MAPPING_FLAG_NONE);
            self.root_heaps.borrow_mut().push(heap);
            Ok(r)
        }
    }
}

fn gpu_va(r: &ID3D12Resource) -> u64 {
    // SAFETY: a plain query on a buffer.
    unsafe { r.GetGPUVirtualAddress() }
}

fn committed(device: &ID3D12Device, heap: D3D12_HEAP_TYPE, desc: &D3D12_RESOURCE_DESC, state: D3D12_RESOURCE_STATES, clear: Option<&D3D12_CLEAR_VALUE>) -> Result<ID3D12Resource, String> {
    let props = D3D12_HEAP_PROPERTIES { Type: heap, ..Default::default() };
    let mut r: Option<ID3D12Resource> = None;
    // SAFETY: valid descriptions and out pointer.
    unsafe { device.CreateCommittedResource(&props, D3D12_HEAP_FLAG_NONE, desc, state, clear.map(|c| c as *const _), &mut r) }.map_err(err)?;
    r.ok_or_else(|| "no resource".to_owned())
}

fn buffer_desc(bytes: u64, flags: D3D12_RESOURCE_FLAGS) -> D3D12_RESOURCE_DESC {
    D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: bytes,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        Flags: flags,
        ..Default::default()
    }
}

fn upload(device: &ID3D12Device, bytes: u64) -> Result<ID3D12Resource, String> {
    committed(device, D3D12_HEAP_TYPE_UPLOAD, &buffer_desc(bytes, D3D12_RESOURCE_FLAG_NONE), D3D12_RESOURCE_STATE_GENERIC_READ, None)
}

fn readback(device: &ID3D12Device, bytes: u64) -> Result<ID3D12Resource, String> {
    committed(device, D3D12_HEAP_TYPE_READBACK, &buffer_desc(bytes, D3D12_RESOURCE_FLAG_NONE), D3D12_RESOURCE_STATE_COPY_DEST, None)
}

fn default_buffer(device: &ID3D12Device, bytes: u64) -> Result<ID3D12Resource, String> {
    committed(device, D3D12_HEAP_TYPE_DEFAULT, &buffer_desc(bytes, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS), D3D12_RESOURCE_STATE_COMMON, None)
}

/// Writes `bytes` at `at` of an upload buffer.
fn write(r: &ID3D12Resource, at: u64, bytes: &[u8]) -> Result<(), String> {
    // SAFETY: checked against the buffer's size; an upload buffer maps.
    unsafe {
        if at + bytes.len() as u64 > r.GetDesc().Width {
            return Err("a write past an upload buffer".into());
        }
        let mut p = std::ptr::null_mut();
        r.Map(0, None, Some(&mut p)).map_err(err)?;
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), p.cast::<u8>().add(at as usize), bytes.len());
        r.Unmap(0, None);
    }
    Ok(())
}

fn format_bytes(f: DXGI_FORMAT) -> u32 {
    match f {
        DXGI_FORMAT_R32G32B32A32_FLOAT | DXGI_FORMAT_R32G32B32A32_UINT | DXGI_FORMAT_R32G32B32A32_SINT => 16,
        DXGI_FORMAT_R16G16B16A16_FLOAT | DXGI_FORMAT_R16G16B16A16_UINT | DXGI_FORMAT_R32G32_FLOAT | DXGI_FORMAT_R32G32_UINT => 8,
        DXGI_FORMAT_R8_UNORM => 1,
        DXGI_FORMAT_R16G16_FLOAT | DXGI_FORMAT_R16G16_UNORM => 4,
        _ => 4,
    }
}

/// The stride table's extra bits for a typed view of an integer format.
fn view_flags(f: DXGI_FORMAT) -> u32 {
    match f {
        DXGI_FORMAT_R32_UINT | DXGI_FORMAT_R16G16B16A16_UINT | DXGI_FORMAT_R32G32_UINT | DXGI_FORMAT_R32G32B32A32_UINT => VIEW_INTEGER,
        DXGI_FORMAT_R32G32B32A32_SINT => VIEW_INTEGER | VIEW_SIGNED,
        _ => 0,
    }
}

fn tex_layout(device: &ID3D12Device, res: &ID3D12Resource, texel: u32) -> Layout {
    // SAFETY: plain queries.
    unsafe {
        let desc = res.GetDesc();
        let planes = if desc.Format == DXGI_FORMAT_D32_FLOAT_S8X24_UINT { 2 } else { 1 };
        let subs = u32::from(desc.MipLevels) * if desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D { 1 } else { u32::from(desc.DepthOrArraySize) } * planes;
        let mut foot = vec![D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default(); subs as usize];
        let mut rows = vec![0u32; subs as usize];
        let mut row_bytes = vec![0u64; subs as usize];
        let mut total = 0u64;
        device.GetCopyableFootprints(&desc, 0, subs, 0, Some(foot.as_mut_ptr()), Some(rows.as_mut_ptr()), Some(row_bytes.as_mut_ptr()), Some(&mut total));
        Layout::Texture { foot, rows, row_bytes, total, texel }
    }
}

fn texture(device: &ID3D12Device, dim: u8, format: DXGI_FORMAT, uav: bool) -> Result<(ID3D12Resource, Layout), String> {
    let (d, w, h, depth, mips) = match dim {
        0 => (D3D12_RESOURCE_DIMENSION_TEXTURE1D, 256, 1, 1, 9),
        2 => (D3D12_RESOURCE_DIMENSION_TEXTURE3D, 32, 32, 8, 6),
        3 => (D3D12_RESOURCE_DIMENSION_TEXTURE2D, 32, 32, 6, 6),
        4 => (D3D12_RESOURCE_DIMENSION_TEXTURE1D, 256, 1, 4, 9),
        5 => (D3D12_RESOURCE_DIMENSION_TEXTURE2D, 64, 64, 4, 7),
        _ if uav => (D3D12_RESOURCE_DIMENSION_TEXTURE2D, 256, 256, 1, 1),
        _ => (D3D12_RESOURCE_DIMENSION_TEXTURE2D, 64, 64, 1, 7),
    };
    let desc = D3D12_RESOURCE_DESC {
        Dimension: d,
        Width: w,
        Height: h,
        DepthOrArraySize: depth,
        MipLevels: if uav || std::env::var_os("V2DIFF_TEX_MIPS1").is_some() { 1 } else { mips },
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
        Flags: if uav { D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS } else { D3D12_RESOURCE_FLAG_NONE },
        ..Default::default()
    };
    let res = committed(device, D3D12_HEAP_TYPE_DEFAULT, &desc, D3D12_RESOURCE_STATE_COMMON, None)?;
    let texel = format_bytes(format);
    let layout = tex_layout(device, &res, texel);
    Ok((res, layout))
}

fn target(device: &ID3D12Device, format: DXGI_FORMAT, depth: bool) -> Result<ID3D12Resource, String> {
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: u64::from(RT_SIZE),
        Height: RT_SIZE,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
        Flags: if depth { D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL } else { D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET },
        ..Default::default()
    };
    committed(device, D3D12_HEAP_TYPE_DEFAULT, &desc, D3D12_RESOURCE_STATE_COMMON, None)
}

fn point_sampler() -> D3D12_SAMPLER_DESC {
    D3D12_SAMPLER_DESC {
        Filter: D3D12_FILTER_MIN_MAG_MIP_POINT,
        AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        MipLODBias: 0.0,
        MaxAnisotropy: 1,
        ComparisonFunc: D3D12_COMPARISON_FUNC_NEVER,
        BorderColor: [0.0; 4],
        MinLOD: 0.0,
        MaxLOD: f32::MAX,
    }
}

fn random_sampler(r: &mut Rng, compare: bool) -> D3D12_SAMPLER_DESC {
    let modes = [D3D12_TEXTURE_ADDRESS_MODE_WRAP, D3D12_TEXTURE_ADDRESS_MODE_MIRROR, D3D12_TEXTURE_ADDRESS_MODE_CLAMP, D3D12_TEXTURE_ADDRESS_MODE_BORDER];
    let filter = if compare {
        r.pick(&[D3D12_FILTER_COMPARISON_MIN_MAG_MIP_POINT, D3D12_FILTER_COMPARISON_MIN_MAG_LINEAR_MIP_POINT, D3D12_FILTER_COMPARISON_MIN_MAG_MIP_LINEAR])
    } else {
        r.pick(&[D3D12_FILTER_MIN_MAG_MIP_POINT, D3D12_FILTER_MIN_MAG_LINEAR_MIP_POINT, D3D12_FILTER_MIN_MAG_MIP_LINEAR, D3D12_FILTER_ANISOTROPIC, D3D12_FILTER_MINIMUM_MIN_MAG_MIP_LINEAR, D3D12_FILTER_MAXIMUM_MIN_MAG_MIP_LINEAR])
    };
    D3D12_SAMPLER_DESC {
        Filter: filter,
        AddressU: r.pick(&modes),
        AddressV: r.pick(&modes),
        AddressW: r.pick(&modes),
        MipLODBias: r.pick(&[0.0, 0.0, -1.0, 0.5]),
        MaxAnisotropy: r.pick(&[1, 4, 16]),
        ComparisonFunc: if compare { r.pick(&[D3D12_COMPARISON_FUNC_LESS_EQUAL, D3D12_COMPARISON_FUNC_GREATER, D3D12_COMPARISON_FUNC_LESS]) } else { D3D12_COMPARISON_FUNC_NEVER },
        BorderColor: r.pick(&[[0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0]]),
        MinLOD: 0.0,
        MaxLOD: f32::MAX,
    }
}

/// The vertex buffer of a pixel program's draw: a large pair of triangles
/// (one turned each way, so both faces) and small triangles in their own
/// cells (partial quads and helper lanes); every input of every vertex from
/// the seed's mix, positions placed, clip and cull distances positive.
/// `outputs` is the vertex stage's output signature, in its input order.
fn vertices(device: &ID3D12Device, outputs: &[SigInfo], seed: u64, mix: Mix) -> Result<(ID3D12Resource, u32, u32), String> {
    let stride: u32 = outputs.iter().map(|e| u32::from(e.cols) * 4).sum();
    // Pixel corners of each triangle.
    let mut tris: Vec<[(f32, f32); 3]> = vec![[(0.0, 0.0), (40.0, 0.0), (0.0, 40.0)], [(40.0, 0.0), (0.0, 40.0), (40.0, 40.0)]];
    let mut r = Rng::keyed(seed, &[8]);
    for cy in 0..8 {
        for cx in 0..8 {
            if cx < 5 && cy < 5 {
                continue;
            }
            let (ox, oy) = (cx as f32 * 8.0, cy as f32 * 8.0);
            let mut p = || (ox + 0.5 + r.below(60) as f32 / 10.0, oy + 0.5 + r.below(60) as f32 / 10.0);
            tris.push([p(), p(), p()]);
        }
    }
    let count = tris.len() as u32 * 3;
    let mut data = vec![0u8; (stride * count) as usize];
    let mut at = 0usize;
    for (t, tri) in tris.iter().enumerate() {
        for (v, &(px, py)) in tri.iter().enumerate() {
            let mut rv = Rng::keyed(seed, &[9, t as u64, v as u64]);
            let w = if t % 3 == 2 { 2.0f32 } else { 1.0 };
            let z = 0.125 + (rv.below(96) as f32) / 128.0;
            for e in outputs {
                for c in 0..e.cols {
                    let word = match e.kind {
                        3 => {
                            let x = (px / RT_SIZE as f32) * 2.0 - 1.0;
                            let y = 1.0 - (py / RT_SIZE as f32) * 2.0;
                            [x * w, y * w, z * w, w][usize::from(c)].to_bits()
                        }
                        6 | 7 => (1.0f32 + rv.below(8) as f32).to_bits(),
                        _ => rng::word(&mut rv, mix),
                    };
                    data[at..at + 4].copy_from_slice(&word.to_le_bytes());
                    at += 4;
                }
            }
        }
    }
    let buf = upload(device, u64::from(stride * count))?;
    write(&buf, 0, &data)?;
    Ok((buf, stride, count))
}
