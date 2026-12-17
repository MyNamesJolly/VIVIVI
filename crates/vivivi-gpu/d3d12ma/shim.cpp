// The layer's use of D3D12 Memory Allocator (D3D12MemAlloc.h, D3D12MemAlloc.cpp: AMD's, v3.3.0, as
// released; LICENSE.txt, NOTICES.txt), as C functions for `vivivi_gpu::texheap`.
//
// A texture is placed in a piece of a heap of one of three pools of the allocator's: by what the heap
// may hold (textures that are targets, and those that are not: as the lowest heap tier wants them),
// and the textures placed on 4 KiB apart from the others (below).
// The pools have a fixed heap size. That is what keeps the allocator's own budget rule out: in its
// default pools, and in a pool that sizes its heaps itself, an allocation made while the process is
// over the system's budget gets a heap of its own before the heaps there are looked at
// (`CalcAllocationParams`, `AllocateMemory`), so their free space is never taken again and every
// texture is a heap. A pool with a fixed heap size has no such path. Whether a pool may make a heap
// is the caller's word (`grow`).
//
// A small texture is placed on 4 KiB where the host allows it (`on_4k`): at the default alignment
// every texture takes a multiple of 64 KiB, and most streamed textures are smaller than that. The
// allocator asks for it only on its own `CreateResource` path, which would own the texture; here
// the caller's `AllocateMemory` is given the sizes the device answers. These textures have heaps of
// their own: tens of thousands of pieces of a few KiB, taken and given back among pieces of
// megabytes, leave free space in which no large texture fits, and a heap is then made for one with
// hundreds of megabytes free (a drive as a Series S: 12 heaps made so with 600 to 870 MB free).
//
// The piece is the texture's private data, so it goes back to the allocator when the host destroys
// the texture, whoever held it last.
#include "D3D12MemAlloc.h"
#include <atomic>

// Times of the placement's parts, kept only while asked for (`vivivi_d3d12ma_timed`; the layer's
// VIVIVI_MIPS_TIMES): [0] pieces taken, [1] their ns, [2] those of SLOW ns or more (a heap made for
// the piece, or a wait for a heap another thread makes: the pool's lock is held while one is made),
// [3] their ns, [4] the longest take's ns, [5] CreatePlacedResource ns, [6] ns of giving the piece
// to the texture, [7] textures the device refused.
static std::atomic<int> g_timed{0};
static std::atomic<UINT64> g_times[8];
static const UINT64 SLOW = 250000;
static UINT64 now_ns() {
    static LARGE_INTEGER rate = {};
    if (rate.QuadPart == 0) QueryPerformanceFrequency(&rate);
    LARGE_INTEGER c;
    QueryPerformanceCounter(&c);
    return (UINT64)((double)c.QuadPart * 1e9 / (double)rate.QuadPart);
}
namespace D3D12MA {
extern std::atomic<UINT64> vivivi_d3d12ma_block_times[6];
extern std::atomic<UINT64> vivivi_d3d12ma_lock_times[6];
extern std::atomic<int> vivivi_d3d12ma_flags;
}
// The priority no thread is below while it places a texture (0: as it comes; `vivivi_d3d12ma_floor`),
// and the placements whose thread was raised for them. A placement holds its pool's lock, and the
// device's own inside CreatePlacedResource: a thread of low priority that loses the processor there
// (the title's streaming threads run as low as idle priority) keeps every other placement waiting,
// the submit thread's among them, until it runs again.
extern "C" UINT32 vivivi_floor_tex_enter();
extern "C" void vivivi_floor_tex_leave(UINT32 token);
static std::atomic<int> g_floor{0};
static std::atomic<UINT64> g_raised{0};
extern "C" void vivivi_d3d12ma_floor(int level) { g_floor.store(level, std::memory_order_relaxed); }
struct Floor {
    UINT32 token = 0;
    Floor() {
        const int floor = g_floor.load(std::memory_order_relaxed);
        if (floor == 0) return;
        token = vivivi_floor_tex_enter();
        if (token != 0) {
            g_raised.fetch_add(1, std::memory_order_relaxed);
        }
    }
    ~Floor() {
        if (token != 0) vivivi_floor_tex_leave(token);
    }
};

extern "C" void vivivi_d3d12ma_timed(int on) {
    g_timed.store(on, std::memory_order_relaxed);
    if (on) D3D12MA::vivivi_d3d12ma_flags.fetch_or(1, std::memory_order_relaxed);
    else D3D12MA::vivivi_d3d12ma_flags.fetch_and(~1, std::memory_order_relaxed);
}
// The allocator asks the system for nothing under a pool's lock (`D3D12MemAlloc.cpp`, the flags'
// bit 1), and `vivivi_d3d12ma_bytes` reads the allocator's own counts alone.
extern "C" void vivivi_d3d12ma_fast(int on) {
    if (on) D3D12MA::vivivi_d3d12ma_flags.fetch_or(2, std::memory_order_relaxed);
    else D3D12MA::vivivi_d3d12ma_flags.fetch_and(~2, std::memory_order_relaxed);
}
// The times since the last call (`out`: 21 values, the last the placements whose thread was raised for them: the 8 above; then the pools' heaps made under
// their lock, their ns, heaps destroyed, their ns, heaps made ahead with no lock held, their ns;
// then ns allocations waited for a pool's lock, waits of 0.25 ms or more, their ns, ns in the
// system's video memory queries, queries of 0.25 ms or more, their ns: `D3D12MemAlloc.cpp`).
extern "C" void vivivi_d3d12ma_times(UINT64* out) {
    for (int i = 0; i < 8; ++i) out[i] = g_times[i].exchange(0, std::memory_order_relaxed);
    for (int i = 0; i < 6; ++i) out[8 + i] = D3D12MA::vivivi_d3d12ma_block_times[i].exchange(0, std::memory_order_relaxed);
    for (int i = 0; i < 6; ++i) out[14 + i] = D3D12MA::vivivi_d3d12ma_lock_times[i].exchange(0, std::memory_order_relaxed);
    out[20] = g_raised.exchange(0, std::memory_order_relaxed);
}


// {5C2E8E1B-93F4-4B0C-A6D1-3E7F0B2A9C44}
static const GUID PIECE = { 0x5c2e8e1b, 0x93f4, 0x4b0c, { 0xa6, 0xd1, 0x3e, 0x7f, 0x0b, 0x2a, 0x9c, 0x44 } };

struct Heaps {
    D3D12MA::Allocator* allocator;
    // [0] textures that are no targets, [1] targets, [2] textures placed on 4 KiB (no targets).
    D3D12MA::Pool* pools[3];
    UINT64 block;
};

static D3D12_HEAP_FLAGS holds(int target) {
    return target ? D3D12_HEAP_FLAG_ALLOW_ONLY_RT_DS_TEXTURES : D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES;
}

// The allocator and its pools of heaps of `block` bytes.
extern "C" HRESULT vivivi_d3d12ma_create(ID3D12Device* device, IDXGIAdapter* adapter, UINT64 block, Heaps** heaps) {
    *heaps = nullptr;
    D3D12MA::ALLOCATOR_DESC desc = {};
    desc.pDevice = device;
    desc.pAdapter = adapter;
    // A heap is not zeroed at its making: a piece holds what the texture before it held anyway.
    desc.Flags = D3D12MA::ALLOCATOR_FLAG_DEFAULT_POOLS_NOT_ZEROED;
    Heaps made = {};
    made.block = block;
    HRESULT hr = D3D12MA::CreateAllocator(&desc, &made.allocator);
    for (int i = 0; SUCCEEDED(hr) && i < 3; ++i) {
        D3D12MA::POOL_DESC pool = {};
        pool.HeapProperties.Type = D3D12_HEAP_TYPE_DEFAULT;
        pool.HeapFlags = holds(i == 1) | D3D12MA_RECOMMENDED_HEAP_FLAGS;
        pool.BlockSize = block;
        hr = made.allocator->CreatePool(&pool, &made.pools[i]);
    }
    if (FAILED(hr)) {
        for (D3D12MA::Pool* pool : made.pools)
            if (pool) pool->Release();
        if (made.allocator) made.allocator->Release();
        return hr;
    }
    *heaps = new Heaps(made);
    return S_OK;
}

// The most a texture takes at the default alignment for the small alignment to be asked for it.
// The host allows 4 KiB for a texture whose most detailed level is 64 KiB at most, and such a
// texture with all its levels takes under 128 KiB; the device says whether one asked is allowed.
static const UINT64 SMALL_MOST = 128 << 10;

// What `desc` takes placed on 4 KiB, where that is allowed and is less than `whole` (what it takes
// at the default alignment): `desc` then names that alignment, as the placed texture's description
// must. Not for a target (the host allows those only the default) nor a texture of several samples.
// A host that cannot place on 4 KiB answers with the default alignment, with a size made larger so
// that it can align the texture itself (vkd3d-proton, where the driver wants more), or with no
// size: each leaves `desc` as it was.
static bool on_4k(ID3D12Device* device, D3D12_RESOURCE_DESC* desc, D3D12_RESOURCE_ALLOCATION_INFO* whole) {
    if (whole->SizeInBytes > SMALL_MOST || desc->Alignment != 0 || desc->SampleDesc.Count != 1 ||
        desc->Layout != D3D12_TEXTURE_LAYOUT_UNKNOWN || desc->Dimension == D3D12_RESOURCE_DIMENSION_BUFFER ||
        (desc->Flags & (D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL)))
        return false;
    desc->Alignment = D3D12_SMALL_RESOURCE_PLACEMENT_ALIGNMENT;
    const D3D12_RESOURCE_ALLOCATION_INFO on = device->GetResourceAllocationInfo(0, 1, desc);
    if (on.SizeInBytes != UINT64_MAX && on.Alignment == D3D12_SMALL_RESOURCE_PLACEMENT_ALIGNMENT &&
        on.SizeInBytes < whole->SizeInBytes) {
        *whole = on;
        return true;
    }
    desc->Alignment = 0;
    return false;
}

// A texture of `desc` in `state`, placed in a piece of `info`'s size and alignment (what the device
// answered for `desc`) of a heap, of the pool of the textures on 4 KiB with `on_small`; `how` as
// `vivivi_d3d12ma_texture`'s, without the 4.
static HRESULT place(Heaps* heaps, ID3D12Device* device, const D3D12_RESOURCE_DESC* desc,
                     const D3D12_RESOURCE_ALLOCATION_INFO* info, bool on_small, D3D12_RESOURCE_STATES state, BOOL grow,
                     ID3D12Resource** texture, UINT32* how) {
    *texture = nullptr;
    *how = 0;
    const int target = (desc->Flags & (D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL)) != 0;
    D3D12MA::Allocation* piece = nullptr;
    HRESULT hr;
    const bool timed = g_timed.load(std::memory_order_relaxed) != 0;
    const UINT64 t0 = timed ? now_ns() : 0;
    {
        // Only hold the priority floor across AllocateMemory (which takes
        // BlockVector::m_Mutex), releasing it before CreatePlacedResource so
        // BELOW_NORMAL background texture workers do not preempt render/update
        // threads during driver/kernel resource creation.
        const Floor floor;
        if (info->SizeInBytes > heaps->block) {
            D3D12MA::ALLOCATION_DESC own = {};
            own.HeapType = D3D12_HEAP_TYPE_DEFAULT;
            own.ExtraHeapFlags = holds(target);
            own.Flags = D3D12MA::ALLOCATION_FLAG_COMMITTED;
            hr = heaps->allocator->AllocateMemory(&own, info, &piece);
            *how = 2;
        } else {
            D3D12MA::ALLOCATION_DESC in = {};
            in.CustomPool = heaps->pools[on_small ? 2 : target];
            in.Flags = grow ? D3D12MA::ALLOCATION_FLAG_NONE : D3D12MA::ALLOCATION_FLAG_NEVER_ALLOCATE;
            hr = heaps->allocator->AllocateMemory(&in, info, &piece);
            if (FAILED(hr) && !grow) {
                in.Flags = D3D12MA::ALLOCATION_FLAG_NONE;
                hr = heaps->allocator->AllocateMemory(&in, info, &piece);
                *how = 1;
            }
        }
    }
    if (FAILED(hr)) return hr;
    const UINT64 t1 = timed ? now_ns() : 0;
    hr = device->CreatePlacedResource(piece->GetHeap(), piece->GetOffset(), desc, state, nullptr, IID_PPV_ARGS(texture));
    const UINT64 t2 = timed ? now_ns() : 0;
    if (SUCCEEDED(hr)) hr = (*texture)->SetPrivateDataInterface(PIECE, piece);
    // The texture holds the piece now; where it does not, this gives the piece back.
    piece->Release();
    if (timed) {
        const UINT64 t3 = now_ns();
        const UINT64 take = t1 - t0;
        g_times[0].fetch_add(1, std::memory_order_relaxed);
        g_times[1].fetch_add(take, std::memory_order_relaxed);
        if (take >= SLOW) {
            g_times[2].fetch_add(1, std::memory_order_relaxed);
            g_times[3].fetch_add(take, std::memory_order_relaxed);
        }
        UINT64 longest = g_times[4].load(std::memory_order_relaxed);
        while (take > longest && !g_times[4].compare_exchange_weak(longest, take, std::memory_order_relaxed)) {}
        g_times[5].fetch_add(t2 - t1, std::memory_order_relaxed);
        g_times[6].fetch_add(t3 - t2, std::memory_order_relaxed);
        if (FAILED(hr)) g_times[7].fetch_add(1, std::memory_order_relaxed);
    }
    if (FAILED(hr) && *texture) {
        (*texture)->Release();
        *texture = nullptr;
    }
    return hr;
}

// A texture of `asked` in `state`, placed in a piece of a heap; `bytes` is the piece's size. With
// `grow` its pool may make a heap for it; without, it is placed in the heaps there are, and only
// where none has room is a heap made all the same (`how` 1: the texture is needed). A texture
// larger than a heap gets a heap of its own (`how` 2). `how` has 4 added for a texture placed on
// 4 KiB, and `saved` is what that took less than the default alignment would have. A texture the
// device said it places on 4 KiB and then does not is placed at the default alignment.
// Direct-mapped cache of `GetResourceAllocationInfo` (both default alignment
// and 4 KiB small alignment) keyed by device + D3D12_RESOURCE_DESC shape.
// Almost all streamed textures share a few hundred distinct shapes, avoiding
// hundreds of thousands of redundant driver calls on texture creation.
struct AllocInfoKey {
    ID3D12Device* device;
    UINT64 width;
    UINT32 height;
    UINT16 depth_or_array;
    UINT16 mip_levels;
    UINT32 dimension;
    UINT32 format;
    UINT32 sample_count;
    UINT32 sample_quality;
    UINT32 layout;
    UINT32 flags;
    UINT64 alignment;
};

struct AllocInfoEntry {
    bool valid;
    AllocInfoKey key;
    D3D12_RESOURCE_ALLOCATION_INFO whole;
    bool has_4k;
    D3D12_RESOURCE_ALLOCATION_INFO info_4k;
};

static const size_t ALLOC_CACHE_SLOTS = 4096;
static SRWLOCK g_alloc_cache_lock = SRWLOCK_INIT;
static AllocInfoEntry g_alloc_cache[ALLOC_CACHE_SLOTS] = {};

static inline size_t alloc_info_hash(const AllocInfoKey& k) {
    UINT64 h = (UINT64)(uintptr_t)k.device;
    h ^= k.width * 0x9e3779b97f4a7c15ULL;
    h = (h ^ (h >> 30)) * 0xbf58476d1ce4e5b9ULL;
    h ^= ((UINT64)k.height << 32) | ((UINT64)k.depth_or_array << 16) | k.mip_levels;
    h = (h ^ (h >> 27)) * 0x94d049bb133111ebULL;
    h ^= ((UINT64)k.format << 32) | ((UINT64)k.flags << 8) | k.dimension;
    h ^= ((UINT64)k.sample_count << 40) | ((UINT64)k.layout << 16) | k.alignment;
    return (size_t)((h ^ (h >> 31)) & (ALLOC_CACHE_SLOTS - 1));
}

static inline bool alloc_info_eq(const AllocInfoKey& a, const AllocInfoKey& b) {
    return a.device == b.device && a.width == b.width && a.height == b.height &&
           a.depth_or_array == b.depth_or_array && a.mip_levels == b.mip_levels &&
           a.dimension == b.dimension && a.format == b.format &&
           a.sample_count == b.sample_count && a.sample_quality == b.sample_quality &&
           a.layout == b.layout && a.flags == b.flags && a.alignment == b.alignment;
}

static void lookup_alloc_info(ID3D12Device* device, const D3D12_RESOURCE_DESC* asked,
                              D3D12_RESOURCE_ALLOCATION_INFO* whole_out, bool* has_4k_out,
                              D3D12_RESOURCE_ALLOCATION_INFO* info_4k_out) {
    AllocInfoKey key = {
        device,
        asked->Width,
        asked->Height,
        asked->DepthOrArraySize,
        asked->MipLevels,
        (UINT32)asked->Dimension,
        (UINT32)asked->Format,
        asked->SampleDesc.Count,
        asked->SampleDesc.Quality,
        (UINT32)asked->Layout,
        (UINT32)asked->Flags,
        asked->Alignment,
    };
    const size_t slot = alloc_info_hash(key);
    AcquireSRWLockShared(&g_alloc_cache_lock);
    const AllocInfoEntry& e = g_alloc_cache[slot];
    if (e.valid && alloc_info_eq(e.key, key)) {
        *whole_out = e.whole;
        *has_4k_out = e.has_4k;
        *info_4k_out = e.info_4k;
        ReleaseSRWLockShared(&g_alloc_cache_lock);
        return;
    }
    ReleaseSRWLockShared(&g_alloc_cache_lock);

    D3D12_RESOURCE_DESC desc = *asked;
    D3D12_RESOURCE_ALLOCATION_INFO whole = device->GetResourceAllocationInfo(0, 1, &desc);
    D3D12_RESOURCE_ALLOCATION_INFO info = whole;
    bool has_4k = (whole.SizeInBytes != UINT64_MAX) && on_4k(device, &desc, &info);
    *whole_out = whole;
    *has_4k_out = has_4k;
    *info_4k_out = info;
    if (whole.SizeInBytes != UINT64_MAX) {
        AcquireSRWLockExclusive(&g_alloc_cache_lock);
        g_alloc_cache[slot] = { true, key, whole, has_4k, info };
        ReleaseSRWLockExclusive(&g_alloc_cache_lock);
    }
}

extern "C" HRESULT vivivi_d3d12ma_texture(Heaps* heaps, ID3D12Device* device, const D3D12_RESOURCE_DESC* asked,
                                           D3D12_RESOURCE_STATES state, BOOL grow, ID3D12Resource** texture,
                                           UINT64* bytes, UINT32* how, UINT64* saved) {
    *texture = nullptr;
    *how = 0;
    *saved = 0;
    D3D12_RESOURCE_ALLOCATION_INFO whole = {};
    D3D12_RESOURCE_ALLOCATION_INFO info = {};
    bool has_4k = false;
    lookup_alloc_info(device, asked, &whole, &has_4k, &info);
    if (whole.SizeInBytes == UINT64_MAX) return E_INVALIDARG;
    D3D12_RESOURCE_DESC desc = *asked;
    if (has_4k) {
        desc.Alignment = D3D12_SMALL_RESOURCE_PLACEMENT_ALIGNMENT;
        *bytes = info.SizeInBytes;
        if (SUCCEEDED(place(heaps, device, &desc, &info, true, state, grow, texture, how))) {
            *how += 4;
            *saved = whole.SizeInBytes - info.SizeInBytes;
            return S_OK;
        }
        desc.Alignment = 0;
    }
    *bytes = whole.SizeInBytes;
    return place(heaps, device, &desc, &whole, false, state, grow, texture, how);
}

// The bytes of the allocator's heaps of the card's own memory, and those of them in pieces taken (the
// allocator's own counts; no pass over its heaps).
extern "C" void vivivi_d3d12ma_bytes(Heaps* heaps, UINT64* all, UINT64* taken) {
    if (D3D12MA::vivivi_d3d12ma_flags.load(std::memory_order_relaxed) & 2) {
        D3D12MA::Statistics own = {};
        heaps->allocator->ViviviStatistics(&own);
        *all = own.BlockBytes;
        *taken = own.AllocationBytes;
        return;
    }
    D3D12MA::Budget own = {};
    heaps->allocator->GetBudget(&own, nullptr);
    *all = own.Stats.BlockBytes;
    *taken = own.Stats.AllocationBytes;
}

// The pools' heaps: their count and bytes (a pass over them, for a line said now and then). What
// `vivivi_d3d12ma_bytes` counts beyond these bytes is in heaps of one texture.
extern "C" void vivivi_d3d12ma_blocks(Heaps* heaps, UINT64* count, UINT64* bytes) {
    *count = 0;
    *bytes = 0;
    for (D3D12MA::Pool* pool : heaps->pools) {
        D3D12MA::Statistics s = {};
        pool->GetStatistics(&s);
        *count += s.BlockCount;
        *bytes += s.BlockBytes;
    }
}

// So many empty heaps of pool `pool` are kept when textures leave it, in place of one.
extern "C" void vivivi_d3d12ma_keep(Heaps* heaps, int pool, UINT32 count) { heaps->pools[pool]->ViviviKeepEmpty(count); }

// One more heap for pool `pool` if it has fewer than `want` empty ones, made with no lock of the
// pool's held: 1 made, 0 none needed, the failure otherwise.
extern "C" HRESULT vivivi_d3d12ma_spare(Heaps* heaps, int pool, UINT32 want) {
    D3D12MA::Pool* p = heaps->pools[pool];
    if (p->ViviviEmptyBlocks() >= want) return 0;
    const HRESULT hr = p->ViviviAddBlock();
    return FAILED(hr) ? hr : 1;
}
