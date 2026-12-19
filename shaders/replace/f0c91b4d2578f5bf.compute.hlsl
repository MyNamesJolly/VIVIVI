// f0c91b4d2578f5bf.compute.hlsl (Wave 14A native HLSL rebuild, mode=full wave64)
// Restored via dxil-spirv + spirv-cross SM 6.6; bindings: ResourceDescriptorHeap + raw t252/t253.
// Optimizations: coalesced_loads=53, precise_removed=662, legacy_mul_removed=254, simp={'asuint_asfloat': 71, 't252_clamp': 39, 'byte_addr_mask': 17, 'double_clamp': 0, 'unmask_aligned': 0, 't253_clamp': 0}.

static uint _108;
static bool _7376;

cbuffer _33_35 : register(b0, space0)
{
    float4 _35_m0[2] : packoffset(c0);
};






ByteAddressBuffer table_lists : register(t252, space1);
ByteAddressBuffer view_shifts : register(t253, space1);

Buffer<float4> heap_Buffer_float4(uint i) { Buffer<float4> r = ResourceDescriptorHeap[i]; return r; }
ByteAddressBuffer heap_ByteAddressBuffer(uint i) { ByteAddressBuffer r = ResourceDescriptorHeap[i]; return r; }
RWTexture2D<float4> heap_RWTexture2D_float4(uint i) { RWTexture2D<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture2D<float4> heap_Texture2D_float4(uint i) { Texture2D<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture2D<uint4> heap_Texture2D_uint4(uint i) { Texture2D<uint4> r = ResourceDescriptorHeap[i]; return r; }

SamplerState _38 : register(s0, space0);

static uint3 gl_WorkGroupID;
static uint gl_LocalInvocationIndex;
struct SPIRV_Cross_Input
{
    uint3 gl_WorkGroupID : SV_GroupID;
    uint gl_LocalInvocationIndex : SV_GroupIndex;
};

uint spvPackHalf2x16(float2 value)
{
    uint2 Packed = f32tof16(value);
    return Packed.x | (Packed.y << 16);
}

float2 spvUnpackHalf2x16(uint value)
{
    return f16tof32(uint2(value & 0xffff, value >> 16));
}

uint spvBitfieldUExtract(uint Base, uint Offset, uint Count)
{
    uint Mask = Count == 32 ? 0xffffffff : ((1 << Count) - 1);
    return (Base >> Offset) & Mask;
}

uint2 spvBitfieldUExtract(uint2 Base, uint Offset, uint Count)
{
    uint Mask = Count == 32 ? 0xffffffff : ((1 << Count) - 1);
    return (Base >> Offset) & Mask;
}

uint3 spvBitfieldUExtract(uint3 Base, uint Offset, uint Count)
{
    uint Mask = Count == 32 ? 0xffffffff : ((1 << Count) - 1);
    return (Base >> Offset) & Mask;
}

uint4 spvBitfieldUExtract(uint4 Base, uint Offset, uint Count)
{
    uint Mask = Count == 32 ? 0xffffffff : ((1 << Count) - 1);
    return (Base >> Offset) & Mask;
}

int spvBitfieldSExtract(int Base, int Offset, int Count)
{
    int Mask = Count == 32 ? -1 : ((1 << Count) - 1);
    int Masked = (Base >> Offset) & Mask;
    int ExtendShift = (32 - Count) & 31;
    return (Masked << ExtendShift) >> ExtendShift;
}

int2 spvBitfieldSExtract(int2 Base, int Offset, int Count)
{
    int Mask = Count == 32 ? -1 : ((1 << Count) - 1);
    int2 Masked = (Base >> Offset) & Mask;
    int ExtendShift = (32 - Count) & 31;
    return (Masked << ExtendShift) >> ExtendShift;
}

int3 spvBitfieldSExtract(int3 Base, int Offset, int Count)
{
    int Mask = Count == 32 ? -1 : ((1 << Count) - 1);
    int3 Masked = (Base >> Offset) & Mask;
    int ExtendShift = (32 - Count) & 31;
    return (Masked << ExtendShift) >> ExtendShift;
}

int4 spvBitfieldSExtract(int4 Base, int Offset, int Count)
{
    int Mask = Count == 32 ? -1 : ((1 << Count) - 1);
    int4 Masked = (Base >> Offset) & Mask;
    int ExtendShift = (32 - Count) & 31;
    return (Masked << ExtendShift) >> ExtendShift;
}

uint ByteAddressMask(uint index, uint stride)
{
    return index & (4294967295u / stride);
}

void comp_main()
{
    uint _51 = WaveReadLaneFirst(gl_LocalInvocationIndex);
    uint _58 = ((_51 & 4294967232u) + WaveGetLaneIndex()) & 63u;
    uint4 _68 = asuint(_35_m0[1u]);
    uint _69 = _68.y;
    uint _73 = ((_58 << 15u) & 1431633920u) | (21845u & _58);
    uint _76 = 858993459u & ((_73 >> 1u) | _73);
    uint _79 = _68.x;
    uint _93 = table_lists.Load((((((_79 + 5664u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _95 = int(_93) < int(0u);
    uint _100 = _95 ? (_93 << 4u) : 0u;
    uint _101 = min((_95 ? 606783u : _93), 999999u);
    uint _118 = 252645135u & ((_76 >> 2u) | _76);
    uint _121 = (_118 >> 4u) | _118;
    uint _128 = 16u & 31u;
    uint _135 = (gl_WorkGroupID.x << 3u) + (255u & _121);
    uint _137 = (gl_WorkGroupID.y << 3u) + spvBitfieldUExtract(_121, _128, min((8u & 31u), (32u - _128)));
    float4 _152 = heap_Texture2D_float4(min(table_lists.Load((((((_79 + 3520u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_135, _137), 0u));
    float _155 = _152.x;
    uint _156 = asuint(_155);
    uint _164 = table_lists.Load(((min(((_69 >> 5u) << 2u), 2147483584u)) & 0xFFFFFFFCu));
    bool _165 = int(_164) < int(0u);
    uint _167 = _164 << 4u;
    uint _168 = min((_165 ? 606783u : _164), 999999u);
    uint _182 = min(table_lists.Load((((((_69 + 64u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
    uint _207;
    if (asuint(asfloat(uint3(_108, _108, heap_ByteAddressBuffer(_101).Load(((((_100 + 2512u) >> 2u) + 2u) << 2u)))).z) == 0u)
    {
        _207 = 0u;
    }
    else
    {
        _207 = uint(0u != heap_Texture2D_uint4(min(table_lists.Load((((((_79 + 1664u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_135 >> 4u, _137 >> 4u), 0u)).x);
    }
    bool _211 = (0.0f == _155) || (0u != _207);
    if (_211)
    {
        uint _228;
        if (_165)
        {
            _228 = _167;
        }
        else
        {
            uint _212 = min(_164, 2097151u);
            _228 = view_shifts.Load(((_212) << 2u));
        }
        uint _229 = 68u + _228;
        uint _233 = ((_229 < _228) ? 68u : _229) >> 2u;
        float2 _241 = asfloat(heap_ByteAddressBuffer(_168).Load2(((_233) << 2u)));
        heap_RWTexture2D_float4(_182)[uint2(_135, _137)] = 1.0f.xxxx;
        float _248 = _241.x + (-1.0f);
        uint _252 = uint(min(float(_135), _248));
        float _253 = _241.y + (-1.0f);
        uint _255 = uint(min(float(_137), _253));
        heap_RWTexture2D_float4(min(table_lists.Load((((((_69 + 224u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_252, _255)] = 0.0f.xxxx;
        heap_RWTexture2D_float4(min(table_lists.Load((((((_69 + 128u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_252, _255)] = 0.0f.xxxx;
        heap_RWTexture2D_float4(min(table_lists.Load((((((_69 + 192u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_135, _137)] = 0.0f.xxxx;
    }
    bool _301 = !_211;
    uint4 _302 = WaveActiveBallot(_301);
    if ((countbits(_302.x) + countbits(_302.y)) != 0u)
    {
        uint _318 = table_lists.Load((((((_79 + 704u) >> 5u) << 2u)) & 0xFFFFFFFCu));
        bool _319 = int(_318) < int(0u);
        uint _321 = _318 << 4u;
        uint _322 = min((_319 ? 606783u : _318), 999999u);
        uint _332;
        if (_319)
        {
            _332 = _321;
        }
        else
        {
            uint _325 = min(_318, 2097151u);
            _332 = view_shifts.Load(((_325) << 2u));
        }
        uint _333 = 504u + _332;
        float4 _355 = heap_Texture2D_float4(min(table_lists.Load((((((_79 + 2336u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_135, _137), 0u));
        float _357 = _355.x;
        uint _358 = asuint(_357);
        float _359 = _355.y;
        uint _360 = asuint(_359);
        float _361 = _355.z;
        uint _362 = asuint(_361);
        float4 _377 = heap_Texture2D_float4(min(table_lists.Load((((((_79 + 3488u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_135, _137), 0u));
        float _386 = (-0.0f) - spvUnpackHalf2x16(heap_ByteAddressBuffer(_322).Load(((((_333 < _332) ? 504u : _333)) & 0xFFFFFFFCu)) >> 16u).x;
        float _390 = 1.0f / mad(0.503921568393707275390625f, 1.0f, _386);
        uint _391 = asuint(_390);
        uint _396 = (_391 >> 23u) & 255u;
        bool _401 = _396 == 255u;
        bool _402 = (_391 & 8388607u) == 0u;
        uint _410 = _401 ? 9u : ((_396 == 0u) ? (_402 ? 6u : 7u) : 8u);
        float _425 = 255.0f * _355.w;
        float _427 = 1.0f - _377.w;
        uint _428 = asuint(_427);
        uint _430 = 31u & uint(_425);
        float _431 = asfloat((((516u >> (((!_402) && _401) ? uint((_391 & 4194304u) != 0u) : (((_391 >> 31u) != 0u) ? (11u - _410) : _410))) & 1u) != 0u) ? (2147483647u & _391) : _391);
        float _432 = _431 * _427;
        uint _493;
        if (0u != _430)
        {
            uint _7945;
            if (1u != _430)
            {
                uint _7944;
                if (2u != _430)
                {
                    uint _7943;
                    if (3u != _430)
                    {
                        uint _7942;
                        if (4u != _430)
                        {
                            uint _7941;
                            if (5u != _430)
                            {
                                uint _7940;
                                if (6u != _430)
                                {
                                    uint _7939;
                                    if (7u != _430)
                                    {
                                        uint _7938;
                                        if (8u != _430)
                                        {
                                            uint _7937;
                                            if (9u != _430)
                                            {
                                                uint _7936;
                                                if (10u != _430)
                                                {
                                                    uint _7935;
                                                    if (11u != _430)
                                                    {
                                                        uint _7934;
                                                        if (12u != _430)
                                                        {
                                                            uint _7933;
                                                            if (28u != _430)
                                                            {
                                                                uint _7932;
                                                                if (29u != _430)
                                                                {
                                                                    uint _7931;
                                                                    if (13u != _430)
                                                                    {
                                                                        uint _7930;
                                                                        if (14u != _430)
                                                                        {
                                                                            uint _7929;
                                                                            if (15u != _430)
                                                                            {
                                                                                uint _7928;
                                                                                if (16u != _430)
                                                                                {
                                                                                    uint _7927;
                                                                                    if (17u != _430)
                                                                                    {
                                                                                        uint _7926;
                                                                                        if (18u != _430)
                                                                                        {
                                                                                            uint _7925;
                                                                                            if (19u != _430)
                                                                                            {
                                                                                                uint _7924;
                                                                                                if (20u != _430)
                                                                                                {
                                                                                                    uint _7923;
                                                                                                    if (21u != _430)
                                                                                                    {
                                                                                                        uint _7922;
                                                                                                        if (22u != _430)
                                                                                                        {
                                                                                                            uint _7921;
                                                                                                            if (23u != _430)
                                                                                                            {
                                                                                                                bool _473 = 24u != _430;
                                                                                                                uint _475 = _473 ? 33280u : 32832u;
                                                                                                                bool _480 = _473 && (25u != _430);
                                                                                                                _7921 = _480 ? ((_480 && (26u != _430)) ? (_480 ? ((_480 && (27u == _430)) ? 135184u : 0u) : _475) : 135168u) : _475;
                                                                                                            }
                                                                                                            else
                                                                                                            {
                                                                                                                _7921 = 576u;
                                                                                                            }
                                                                                                            _7922 = _7921;
                                                                                                        }
                                                                                                        else
                                                                                                        {
                                                                                                            _7922 = 1570u;
                                                                                                        }
                                                                                                        _7923 = _7922;
                                                                                                    }
                                                                                                    else
                                                                                                    {
                                                                                                        _7923 = 1058u;
                                                                                                    }
                                                                                                    _7924 = _7923;
                                                                                                }
                                                                                                else
                                                                                                {
                                                                                                    _7924 = 10u;
                                                                                                }
                                                                                                _7925 = _7924;
                                                                                            }
                                                                                            else
                                                                                            {
                                                                                                _7925 = 44u;
                                                                                            }
                                                                                            _7926 = _7925;
                                                                                        }
                                                                                        else
                                                                                        {
                                                                                            _7926 = 12u;
                                                                                        }
                                                                                        _7927 = _7926;
                                                                                    }
                                                                                    else
                                                                                    {
                                                                                        _7927 = 4097u;
                                                                                    }
                                                                                    _7928 = _7927;
                                                                                }
                                                                                else
                                                                                {
                                                                                    _7928 = 3u;
                                                                                }
                                                                                _7929 = _7928;
                                                                            }
                                                                            else
                                                                            {
                                                                                _7929 = 98305u;
                                                                            }
                                                                            _7930 = _7929;
                                                                        }
                                                                        else
                                                                        {
                                                                            _7930 = 32769u;
                                                                        }
                                                                        _7931 = _7930;
                                                                    }
                                                                    else
                                                                    {
                                                                        _7931 = 5u;
                                                                    }
                                                                    _7932 = _7931;
                                                                }
                                                                else
                                                                {
                                                                    _7932 = 8224u;
                                                                }
                                                                _7933 = _7932;
                                                            }
                                                            else
                                                            {
                                                                _7933 = 262144u;
                                                            }
                                                            _7934 = _7933;
                                                        }
                                                        else
                                                        {
                                                            _7934 = 98304u;
                                                        }
                                                        _7935 = _7934;
                                                    }
                                                    else
                                                    {
                                                        _7935 = 32768u;
                                                    }
                                                    _7936 = _7935;
                                                }
                                                else
                                                {
                                                    _7936 = 16384u;
                                                }
                                                _7937 = _7936;
                                            }
                                            else
                                            {
                                                _7937 = 512u;
                                            }
                                            _7938 = _7937;
                                        }
                                        else
                                        {
                                            _7938 = 4096u;
                                        }
                                        _7939 = _7938;
                                    }
                                    else
                                    {
                                        _7939 = 8u;
                                    }
                                    _7940 = _7939;
                                }
                                else
                                {
                                    _7940 = 128u;
                                }
                                _7941 = _7940;
                            }
                            else
                            {
                                _7941 = 16u;
                            }
                            _7942 = _7941;
                        }
                        else
                        {
                            _7942 = 64u;
                        }
                        _7943 = _7942;
                    }
                    else
                    {
                        _7943 = 2u;
                    }
                    _7944 = _7943;
                }
                else
                {
                    _7944 = 4u;
                }
                _7945 = _7944;
            }
            else
            {
                _7945 = 1u;
            }
            _493 = _7945;
        }
        else
        {
            _493 = 0u;
        }
        uint _508 = _137 >> 4u;
        uint _521 = table_lists.Load((((((_79 + 768u) >> 5u) << 2u)) & 0xFFFFFFFCu));
        bool _522 = int(_521) < int(0u);
        uint _524 = _521 << 4u;
        uint _525 = min((_522 ? 606783u : _521), 999999u);
        uint _535;
        if (_522)
        {
            _535 = _524;
        }
        else
        {
            uint _528 = min(_521, 2097151u);
            _535 = view_shifts.Load(((_528) << 2u));
        }
        uint _536 = 900u + _535;
        uint _540 = ((_536 < _535) ? 900u : _536) >> 2u;
        float2 _547 = asfloat(heap_ByteAddressBuffer(_525).Load2(((_540) << 2u)));
        uint _552 = 1608u + _535;
        bool _584 = (0.0f < clamp(_432, 0.0f, 1.0f)) || (1u == (1u & (_493 >> 10u)));
        uint _585 = 1u << (15u & _137);
        bool _587 = 0u != (heap_Texture2D_uint4(min(table_lists.Load((((((_79 + 1952u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(min((asuint(_547.x) + 4294967295u), _135), min((asuint(_547.y) + 4294967295u), _508)), 0u)).x & _585);
        uint _599;
        if (0.999000012874603271484375f > asfloat(heap_ByteAddressBuffer(_525).Load(((((_552 < _535) ? 1608u : _552)) & 0xFFFFFFFCu))))
        {
            _599 = 4294967295u;
        }
        else
        {
            uint _588 = 1612u + _535;
            _599 = (0.001000000047497451305389404296875f < asfloat(heap_ByteAddressBuffer(_525).Load(((((_588 < _535) ? 1612u : _588)) & 0xFFFFFFFCu)))) ? 4294967295u : 0u;
        }
        uint _609 = table_lists.Load((((((_79 + 5696u) >> 5u) << 2u)) & 0xFFFFFFFCu));
        bool _610 = int(_609) < int(0u);
        uint _643;
        if ((asuint(asfloat(uint4(_108, _108, _108, heap_ByteAddressBuffer(min((_610 ? 606783u : _609), 999999u)).Load((((((_610 ? (_609 << 4u) : 0u) + 48u) >> 2u) + 3u) << 2u)))).w) & 2u) == 0u)
        {
            _643 = _430;
        }
        else
        {
            uint _631 = _587 ? (60u + _430) : _430;
            uint _7920;
            if (_587)
            {
                _7920 = _631;
            }
            else
            {
                uint _634 = _584 ? (30u + _430) : _631;
                bool _635 = !_584;
                _7920 = _635 ? ((_635 && (4294967295u == _599)) ? (_635 ? (90u + _430) : _634) : _430) : _634;
            }
            _643 = _7920;
        }
        if (!_211)
        {
            float _646 = 1.525902189314365386962890625e-05f * float(_643 & 255u);
            heap_RWTexture2D_float4(_182)[uint2(_135, _137)] = _646.xxxx;
        }
        uint _657;
        if (_165)
        {
            _657 = _167;
        }
        else
        {
            uint _650 = min(_164, 2097151u);
            _657 = view_shifts.Load(((_650) << 2u));
        }
        uint _658 = 16u + _657;
        uint _661 = ((_658 < _657) ? 16u : _658) >> 2u;
        float3 _671 = asfloat(heap_ByteAddressBuffer(_168).Load3(((_661) << 2u)));
        uint _675 = 28u + _657;
        uint _678 = ((_675 < _657) ? 28u : _675) >> 2u;
        float3 _688 = asfloat(heap_ByteAddressBuffer(_168).Load3(((_678) << 2u)));
        uint _692 = 40u + _657;
        uint _696 = ((_692 < _657) ? 40u : _692) >> 2u;
        float3 _706 = asfloat(heap_ByteAddressBuffer(_168).Load3(((_696) << 2u)));
        uint _710 = 76u + _657;
        uint _714 = ((_710 < _657) ? 76u : _710) >> 2u;
        float2 _721 = asfloat(heap_ByteAddressBuffer(_168).Load2(((_714) << 2u)));
        float _724 = float(_137);
        uint _725 = asuint(_724);
        float _726 = float(_135);
        uint _727 = asuint(_726);
        float _728 = 0.5f + _724;
        uint _730 = asuint(_728);
        float _731 = 0.5f + _726;
        uint _732 = asuint(_731);
        float _733 = _728 + _728;
        uint _734 = asuint(_733);
        float _735 = _731 + _731;
        uint _736 = asuint(_735);
        uint _746 = table_lists.Load((((((_79 + 5504u) >> 5u) << 2u)) & 0xFFFFFFFCu));
        bool _747 = int(_746) < int(0u);
        uint _750 = _747 ? (_746 << 4u) : 0u;
        uint _751 = min((_747 ? 606783u : _746), 999999u);
        uint _756 = (_750 + 384u) >> 2u;
        float3 _763 = asfloat(uint3(heap_ByteAddressBuffer(_751).Load(((_756) << 2u)), _108, heap_ByteAddressBuffer(_751).Load(((_756 + 2u) << 2u))));
        uint _765 = asuint(_763.x);
        float _768 = (-0.0f) - _733;
        float _769 = mad(_768, _721.y, 1.0f);
        float _770 = mad(_735, _721.x, -1.0f);
        float _774 = mad(_671.x, _770, mad(_769, _671.y, _671.z));
        float _775 = mad(_688.x, _770, mad(_769, _688.y, _688.z));
        float _776 = mad(_706.x, _770, mad(_769, _706.y, _706.z));
        uint _796;
        if (asuint(_763.z) == 0u)
        {
            _796 = _156;
        }
        else
        {
            _796 = 2147483647u & asuint(heap_Texture2D_float4(min(table_lists.Load((((((_79 + 3968u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_135, _137), 0u)).x);
        }
        float4 _810 = heap_Texture2D_float4(min(table_lists.Load((((((_79 + 4672u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_135, _137), 0u));
        float _812 = _810.x;
        uint _813 = asuint(_812);
        float _814 = _810.y;
        uint _815 = asuint(_814);
        float _817 = _810.w;
        uint _818 = asuint(_817);
        float4 _832 = heap_Texture2D_float4(min(table_lists.Load((((((_79 + 3008u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_135, _137), 0u));
        float _834 = _832.x;
        float _835 = _832.y;
        uint _836 = asuint(_835);
        float _837 = _832.z;
        uint _838 = asuint(_837);
        float _839 = _832.w;
        uint _840 = asuint(_839);
        uint4 _854 = heap_Texture2D_uint4(min(table_lists.Load((((((_79 + 1728u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_135, _137), 0u));
        uint _856 = _854.y;
        float4 _870 = heap_Texture2D_float4(min(table_lists.Load((((((_79 + 4000u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_135, _137), 0u));
        uint _873 = asuint(_870.x);
        float _874 = _870.y;
        float _876 = _870.z;
        float _878 = _870.w;
        float4 _893 = heap_Texture2D_float4(min(table_lists.Load((((((_79 + 5056u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_135, _137), 0u));
        float _895 = _893.x;
        uint _896 = asuint(_895);
        float _897 = _893.y;
        uint _898 = asuint(_897);
        float _899 = _893.z;
        uint _900 = asuint(_899);
        float _901 = _893.w;
        uint _902 = asuint(_901);
        float _903 = 255.0f * _814;
        float _904 = 255.0f * _810.z;
        float _905 = 255.0f * _817;
        uint _910 = (uint(_904) << 8u) | uint(_903);
        uint _916 = 12u & 31u;
        float _922 = 255.0f * _876;
        float _923 = (-0.0f) - _834;
        float _924 = mad(_923, _834, 2.0f);
        float _928 = mad(0.0004884005174972116947174072265625f, float(4095u & _910), -1.0f);
        float _931 = (-0.0f) - _835;
        float _932 = mad(_931, _835, 2.0f);
        float _933 = (-0.0f) - _837;
        float _934 = mad(_933, _837, 2.0f);
        float _935 = mad(0.0004884005174972116947174072265625f, float(spvBitfieldUExtract((uint(_905) << 16u) | _910, _916, min((12u & 31u), (32u - _916)))), -1.0f);
        float _937 = 1.0f - abs(_928);
        bool _939 = 1u == (1u & (_856 >> 3u));
        float _942 = _937 - abs(_935);
        float _943 = (-0.0f) - _942;
        float _945 = clamp(max(_943, _943), 0.0f, 1.0f);
        float _946 = (-0.0f) - _945;
        float _949 = ((0.0f <= _935) ? _946 : _945) + _935;
        float _951 = _834 * _834;
        float _952 = 255.0f * _878;
        float _953 = _837 * _837;
        float _954 = ((0.0f <= _928) ? _946 : _945) + _928;
        float _955 = _949 * _949;
        float _957 = _835 * _835;
        float _958 = _953 * _934;
        uint _964 = asuint(_958);
        uint _967 = (uint(_952) << 8u) | uint(_922);
        float _969 = rsqrt(mad(_942, _942, mad(_954, _954, _955)));
        float _970 = _951 * _924;
        float _975 = _970;
        uint _976 = asuint(_975);
        float _977 = _957 * _932;
        uint _983 = asuint(_977);
        uint _984 = _939 ? 1065353216u : 0u;
        float _986 = _954 * _969;
        float _988 = abs(_969);
        float _991 = _986;
        uint _992 = asuint(_991);
        float _993 = _949 * _969;
        float _997 = _993;
        uint _998 = asuint(_997);
        float _999 = _969 * _942;
        float _1003 = _999;
        uint _1004 = asuint(_1003);
        uint _1042;
        if (0u == _430)
        {
            _1042 = 0u;
        }
        else
        {
            uint _7919;
            if (1u != _430)
            {
                uint _7918;
                if (2u != _430)
                {
                    uint _7917;
                    if (3u != _430)
                    {
                        uint _7916;
                        if (4u != _430)
                        {
                            uint _7915;
                            if (5u != _430)
                            {
                                uint _7914;
                                if (6u != _430)
                                {
                                    uint _7913;
                                    if (7u != _430)
                                    {
                                        uint _7912;
                                        if (8u != _430)
                                        {
                                            uint _7911;
                                            if (9u != _430)
                                            {
                                                uint _7910;
                                                if (10u != _430)
                                                {
                                                    uint _7909;
                                                    if (11u != _430)
                                                    {
                                                        uint _7908;
                                                        if (12u != _430)
                                                        {
                                                            uint _7907;
                                                            if (28u != _430)
                                                            {
                                                                uint _7906;
                                                                if (29u != _430)
                                                                {
                                                                    uint _7905;
                                                                    if (13u != _430)
                                                                    {
                                                                        uint _7904;
                                                                        if (14u != _430)
                                                                        {
                                                                            uint _7903;
                                                                            if (15u != _430)
                                                                            {
                                                                                uint _7902;
                                                                                if (16u != _430)
                                                                                {
                                                                                    uint _7901;
                                                                                    if (17u != _430)
                                                                                    {
                                                                                        uint _7900;
                                                                                        if (18u != _430)
                                                                                        {
                                                                                            uint _7899;
                                                                                            if (19u != _430)
                                                                                            {
                                                                                                uint _7898;
                                                                                                if (20u != _430)
                                                                                                {
                                                                                                    uint _7897;
                                                                                                    if (21u != _430)
                                                                                                    {
                                                                                                        uint _7896;
                                                                                                        if (22u != _430)
                                                                                                        {
                                                                                                            uint _7895;
                                                                                                            if (23u != _430)
                                                                                                            {
                                                                                                                bool _1030 = 24u != _430;
                                                                                                                bool _1033 = _1030 && (25u != _430);
                                                                                                                _7895 = _1033 ? ((_1033 && (26u != _430)) ? (_1033 ? ((_1033 && (27u == _430)) ? 135184u : 0u) : asuint(_924)) : 135168u) : (_1030 ? 33280u : 32832u);
                                                                                                            }
                                                                                                            else
                                                                                                            {
                                                                                                                _7895 = 576u;
                                                                                                            }
                                                                                                            _7896 = _7895;
                                                                                                        }
                                                                                                        else
                                                                                                        {
                                                                                                            _7896 = 1570u;
                                                                                                        }
                                                                                                        _7897 = _7896;
                                                                                                    }
                                                                                                    else
                                                                                                    {
                                                                                                        _7897 = 1058u;
                                                                                                    }
                                                                                                    _7898 = _7897;
                                                                                                }
                                                                                                else
                                                                                                {
                                                                                                    _7898 = 10u;
                                                                                                }
                                                                                                _7899 = _7898;
                                                                                            }
                                                                                            else
                                                                                            {
                                                                                                _7899 = 44u;
                                                                                            }
                                                                                            _7900 = _7899;
                                                                                        }
                                                                                        else
                                                                                        {
                                                                                            _7900 = 12u;
                                                                                        }
                                                                                        _7901 = _7900;
                                                                                    }
                                                                                    else
                                                                                    {
                                                                                        _7901 = 4097u;
                                                                                    }
                                                                                    _7902 = _7901;
                                                                                }
                                                                                else
                                                                                {
                                                                                    _7902 = 3u;
                                                                                }
                                                                                _7903 = _7902;
                                                                            }
                                                                            else
                                                                            {
                                                                                _7903 = 98305u;
                                                                            }
                                                                            _7904 = _7903;
                                                                        }
                                                                        else
                                                                        {
                                                                            _7904 = 32769u;
                                                                        }
                                                                        _7905 = _7904;
                                                                    }
                                                                    else
                                                                    {
                                                                        _7905 = 5u;
                                                                    }
                                                                    _7906 = _7905;
                                                                }
                                                                else
                                                                {
                                                                    _7906 = 8224u;
                                                                }
                                                                _7907 = _7906;
                                                            }
                                                            else
                                                            {
                                                                _7907 = 262144u;
                                                            }
                                                            _7908 = _7907;
                                                        }
                                                        else
                                                        {
                                                            _7908 = 98304u;
                                                        }
                                                        _7909 = _7908;
                                                    }
                                                    else
                                                    {
                                                        _7909 = 32768u;
                                                    }
                                                    _7910 = _7909;
                                                }
                                                else
                                                {
                                                    _7910 = 16384u;
                                                }
                                                _7911 = _7910;
                                            }
                                            else
                                            {
                                                _7911 = 512u;
                                            }
                                            _7912 = _7911;
                                        }
                                        else
                                        {
                                            _7912 = 4096u;
                                        }
                                        _7913 = _7912;
                                    }
                                    else
                                    {
                                        _7913 = 8u;
                                    }
                                    _7914 = _7913;
                                }
                                else
                                {
                                    _7914 = 128u;
                                }
                                _7915 = _7914;
                            }
                            else
                            {
                                _7915 = 16u;
                            }
                            _7916 = _7915;
                        }
                        else
                        {
                            _7916 = 64u;
                        }
                        _7917 = _7916;
                    }
                    else
                    {
                        _7917 = 2u;
                    }
                    _7918 = _7917;
                }
                else
                {
                    _7918 = 4u;
                }
                _7919 = _7918;
            }
            else
            {
                _7919 = 1u;
            }
            _1042 = _7919;
        }
        float _1043 = 255.0f * _377.x;
        float _1044 = 255.0f * _377.y;
        float _1045 = 255.0f * _377.z;
        float _1049 = 1.0f - _812;
        uint _1050 = asuint(_1049);
        uint _1052 = (uint(_1044) << 8u) | uint(_1043);
        uint _1057 = 12u & 31u;
        float _1063 = mad(0.0004884005174972116947174072265625f, float(4095u & _1052), -1.0f);
        float _1064 = mad(0.0004884005174972116947174072265625f, float(spvBitfieldUExtract((uint(_1045) << 16u) | _1052, _1057, min((12u & 31u), (32u - _1057)))), -1.0f);
        float _1066 = 1.0f - abs(_1063);
        float _1069 = _1066 - abs(_1064);
        float _1070 = (-0.0f) - _1069;
        float _1072 = clamp(max(_1070, _1070), 0.0f, 1.0f);
        float _1073 = (-0.0f) - _1072;
        float _1076 = ((0.0f <= _1064) ? _1073 : _1072) + _1064;
        float _1079 = 1.0f - _874;
        uint _1080 = asuint(_1079);
        float _1081 = _1076 * _1076;
        float _1082 = ((0.0f <= _1063) ? _1073 : _1072) + _1063;
        float _1085 = rsqrt(mad(_1069, _1069, mad(_1082, _1082, _1081)));
        float _1086 = _1082 * _1085;
        float _1088 = abs(_1085);
        float _1091 = _1086;
        uint _1092 = asuint(_1091);
        float _1093 = _1076 * _1085;
        float _1097 = _1093;
        uint _1098 = asuint(_1097);
        float _1099 = _1085 * _1069;
        float _1103 = _1099;
        uint _1104 = asuint(_1103);
        uint _1271;
        uint _1272;
        uint _1273;
        uint _1274;
        uint _1275;
        uint _1276;
        uint _1277;
        if (_587)
        {
            uint _1105 = 52u + _657;
            uint _1109 = ((_1105 < _657) ? 52u : _1105) >> 2u;
            float2 _1116 = asfloat(heap_ByteAddressBuffer(_168).Load2(((_1109) << 2u)));
            float _1117 = _1116.x;
            float _1119 = _1116.y;
            float _1120 = _1119 - _1117;
            uint _1131 = table_lists.Load((((((_69 + 256u) >> 5u) << 2u)) & 0xFFFFFFFCu));
            bool _1132 = int(_1131) < int(0u);
            float3 _1145 = asfloat(uint3(_108, _108, heap_ByteAddressBuffer(min((_1132 ? 606783u : _1131), 999999u)).Load((((((_1132 ? (_1131 << 4u) : 0u) + 192u) >> 2u) + 2u) << 2u))));
            float _1146 = _1145.z;
            float _1152 = asfloat(heap_ByteAddressBuffer(_101).Load((((_100 + 2352u)) & 0xFFFFFFFCu)));
            float _1154 = _1119 * _1117;
            float _1159 = _1154;
            float _1163 = 1.0f / mad(_1120, asfloat(_796), _1117);
            float _1164 = _1159 * _1163;
            float _1165 = abs(_1159);
            float _1169 = _1164;
            float _1173 = _1169 * _776;
            uint _1189;
            if ((_1152 < (-1.0f)) || (_1152 > (-1.0f)))
            {
                _1189 = asuint(_1152);
            }
            else
            {
                _1189 = asuint(asfloat(uint4(_108, _108, _108, heap_ByteAddressBuffer(_101).Load(((((_100 + 1856u) >> 2u) + 3u) << 2u)))).w);
            }
            float4 _1203 = heap_Texture2D_float4(min(table_lists.Load((((((_79 + 5248u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_135, _137), 0u));
            float _1205 = _1203.x;
            float4 _1220 = heap_Texture2D_float4(min(table_lists.Load((((((_79 + 2656u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_135, _137), 0u));
            float _1222 = _1220.x;
            uint _1256;
            uint _1257;
            if ((0.0f < _1205) || (0.0f < _1222))
            {
                bool _1227 = _1222 > _1205;
                uint _1237;
                if (_1227)
                {
                    uint _1228 = 880u + _535;
                    _1237 = heap_ByteAddressBuffer(_525).Load(((((_1228 < _535) ? 880u : _1228)) & 0xFFFFFFFCu));
                }
                else
                {
                    _1237 = 3296329728u;
                }
                bool _1239 = !_1227;
                float _1242 = 1.0f / (_1239 ? mad(_1120, _1205, _1117) : _1117);
                float _1243 = _1239 ? _1242 : _1117;
                float _1244 = _1159 * _1243;
                float _1249 = _1239 ? (_1244) : _1117;
                float _1251 = (-0.0f) - _1146;
                _1256 = asuint(_1249);
                _1257 = asuint(_1239 ? mad(_1249, _776, _1251) : asfloat(_1237));
            }
            else
            {
                _1256 = asuint(_1117);
                _1257 = 3296329728u;
            }
            float _1258 = asfloat(_1257);
            float _1263 = _1146 - (_1173);
            float _1266 = _1263 + asfloat((((-1000.0f) < _1258) || ((-1000.0f) > _1258)) ? _1257 : _1189);
            _1271 = asuint(max(max(_1266, 0.0f), 9.9999997473787516355514526367188e-05f));
            _1272 = _1256;
            _1273 = asuint(_1159);
            _1274 = asuint(_1120);
            _1275 = asuint(_1205);
            _1276 = _1257;
            _1277 = asuint(_1222);
        }
        else
        {
            _1271 = 0u;
            _1272 = asuint(_1076);
            _1273 = 0u;
            _1274 = 0u;
            _1275 = asuint(_874);
            _1276 = asuint(_876);
            _1277 = asuint(_878);
        }
        uint _1278 = 128u & _1042;
        bool _1279 = 0u == _1278;
        uint _3624;
        uint _3625;
        uint _3626;
        uint _3627;
        uint _3628;
        uint _3629;
        uint _3630;
        uint _3631;
        uint _3632;
        uint _3633;
        uint _3634;
        uint _3635;
        uint _3636;
        uint _3637;
        uint _3638;
        uint _3639;
        uint _3640;
        uint _3641;
        uint _3642;
        uint _3643;
        uint _3644;
        uint _3645;
        uint _3646;
        uint _3647;
        uint _3648;
        uint _3649;
        uint _3650;
        uint _3651;
        uint _3652;
        uint _3653;
        uint _3654;
        uint _3655;
        uint _3656;
        uint _3657;
        uint _3658;
        uint _3659;
        uint _3660;
        uint _3661;
        uint _3662;
        uint _3663;
        if (_1279)
        {
            uint _1280 = 9216u & _1042;
            bool _1282 = 0u == _1280;
            uint _2550;
            uint _2551;
            uint _2552;
            uint _2553;
            uint _2554;
            uint _2555;
            uint _2556;
            uint _2557;
            uint _2558;
            uint _2559;
            uint _2560;
            uint _2561;
            uint _2562;
            uint _2563;
            uint _2564;
            uint _2565;
            uint _2566;
            uint _2567;
            uint _2568;
            uint _2569;
            uint _2570;
            uint _2571;
            uint _2572;
            uint _2573;
            uint _2574;
            uint _2575;
            uint _2576;
            uint _2577;
            uint _2578;
            uint _2579;
            uint _2580;
            uint _2581;
            if (_1282)
            {
                uint _1283 = 5u & _1042;
                bool _1284 = 5u == _1283;
                uint _1443;
                uint _1444;
                uint _1445;
                uint _1446;
                uint _1447;
                uint _1449;
                uint _1450;
                uint _1451;
                uint _1452;
                uint _1453;
                uint _1454;
                uint _1455;
                uint _1456;
                uint _1457;
                uint _1458;
                uint _1459;
                uint _1460;
                if (_1284)
                {
                    uint _1291 = uint(mad(3.9843747615814208984375f, _895, 0.0039215688593685626983642578125f));
                    float _1292 = asfloat((0.0f <= _1003) ? 1065353216u : 3212836864u);
                    float _1293 = _1292 * _991;
                    float _1294 = abs(_1292);
                    float _1295 = abs(_991);
                    float _1298 = _1293;
                    uint _1302 = 1u & 31u;
                    float _1308 = _1298 * _991;
                    float _1309 = abs(_1298);
                    bool _1315 = 1u == (1u & _1291);
                    float _1316 = _1292 + _1003;
                    uint _1317 = uint(mad(1.99218738079071044921875f, _839, 0.0039215688593685626983642578125f));
                    float _1318 = 4.047618865966796875f * mad(-0.2509804069995880126953125f, float(_1291), _895);
                    float _1321 = 1.0f / _1316;
                    float _1322 = 0.707106769084930419921875f * clamp(_1318, 0.0f, 1.0f);
                    uint _1324 = asuint(_1322);
                    float _1325 = (-0.0f) - _1322;
                    float _1327 = _1321 * _997;
                    float _1329 = abs(_997);
                    float _1332 = _1327;
                    float _1333 = mad(_1308, _1321, -1.0f);
                    uint _1335 = asuint(sqrt(mad(_1325, _1322, 1.0f)));
                    float _1336 = _1332 * _991;
                    float _1340 = _1336;
                    float _1341 = (-0.0f) - _1292;
                    float _1342 = mad(_1332, _997, _1341);
                    float _1343 = mad(_901, 2.0f, -1.0f);
                    float _1347 = asfloat(_1315 ? _1335 : _1324);
                    float _1348 = _1347 * _1292;
                    float _1349 = abs(_1347);
                    float _1352 = _1348;
                    float _1353 = _1333 * _1347;
                    float _1358 = _1352 * _1340;
                    float _1364 = mad(_899, 2.0f, -1.0f);
                    float _1365 = asfloat(_1315 ? _1324 : _1335);
                    float _1370 = _1364 + _1343;
                    float _1371 = _1370 * 0.5f;
                    float _1373 = _1364 - _1343;
                    float _1374 = _1373 * 0.5f;
                    float _1375 = abs(_1371);
                    float _1376 = 1.0f - _1375;
                    float _1377 = _1374 * _1374;
                    float _1378 = abs(_1374);
                    float _1379 = _1376 - _1378;
                    float _1382 = rsqrt(mad(_1379, _1379, mad(_1371, _1371, _1377)));
                    float _1383 = _1382 * _1379;
                    float _1384 = abs(_1382);
                    float _1388 = _1383;
                    float _1390 = _1382 * _1374;
                    float _1393 = _1390;
                    float _1394 = _1347 * _1298;
                    float _1398 = _1388 * _991;
                    float _1399 = abs(_1388);
                    float _1403 = _1393 * _997;
                    float _1410 = _1382 * _1371;
                    float _1413 = _1410;
                    float _1415 = _1413 * _1292;
                    float _1420 = _1388 * _997;
                    float _1433 = mad(-0.501960813999176025390625f, float(_1317), _839);
                    float _1436 = 2.007874011993408203125f * _1433;
                    _1443 = asuint(mad(_1365, _997, _1394));
                    _1444 = asuint(mad(_1342, _1365, _1358));
                    _1445 = asuint(mad(_1340, _1365, _1353));
                    _1446 = _1317;
                    _1447 = 1061997773u;
                    _1449 = asuint(mad(_1388, _1003, mad(_1413, _1298, _1403)));
                    _1450 = asuint(mad(_1415, _1340, mad(_1342, _1393, _1420)));
                    _1451 = asuint(mad(_1333, _1413, mad(_1340, _1393, _1398)));
                    _1452 = asuint(_1433);
                    _1453 = asuint(clamp(_1436, 0.0f, 1.0f));
                    _1454 = _1042;
                    _1455 = 0u;
                    _1456 = asuint(_1371);
                    _1457 = (0u != _1317) ? 1034147594u : 1025758986u;
                    _1458 = asuint(_1388);
                    _1459 = 0u;
                    _1460 = spvBitfieldUExtract(_1291, _1302, min((1u & 31u), (32u - _1302)));
                }
                else
                {
                    _1443 = _1283;
                    _1444 = _725;
                    _1445 = _967;
                    _1446 = _838;
                    _1447 = _1280;
                    _1449 = _1272;
                    _1450 = _1273;
                    _1451 = _1274;
                    _1452 = _873;
                    _1453 = _1275;
                    _1454 = _1276;
                    _1455 = _1277;
                    _1456 = _813;
                    _1457 = _815;
                    _1458 = _896;
                    _1459 = _818;
                    _1460 = 0u;
                }
                uint _7655;
                uint _7662;
                uint _7669;
                uint _7676;
                uint _7683;
                uint _7690;
                uint _7697;
                uint _7704;
                uint _7711;
                uint _7718;
                uint _7725;
                uint _7732;
                uint _7739;
                uint _7746;
                uint _7753;
                uint _7760;
                uint _7767;
                uint _7774;
                uint _7781;
                uint _7788;
                uint _7795;
                uint _7802;
                uint _7816;
                uint _7823;
                uint _7830;
                uint _7837;
                uint _7844;
                uint _7851;
                uint _7858;
                uint _7865;
                uint _7872;
                if (_1284)
                {
                    _7655 = _983;
                    _7662 = _964;
                    _7669 = _1443;
                    _7676 = _1444;
                    _7683 = _1445;
                    _7690 = _358;
                    _7697 = _360;
                    _7704 = _362;
                    _7711 = _836;
                    _7718 = _1446;
                    _7725 = _840;
                    _7732 = _898;
                    _7739 = _1447;
                    _7746 = _1449;
                    _7753 = _1450;
                    _7760 = _1451;
                    _7767 = _1452;
                    _7774 = _1453;
                    _7781 = _1454;
                    _7788 = _1455;
                    _7795 = _1456;
                    _7802 = _1457;
                    _7816 = _1459;
                    _7823 = 0u;
                    _7830 = 0u;
                    _7837 = 0u;
                    _7844 = _902;
                    _7851 = _1004;
                    _7858 = _998;
                    _7865 = _992;
                    _7872 = _1460;
                }
                else
                {
                    uint _1461 = 32769u & _1042;
                    bool _1462 = 32769u == _1461;
                    uint _1660;
                    uint _1661;
                    uint _1662;
                    uint _1663;
                    uint _1664;
                    uint _1665;
                    uint _1666;
                    uint _1667;
                    uint _1668;
                    uint _1669;
                    uint _1670;
                    uint _1671;
                    uint _1672;
                    uint _1673;
                    uint _1674;
                    uint _1675;
                    if (_1462)
                    {
                        float _1464 = 255.0f * _897;
                        uint _1465 = 65536u & _1042;
                        uint _1467 = (0.0f <= _1003) ? 1065353216u : 3212836864u;
                        uint _1468 = uint(_1464);
                        float _1469 = asfloat(_1467);
                        float _1470 = _1469 + _1003;
                        float _1471 = 1.0f / _1470;
                        float _1472 = _1469 * _991;
                        float _1473 = abs(_1469);
                        float _1474 = abs(_991);
                        float _1477 = _1472;
                        float _1479 = _1477 * _991;
                        float _1480 = abs(_1477);
                        float _1484 = _1471 * _997;
                        float _1486 = abs(_997);
                        float _1489 = _1484;
                        float _1491 = mad(_1479, _1471, -1.0f);
                        float _1493 = _1489 * _991;
                        float _1497 = _1493;
                        float _1499 = (-0.0f) - _1469;
                        float _1500 = mad(_1489, _997, _1499);
                        bool _1502 = 0u == _1465;
                        uint _1560;
                        uint _1561;
                        uint _1562;
                        uint _1563;
                        uint _1564;
                        uint _1565;
                        uint _1566;
                        uint _1567;
                        uint _1568;
                        uint _1569;
                        if (_1502)
                        {
                            bool _1504 = 1u == (1u & _1468);
                            float _1511 = 0.707106769084930419921875f * _899;
                            uint _1512 = asuint(_1511);
                            float _1513 = (-0.0f) - _1511;
                            uint _1516 = asuint(sqrt(mad(_1513, _1511, 1.0f)));
                            float _1519 = asfloat(_1504 ? _1512 : _1516);
                            float _1520 = (-0.0f) - _1519;
                            float _1521 = (1u == (1u & (_1468 >> 1u))) ? _1520 : _1519;
                            float _1522 = asfloat(_1504 ? _1516 : _1512);
                            float _1523 = (-0.0f) - _1522;
                            float _1524 = (1u == (1u & (_1468 >> 2u))) ? _1523 : _1522;
                            float _1525 = _1491 * _1524;
                            float _1527 = abs(_1524);
                            float _1531 = _1524 * _1469;
                            float _1534 = _1531;
                            float _1535 = _1524 * _1477;
                            float _1542 = _1534 * _1497;
                            uint _1548 = uint(mad(_839, 1.99218738079071044921875f, 0.0039215688593685626983642578125f));
                            float _1553 = float(_1548);
                            float _1555 = mad(-0.501960813999176025390625f, _1553, _839);
                            float _1557 = 2.007874011993408203125f * _1555;
                            _1560 = asuint(mad(_1521, _997, _1535));
                            _1561 = asuint(mad(_1500, _1521, _1542));
                            _1562 = asuint(mad(_1497, _1521, _1525));
                            _1563 = _1548;
                            _1564 = asuint(_1553);
                            _1565 = asuint(_1555);
                            _1566 = _1004;
                            _1567 = _998;
                            _1568 = _992;
                            _1569 = asuint(clamp(_1557, 0.0f, 1.0f));
                        }
                        else
                        {
                            _1560 = asuint(_1477);
                            _1561 = _1467;
                            _1562 = asuint(_1491);
                            _1563 = _1468;
                            _1564 = asuint(_1500);
                            _1565 = asuint(_1497);
                            _1566 = asuint(_1489);
                            _1567 = _1465;
                            _1568 = _1451;
                            _1569 = _1453;
                        }
                        uint _1649;
                        uint _1650;
                        uint _1651;
                        uint _1652;
                        uint _1653;
                        uint _1654;
                        uint _1655;
                        uint _1656;
                        uint _1657;
                        if (_1502)
                        {
                            _1649 = _1560;
                            _1650 = _1561;
                            _1651 = _1562;
                            _1652 = _1566;
                            _1653 = _1567;
                            _1654 = _1568;
                            _1655 = _1452;
                            _1656 = _1569;
                            _1657 = _902;
                        }
                        else
                        {
                            float _1570 = 255.0f * _839;
                            uint _1571 = uint(_1570);
                            uint _1574 = 4u & 31u;
                            float _1581 = 0.066666670143604278564453125f * float(15u & _1571);
                            float _1584 = 0.066666670143604278564453125f * float(spvBitfieldUExtract(_1571, _1574, min((4u & 31u), (32u - _1574))) & 255u);
                            float _1586 = mad(_899, 2.0f, -1.0f);
                            float _1587 = mad(_901, 2.0f, -1.0f);
                            float _1588 = _1586 + _1587;
                            float _1589 = _1588 * 0.5f;
                            float _1590 = _1586 - _1587;
                            float _1591 = _1590 * 0.5f;
                            float _1592 = abs(_1589);
                            float _1593 = 1.0f - _1592;
                            float _1594 = _1591 * _1591;
                            float _1595 = abs(_1591);
                            float _1596 = _1593 - _1595;
                            float _1599 = rsqrt(mad(_1596, _1596, mad(_1589, _1589, _1594)));
                            float _1600 = _1599 * _1591;
                            float _1601 = abs(_1599);
                            float _1604 = _1600;
                            float _1605 = _1599 * _1589;
                            float _1608 = _1605;
                            float _1609 = _1599 * _1596;
                            float _1613 = _1609;
                            float _1615 = _1604 * _997;
                            float _1620 = asfloat(_1561);
                            float _1621 = _1608 * _1620;
                            float _1627 = _1613 * _991;
                            float _1628 = abs(_1613);
                            float _1632 = _1613 * _997;
                            float _1638 = asfloat(_1565);
                            _1649 = 0u;
                            _1650 = 0u;
                            _1651 = 0u;
                            _1652 = asuint(mad(_1613, _1003, mad(_1608, asfloat(_1560), _1615)));
                            _1653 = asuint(mad(_1621, _1638, mad(asfloat(_1564), _1604, _1632)));
                            _1654 = asuint(mad(asfloat(_1562), _1608, mad(_1638, _1604, _1627)));
                            _1655 = asuint(_1613);
                            _1656 = asuint(_1581);
                            _1657 = asuint(_1584);
                        }
                        _1660 = _1649;
                        _1661 = _1650;
                        _1662 = _1651;
                        _1663 = _1563;
                        _1664 = 1034147594u;
                        _1665 = 0u;
                        _1666 = _1652;
                        _1667 = _1653;
                        _1668 = _1654;
                        _1669 = _1655;
                        _1670 = _1656;
                        _1671 = _1042;
                        _1672 = 0u;
                        _1673 = (0u != _1563) ? 1034147594u : 1025758986u;
                        _1674 = 0u;
                        _1675 = _1657;
                    }
                    else
                    {
                        _1660 = _1461;
                        _1661 = _1444;
                        _1662 = _1445;
                        _1663 = _1446;
                        _1664 = _898;
                        _1665 = _1447;
                        _1666 = _1449;
                        _1667 = _1450;
                        _1668 = _1451;
                        _1669 = _1452;
                        _1670 = _1453;
                        _1671 = _1454;
                        _1672 = _1455;
                        _1673 = _1457;
                        _1674 = _1459;
                        _1675 = _902;
                    }
                    uint _7654;
                    uint _7661;
                    uint _7668;
                    uint _7675;
                    uint _7682;
                    uint _7689;
                    uint _7696;
                    uint _7703;
                    uint _7710;
                    uint _7717;
                    uint _7724;
                    uint _7731;
                    uint _7738;
                    uint _7745;
                    uint _7752;
                    uint _7759;
                    uint _7766;
                    uint _7773;
                    uint _7780;
                    uint _7787;
                    uint _7794;
                    uint _7801;
                    uint _7815;
                    uint _7822;
                    uint _7829;
                    uint _7836;
                    uint _7843;
                    uint _7850;
                    uint _7857;
                    uint _7864;
                    if (_1462)
                    {
                        _7654 = _983;
                        _7661 = _964;
                        _7668 = _1660;
                        _7675 = _1661;
                        _7682 = _1662;
                        _7689 = _358;
                        _7696 = _360;
                        _7703 = _362;
                        _7710 = _836;
                        _7717 = _1663;
                        _7724 = _840;
                        _7731 = _1675;
                        _7738 = _1665;
                        _7745 = _1666;
                        _7752 = _1667;
                        _7759 = _1668;
                        _7766 = _1669;
                        _7773 = _1670;
                        _7780 = _1671;
                        _7787 = _1672;
                        _7794 = _1456;
                        _7801 = _1673;
                        _7815 = _1674;
                        _7822 = 0u;
                        _7829 = 0u;
                        _7836 = 0u;
                        _7843 = _1675;
                        _7850 = _1004;
                        _7857 = _998;
                        _7864 = _992;
                    }
                    else
                    {
                        uint _1676 = 3u & _1042;
                        bool _1677 = 3u == _1676;
                        uint _1785;
                        uint _1786;
                        uint _1787;
                        uint _1788;
                        uint _1789;
                        uint _1790;
                        uint _1791;
                        uint _1792;
                        uint _1793;
                        uint _1794;
                        uint _1795;
                        uint _1796;
                        uint _1797;
                        uint _1798;
                        uint _1799;
                        uint _1800;
                        if (_1677)
                        {
                            float _1678 = mad(_899, 2.0f, -1.0f);
                            float _1679 = mad(_901, 2.0f, -1.0f);
                            float _1681 = _1678 + _1679;
                            float _1682 = _1681 * 0.5f;
                            float _1683 = _1678 - _1679;
                            float _1684 = _1683 * 0.5f;
                            float _1686 = abs(_1682);
                            float _1687 = 1.0f - _1686;
                            float _1688 = _1684 * _1684;
                            float _1689 = asfloat((0.0f <= _1003) ? 1065353216u : 3212836864u);
                            float _1690 = _1689 + _1003;
                            float _1691 = _1689 * _991;
                            float _1692 = abs(_1689);
                            float _1693 = abs(_991);
                            float _1696 = _1691;
                            float _1698 = abs(_1684);
                            float _1699 = _1687 - _1698;
                            float _1701 = 1.0f / _1690;
                            float _1702 = _1696 * _991;
                            float _1708 = rsqrt(mad(_1699, _1699, mad(_1682, _1682, _1688)));
                            float _1710 = _1701 * _997;
                            float _1712 = abs(_997);
                            float _1715 = _1710;
                            float _1716 = _1708 * _1699;
                            float _1717 = abs(_1708);
                            float _1721 = _1716;
                            float _1722 = _1708 * _1684;
                            float _1725 = _1722;
                            float _1726 = _1708 * _1682;
                            float _1729 = _1726;
                            float _1730 = (-0.0f) - _1689;
                            float _1732 = _1721 * _997;
                            float _1733 = abs(_1721);
                            float _1737 = _1721 * _991;
                            float _1741 = _1725 * _997;
                            float _1747 = _1715 * _991;
                            float _1751 = _1747;
                            float _1755 = 255.0f * _839;
                            float _1760 = _1729 * _1689;
                            uint _1765 = uint(_1755);
                            uint _1770 = 4u & 31u;
                            uint _1774 = uint(mad(_897, 1.99218738079071044921875f, 0.0039215688593685626983642578125f));
                            float _1777 = float(spvBitfieldUExtract(_1765, _1770, min((4u & 31u), (32u - _1770))) & 255u);
                            float _1780 = 0.066666670143604278564453125f * float(15u & _1765);
                            float _1782 = 0.066666670143604278564453125f * _1777;
                            _1785 = 1065353216u;
                            _1786 = 0u;
                            _1787 = 0u;
                            _1788 = asuint(_1777);
                            _1789 = _1774;
                            _1790 = 0u;
                            _1791 = asuint(mad(_1721, _1003, mad(_1729, _1696, _1741)));
                            _1792 = asuint(mad(_1760, _1751, mad(mad(_1715, _997, _1730), _1725, _1732)));
                            _1793 = asuint(mad(mad(_1702, _1701, -1.0f), _1729, mad(_1751, _1725, _1737)));
                            _1794 = asuint(_1696);
                            _1795 = asuint(_1780);
                            _1796 = _1042;
                            _1797 = 0u;
                            _1798 = (0u != _1774) ? 1034147594u : 1025758986u;
                            _1799 = 0u;
                            _1800 = asuint(_1782);
                        }
                        else
                        {
                            _1785 = _1676;
                            _1786 = _1661;
                            _1787 = _1662;
                            _1788 = _1663;
                            _1789 = _1664;
                            _1790 = _1665;
                            _1791 = _1666;
                            _1792 = _1667;
                            _1793 = _1668;
                            _1794 = _1669;
                            _1795 = _1670;
                            _1796 = _1671;
                            _1797 = _1672;
                            _1798 = _1673;
                            _1799 = _1674;
                            _1800 = _1675;
                        }
                        uint _7653;
                        uint _7660;
                        uint _7667;
                        uint _7674;
                        uint _7681;
                        uint _7688;
                        uint _7695;
                        uint _7702;
                        uint _7709;
                        uint _7716;
                        uint _7723;
                        uint _7730;
                        uint _7737;
                        uint _7744;
                        uint _7751;
                        uint _7758;
                        uint _7765;
                        uint _7772;
                        uint _7779;
                        uint _7786;
                        uint _7793;
                        uint _7800;
                        uint _7814;
                        uint _7821;
                        uint _7828;
                        uint _7835;
                        uint _7842;
                        uint _7849;
                        uint _7856;
                        uint _7863;
                        if (_1677)
                        {
                            _7653 = _983;
                            _7660 = _964;
                            _7667 = _1785;
                            _7674 = _1786;
                            _7681 = _1787;
                            _7688 = _358;
                            _7695 = _360;
                            _7702 = _362;
                            _7709 = _836;
                            _7716 = _1788;
                            _7723 = _840;
                            _7730 = _1800;
                            _7737 = _1790;
                            _7744 = _1791;
                            _7751 = _1792;
                            _7758 = _1793;
                            _7765 = _1794;
                            _7772 = _1795;
                            _7779 = _1796;
                            _7786 = _1797;
                            _7793 = _1456;
                            _7800 = _1798;
                            _7814 = _1799;
                            _7821 = 0u;
                            _7828 = 0u;
                            _7835 = 0u;
                            _7842 = _1800;
                            _7849 = _1004;
                            _7856 = _998;
                            _7863 = _992;
                        }
                        else
                        {
                            uint _1801 = 4097u & _1042;
                            bool _1802 = 4097u == _1801;
                            uint _1900;
                            uint _1901;
                            uint _1902;
                            uint _1903;
                            uint _1904;
                            uint _1905;
                            uint _1906;
                            uint _1907;
                            uint _1908;
                            uint _1909;
                            uint _1910;
                            uint _1911;
                            uint _1912;
                            uint _1913;
                            if (_1802)
                            {
                                float _1803 = mad(_899, 2.0f, -1.0f);
                                float _1804 = mad(_901, 2.0f, -1.0f);
                                float _1806 = _1803 + _1804;
                                float _1807 = _1806 * 0.5f;
                                float _1808 = _1803 - _1804;
                                float _1809 = _1808 * 0.5f;
                                float _1811 = abs(_1807);
                                float _1812 = 1.0f - _1811;
                                float _1813 = _1809 * _1809;
                                float _1814 = asfloat((0.0f <= _1003) ? 1065353216u : 3212836864u);
                                float _1815 = _1814 + _1003;
                                float _1816 = _1814 * _991;
                                float _1817 = abs(_1814);
                                float _1818 = abs(_991);
                                float _1821 = _1816;
                                float _1822 = abs(_1809);
                                float _1823 = _1812 - _1822;
                                float _1825 = 1.0f / _1815;
                                float _1826 = _1821 * _991;
                                float _1832 = rsqrt(mad(_1823, _1823, mad(_1807, _1807, _1813)));
                                float _1834 = _1825 * _997;
                                float _1836 = abs(_997);
                                float _1839 = _1834;
                                float _1840 = _1832 * _1823;
                                float _1841 = abs(_1832);
                                float _1845 = _1840;
                                float _1846 = _1832 * _1807;
                                float _1849 = _1846;
                                float _1850 = _1832 * _1809;
                                float _1853 = _1850;
                                float _1854 = (-0.0f) - _1814;
                                float _1856 = _1845 * _997;
                                float _1857 = abs(_1845);
                                float _1861 = _1845 * _991;
                                float _1866 = _1839 * _991;
                                float _1870 = _1866;
                                float _1872 = _1853 * _997;
                                float _1882 = _1849 * _1814;
                                uint _1887 = uint(mad(_839, 1.99218738079071044921875f, 0.0039215688593685626983642578125f));
                                float _1894 = mad(-0.501960813999176025390625f, float(_1887), _839);
                                float _1896 = 2.007874011993408203125f * _1894;
                                _1900 = 1065353216u;
                                _1901 = 0u;
                                _1902 = 0u;
                                _1903 = asuint(_1870);
                                _1904 = 0u;
                                _1905 = asuint(mad(_1845, _1003, mad(_1849, _1821, _1872)));
                                _1906 = asuint(mad(_1882, _1870, mad(mad(_1839, _997, _1854), _1853, _1856)));
                                _1907 = asuint(mad(mad(_1826, _1825, -1.0f), _1849, mad(_1870, _1853, _1861)));
                                _1908 = asuint(_1894);
                                _1909 = asuint(clamp(_1896, 0.0f, 1.0f));
                                _1910 = _1042;
                                _1911 = 0u;
                                _1912 = (0u != _1887) ? 1034147594u : 1025758986u;
                                _1913 = 0u;
                            }
                            else
                            {
                                _1900 = _1801;
                                _1901 = _1786;
                                _1902 = _1787;
                                _1903 = _1788;
                                _1904 = _1790;
                                _1905 = _1791;
                                _1906 = _1792;
                                _1907 = _1793;
                                _1908 = _1794;
                                _1909 = _1795;
                                _1910 = _1796;
                                _1911 = _1797;
                                _1912 = _1798;
                                _1913 = _1799;
                            }
                            uint _7652;
                            uint _7659;
                            uint _7666;
                            uint _7673;
                            uint _7680;
                            uint _7687;
                            uint _7694;
                            uint _7701;
                            uint _7708;
                            uint _7715;
                            uint _7722;
                            uint _7729;
                            uint _7736;
                            uint _7743;
                            uint _7750;
                            uint _7757;
                            uint _7764;
                            uint _7771;
                            uint _7778;
                            uint _7785;
                            uint _7792;
                            uint _7799;
                            uint _7813;
                            uint _7820;
                            uint _7827;
                            uint _7834;
                            uint _7841;
                            uint _7848;
                            uint _7855;
                            uint _7862;
                            if (_1802)
                            {
                                _7652 = _983;
                                _7659 = _964;
                                _7666 = _1900;
                                _7673 = _1901;
                                _7680 = _1902;
                                _7687 = _358;
                                _7694 = _360;
                                _7701 = _362;
                                _7708 = _836;
                                _7715 = _1903;
                                _7722 = _840;
                                _7729 = _1789;
                                _7736 = _1904;
                                _7743 = _1905;
                                _7750 = _1906;
                                _7757 = _1907;
                                _7764 = _1908;
                                _7771 = _1909;
                                _7778 = _1910;
                                _7785 = _1911;
                                _7792 = _1456;
                                _7799 = _1912;
                                _7813 = _1913;
                                _7820 = 0u;
                                _7827 = 0u;
                                _7834 = 0u;
                                _7841 = _1789;
                                _7848 = _1004;
                                _7855 = _998;
                                _7862 = _992;
                            }
                            else
                            {
                                uint _1914 = 12u & _1042;
                                bool _1915 = 12u == _1914;
                                uint _2093;
                                uint _2094;
                                uint _2095;
                                uint _2096;
                                uint _2097;
                                uint _2098;
                                uint _2099;
                                uint _2100;
                                uint _2101;
                                uint _2102;
                                uint _2103;
                                uint _2104;
                                uint _2105;
                                uint _2106;
                                uint _2107;
                                uint _2108;
                                uint _2109;
                                uint _2110;
                                uint _2111;
                                if (_1915)
                                {
                                    uint _1919 = uint(mad(_897, 1.99218738079071044921875f, 0.0039215688593685626983642578125f));
                                    bool _1924 = 1u == (1u & _1919);
                                    float _1925 = 0.707106769084930419921875f * _895;
                                    uint _1926 = asuint(_1925);
                                    float _1927 = 2.007874011993408203125f * mad(-0.501960813999176025390625f, float(_1919), asfloat(_1789));
                                    float _1929 = asfloat((0.0f <= _1003) ? 1065353216u : 3212836864u);
                                    float _1930 = _1929 + _1003;
                                    float _1933 = (-0.0f) - _1925;
                                    float _1935 = 1.0f / _1930;
                                    uint _1937 = asuint(sqrt(mad(_1933, _1925, 1.0f)));
                                    float _1938 = _1935 * _997;
                                    float _1943 = _1938;
                                    float _1946 = (-0.0f) - _1929;
                                    float _1948 = _1943 * _991;
                                    float _1950 = abs(_991);
                                    float _1953 = _1948;
                                    float _1954 = asfloat(_1924 ? _1937 : _1926);
                                    float _1955 = _1954 * _1929;
                                    float _1956 = abs(_1954);
                                    float _1957 = abs(_1929);
                                    float _1960 = _1955;
                                    float _1961 = _1929 * _991;
                                    float _1964 = _1961;
                                    float _1965 = _1960 * _1953;
                                    float _1971 = _1954 * _1964;
                                    float _1972 = abs(_1964);
                                    float _1976 = _1964 * _991;
                                    float _1980 = asfloat(_1924 ? _1926 : _1937);
                                    float _1985 = mad(_1976, _1935, -1.0f);
                                    float _1986 = 255.0f * _901;
                                    float _1987 = _1985 * _1954;
                                    float _1995 = 255.0f * _899;
                                    uint _1998 = (uint(_1986) << 8u) + uint(_1995);
                                    float _2000 = float(31u & _1998);
                                    uint _2002 = 5u & 31u;
                                    float _2006 = 0.0322580635547637939453125f * _2000;
                                    float _2009 = float(spvBitfieldUExtract(_1998, _2002, min((5u & 31u), (32u - _2002))) & 255u);
                                    uint _2011 = 10u & 31u;
                                    float _2015 = 0.0322580635547637939453125f * _2009;
                                    float _2017 = float(spvBitfieldUExtract(_1998, _2011, min((5u & 31u), (32u - _2011))) & 255u);
                                    float _2018 = 0.0322580635547637939453125f * _2017;
                                    bool _2019 = 0.040449999272823333740234375f < _2006;
                                    float _2027 = 2.400000095367431640625f * (_2019 ? log2(_2019 ? mad(_2000, 0.03057636506855487823486328125f, 0.052132703363895416259765625f) : _2000) : _2000);
                                    float _2029 = _2019 ? _2027 : _2000;
                                    float _2035 = 0.00249675405211746692657470703125f * _2029;
                                    bool _2039 = 0.040449999272823333740234375f < _2015;
                                    float _2044 = 2.400000095367431640625f * (_2039 ? log2(_2039 ? mad(_2009, 0.03057636506855487823486328125f, 0.052132703363895416259765625f) : _2009) : _2009);
                                    float _2045 = _2039 ? _2044 : _2009;
                                    float _2049 = 0.00249675405211746692657470703125f * _2045;
                                    bool _2052 = 0.040449999272823333740234375f < _2018;
                                    float _2057 = 2.400000095367431640625f * (_2052 ? log2(_2052 ? mad(_2017, 0.03057636506855487823486328125f, 0.052132703363895416259765625f) : _2017) : _2017);
                                    float _2058 = _2052 ? _2057 : _2017;
                                    float _2062 = 0.00249675405211746692657470703125f * _2058;
                                    uint _2087;
                                    uint _2088;
                                    uint _2089;
                                    if (0u == (32u & _1042))
                                    {
                                        uint _2077;
                                        if (_319)
                                        {
                                            _2077 = _321;
                                        }
                                        else
                                        {
                                            uint _2070 = min(_318, 2097151u);
                                            _2077 = view_shifts.Load(((_2070) << 2u));
                                        }
                                        uint _2078 = 316u + _2077;
                                        _2087 = _983;
                                        _2088 = _964;
                                        _2089 = heap_ByteAddressBuffer(_322).Load(((((_2078 < _2077) ? 316u : _2078)) & 0xFFFFFFFCu));
                                    }
                                    else
                                    {
                                        _2087 = _976;
                                        _2088 = _976;
                                        _2089 = _836;
                                    }
                                    _2093 = asuint(mad(_1980, _997, _1971));
                                    _2094 = asuint(mad(mad(_1943, _997, _1946), _1980, _1965));
                                    _2095 = asuint(mad(_1953, _1980, _1987));
                                    _2096 = _2087;
                                    _2097 = _2088;
                                    _2098 = 0u;
                                    _2099 = asuint(mad(clamp(_1927, 0.0f, 1.0f), 2.0f, -1.0f));
                                    _2100 = _1004;
                                    _2101 = _998;
                                    _2102 = _992;
                                    _2103 = asuint(_2029);
                                    _2104 = 0u;
                                    _2105 = (0.0f < _839) ? (16u | _1042) : _1042;
                                    _2106 = _2089;
                                    _2107 = 1025758986u;
                                    _2108 = asuint((!_2019) ? _2035 : (_2019 ? exp2(_2029) : asfloat(_1913)));
                                    _2109 = uint(32767u < _1998);
                                    _2110 = asuint((!_2039) ? _2049 : (_2039 ? exp2(_2045) : 0.0f));
                                    _2111 = asuint((!_2052) ? _2062 : (_2052 ? exp2(_2058) : 0.0f));
                                }
                                else
                                {
                                    _2093 = _1914;
                                    _2094 = _1901;
                                    _2095 = _1902;
                                    _2096 = _836;
                                    _2097 = _1903;
                                    _2098 = _1789;
                                    _2099 = _1904;
                                    _2100 = _1905;
                                    _2101 = _1906;
                                    _2102 = _1907;
                                    _2103 = _1908;
                                    _2104 = _1909;
                                    _2105 = _1910;
                                    _2106 = _1911;
                                    _2107 = _1912;
                                    _2108 = _1913;
                                    _2109 = 0u;
                                    _2110 = 0u;
                                    _2111 = 0u;
                                }
                                uint _7651;
                                uint _7658;
                                uint _7665;
                                uint _7672;
                                uint _7679;
                                uint _7686;
                                uint _7693;
                                uint _7700;
                                uint _7707;
                                uint _7714;
                                uint _7721;
                                uint _7728;
                                uint _7735;
                                uint _7742;
                                uint _7749;
                                uint _7756;
                                uint _7763;
                                uint _7770;
                                uint _7777;
                                uint _7784;
                                uint _7791;
                                uint _7798;
                                uint _7812;
                                uint _7819;
                                uint _7826;
                                uint _7833;
                                uint _7840;
                                uint _7847;
                                uint _7854;
                                uint _7861;
                                if (_1915)
                                {
                                    _7651 = _2096;
                                    _7658 = _2097;
                                    _7665 = _2093;
                                    _7672 = _2094;
                                    _7679 = _2095;
                                    _7686 = _358;
                                    _7693 = _360;
                                    _7700 = _362;
                                    _7707 = _2096;
                                    _7714 = _2097;
                                    _7721 = _840;
                                    _7728 = _2098;
                                    _7735 = _2099;
                                    _7742 = _2100;
                                    _7749 = _2101;
                                    _7756 = _2102;
                                    _7763 = _2103;
                                    _7770 = _2104;
                                    _7777 = _2105;
                                    _7784 = _2106;
                                    _7791 = _1456;
                                    _7798 = _2107;
                                    _7812 = _2108;
                                    _7819 = _2109;
                                    _7826 = _2110;
                                    _7833 = _2111;
                                    _7840 = _2098;
                                    _7847 = _1004;
                                    _7854 = _998;
                                    _7861 = _992;
                                }
                                else
                                {
                                    uint _2112 = 10u & _1042;
                                    bool _2113 = 10u == _2112;
                                    uint _2140;
                                    uint _2141;
                                    uint _2142;
                                    uint _2143;
                                    uint _2144;
                                    uint _2145;
                                    uint _2146;
                                    uint _2147;
                                    uint _2148;
                                    uint _2149;
                                    uint _2150;
                                    uint _2151;
                                    uint _2152;
                                    uint _2153;
                                    uint _2154;
                                    uint _2155;
                                    uint _2156;
                                    if (_2113)
                                    {
                                        float _2114 = sqrt(_357);
                                        float _2116 = sqrt(_359);
                                        uint _2117 = 16u | _1042;
                                        float _2118 = sqrt(_361);
                                        float _2120 = _2114 * _901;
                                        float _2122 = abs(_901);
                                        float _2128 = _2116 * _901;
                                        float _2134 = _2118 * _901;
                                        _2140 = 1065353216u;
                                        _2141 = 0u;
                                        _2142 = 0u;
                                        _2143 = asuint(_2118);
                                        _2144 = _2117;
                                        _2145 = 0u;
                                        _2146 = 0u;
                                        _2147 = _1004;
                                        _2148 = _998;
                                        _2149 = _992;
                                        _2150 = 0u;
                                        _2151 = (0.0f < _839) ? _2117 : _1042;
                                        _2152 = 0u;
                                        _2153 = 1025758986u;
                                        _2154 = asuint(_2120);
                                        _2155 = asuint(_2128);
                                        _2156 = asuint(_2134);
                                    }
                                    else
                                    {
                                        _2140 = _2112;
                                        _2141 = _2094;
                                        _2142 = _2095;
                                        _2143 = _358;
                                        _2144 = _360;
                                        _2145 = _2098;
                                        _2146 = _2099;
                                        _2147 = _2100;
                                        _2148 = _2101;
                                        _2149 = _2102;
                                        _2150 = _2104;
                                        _2151 = _2105;
                                        _2152 = _2106;
                                        _2153 = _2107;
                                        _2154 = _2108;
                                        _2155 = _2110;
                                        _2156 = _2111;
                                    }
                                    uint _7650;
                                    uint _7657;
                                    uint _7664;
                                    uint _7671;
                                    uint _7678;
                                    uint _7685;
                                    uint _7692;
                                    uint _7699;
                                    uint _7706;
                                    uint _7713;
                                    uint _7720;
                                    uint _7727;
                                    uint _7734;
                                    uint _7741;
                                    uint _7748;
                                    uint _7755;
                                    uint _7762;
                                    uint _7769;
                                    uint _7776;
                                    uint _7783;
                                    uint _7790;
                                    uint _7797;
                                    uint _7811;
                                    uint _7825;
                                    uint _7832;
                                    uint _7839;
                                    uint _7846;
                                    uint _7853;
                                    uint _7860;
                                    if (_2113)
                                    {
                                        _7650 = _983;
                                        _7657 = _964;
                                        _7664 = _2140;
                                        _7671 = _2141;
                                        _7678 = _2142;
                                        _7685 = _2143;
                                        _7692 = _2144;
                                        _7699 = _362;
                                        _7706 = _983;
                                        _7713 = _964;
                                        _7720 = _840;
                                        _7727 = _2145;
                                        _7734 = _2146;
                                        _7741 = _2147;
                                        _7748 = _2148;
                                        _7755 = _2149;
                                        _7762 = _2103;
                                        _7769 = _2150;
                                        _7776 = _2151;
                                        _7783 = _2152;
                                        _7790 = _1456;
                                        _7797 = _2153;
                                        _7811 = _2154;
                                        _7825 = _2155;
                                        _7832 = _2156;
                                        _7839 = _2145;
                                        _7846 = _1004;
                                        _7853 = _998;
                                        _7860 = _992;
                                    }
                                    else
                                    {
                                        uint _2157 = 32832u & _1042;
                                        bool _2158 = 32832u == _2157;
                                        uint _2248;
                                        uint _2249;
                                        uint _2250;
                                        uint _2251;
                                        uint _2252;
                                        uint _2253;
                                        uint _2254;
                                        uint _2255;
                                        uint _2256;
                                        uint _2257;
                                        uint _2258;
                                        uint _2259;
                                        uint _2260;
                                        uint _2261;
                                        uint _2262;
                                        uint _2263;
                                        uint _2264;
                                        uint _2265;
                                        if (_2158)
                                        {
                                            uint _2163 = uint(mad(_839, 7.968749523162841796875f, 0.0039215688593685626983642578125f));
                                            float _2164 = asfloat((0.0f <= _1003) ? 1065353216u : 3212836864u);
                                            float _2165 = _2164 + _1003;
                                            float _2168 = 1.0f / _2165;
                                            bool _2169 = 1u == (1u & _2163);
                                            uint _2172 = 1u & (_2163 >> 1u);
                                            float _2177 = _2168 * _997;
                                            float _2182 = _2177;
                                            float _2183 = 8.22580623626708984375f * mad(-0.12549020349979400634765625f, float(_2163), _839);
                                            float _2186 = (-0.0f) - _2164;
                                            float _2188 = 0.707106769084930419921875f * clamp(_2183, 0.0f, 1.0f);
                                            uint _2189 = asuint(_2188);
                                            float _2190 = (-0.0f) - _2188;
                                            uint _2193 = asuint(sqrt(mad(_2190, _2188, 1.0f)));
                                            float _2197 = _2182 * _991;
                                            float _2199 = abs(_991);
                                            float _2202 = _2197;
                                            float _2203 = asfloat(_2169 ? _2189 : _2193);
                                            float _2204 = (-0.0f) - _2203;
                                            float _2205 = (1u == _2172) ? _2204 : _2203;
                                            float _2206 = asfloat(_2169 ? _2193 : _2189);
                                            float _2207 = (-0.0f) - _2206;
                                            float _2208 = (1u == (1u & (_2163 >> 2u))) ? _2207 : _2206;
                                            float _2210 = _2208 * _2164;
                                            float _2211 = abs(_2208);
                                            float _2212 = abs(_2164);
                                            float _2215 = _2210;
                                            float _2217 = _2215 * _2202;
                                            float _2225 = _2164 * _991;
                                            float _2228 = _2225;
                                            float _2229 = _2208 * _2228;
                                            float _2230 = abs(_2228);
                                            float _2234 = _2228 * _991;
                                            float _2240 = mad(_2234, _2168, -1.0f);
                                            float _2241 = _2240 * _2208;
                                            _2248 = asuint(mad(_2205, _997, _2229));
                                            _2249 = asuint(mad(mad(_2182, _997, _2186), _2205, _2217));
                                            _2250 = asuint(mad(_2202, _2205, _2241));
                                            _2251 = 0u;
                                            _2252 = asuint(_2208);
                                            _2253 = asuint(_2215);
                                            _2254 = _2172;
                                            _2255 = 0u;
                                            _2256 = _1004;
                                            _2257 = _998;
                                            _2258 = _992;
                                            _2259 = 0u;
                                            _2260 = _1042;
                                            _2261 = 0u;
                                            _2262 = 1025758986u;
                                            _2263 = 0u;
                                            _2264 = 0u;
                                            _2265 = 0u;
                                        }
                                        else
                                        {
                                            _2248 = _2157;
                                            _2249 = _2141;
                                            _2250 = _2142;
                                            _2251 = _2143;
                                            _2252 = _2144;
                                            _2253 = _362;
                                            _2254 = _2145;
                                            _2255 = _2146;
                                            _2256 = _2147;
                                            _2257 = _2148;
                                            _2258 = _2149;
                                            _2259 = _2150;
                                            _2260 = _2151;
                                            _2261 = _2152;
                                            _2262 = _2153;
                                            _2263 = _2154;
                                            _2264 = _2155;
                                            _2265 = _2156;
                                        }
                                        uint _7649;
                                        uint _7656;
                                        uint _7663;
                                        uint _7670;
                                        uint _7677;
                                        uint _7684;
                                        uint _7691;
                                        uint _7698;
                                        uint _7705;
                                        uint _7712;
                                        uint _7719;
                                        uint _7726;
                                        uint _7733;
                                        uint _7740;
                                        uint _7747;
                                        uint _7754;
                                        uint _7761;
                                        uint _7768;
                                        uint _7775;
                                        uint _7782;
                                        uint _7789;
                                        uint _7796;
                                        uint _7810;
                                        uint _7824;
                                        uint _7831;
                                        uint _7838;
                                        uint _7845;
                                        uint _7852;
                                        uint _7859;
                                        if (_2158)
                                        {
                                            _7649 = _983;
                                            _7656 = _964;
                                            _7663 = _2248;
                                            _7670 = _2249;
                                            _7677 = _2250;
                                            _7684 = _2251;
                                            _7691 = _2252;
                                            _7698 = _2253;
                                            _7705 = _983;
                                            _7712 = _964;
                                            _7719 = _840;
                                            _7726 = _2251;
                                            _7733 = _2255;
                                            _7740 = _2256;
                                            _7747 = _2257;
                                            _7754 = _2258;
                                            _7761 = _2103;
                                            _7768 = _2259;
                                            _7775 = _2260;
                                            _7782 = _2261;
                                            _7789 = _1456;
                                            _7796 = _2262;
                                            _7810 = _2263;
                                            _7824 = _2264;
                                            _7831 = _2265;
                                            _7838 = _2251;
                                            _7845 = _1004;
                                            _7852 = _998;
                                            _7859 = _992;
                                        }
                                        else
                                        {
                                            bool _2267 = 0u == (4096u & _1042);
                                            uint _2347;
                                            uint _2348;
                                            uint _2349;
                                            uint _2350;
                                            uint _2351;
                                            uint _2352;
                                            uint _2353;
                                            uint _2354;
                                            if (_2267)
                                            {
                                                uint _7880;
                                                uint _7882;
                                                uint _7884;
                                                uint _7886;
                                                uint _7888;
                                                uint _7890;
                                                uint _7892;
                                                uint _7894;
                                                if (0u == (16912u & _1042))
                                                {
                                                    bool _2272 = 0u == (1u & _1042);
                                                    uint _2278;
                                                    uint _2279;
                                                    if (_2272)
                                                    {
                                                        _2278 = ((0.0f < _839) && (0u != _1042)) ? (16u | _1042) : _1042;
                                                        _2279 = 0u;
                                                    }
                                                    else
                                                    {
                                                        _2278 = _1042;
                                                        _2279 = _1458;
                                                    }
                                                    uint _7879;
                                                    uint _7881;
                                                    uint _7883;
                                                    uint _7885;
                                                    uint _7887;
                                                    uint _7889;
                                                    uint _7891;
                                                    uint _7893;
                                                    if (_2272)
                                                    {
                                                        _7879 = _2279;
                                                        _7881 = _2253;
                                                        _7883 = _1004;
                                                        _7885 = _998;
                                                        _7887 = _992;
                                                        _7889 = 0u;
                                                        _7891 = _2278;
                                                        _7893 = 1025758986u;
                                                    }
                                                    else
                                                    {
                                                        float _2280 = 255.0f * _897;
                                                        float _2281 = 255.0f * _899;
                                                        float _2282 = 255.0f * _901;
                                                        uint _2287 = (uint(_2281) << 8u) | uint(_2280);
                                                        uint _2292 = 12u & 31u;
                                                        float _2298 = mad(0.0004884005174972116947174072265625f, float(4095u & _2287), -1.0f);
                                                        float _2299 = mad(0.0004884005174972116947174072265625f, float(spvBitfieldUExtract((uint(_2282) << 16u) | _2287, _2292, min((12u & 31u), (32u - _2292)))), -1.0f);
                                                        float _2301 = 1.0f - abs(_2298);
                                                        float _2304 = _2301 - abs(_2299);
                                                        float _2305 = (-0.0f) - _2304;
                                                        float _2307 = clamp(max(_2305, _2305), 0.0f, 1.0f);
                                                        float _2308 = (-0.0f) - _2307;
                                                        float _2311 = ((0.0f <= _2299) ? _2308 : _2307) + _2299;
                                                        float _2314 = ((0.0f <= _2298) ? _2308 : _2307) + _2298;
                                                        float _2315 = _2311 * _2311;
                                                        uint _2316 = uint(mad(_839, 1.99218738079071044921875f, 0.0039215688593685626983642578125f));
                                                        float _2321 = mad(-0.501960813999176025390625f, float(_2316), _839);
                                                        float _2324 = rsqrt(mad(_2304, _2304, mad(_2314, _2314, _2315)));
                                                        float _2325 = 2.007874011993408203125f * _2321;
                                                        float _2328 = _2314 * _2324;
                                                        float _2330 = abs(_2324);
                                                        float _2335 = _2311 * _2324;
                                                        float _2341 = _2324 * _2304;
                                                        _7879 = _2279;
                                                        _7881 = asuint(_2321);
                                                        _7883 = asuint(_2341);
                                                        _7885 = asuint(_2335);
                                                        _7887 = asuint(_2328);
                                                        _7889 = asuint(clamp(_2325, 0.0f, 1.0f));
                                                        _7891 = _1042;
                                                        _7893 = (0u != _2316) ? 1034147594u : 1025758986u;
                                                    }
                                                    _7880 = _7879;
                                                    _7882 = _7881;
                                                    _7884 = _7883;
                                                    _7886 = _7885;
                                                    _7888 = _7887;
                                                    _7890 = _7889;
                                                    _7892 = _7891;
                                                    _7894 = _7893;
                                                }
                                                else
                                                {
                                                    _7880 = 0u;
                                                    _7882 = _2253;
                                                    _7884 = _1004;
                                                    _7886 = _998;
                                                    _7888 = _992;
                                                    _7890 = 0u;
                                                    _7892 = _1042;
                                                    _7894 = 1025758986u;
                                                }
                                                _2347 = _7880;
                                                _2348 = _7882;
                                                _2349 = _7884;
                                                _2350 = _7886;
                                                _2351 = _7888;
                                                _2352 = _7890;
                                                _2353 = _7892;
                                                _2354 = _7894;
                                            }
                                            else
                                            {
                                                _2347 = _2251;
                                                _2348 = _2253;
                                                _2349 = _2256;
                                                _2350 = _2257;
                                                _2351 = _2258;
                                                _2352 = _2259;
                                                _2353 = _2260;
                                                _2354 = _2262;
                                            }
                                            bool _2355 = !_2267;
                                            uint _2358 = _2355 ? _1042 : _2353;
                                            uint _2361 = _2355 ? 0u : _2347;
                                            uint _2444;
                                            uint _2445;
                                            uint _2446;
                                            uint _2447;
                                            uint _2448;
                                            uint _2449;
                                            if (1u == (1u & (_2358 >> 2u)))
                                            {
                                                uint _2369 = uint(mad(_897, 1.99218738079071044921875f, 0.0039215688593685626983642578125f));
                                                float _2370 = asfloat((0.0f <= _1003) ? 1065353216u : 3212836864u);
                                                float _2371 = _2370 + _1003;
                                                float _2374 = 1.0f / _2371;
                                                bool _2378 = 1u == (1u & _2369);
                                                float _2379 = 0.707106769084930419921875f * _895;
                                                uint _2380 = asuint(_2379);
                                                float _2381 = 2.007874011993408203125f * mad(-0.501960813999176025390625f, float(_2369), asfloat(_2254));
                                                float _2383 = _2374 * _997;
                                                float _2388 = _2383;
                                                float _2391 = (-0.0f) - _2379;
                                                float _2393 = (-0.0f) - _2370;
                                                float _2395 = _2388 * _991;
                                                float _2397 = abs(_991);
                                                float _2400 = _2395;
                                                uint _2402 = asuint(sqrt(mad(_2391, _2379, 1.0f)));
                                                uint _2403 = _2378 ? _2402 : _2380;
                                                float _2405 = asfloat(_2403);
                                                float _2406 = _2405 * _2370;
                                                float _2407 = abs(_2405);
                                                float _2408 = abs(_2370);
                                                float _2411 = _2406;
                                                float _2412 = _2370 * _991;
                                                float _2415 = _2412;
                                                float _2416 = _2411 * _2400;
                                                float _2422 = _2405 * _2415;
                                                float _2423 = abs(_2415);
                                                float _2427 = _2415 * _991;
                                                float _2431 = asfloat(_2378 ? _2380 : _2402);
                                                float _2436 = mad(_2427, _2374, -1.0f);
                                                float _2437 = _2436 * _2405;
                                                _2444 = asuint(mad(_2431, _997, _2422));
                                                _2445 = asuint(mad(mad(_2388, _997, _2393), _2431, _2416));
                                                _2446 = asuint(mad(_2400, _2431, _2437));
                                                _2447 = asuint(_2374);
                                                _2448 = _2403;
                                                _2449 = asuint(mad(clamp(_2381, 0.0f, 1.0f), 2.0f, -1.0f));
                                            }
                                            else
                                            {
                                                _2444 = 1065353216u;
                                                _2445 = 0u;
                                                _2446 = 0u;
                                                _2447 = _2348;
                                                _2448 = _840;
                                                _2449 = 0u;
                                            }
                                            uint _2537;
                                            uint _2538;
                                            uint _2539;
                                            uint _2540;
                                            uint _2541;
                                            uint _2542;
                                            if (32768u == (33280u & _2358))
                                            {
                                                uint _7873;
                                                uint _7874;
                                                uint _7875;
                                                uint _7876;
                                                uint _7877;
                                                uint _7878;
                                                if (0u == (65536u & _2358))
                                                {
                                                    float _2454 = 255.0f * _897;
                                                    float _2455 = 0.707106769084930419921875f * _899;
                                                    uint _2456 = asuint(_2455);
                                                    uint _2458 = uint(_2454);
                                                    float _2459 = (-0.0f) - _2455;
                                                    float _2464 = asfloat((0.0f <= _1003) ? 1065353216u : 3212836864u);
                                                    float _2465 = _2464 + _1003;
                                                    uint _2467 = asuint(sqrt(mad(_2459, _2455, 1.0f)));
                                                    bool _2470 = 1u == (1u & _2458);
                                                    float _2471 = _2464 * _991;
                                                    float _2472 = abs(_2464);
                                                    float _2473 = abs(_991);
                                                    float _2476 = _2471;
                                                    float _2477 = 1.0f / _2465;
                                                    float _2480 = _2476 * _991;
                                                    float _2481 = abs(_2476);
                                                    float _2488 = asfloat(_2470 ? _2467 : _2456);
                                                    float _2489 = (-0.0f) - _2488;
                                                    float _2490 = (1u == (1u & (_2458 >> 2u))) ? _2489 : _2488;
                                                    float _2491 = _2477 * _997;
                                                    float _2496 = _2491;
                                                    float _2497 = mad(_2480, _2477, -1.0f);
                                                    float _2498 = asfloat(_2470 ? _2456 : _2467);
                                                    float _2499 = (-0.0f) - _2498;
                                                    float _2500 = (1u == (1u & (_2458 >> 1u))) ? _2499 : _2498;
                                                    float _2501 = _2490 * _2464;
                                                    float _2502 = abs(_2490);
                                                    float _2505 = _2501;
                                                    float _2507 = _2496 * _991;
                                                    float _2511 = _2507;
                                                    float _2513 = _2490 * _2476;
                                                    float _2517 = (-0.0f) - _2464;
                                                    float _2518 = mad(_2496, _997, _2517);
                                                    float _2520 = _2497 * _2490;
                                                    float _2525 = _2505 * _2511;
                                                    _7873 = asuint(mad(_2500, _997, _2513));
                                                    _7874 = asuint(mad(_2518, _2500, _2525));
                                                    _7875 = asuint(mad(_2511, _2500, _2520));
                                                    _7876 = asuint(_2511);
                                                    _7877 = asuint(_2505);
                                                    _7878 = asuint(_2518);
                                                }
                                                else
                                                {
                                                    _7873 = 0u;
                                                    _7874 = 0u;
                                                    _7875 = 0u;
                                                    _7876 = _2447;
                                                    _7877 = _2448;
                                                    _7878 = _2103;
                                                }
                                                _2537 = _7873;
                                                _2538 = _7874;
                                                _2539 = _7875;
                                                _2540 = _7876;
                                                _2541 = _7877;
                                                _2542 = _7878;
                                            }
                                            else
                                            {
                                                _2537 = _2444;
                                                _2538 = _2445;
                                                _2539 = _2446;
                                                _2540 = _2447;
                                                _2541 = _2448;
                                                _2542 = _2103;
                                            }
                                            uint _2544 = 1u & (_2358 >> 3u);
                                            bool _2545 = 1u == _2544;
                                            _7649 = _983;
                                            _7656 = _964;
                                            _7663 = _2537;
                                            _7670 = _2538;
                                            _7677 = _2539;
                                            _7684 = _2361;
                                            _7691 = _2544;
                                            _7698 = _2540;
                                            _7705 = _983;
                                            _7712 = _964;
                                            _7719 = _2541;
                                            _7726 = _2361;
                                            _7733 = _2449;
                                            _7740 = _2355 ? _1004 : _2349;
                                            _7747 = _2355 ? _998 : _2350;
                                            _7754 = _2355 ? _992 : _2351;
                                            _7761 = _2542;
                                            _7768 = _2355 ? 0u : _2352;
                                            _7775 = _2358;
                                            _7782 = _2545 ? _902 : 0u;
                                            _7789 = _1456;
                                            _7796 = _2355 ? 1025758986u : _2354;
                                            _7810 = _2545 ? _896 : 0u;
                                            _7824 = _2545 ? _898 : 0u;
                                            _7831 = _2545 ? _900 : 0u;
                                            _7838 = _2361;
                                            _7845 = _1004;
                                            _7852 = _998;
                                            _7859 = _992;
                                        }
                                        _7650 = _7649;
                                        _7657 = _7656;
                                        _7664 = _7663;
                                        _7671 = _7670;
                                        _7678 = _7677;
                                        _7685 = _7684;
                                        _7692 = _7691;
                                        _7699 = _7698;
                                        _7706 = _7705;
                                        _7713 = _7712;
                                        _7720 = _7719;
                                        _7727 = _7726;
                                        _7734 = _7733;
                                        _7741 = _7740;
                                        _7748 = _7747;
                                        _7755 = _7754;
                                        _7762 = _7761;
                                        _7769 = _7768;
                                        _7776 = _7775;
                                        _7783 = _7782;
                                        _7790 = _7789;
                                        _7797 = _7796;
                                        _7811 = _7810;
                                        _7825 = _7824;
                                        _7832 = _7831;
                                        _7839 = _7838;
                                        _7846 = _7845;
                                        _7853 = _7852;
                                        _7860 = _7859;
                                    }
                                    _7651 = _7650;
                                    _7658 = _7657;
                                    _7665 = _7664;
                                    _7672 = _7671;
                                    _7679 = _7678;
                                    _7686 = _7685;
                                    _7693 = _7692;
                                    _7700 = _7699;
                                    _7707 = _7706;
                                    _7714 = _7713;
                                    _7721 = _7720;
                                    _7728 = _7727;
                                    _7735 = _7734;
                                    _7742 = _7741;
                                    _7749 = _7748;
                                    _7756 = _7755;
                                    _7763 = _7762;
                                    _7770 = _7769;
                                    _7777 = _7776;
                                    _7784 = _7783;
                                    _7791 = _7790;
                                    _7798 = _7797;
                                    _7812 = _7811;
                                    _7819 = 0u;
                                    _7826 = _7825;
                                    _7833 = _7832;
                                    _7840 = _7839;
                                    _7847 = _7846;
                                    _7854 = _7853;
                                    _7861 = _7860;
                                }
                                _7652 = _7651;
                                _7659 = _7658;
                                _7666 = _7665;
                                _7673 = _7672;
                                _7680 = _7679;
                                _7687 = _7686;
                                _7694 = _7693;
                                _7701 = _7700;
                                _7708 = _7707;
                                _7715 = _7714;
                                _7722 = _7721;
                                _7729 = _7728;
                                _7736 = _7735;
                                _7743 = _7742;
                                _7750 = _7749;
                                _7757 = _7756;
                                _7764 = _7763;
                                _7771 = _7770;
                                _7778 = _7777;
                                _7785 = _7784;
                                _7792 = _7791;
                                _7799 = _7798;
                                _7813 = _7812;
                                _7820 = _7819;
                                _7827 = _7826;
                                _7834 = _7833;
                                _7841 = _7840;
                                _7848 = _7847;
                                _7855 = _7854;
                                _7862 = _7861;
                            }
                            _7653 = _7652;
                            _7660 = _7659;
                            _7667 = _7666;
                            _7674 = _7673;
                            _7681 = _7680;
                            _7688 = _7687;
                            _7695 = _7694;
                            _7702 = _7701;
                            _7709 = _7708;
                            _7716 = _7715;
                            _7723 = _7722;
                            _7730 = _7729;
                            _7737 = _7736;
                            _7744 = _7743;
                            _7751 = _7750;
                            _7758 = _7757;
                            _7765 = _7764;
                            _7772 = _7771;
                            _7779 = _7778;
                            _7786 = _7785;
                            _7793 = _7792;
                            _7800 = _7799;
                            _7814 = _7813;
                            _7821 = _7820;
                            _7828 = _7827;
                            _7835 = _7834;
                            _7842 = _7841;
                            _7849 = _7848;
                            _7856 = _7855;
                            _7863 = _7862;
                        }
                        _7654 = _7653;
                        _7661 = _7660;
                        _7668 = _7667;
                        _7675 = _7674;
                        _7682 = _7681;
                        _7689 = _7688;
                        _7696 = _7695;
                        _7703 = _7702;
                        _7710 = _7709;
                        _7717 = _7716;
                        _7724 = _7723;
                        _7731 = _7730;
                        _7738 = _7737;
                        _7745 = _7744;
                        _7752 = _7751;
                        _7759 = _7758;
                        _7766 = _7765;
                        _7773 = _7772;
                        _7780 = _7779;
                        _7787 = _7786;
                        _7794 = _7793;
                        _7801 = _7800;
                        _7815 = _7814;
                        _7822 = _7821;
                        _7829 = _7828;
                        _7836 = _7835;
                        _7843 = _7842;
                        _7850 = _7849;
                        _7857 = _7856;
                        _7864 = _7863;
                    }
                    _7655 = _7654;
                    _7662 = _7661;
                    _7669 = _7668;
                    _7676 = _7675;
                    _7683 = _7682;
                    _7690 = _7689;
                    _7697 = _7696;
                    _7704 = _7703;
                    _7711 = _7710;
                    _7718 = _7717;
                    _7725 = _7724;
                    _7732 = _7731;
                    _7739 = _7738;
                    _7746 = _7745;
                    _7753 = _7752;
                    _7760 = _7759;
                    _7767 = _7766;
                    _7774 = _7773;
                    _7781 = _7780;
                    _7788 = _7787;
                    _7795 = _7794;
                    _7802 = _7801;
                    _7816 = _7815;
                    _7823 = _7822;
                    _7830 = _7829;
                    _7837 = _7836;
                    _7844 = _7843;
                    _7851 = _7850;
                    _7858 = _7857;
                    _7865 = _7864;
                    _7872 = 0u;
                }
                _2550 = _7655;
                _2551 = _7662;
                _2552 = _7669;
                _2553 = _7676;
                _2554 = _7683;
                _2555 = _7690;
                _2556 = _7697;
                _2557 = _7704;
                _2558 = _7711;
                _2559 = _7718;
                _2560 = _7725;
                _2561 = _7732;
                _2562 = _7739;
                _2563 = _7746;
                _2564 = _7753;
                _2565 = _7760;
                _2566 = _7767;
                _2567 = _7774;
                _2568 = _7781;
                _2569 = _7788;
                _2570 = _7795;
                _2571 = _7802;
                _2572 = 0u;
                _2573 = _7816;
                _2574 = _7823;
                _2575 = _7830;
                _2576 = _7837;
                _2577 = _7844;
                _2578 = _7851;
                _2579 = _7858;
                _2580 = _7865;
                _2581 = _7872;
            }
            else
            {
                _2550 = _983;
                _2551 = _964;
                _2552 = _727;
                _2553 = _725;
                _2554 = _967;
                _2555 = _358;
                _2556 = _360;
                _2557 = _362;
                _2558 = _836;
                _2559 = _838;
                _2560 = _840;
                _2561 = _898;
                _2562 = _1280;
                _2563 = _1272;
                _2564 = _1273;
                _2565 = _1274;
                _2566 = _873;
                _2567 = _1275;
                _2568 = _1276;
                _2569 = _1277;
                _2570 = _813;
                _2571 = _815;
                _2572 = _896;
                _2573 = _818;
                _2574 = 0u;
                _2575 = 0u;
                _2576 = 0u;
                _2577 = _902;
                _2578 = 0u;
                _2579 = 0u;
                _2580 = 0u;
                _2581 = 0u;
            }
            uint _7465;
            uint _7467;
            uint _7469;
            uint _7471;
            uint _7473;
            uint _7475;
            uint _7477;
            uint _7479;
            uint _7481;
            uint _7483;
            uint _7485;
            uint _7487;
            uint _7489;
            uint _7491;
            uint _7493;
            uint _7495;
            uint _7497;
            uint _7499;
            uint _7501;
            uint _7503;
            uint _7505;
            uint _7507;
            uint _7509;
            uint _7511;
            uint _7513;
            uint _7515;
            uint _7517;
            uint _7519;
            uint _7521;
            uint _7523;
            uint _7525;
            uint _7527;
            uint _7529;
            uint _7531;
            uint _7535;
            uint _7537;
            uint _7539;
            uint _7543;
            if (_1282)
            {
                _7465 = _976;
                _7467 = _2550;
                _7469 = _2551;
                _7471 = _428;
                _7473 = _2564;
                _7475 = _2565;
                _7477 = _2563;
                _7479 = _1098;
                _7481 = _1092;
                _7483 = _1104;
                _7485 = _2552;
                _7487 = _2553;
                _7489 = _2554;
                _7491 = _1080;
                _7493 = _1004;
                _7495 = _992;
                _7497 = _998;
                _7499 = _2568;
                _7501 = _900;
                _7503 = _902;
                _7505 = _1050;
                _7507 = _2561;
                _7509 = _2562;
                _7511 = _2563;
                _7513 = _2565;
                _7515 = _2566;
                _7517 = _2567;
                _7519 = _2569;
                _7521 = _2571;
                _7523 = _2572;
                _7525 = _2573;
                _7527 = _2574;
                _7529 = _2575;
                _7531 = _2576;
                _7535 = _2578;
                _7537 = _2579;
                _7539 = _2580;
                _7543 = _2581;
            }
            else
            {
                uint _2582 = 68u + _657;
                uint _2589 = 8192u & _1042;
                uint _2594 = uint(mad(asfloat(heap_ByteAddressBuffer(_168).Load(((((_2582 < _657) ? 68u : _2582)) & 0xFFFFFFFCu))), asfloat(_2553), asfloat(_2552)));
                uint _2597 = 1u << (_2594 & 31u);
                uint _2614 = asuint(heap_Buffer_float4(min(table_lists.Load((((((_79 + 416u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(_2594 >> 5u).x);
                uint _2615 = _2597 & _2614;
                bool _2616 = 0u == _2589;
                uint _3212;
                uint _3213;
                uint _3214;
                uint _3215;
                uint _3216;
                uint _3217;
                uint _3218;
                uint _3219;
                uint _3220;
                uint _3221;
                uint _3222;
                uint _3223;
                uint _3224;
                uint _3225;
                uint _3226;
                uint _3227;
                uint _3228;
                uint _3229;
                uint _3230;
                uint _3231;
                uint _3232;
                uint _3233;
                uint _3234;
                uint _3235;
                uint _3236;
                uint _3237;
                uint _3238;
                uint _3239;
                uint _3240;
                uint _3241;
                if (_2616)
                {
                    uint _7578;
                    uint _7580;
                    uint _7582;
                    uint _7584;
                    uint _7586;
                    uint _7588;
                    uint _7590;
                    uint _7592;
                    uint _7594;
                    uint _7596;
                    uint _7598;
                    uint _7600;
                    uint _7602;
                    uint _7604;
                    uint _7606;
                    uint _7608;
                    uint _7610;
                    uint _7612;
                    uint _7616;
                    uint _7618;
                    uint _7620;
                    uint _7622;
                    uint _7624;
                    uint _7626;
                    uint _7628;
                    uint _7630;
                    uint _7632;
                    uint _7634;
                    uint _7636;
                    if (1u == (1u & (_1042 >> 10u)))
                    {
                        float _2620 = 255.0f * _897;
                        float _2621 = 255.0f * _895;
                        float _2623 = 255.0f * asfloat(_2566);
                        uint _2624 = uint(_2620);
                        float _2628 = 1.0f - asfloat(_2560);
                        uint _2629 = asuint(_2628);
                        uint _2632 = 6u & 31u;
                        uint _2635 = spvBitfieldUExtract(uint(_2623), _2632, min((1u & 31u), (32u - _2632)));
                        uint _2638 = ((_2624 << 8u) & 1792u) | uint(_2621);
                        uint _2641 = (0u == (8u & _2624)) ? _900 : 0u;
                        bool _2642 = 2047u != _2638;
                        uint _2909;
                        uint _2910;
                        uint _2911;
                        uint _2912;
                        uint _2913;
                        uint _2914;
                        uint _2915;
                        uint _2916;
                        uint _2917;
                        uint _2918;
                        uint _2919;
                        uint _2920;
                        if (_2642)
                        {
                            uint _2644 = _2638 << 5u;
                            uint _2654 = table_lists.Load((((((_79 + 992u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                            bool _2655 = int(_2654) < int(0u);
                            uint _2665;
                            if (_2655)
                            {
                                _2665 = _2654 << 4u;
                            }
                            else
                            {
                                uint _2658 = min(_2654, 2097151u);
                                _2665 = view_shifts.Load(((_2658) << 2u));
                            }
                            uint _2666 = _2644 + _2665;
                            uint _2669 = min((_2655 ? 606783u : _2654), 999999u);
                            uint _2672 = ((_2666 < _2665) ? _2644 : _2666) >> 2u;
                            float3 _2682 = asfloat(heap_ByteAddressBuffer(_2669).Load3(((_2672) << 2u)));
                            float _2683 = _2682.x;
                            float _2684 = _2682.y;
                            float _2685 = _2682.z;
                            uint _2686 = _2644 + 12u;
                            uint _2687 = _2686 + _2665;
                            uint _2690 = ((_2687 < _2665) ? _2686 : _2687) >> 2u;
                            float3 _2700 = asfloat(heap_ByteAddressBuffer(_2669).Load3(((_2690) << 2u)));
                            float _2701 = _2700.x;
                            uint _2702 = asuint(_2701);
                            float _2703 = _2700.y;
                            uint _2704 = asuint(_2703);
                            float _2705 = _2700.z;
                            uint _2706 = asuint(_2705);
                            float _2707 = _2684 * _2703;
                            float _2708 = abs(_2684);
                            float _2709 = abs(_2703);
                            float _2715 = (-0.0f) - mad(_2685, _2705, mad(_2683, _2701, _2707));
                            float _2716 = mad(_2703, _2715, _2684);
                            float _2717 = mad(_2701, _2715, _2683);
                            float _2718 = mad(_2705, _2715, _2685);
                            float _2719 = _2716 * _2716;
                            float _2722 = rsqrt(mad(_2718, _2718, mad(_2717, _2717, _2719)));
                            float _2723 = _2717 * _2722;
                            float _2725 = abs(_2722);
                            float _2728 = _2723;
                            uint _2729 = asuint(_2728);
                            float _2730 = _2705 * _2683;
                            float _2736 = _2716 * _2722;
                            float _2740 = _2736;
                            uint _2741 = asuint(_2740);
                            float _2742 = _2703 * _2685;
                            float _2747 = _2718 * _2722;
                            float _2751 = _2747;
                            uint _2752 = asuint(_2751);
                            float _2753 = (-0.0f) - (_2730);
                            float _2754 = mad(_2701, _2685, _2753);
                            float _2755 = (-0.0f) - (_2742);
                            float _2756 = mad(_2705, _2684, _2755);
                            float _2757 = _2701 * _2684;
                            float _2762 = _2754 * _2754;
                            float _2763 = (-0.0f) - (_2757);
                            float _2764 = mad(_2703, _2683, _2763);
                            float _2767 = rsqrt(mad(_2764, _2764, mad(_2756, _2756, _2762)));
                            float _2768 = _2756 * _2767;
                            float _2770 = abs(_2767);
                            float _2773 = _2768;
                            uint _2774 = asuint(_2773);
                            float _2775 = _2754 * _2767;
                            float _2779 = _2775;
                            uint _2780 = asuint(_2779);
                            float _2781 = _2764 * _2767;
                            float _2785 = _2781;
                            uint _2786 = asuint(_2785);
                            uint _7637;
                            uint _7638;
                            uint _7639;
                            uint _7640;
                            uint _7641;
                            uint _7642;
                            uint _7643;
                            uint _7644;
                            uint _7645;
                            uint _7646;
                            uint _7647;
                            uint _7648;
                            if (1.0f > _899)
                            {
                                uint _2797 = table_lists.Load((((((_79 + 5568u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                                bool _2798 = int(_2797) < int(0u);
                                uint _2802 = min((_2798 ? 606783u : _2797), 999999u);
                                uint _2806 = ((_2798 ? (_2797 << 4u) : 0u) + 48u) >> 2u;
                                float4 _2814 = asfloat(uint4(_108, _108, heap_ByteAddressBuffer(_2802).Load(((_2806 + 2u) << 2u)), heap_ByteAddressBuffer(_2802).Load(((_2806 + 3u) << 2u))));
                                float _2815 = _2814.z;
                                float _2816 = _2814.w;
                                float _2817 = 1.0f - _899;
                                float _2818 = asfloat(_2558);
                                float _2819 = _2816 * _2818;
                                float _2820 = abs(_2816);
                                float _2825 = asfloat(_2559);
                                float _2826 = _2816 * _2825;
                                float4 _2847 = heap_Texture2D_float4(min(table_lists.Load((((((_79 + 1472u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_38, float2(_2819, _2826), 0.0f);
                                float _2851 = mad(_2847.y, 2.0f, -1.0f);
                                float _2852 = mad(_2847.x, 2.0f, -1.0f);
                                float _2853 = _2815 * _2851;
                                float _2854 = abs(_2815);
                                float _2858 = _2853;
                                float _2859 = _2815 * _2852;
                                float _2863 = _2859;
                                float _2864 = _2858 * _2779;
                                float _2865 = abs(_2858);
                                float _2870 = _2858 * _2773;
                                float _2875 = _2858 * _2785;
                                float _2883 = mad(mad(_2863, _2740, _2864), _2817, _997);
                                float _2884 = mad(mad(_2863, _2728, _2870), _2817, _991);
                                float _2885 = mad(mad(_2863, _2751, _2875), _2817, _1003);
                                float _2886 = _2883 * _2883;
                                float _2889 = rsqrt(mad(_2885, _2885, mad(_2884, _2884, _2886)));
                                float _2890 = _2884 * _2889;
                                float _2892 = abs(_2889);
                                float _2897 = _2883 * _2889;
                                float _2903 = _2885 * _2889;
                                _7637 = _2752;
                                _7638 = _2729;
                                _7639 = _2741;
                                _7640 = asuint(_2903);
                                _7641 = asuint(_2897);
                                _7642 = asuint(_2890);
                                _7643 = _2786;
                                _7644 = _2774;
                                _7645 = _2702;
                                _7646 = _2704;
                                _7647 = _2706;
                                _7648 = _2780;
                            }
                            else
                            {
                                _7637 = _2752;
                                _7638 = _2729;
                                _7639 = _2741;
                                _7640 = _1004;
                                _7641 = _998;
                                _7642 = _992;
                                _7643 = _2786;
                                _7644 = _2774;
                                _7645 = _2702;
                                _7646 = _2704;
                                _7647 = _2706;
                                _7648 = _2780;
                            }
                            _2909 = _7637;
                            _2910 = _7638;
                            _2911 = _7639;
                            _2912 = _7640;
                            _2913 = _7641;
                            _2914 = _7642;
                            _2915 = _7643;
                            _2916 = _7644;
                            _2917 = _7645;
                            _2918 = _7646;
                            _2919 = _7647;
                            _2920 = _7648;
                        }
                        else
                        {
                            _2909 = 0u;
                            _2910 = 1065353216u;
                            _2911 = 0u;
                            _2912 = _1004;
                            _2913 = _998;
                            _2914 = _992;
                            _2915 = 0u;
                            _2916 = 0u;
                            _2917 = 0u;
                            _2918 = 0u;
                            _2919 = 1065353216u;
                            _2920 = 1065353216u;
                        }
                        float _2921 = asfloat(_2913);
                        float _2922 = _1097 - _2921;
                        float _2923 = asfloat(_2914);
                        float _2924 = _1091 - _2923;
                        float _2925 = asfloat(_2912);
                        float _2926 = _1103 - _2925;
                        uint _2935 = table_lists.Load((((((_79 + 5568u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                        bool _2936 = int(_2935) < int(0u);
                        uint _2939 = _2936 ? (_2935 << 4u) : 0u;
                        uint _2940 = min((_2936 ? 606783u : _2935), 999999u);
                        uint _2944 = (_2939 + 48u) >> 2u;
                        float2 _2951 = asfloat(heap_ByteAddressBuffer(_2940).Load2(((_2944) << 2u)));
                        float _2952 = _2951.x;
                        float _2954 = mad(_2922, _427, _2921);
                        float _2955 = mad(_2924, _427, _2923);
                        float _2956 = mad(_2926, _427, _2925);
                        float _2958 = asfloat(_2641);
                        float _2962 = _2954 * _2954;
                        float _2966 = _2951.y - _2952;
                        float _2967 = rsqrt(mad(_2956, _2956, mad(_2955, _2955, _2962)));
                        uint _2969 = asuint(mad(_2966, _427, _2952));
                        float _2970 = _2967 * _2955;
                        float _2971 = abs(_2967);
                        uint _2976 = asuint(_2970);
                        float _2977 = _2967 * _2954;
                        uint _2982 = asuint(_2977);
                        float _2983 = _2967 * _2956;
                        uint _2988 = asuint(_2983);
                        uint _7577;
                        uint _7579;
                        uint _7581;
                        uint _7583;
                        uint _7585;
                        uint _7587;
                        uint _7589;
                        uint _7591;
                        uint _7593;
                        uint _7595;
                        uint _7597;
                        uint _7599;
                        uint _7601;
                        uint _7605;
                        uint _7607;
                        uint _7609;
                        uint _7611;
                        uint _7615;
                        uint _7617;
                        uint _7619;
                        uint _7621;
                        uint _7623;
                        uint _7625;
                        uint _7627;
                        uint _7629;
                        uint _7631;
                        uint _7633;
                        uint _7635;
                        if ((0.01960784383118152618408203125f < _2958) && _2642)
                        {
                            float _2990 = mad(asfloat(_2559), 2.0f, -1.0f);
                            float _2992 = mad(asfloat(_2558), 2.0f, -1.0f);
                            uint _2994 = (_2939 + 64u) >> 2u;
                            float2 _3001 = asfloat(heap_ByteAddressBuffer(_2940).Load2(((_2994) << 2u)));
                            uint _3008 = (_2939 + 80u) >> 2u;
                            float3 _3018 = asfloat(heap_ByteAddressBuffer(_2940).Load3(((_3008) << 2u)));
                            float _3020 = _3018.y;
                            float _3021 = _3018.z;
                            float _3022 = _2990 * _2990;
                            float _3023 = asfloat(_2911);
                            float _3024 = _3023 * _2992;
                            float _3026 = abs(_2992);
                            float _3030 = asfloat(_2910);
                            float _3031 = _3030 * _2992;
                            float _3036 = asfloat(_2909);
                            float _3037 = _3036 * _2992;
                            float _3044 = mad(asfloat(_2920), _2990, _3024);
                            float _3046 = mad(asfloat(_2916), _2990, _3031);
                            float _3048 = mad(asfloat(_2915), _2990, _3037);
                            float _3050 = _3044 * _3044;
                            float _3054 = _3018.x * sqrt(mad(_2992, _2992, _3022));
                            float _3057 = log2(clamp(_3054, 0.0f, 1.0f));
                            float _3058 = rsqrt(mad(_3048, _3048, mad(_3046, _3046, _3050)));
                            float _3059 = _3021 * _3057;
                            float _3065 = (-0.0f) - _3044;
                            float _3066 = asfloat(_2918);
                            float _3067 = (-0.0f) - _3066;
                            float _3068 = mad(_3065, _3058, _3067);
                            float _3070 = (-0.0f) - _3046;
                            float _3071 = asfloat(_2917);
                            float _3072 = (-0.0f) - _3071;
                            float _3073 = mad(_3070, _3058, _3072);
                            float _3074 = (-0.0f) - _3048;
                            float _3075 = asfloat(_2919);
                            float _3076 = (-0.0f) - _3075;
                            float _3077 = mad(_3074, _3058, _3076);
                            float _3078 = _3044 * _3058;
                            float _3080 = abs(_3058);
                            float _3083 = _3078;
                            float _3084 = _3020 * _3068;
                            float _3085 = abs(_3020);
                            float _3091 = _3020 * _3073;
                            float _3097 = _3020 * _3077;
                            float _3103 = (-0.0f) - exp2(_3059);
                            float _3104 = mad(_3103, _3084, mad(_3020, _3068, _3066));
                            float _3105 = _3046 * _3058;
                            float _3110 = _3048 * _3058;
                            float _3115 = mad(_3103, _3091, mad(_3020, _3073, _3071));
                            float _3116 = mad(_3103, _3097, mad(_3020, _3077, _3075));
                            float _3117 = _3104 * _3104;
                            float _3120 = rsqrt(mad(_3116, _3116, mad(_3115, _3115, _3117)));
                            float _3121 = _3104 * _3120;
                            float _3123 = abs(_3120);
                            float _3126 = _3121;
                            float _3127 = (-0.0f) - _997;
                            float _3129 = _3115 * _3120;
                            float _3133 = _3129;
                            float _3134 = _3116 * _3120;
                            float _3138 = _3134;
                            float _3140 = (-0.0f) - _991;
                            float _3142 = _3083 * _3126;
                            float _3148 = mad(mad(_3104, _3120, _3127), _2958, _997);
                            float _3149 = (-0.0f) - _1003;
                            float _3151 = mad(mad(_3115, _3120, _3140), _2958, _991);
                            float _3152 = (-0.0f) - (_3105);
                            float _3153 = (-0.0f) - (_3142);
                            float _3155 = mad(mad(_3116, _3120, _3149), _2958, _1003);
                            float _3156 = _3148 * _3148;
                            float _3157 = (-0.0f) - (_3110);
                            float _3158 = mad(_3157, _3138, mad(_3152, _3133, _3153));
                            float _3160 = (-0.0f) - _3126;
                            float _3161 = (-0.0f) - _3083;
                            float _3162 = mad(_3160, _3158, _3161);
                            float _3164 = (-0.0f) - _3133;
                            float _3165 = mad(_3164, _3158, _3152);
                            float _3166 = (-0.0f) - _3138;
                            float _3167 = mad(_3166, _3158, _3157);
                            float _3169 = _3162 * _3162;
                            float _3170 = rsqrt(mad(_3155, _3155, mad(_3151, _3151, _3156)));
                            float _3173 = _3170 * _3151;
                            float _3174 = abs(_3170);
                            uint _3179 = asuint(_3173);
                            float _3180 = _3170 * _3148;
                            uint _3185 = asuint(_3180);
                            float _3186 = rsqrt(mad(_3167, _3167, mad(_3165, _3165, _3169)));
                            float _3187 = _3170 * _3155;
                            uint _3192 = asuint(_3187);
                            float _3193 = _3165 * _3186;
                            float _3195 = abs(_3186);
                            float _3200 = _3162 * _3186;
                            float _3206 = _3167 * _3186;
                            _7577 = _976;
                            _7579 = _976;
                            _7581 = asuint(_3206);
                            _7583 = asuint(_3200);
                            _7585 = asuint(_3193);
                            _7587 = _2629;
                            _7589 = asuint(_3162);
                            _7591 = _1050;
                            _7593 = asuint(_3001.y);
                            _7595 = _2912;
                            _7597 = _2913;
                            _7599 = _2914;
                            _7601 = asuint(_3138);
                            _7605 = 2053u | _1042;
                            _7607 = _2635;
                            _7609 = _2641;
                            _7611 = _428;
                            _7615 = _2969;
                            _7617 = _2988;
                            _7619 = _2982;
                            _7621 = _2976;
                            _7623 = asuint(_3001.x);
                            _7625 = _3192;
                            _7627 = _3185;
                            _7629 = _3179;
                            _7631 = _3192;
                            _7633 = _3185;
                            _7635 = _3179;
                        }
                        else
                        {
                            _7577 = _976;
                            _7579 = _976;
                            _7581 = 1065353216u;
                            _7583 = 0u;
                            _7585 = 0u;
                            _7587 = _2629;
                            _7589 = asuint(_2956);
                            _7591 = _1050;
                            _7593 = 0u;
                            _7595 = _2912;
                            _7597 = _2913;
                            _7599 = _2914;
                            _7601 = _2915;
                            _7605 = 1u | _1042;
                            _7607 = _2635;
                            _7609 = _2641;
                            _7611 = _428;
                            _7615 = _2969;
                            _7617 = _2988;
                            _7619 = _2982;
                            _7621 = _2976;
                            _7623 = _1050;
                            _7625 = _1004;
                            _7627 = _998;
                            _7629 = _992;
                            _7631 = _2912;
                            _7633 = _2913;
                            _7635 = _2914;
                        }
                        _7578 = _7577;
                        _7580 = _7579;
                        _7582 = _7581;
                        _7584 = _7583;
                        _7586 = _7585;
                        _7588 = _7587;
                        _7590 = _7589;
                        _7592 = _7591;
                        _7594 = _7593;
                        _7596 = _7595;
                        _7598 = _7597;
                        _7600 = _7599;
                        _7602 = _7601;
                        _7604 = 1065353216u;
                        _7606 = _7605;
                        _7608 = _7607;
                        _7610 = _7609;
                        _7612 = _7611;
                        _7616 = _7615;
                        _7618 = _7617;
                        _7620 = _7619;
                        _7622 = _7621;
                        _7624 = _7623;
                        _7626 = _7625;
                        _7628 = _7627;
                        _7630 = _7629;
                        _7632 = _7631;
                        _7634 = _7633;
                        _7636 = _7635;
                    }
                    else
                    {
                        _7578 = _2550;
                        _7580 = _2551;
                        _7582 = 1065353216u;
                        _7584 = 0u;
                        _7586 = 0u;
                        _7588 = _1080;
                        _7590 = _900;
                        _7592 = 0u;
                        _7594 = 0u;
                        _7596 = _1004;
                        _7598 = _998;
                        _7600 = _992;
                        _7602 = _2566;
                        _7604 = 0u;
                        _7606 = _1042;
                        _7608 = 0u;
                        _7610 = 0u;
                        _7612 = 0u;
                        _7616 = _428;
                        _7618 = _1104;
                        _7620 = _1098;
                        _7622 = _1092;
                        _7624 = _1050;
                        _7626 = _1004;
                        _7628 = _998;
                        _7630 = _992;
                        _7632 = _1004;
                        _7634 = _998;
                        _7636 = _992;
                    }
                    _3212 = _7578;
                    _3213 = _7580;
                    _3214 = _7582;
                    _3215 = _7584;
                    _3216 = _7586;
                    _3217 = _7588;
                    _3218 = _7590;
                    _3219 = _7592;
                    _3220 = _7594;
                    _3221 = _7596;
                    _3222 = _7598;
                    _3223 = _7600;
                    _3224 = _7602;
                    _3225 = _7604;
                    _3226 = _7606;
                    _3227 = _7608;
                    _3228 = _7610;
                    _3229 = _7612;
                    _3230 = 0u;
                    _3231 = _7616;
                    _3232 = _7618;
                    _3233 = _7620;
                    _3234 = _7622;
                    _3235 = _7624;
                    _3236 = _7626;
                    _3237 = _7628;
                    _3238 = _7630;
                    _3239 = _7632;
                    _3240 = _7634;
                    _3241 = _7636;
                }
                else
                {
                    _3212 = _2550;
                    _3213 = _2551;
                    _3214 = _2597;
                    _3215 = _2614;
                    _3216 = _2554;
                    _3217 = _1080;
                    _3218 = _900;
                    _3219 = _2589;
                    _3220 = _2562;
                    _3221 = _2563;
                    _3222 = _2564;
                    _3223 = _2565;
                    _3224 = _2566;
                    _3225 = _2567;
                    _3226 = _2568;
                    _3227 = _2569;
                    _3228 = _2570;
                    _3229 = _2571;
                    _3230 = _2572;
                    _3231 = _2577;
                    _3232 = 0u;
                    _3233 = 0u;
                    _3234 = 0u;
                    _3235 = 0u;
                    _3236 = _2578;
                    _3237 = _2579;
                    _3238 = _2580;
                    _3239 = 0u;
                    _3240 = 0u;
                    _3241 = 0u;
                }
                uint _3440;
                uint _3441;
                uint _3442;
                uint _3443;
                uint _3444;
                uint _3445;
                uint _3446;
                uint _3447;
                uint _3448;
                uint _3449;
                uint _3450;
                uint _3451;
                uint _3452;
                uint _3453;
                uint _3454;
                uint _3455;
                uint _3456;
                uint _3457;
                uint _3458;
                uint _3459;
                uint _3460;
                uint _3461;
                uint _3462;
                uint _3463;
                uint _3464;
                uint _3465;
                if (_2616)
                {
                    _3440 = _3214;
                    _3441 = _3215;
                    _3442 = _3216;
                    _3443 = _3217;
                    _3444 = _3219;
                    _3445 = _3220;
                    _3446 = _3221;
                    _3447 = _3222;
                    _3448 = _3223;
                    _3449 = _3225;
                    _3450 = _3226;
                    _3451 = _3227;
                    _3452 = _3228;
                    _3453 = _3229;
                    _3454 = _3230;
                    _3455 = _3231;
                    _3456 = _3232;
                    _3457 = _3233;
                    _3458 = _3234;
                    _3459 = _3235;
                    _3460 = _3236;
                    _3461 = _3237;
                    _3462 = _3238;
                    _3463 = _3239;
                    _3464 = _3240;
                    _3465 = _3241;
                }
                else
                {
                    float _3242 = 255.0f * _895;
                    bool _3243 = 0u != _2615;
                    uint _3244 = 16u | _1042;
                    uint _3248 = (uint(_3242) & 128u) | _2615;
                    bool _3249 = 0u != _3248;
                    float _3251 = 255.0f * asfloat(_3224);
                    float _3253 = _3249 ? _3251 : asfloat(_3248);
                    uint _3258 = 6u & 31u;
                    uint _3262 = _3249 ? spvBitfieldUExtract(_3249 ? uint(_3253) : asuint(_3253), _3258, min((1u & 31u), (32u - _3258))) : 0u;
                    uint _3371;
                    if ((1u == (3u & _856)) && (65535u != _3216))
                    {
                        uint _3269 = (_3216 * 48u) + 28u;
                        uint _3279 = table_lists.Load((((((_79 + 1344u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                        bool _3280 = int(_3279) < int(0u);
                        uint _3290;
                        if (_3280)
                        {
                            _3290 = _3279 << 4u;
                        }
                        else
                        {
                            uint _3283 = min(_3279, 2097151u);
                            _3290 = view_shifts.Load(((_3283) << 2u));
                        }
                        uint _3291 = _3269 + _3290;
                        uint _3304 = ((heap_ByteAddressBuffer(min((_3280 ? 606783u : _3279), 999999u)).Load(((((_3291 < _3290) ? _3269 : _3291)) & 0xFFFFFFFCu)) >> 16u) * 416u) + 356u;
                        uint _3314 = table_lists.Load((((((_79 + 64u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                        bool _3315 = int(_3314) < int(0u);
                        uint _3325;
                        if (_3315)
                        {
                            _3325 = _3314 << 4u;
                        }
                        else
                        {
                            uint _3318 = min(_3314, 2097151u);
                            _3325 = view_shifts.Load(((_3318) << 2u));
                        }
                        uint _3326 = _3304 + _3325;
                        uint _3338 = (heap_ByteAddressBuffer(min((_3315 ? 606783u : _3314), 999999u)).Load(((((_3326 < _3325) ? _3304 : _3326)) & 0xFFFFFFFCu)) * 60u) + 52u;
                        uint _3348 = table_lists.Load((((((_79 + 480u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                        bool _3349 = int(_3348) < int(0u);
                        uint _3359;
                        if (_3349)
                        {
                            _3359 = _3348 << 4u;
                        }
                        else
                        {
                            uint _3352 = min(_3348, 2097151u);
                            _3359 = view_shifts.Load(((_3352) << 2u));
                        }
                        uint _3360 = _3338 + _3359;
                        _3371 = heap_ByteAddressBuffer(min((_3349 ? 606783u : _3348), 999999u)).Load(((((_3360 < _3359) ? _3338 : _3360)) & 0xFFFFFFFCu));
                    }
                    else
                    {
                        _3371 = 0u;
                    }
                    float _3372 = _897 - _1049;
                    float _3374 = 1.0f - asfloat(_2560);
                    uint _3375 = asuint(_3374);
                    uint _3378 = asuint(mad(asfloat(_3371), _3372, _1049));
                    uint _7554;
                    uint _7557;
                    uint _7558;
                    uint _7559;
                    uint _7561;
                    uint _7562;
                    uint _7564;
                    uint _7565;
                    uint _7566;
                    uint _7567;
                    uint _7568;
                    uint _7569;
                    uint _7570;
                    uint _7571;
                    uint _7572;
                    uint _7573;
                    uint _7574;
                    uint _7575;
                    uint _7576;
                    if (_3243)
                    {
                        float _3379 = _1097 - _997;
                        float _3380 = _1091 - _991;
                        float _3381 = _1103 - _1003;
                        uint _3390 = table_lists.Load((((((_79 + 5568u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                        bool _3391 = int(_3390) < int(0u);
                        float2 _3404 = asfloat(uint2(_108, heap_ByteAddressBuffer(min((_3391 ? 606783u : _3390), 999999u)).Load((((((_3391 ? (_3390 << 4u) : 0u) + 48u) >> 2u) + 1u) << 2u))));
                        float _3405 = _3404.y;
                        float _3406 = asfloat(_3243 ? _428 : 0u);
                        float _3407 = mad(_3406, _3379, _997);
                        float _3408 = mad(_3406, _3380, _991);
                        float _3409 = mad(_3406, _3381, _1003);
                        float _3410 = _3407 * _3407;
                        float _3413 = _3405 * _3406;
                        float _3420 = rsqrt(mad(_3409, _3409, mad(_3408, _3408, _3410)));
                        float _3421 = _3420 * _3408;
                        float _3422 = abs(_3420);
                        float _3428 = _3420 * _3407;
                        float _3434 = _3420 * _3409;
                        _7554 = _3375;
                        _7557 = _1004;
                        _7558 = _998;
                        _7559 = _992;
                        _7561 = _3244;
                        _7562 = _3262;
                        _7564 = _428;
                        _7565 = _3378;
                        _7566 = asuint(_3413);
                        _7567 = asuint(_3434);
                        _7568 = asuint(_3428);
                        _7569 = asuint(_3421);
                        _7570 = _1050;
                        _7571 = _1004;
                        _7572 = _998;
                        _7573 = _992;
                        _7574 = _1004;
                        _7575 = _998;
                        _7576 = _992;
                    }
                    else
                    {
                        _7554 = _3375;
                        _7557 = _1004;
                        _7558 = _998;
                        _7559 = _992;
                        _7561 = _3244;
                        _7562 = _3262;
                        _7564 = 0u;
                        _7565 = _3378;
                        _7566 = _428;
                        _7567 = _1104;
                        _7568 = _1098;
                        _7569 = _1092;
                        _7570 = _1050;
                        _7571 = _1004;
                        _7572 = _998;
                        _7573 = _992;
                        _7574 = _1004;
                        _7575 = _998;
                        _7576 = _992;
                    }
                    _3440 = 1065353216u;
                    _3441 = 0u;
                    _3442 = 0u;
                    _3443 = _7554;
                    _3444 = 0u;
                    _3445 = 0u;
                    _3446 = _7557;
                    _3447 = _7558;
                    _3448 = _7559;
                    _3449 = 0u;
                    _3450 = _7561;
                    _3451 = _7562;
                    _3452 = 0u;
                    _3453 = _7564;
                    _3454 = _7565;
                    _3455 = _7566;
                    _3456 = _7567;
                    _3457 = _7568;
                    _3458 = _7569;
                    _3459 = _7570;
                    _3460 = _7571;
                    _3461 = _7572;
                    _3462 = _7573;
                    _3463 = _7574;
                    _3464 = _7575;
                    _3465 = _7576;
                }
                uint _3466 = 1024u & _3450;
                uint _3544;
                uint _3545;
                uint _3546;
                uint _3547;
                uint _3548;
                uint _3549;
                uint _3550;
                if (0u != (_3466 | _2615))
                {
                    float _3471 = 1.0f - asfloat(_2560);
                    uint _3474 = (0u != _3466) ? asuint(_3471) : _3443;
                    uint _7544;
                    uint _7545;
                    uint _7546;
                    uint _7547;
                    uint _7548;
                    uint _7549;
                    uint _7550;
                    if (0u != _3451)
                    {
                        float _3476 = asfloat(_3457);
                        float _3477 = asfloat(_3461);
                        float _3478 = _3476 - _3477;
                        float _3479 = asfloat(_3464);
                        float _3480 = _3476 - _3479;
                        float _3481 = asfloat(_3458);
                        float _3482 = asfloat(_3462);
                        float _3483 = _3481 - _3482;
                        float _3484 = asfloat(_3465);
                        float _3485 = _3481 - _3484;
                        float _3486 = asfloat(_3453);
                        float _3487 = mad(_3486, _3478, _3477);
                        float _3488 = mad(_3486, _3480, _3479);
                        float _3489 = asfloat(_3456);
                        float _3490 = asfloat(_3460);
                        float _3491 = _3489 - _3490;
                        float _3492 = asfloat(_3463);
                        float _3493 = _3489 - _3492;
                        float _3494 = mad(_3486, _3483, _3482);
                        float _3495 = _3487 * _3487;
                        float _3496 = mad(_3486, _3485, _3484);
                        float _3497 = _3488 * _3488;
                        float _3498 = mad(_3486, _3491, _3490);
                        float _3499 = mad(_3486, _3493, _3492);
                        float _3504 = rsqrt(mad(_3498, _3498, mad(_3494, _3494, _3495)));
                        float _3505 = rsqrt(mad(_3499, _3499, mad(_3496, _3496, _3497)));
                        float _3506 = _3504 * _3494;
                        float _3507 = abs(_3504);
                        float _3513 = _3504 * _3487;
                        float _3519 = _3504 * _3498;
                        float _3525 = _3505 * _3496;
                        float _3526 = abs(_3505);
                        float _3532 = _3505 * _3488;
                        float _3538 = _3505 * _3499;
                        _7544 = _3474;
                        _7545 = asuint(_3519);
                        _7546 = asuint(_3513);
                        _7547 = asuint(_3506);
                        _7548 = asuint(_3538);
                        _7549 = asuint(_3532);
                        _7550 = asuint(_3525);
                    }
                    else
                    {
                        _7544 = _3474;
                        _7545 = _3460;
                        _7546 = _3461;
                        _7547 = _3462;
                        _7548 = _3463;
                        _7549 = _3464;
                        _7550 = _3465;
                    }
                    _3544 = _7544;
                    _3545 = _7545;
                    _3546 = _7546;
                    _3547 = _7547;
                    _3548 = _7548;
                    _3549 = _7549;
                    _3550 = _7550;
                }
                else
                {
                    _3544 = _3443;
                    _3545 = _3460;
                    _3546 = _3461;
                    _3547 = _3462;
                    _3548 = _3463;
                    _3549 = _3464;
                    _3550 = _3465;
                }
                uint _7464;
                uint _7466;
                uint _7468;
                uint _7470;
                uint _7472;
                uint _7474;
                uint _7476;
                uint _7478;
                uint _7480;
                uint _7482;
                uint _7484;
                uint _7486;
                uint _7488;
                uint _7490;
                uint _7492;
                uint _7494;
                uint _7496;
                uint _7498;
                uint _7500;
                uint _7502;
                uint _7504;
                uint _7506;
                uint _7508;
                uint _7510;
                uint _7512;
                uint _7514;
                uint _7516;
                uint _7522;
                uint _7534;
                uint _7536;
                uint _7538;
                if (1u == (1u & (_3450 >> 11u)))
                {
                    uint _3562 = table_lists.Load((((((_79 + 5568u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                    bool _3563 = int(_3562) < int(0u);
                    float3 _3576 = asfloat(uint3(_108, _108, heap_ByteAddressBuffer(min((_3563 ? 606783u : _3562), 999999u)).Load((((((_3563 ? (_3562 << 4u) : 0u) + 64u) >> 2u) + 2u) << 2u))));
                    float _3577 = _3576.z;
                    float _3578 = asfloat(_2556);
                    float _3579 = 0.7153999805450439453125f * _3578;
                    float _3581 = _3578 - _975;
                    float _3582 = asfloat(_2557);
                    float _3583 = _3582 - _975;
                    float _3584 = asfloat(_2555);
                    float _3589 = (-0.00200000009499490261077880859375f) + mad(0.07209999859333038330078125f, _3582, mad(0.2125000059604644775390625f, _3584, _3579));
                    float _3591 = _3584 - _975;
                    float _3592 = asfloat(_3452);
                    float _3593 = _3577 * _3592;
                    float _3598 = _3593;
                    float _3599 = 333.333343505859375f * _3589;
                    float _3601 = clamp(_3599, 0.0f, 1.0f);
                    float _3602 = mad(_3598, _3591, _975);
                    float _3603 = mad(_3598, _3581, _975);
                    float _3604 = mad(_3598, _3583, _975);
                    float _3605 = _3602 * _3601;
                    float _3607 = abs(_3601);
                    float _3612 = _3603 * _3601;
                    float _3618 = _3604 * _3601;
                    _7464 = asuint(_3605);
                    _7466 = asuint(_3612);
                    _7468 = asuint(_3618);
                    _7470 = _3455;
                    _7472 = _3447;
                    _7474 = _3448;
                    _7476 = _3446;
                    _7478 = _3457;
                    _7480 = _3458;
                    _7482 = _3456;
                    _7484 = _3440;
                    _7486 = _3441;
                    _7488 = _3442;
                    _7490 = _3544;
                    _7492 = _3548;
                    _7494 = _3550;
                    _7496 = _3549;
                    _7498 = _3450;
                    _7500 = _3218;
                    _7502 = _2615;
                    _7504 = _3459;
                    _7506 = _3444;
                    _7508 = _3445;
                    _7510 = _3446;
                    _7512 = _3448;
                    _7514 = _3224;
                    _7516 = _3449;
                    _7522 = _3454;
                    _7534 = _3545;
                    _7536 = _3546;
                    _7538 = _3547;
                }
                else
                {
                    _7464 = _976;
                    _7466 = _3212;
                    _7468 = _3213;
                    _7470 = _3455;
                    _7472 = _3447;
                    _7474 = _3448;
                    _7476 = _3446;
                    _7478 = _3457;
                    _7480 = _3458;
                    _7482 = _3456;
                    _7484 = _3440;
                    _7486 = _3441;
                    _7488 = _3442;
                    _7490 = _3544;
                    _7492 = _3548;
                    _7494 = _3550;
                    _7496 = _3549;
                    _7498 = _3450;
                    _7500 = _3218;
                    _7502 = _2615;
                    _7504 = _3459;
                    _7506 = _3444;
                    _7508 = _3445;
                    _7510 = _3446;
                    _7512 = _3448;
                    _7514 = _3224;
                    _7516 = _3449;
                    _7522 = _3454;
                    _7534 = _3545;
                    _7536 = _3546;
                    _7538 = _3547;
                }
                _7465 = _7464;
                _7467 = _7466;
                _7469 = _7468;
                _7471 = _7470;
                _7473 = _7472;
                _7475 = _7474;
                _7477 = _7476;
                _7479 = _7478;
                _7481 = _7480;
                _7483 = _7482;
                _7485 = _7484;
                _7487 = _7486;
                _7489 = _7488;
                _7491 = _7490;
                _7493 = _7492;
                _7495 = _7494;
                _7497 = _7496;
                _7499 = _7498;
                _7501 = _7500;
                _7503 = _7502;
                _7505 = _7504;
                _7507 = _7506;
                _7509 = _7508;
                _7511 = _7510;
                _7513 = _7512;
                _7515 = _7514;
                _7517 = _7516;
                _7519 = 0u;
                _7521 = 1025758986u;
                _7523 = _7522;
                _7525 = 0u;
                _7527 = 0u;
                _7529 = 0u;
                _7531 = 0u;
                _7535 = _7534;
                _7537 = _7536;
                _7539 = _7538;
                _7543 = 0u;
            }
            _3624 = _7465;
            _3625 = _7467;
            _3626 = _7469;
            _3627 = _7471;
            _3628 = _7473;
            _3629 = _7475;
            _3630 = _7477;
            _3631 = _7479;
            _3632 = _7481;
            _3633 = _7483;
            _3634 = _7485;
            _3635 = _7487;
            _3636 = _7489;
            _3637 = _7491;
            _3638 = _7493;
            _3639 = _7495;
            _3640 = _7497;
            _3641 = _7499;
            _3642 = _7501;
            _3643 = _7503;
            _3644 = _7505;
            _3645 = _7507;
            _3646 = _7509;
            _3647 = _7511;
            _3648 = _7513;
            _3649 = _7515;
            _3650 = _7517;
            _3651 = _7519;
            _3652 = _7521;
            _3653 = _7523;
            _3654 = _7525;
            _3655 = _7527;
            _3656 = _7529;
            _3657 = _7531;
            _3658 = 0u;
            _3659 = _7535;
            _3660 = _7537;
            _3661 = _7539;
            _3662 = 1065353216u;
            _3663 = _7543;
        }
        else
        {
            _3624 = _976;
            _3625 = _983;
            _3626 = _964;
            _3627 = _428;
            _3628 = _998;
            _3629 = _992;
            _3630 = _1004;
            _3631 = _1098;
            _3632 = _1092;
            _3633 = _1104;
            _3634 = _727;
            _3635 = _725;
            _3636 = _967;
            _3637 = _1080;
            _3638 = _358;
            _3639 = _360;
            _3640 = _362;
            _3641 = _1042;
            _3642 = _900;
            _3643 = _902;
            _3644 = _1050;
            _3645 = _898;
            _3646 = _1278;
            _3647 = _1272;
            _3648 = _1274;
            _3649 = _873;
            _3650 = _1275;
            _3651 = _1277;
            _3652 = _815;
            _3653 = _896;
            _3654 = _818;
            _3655 = 0u;
            _3656 = 0u;
            _3657 = 0u;
            _3658 = _902;
            _3659 = 0u;
            _3660 = 0u;
            _3661 = 0u;
            _3662 = 0u;
            _3663 = 0u;
        }
        uint _3798;
        uint _3799;
        uint _3800;
        uint _3801;
        uint _3802;
        uint _3803;
        uint _3804;
        uint _3805;
        uint _3806;
        uint _3807;
        uint _3808;
        uint _3809;
        uint _3810;
        uint _3811;
        uint _3812;
        uint _3813;
        uint _3814;
        uint _3815;
        uint _3816;
        uint _3817;
        uint _3818;
        uint _3819;
        uint _3820;
        uint _3821;
        uint _3822;
        uint _3823;
        uint _3824;
        if (_1279)
        {
            _3798 = _3624;
            _3799 = _3625;
            _3800 = _3626;
            _3801 = _3634;
            _3802 = _3635;
            _3803 = _3636;
            _3804 = _3638;
            _3805 = _3639;
            _3806 = _3640;
            _3807 = _3645;
            _3808 = _3646;
            _3809 = _3650;
            _3810 = _3651;
            _3811 = _3652;
            _3812 = _3653;
            _3813 = _3654;
            _3814 = _3655;
            _3815 = _3656;
            _3816 = _3657;
            _3817 = _3658;
            _3818 = 0u;
            _3819 = _3659;
            _3820 = _3660;
            _3821 = _3661;
            _3822 = _3662;
            _3823 = 0u;
            _3824 = _3663;
        }
        else
        {
            float _3665 = mad(asfloat(_3642), 2.0f, -1.0f);
            float _3667 = mad(asfloat(_3643), 2.0f, -1.0f);
            float _3668 = asfloat(_3630);
            float _3670 = 255.0f * _897;
            float _3672 = 21.523448944091796875f * asfloat(_3624);
            float _3677 = 1.0f - abs(_3665);
            float _3678 = 0.707106769084930419921875f * _895;
            uint _3679 = asuint(_3678);
            uint _3681 = uint(_3670);
            float _3684 = _3677 - abs(_3667);
            float _3685 = (-0.0f) - _3678;
            float _3688 = asfloat((0.0f <= _3668) ? 1065353216u : 3212836864u);
            float _3689 = _3688 + _3668;
            float _3692 = (-0.0f) - _3684;
            float _3694 = clamp(max(_3692, _3692), 0.0f, 1.0f);
            uint _3696 = asuint(sqrt(clamp(mad(_3685, _3678, 1.0f), 0.0f, 1.0f)));
            float _3697 = asfloat(_3629);
            float _3698 = _3688 * _3697;
            float _3699 = abs(_3688);
            float _3700 = abs(_3697);
            float _3703 = _3698;
            float _3706 = (-0.0f) - _3694;
            float _3709 = 1.0f / _3689;
            float _3711 = ((0.0f <= _3667) ? _3706 : _3694) + _3667;
            bool _3713 = 1u == (1u & (_3681 >> 4u));
            float _3715 = _3703 * _3697;
            float _3716 = abs(_3703);
            float _3720 = ((0.0f <= _3665) ? _3706 : _3694) + _3665;
            float _3721 = _3711 * _3711;
            float _3724 = asfloat(_3628);
            float _3725 = _3709 * _3724;
            float _3730 = _3725;
            float _3731 = mad(_3715, _3709, -1.0f);
            float _3734 = asfloat(_3713 ? _3696 : _3679);
            float _3735 = (-0.0f) - _3734;
            float _3736 = (1u == (1u & (_3681 >> 5u))) ? _3735 : _3734;
            float _3737 = (-0.0f) - _3688;
            float _3739 = _3730 * _3697;
            float _3743 = _3739;
            float _3746 = _3736 * _3688;
            float _3747 = abs(_3736);
            float _3750 = _3746;
            float _3751 = _3731 * _3736;
            float _3756 = rsqrt(mad(_3684, _3684, mad(_3720, _3720, _3721)));
            float _3757 = asfloat(_3713 ? _3679 : _3696);
            float _3758 = (-0.0f) - _3757;
            float _3759 = (1u == (1u & (_3681 >> 6u))) ? _3758 : _3757;
            float _3760 = _3750 * _3743;
            float _3766 = _3736 * _3703;
            float _3776 = _3711 * _3756;
            float _3778 = abs(_3756);
            uint _3783 = _587 ? 1002386874u : 1027493336u;
            float _3786 = _3720 * _3756;
            float _3792 = _3756 * _3684;
            _3798 = _3783;
            _3799 = _3783;
            _3800 = _3783;
            _3801 = asuint(mad(_3759, _3724, _3766));
            _3802 = asuint(mad(mad(_3730, _3724, _3737), _3759, _3760));
            _3803 = asuint(mad(_3743, _3759, _3751));
            _3804 = _3630;
            _3805 = _3629;
            _3806 = _3628;
            _3807 = 0u;
            _3808 = 0u;
            _3809 = 0u;
            _3810 = 0u;
            _3811 = 1025758986u;
            _3812 = 0u;
            _3813 = 0u;
            _3814 = 0u;
            _3815 = 0u;
            _3816 = 0u;
            _3817 = asuint(clamp(_3672, 0.0f, 1.0f));
            _3818 = asuint(_3786);
            _3819 = _3630;
            _3820 = _3628;
            _3821 = _3629;
            _3822 = asuint(_3792);
            _3823 = asuint(_3776);
            _3824 = 0u;
        }
        float _3825 = _775 * _775;
        float _3830 = asfloat(heap_ByteAddressBuffer(_751).Load((((_750 + 416u)) & 0xFFFFFFFCu)));
        uint _3832 = 7u & _856;
        bool _3835 = 0u == (128u & _3641);
        bool _3836 = 5u == _3832;
        bool _3838 = _3836 || _3835;
        float _3844 = _3830 + asfloat(_3644);
        float _3845 = clamp(_3844, 0.0f, 1.0f);
        uint _3846 = asuint(_3845);
        float _3848 = _3830 + asfloat(_3807);
        float _3849 = clamp(_3848, 0.0f, 1.0f);
        float _3851 = (-0.0f) - rsqrt(mad(_776, _776, mad(_774, _774, _3825)));
        float _3852 = _776 * _3851;
        float _3854 = abs(_3851);
        float _3857 = _3852;
        float _3858 = _775 * _3851;
        float _3862 = _3858;
        float _3863 = _774 * _3851;
        float _3867 = _3863;
        bool _3868 = 33280u == (33280u & _3641);
        uint _3945;
        uint _3946;
        uint _3947;
        uint _3948;
        uint _3949;
        uint _3950;
        if (_3868)
        {
            float _3869 = asfloat(_3804);
            float _3870 = abs(_3869);
            bool _3871 = 0.9900000095367431640625f > _3870;
            float _3875 = asfloat(_3871 ? 0u : 1065353216u);
            float _3876 = _3875 * _3869;
            float _3877 = abs(_3875);
            float _3881 = asfloat(_3806);
            float _3882 = asfloat(_3871 ? 1065353216u : 0u);
            float _3883 = _3881 * _3882;
            float _3884 = abs(_3881);
            float _3888 = _3883;
            float _3889 = _3875 * _3881;
            float _3892 = _3889;
            float _3893 = asfloat(_3805);
            float _3894 = (-0.0f) - (_3876);
            float _3895 = mad(_3882, _3893, _3894);
            float _3896 = _3888 * _3888;
            float _3899 = rsqrt(mad(_3892, _3892, mad(_3895, _3895, _3896)));
            float _3900 = _3892 * _3899;
            float _3902 = abs(_3899);
            float _3905 = _3900;
            float _3907 = _3895 * _3899;
            float _3911 = _3907;
            float _3913 = (-0.0f) - _3888;
            float _3914 = _3899 * _3913;
            float _3918 = _3914;
            float _3920 = _3905 * _3893;
            float _3926 = _3911 * _3869;
            float _3931 = _3918 * _3881;
            float _3936 = (-0.0f) - (_3920);
            float _3939 = (-0.0f) - (_3926);
            float _3942 = (-0.0f) - (_3931);
            _3945 = asuint(_3905);
            _3946 = asuint(_3911);
            _3947 = asuint(_3918);
            _3948 = asuint(mad(_3905, _3881, _3939));
            _3949 = asuint(mad(_3918, _3869, _3936));
            _3950 = asuint(mad(_3911, _3893, _3942));
        }
        else
        {
            _3945 = _3801;
            _3946 = _3802;
            _3947 = _3803;
            _3948 = _3647;
            _3949 = _3648;
            _3950 = _3649;
        }
        uint _4004;
        uint _4005;
        uint _4006;
        if (_3868)
        {
            _4004 = _3948;
            _4005 = _3949;
            _4006 = _3950;
        }
        else
        {
            float _3951 = asfloat(_3947);
            float _3952 = asfloat(_3804);
            float _3953 = _3951 * _3952;
            float _3959 = asfloat(_3945);
            float _3960 = asfloat(_3806);
            float _3961 = _3959 * _3960;
            float _3967 = asfloat(_3946);
            float _3968 = asfloat(_3805);
            float _3969 = _3967 * _3968;
            float _3975 = (-0.0f) - (_3953);
            float _3976 = mad(_3959, _3968, _3975);
            float _3977 = (-0.0f) - (_3961);
            float _3978 = mad(_3967, _3952, _3977);
            float _3979 = (-0.0f) - (_3969);
            float _3980 = mad(_3951, _3960, _3979);
            float _3981 = _3976 * _3976;
            float _3984 = rsqrt(mad(_3980, _3980, mad(_3978, _3978, _3981)));
            float _3985 = _3984 * _3978;
            float _3986 = abs(_3984);
            float _3992 = _3984 * _3976;
            float _3998 = _3984 * _3980;
            _4004 = asuint(_3985);
            _4005 = asuint(_3992);
            _4006 = asuint(_3998);
        }
        float _4008 = asfloat(_3627);
        float _4009 = _431 * _4008;
        float _4010 = clamp(_4009, 0.0f, 1.0f);
        float _4013 = asfloat((0u != _3824) ? 3212836864u : 1065353216u);
        float _4014 = asfloat(_3808);
        float _4015 = _4013 * _4014;
        float _4023 = min(max(_4015, -0.949999988079071044921875f), 0.949999988079071044921875f);
        float _4025 = asfloat(_3637);
        float _4026 = _4023 * _4025;
        float _4028 = abs(_4025);
        float _4031 = _4026;
        bool _4034 = 1u == (1u & (_3641 >> 10u));
        float _4035 = _4010 * _4025;
        uint _4043 = 1u & (_3641 >> 3u);
        bool _4044 = 1u == _4043;
        float _4045 = asfloat(_3813);
        float _4046 = _4045 * _4025;
        float _4051 = _4044 ? (_4046) : 1.0f;
        float _4052 = asfloat(_3815);
        float _4053 = _4052 * _4025;
        float _4058 = _4044 ? (_4053) : 1.0f;
        float _4059 = asfloat(_3816);
        float _4060 = _4059 * _4025;
        float _4065 = _4044 ? (_4060) : 1.0f;
        float _4066 = asfloat(_1271);
        bool _4067 = 0.0f >= _4066;
        bool _4068 = _4044 && _4067;
        float _4069 = asfloat(_4034 ? asuint(_4035) : asuint(_4010));
        float _4070 = 1.0f - _4069;
        float _4072 = _4068 ? _4070 : asfloat(_4043);
        float _4073 = _4072 * _4051;
        float _4074 = abs(_4072);
        float _4079 = _4068 ? (_4073) : _4051;
        float _4080 = _4072 * _4058;
        float _4085 = _4068 ? (_4080) : _4058;
        float _4086 = _4072 * _4065;
        float _4091 = _4068 ? (_4086) : _4065;
        bool _4093 = 1u == (1u & _3641);
        float _4094 = asfloat(_3809);
        float _4095 = _4094 * _4025;
        bool _4103 = !_3835;
        float _4106 = _4103 ? max(0.5f, asfloat(_3817)) : 0.0f;
        uint _4108 = _4103 ? _3823 : 0u;
        uint _4109 = _4103 ? _3818 : 0u;
        float _4110 = asfloat(_3798);
        float _4111 = _4106 * _4110;
        float _4112 = abs(_4106);
        float _4117 = _4103 ? (_4111) : _4110;
        float _4119 = asfloat(_3799);
        float _4120 = _4106 * _4119;
        float _4125 = _4103 ? (_4120) : _4119;
        float _4127 = asfloat(_3800);
        float _4128 = _4106 * _4127;
        float _4133 = _4103 ? (_4128) : _4127;
        uint _4135 = _4103 ? _3822 : asuint(_4106);
        uint _4142 = ((1.0f > _4025) && _4034) ? (522239u & _3641) : _3641;
        uint _4265;
        uint _4266;
        if (0u == (16384u & _4142))
        {
            bool _4148 = 0u == (8u & _4142);
            uint _4175;
            if (_4148)
            {
                uint _7463;
                if (0u == (9344u & _4142))
                {
                    uint _4152 = 1588u + _535;
                    uint _4156 = ((_4152 < _535) ? 1588u : _4152) >> 2u;
                    float3 _4166 = asfloat(heap_ByteAddressBuffer(_525).Load3(((_4156) << 2u)));
                    float _4170 = _4166.x + _3845;
                    float _4171 = clamp(_4170, 0.0f, 1.0f);
                    float _4172 = _4166.y - _4171;
                    _7463 = asuint(mad(_4166.z, _4172, _4171));
                }
                else
                {
                    _7463 = _3846;
                }
                _4175 = _7463;
            }
            else
            {
                _4175 = _3846;
            }
            uint _7461;
            uint _7462;
            if (_4148)
            {
                _7461 = 0u;
                _7462 = _4175;
            }
            else
            {
                uint _4188;
                uint _4189;
                if (1u == (1u & (_4142 >> 1u)))
                {
                    uint _4179 = 312u + _332;
                    _4188 = _4175;
                    _4189 = heap_ByteAddressBuffer(_322).Load(((((_4179 < _332) ? 312u : _4179)) & 0xFFFFFFFCu));
                }
                else
                {
                    _4188 = _3810;
                    _4189 = _4175;
                }
                uint _4259;
                if (_4067)
                {
                    uint _4197;
                    if (_319)
                    {
                        _4197 = _321;
                    }
                    else
                    {
                        uint _4190 = min(_318, 2097151u);
                        _4197 = view_shifts.Load(((_4190) << 2u));
                    }
                    uint _4198 = 448u + _4197;
                    uint _4206 = heap_ByteAddressBuffer(_322).Load(((((_4198 < _4197) ? 448u : _4198)) & 0xFFFFFFFCu));
                    uint _4207 = 428u + _4197;
                    float _4220 = (-0.0f) - spvUnpackHalf2x16(_4206).x;
                    float _4223 = 1.0f / mad(spvUnpackHalf2x16(_4206 >> 16u).x, 1.0f, _4220);
                    uint _4224 = asuint(_4223);
                    uint _4227 = (_4224 >> 23u) & 255u;
                    bool _4231 = _4227 == 255u;
                    bool _4232 = (_4224 & 8388607u) == 0u;
                    uint _4237 = _4231 ? 9u : ((_4227 == 0u) ? (_4232 ? 6u : 7u) : 8u);
                    float _4250 = 1.0f - asfloat(_4188);
                    float _4252 = asfloat((((516u >> (((!_4232) && _4231) ? uint((_4224 & 4194304u) != 0u) : (((_4224 >> 31u) != 0u) ? (11u - _4237) : _4237))) & 1u) != 0u) ? (2147483647u & _4224) : _4224) * mad(_4069, 1.0f, _4220);
                    float _4257 = 1.0f - min(0.89999997615814208984375f, mad(asfloat(heap_ByteAddressBuffer(_322).Load(((((_4207 < _4197) ? 428u : _4207)) & 0xFFFFFFFCu))), clamp(_4252, 0.0f, 1.0f), _4250));
                    _4259 = asuint(_4257);
                }
                else
                {
                    _4259 = _4188;
                }
                float _4261 = asfloat(_4189);
                float _4262 = asfloat(_4259) - _4261;
                _7461 = _4189;
                _7462 = asuint(mad(_4262, _4025, _4261));
            }
            _4265 = _7461;
            _4266 = _7462;
        }
        else
        {
            _4265 = 0u;
            _4266 = 0u;
        }
        uint _4267 = 1u & _4142;
        bool _4268 = 0u == _4267;
        bool _4269 = 1u == _4267;
        float _4270 = asfloat(_4266);
        float _4272 = asfloat(_4267);
        float _4275 = (_4269 ? max(_4270, _3849) : _4272) - _4270;
        float _4277 = asfloat(_4093 ? asuint(_4095) : 0u);
        float _4279 = _4269 ? mad(_4269 ? _4275 : _4272, _4277, _4270) : _4270;
        uint _4281 = _4142 >> 10u;
        bool _4285 = 1u == (1u & _4281);
        uint _4345;
        if (_4285 || (0.0f >= _4069))
        {
            _4345 = 0u;
        }
        else
        {
            bool _4288 = 0u == (128u & _4142);
            uint _4338;
            if (_4288)
            {
                uint _4289 = 8192u & _4142;
                bool _4290 = 0u == _4289;
                float _4291 = _4069 * _4069;
                float _4294 = (-0.0f) - (_4290 ? _4291 : asfloat(_4289));
                uint _7460;
                if (_4290)
                {
                    _7460 = asuint(_4290 ? mad(_4279, _4294, _4279) : 0.0f);
                }
                else
                {
                    uint _4306 = table_lists.Load((((((_79 + 5568u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                    bool _4307 = int(_4306) < int(0u);
                    uint _4310 = _4307 ? (_4306 << 4u) : 0u;
                    uint _4311 = min((_4307 ? 606783u : _4306), 999999u);
                    float _4326 = asfloat(heap_ByteAddressBuffer(_4311).Load((((_4310 + 32u)) & 0xFFFFFFFCu)));
                    float _4327 = _4326 * _4069;
                    float _4332 = _4327;
                    float _4333 = asfloat(uint4(_108, _108, _108, heap_ByteAddressBuffer(_4311).Load(((((_4310 + 16u) >> 2u) + 3u) << 2u)))).w - _4279;
                    float _4334 = _4332 * _4332;
                    _7460 = asuint(mad(_4333, clamp(_4334, 0.0f, 1.0f), _4279));
                }
                _4338 = _7460;
            }
            else
            {
                _4338 = 0u;
            }
            _4345 = asuint((!_4288) ? mad(-0.39999997615814208984375f, _4069, 1.0f) : asfloat(_4338));
        }
        uint _4346 = 1520u + _535;
        float _4363 = float((WaveReadLaneFirst(heap_ByteAddressBuffer(_525).Load(((((_4346 < _535) ? 1520u : _4346)) & 0xFFFFFFFCu))) + 18u) & 63u);
        bool _4364 = 0.0f < _4069;
        float _4368 = 0.005837149918079376220703125f * mad(5.588237762451171875f, _4363, float(int(uint(int(_728)))));
        float _4373 = 52.98291778564453125f * frac(mad(0.067110560834407806396484375f, mad(5.588237762451171875f, _4363, float(int(uint(int(_731))))), _4368));
        float _4375 = frac(_4373);
        float _4376 = 5.0f * _4069;
        float _4378 = clamp(_4376, 0.0f, 1.0f);
        float _4379 = _4364 ? _4378 : 0.0f;
        uint _4380 = asuint(_4379);
        bool _4381 = 2u == _3832;
        bool _4382 = _4364 && _4381;
        bool _4389 = _4285 || (_4364 && (_4375 < _4379));
        uint _4391 = _4364 ? (_4389 ? (_4364 ? (_4382 ? 3u : 0u) : _4380) : 4294967295u) : 4294967295u;
        uint _4393 = _4364 ? (_4389 ? (_4364 ? (_4382 ? 0u : 3u) : _3814) : 0u) : _4380;
        bool _4398 = (1u != (1025u & _4142)) || (!(0.0f < _4277));
        bool _4399 = !_4398;
        uint _4415;
        uint _4416;
        if (_4398)
        {
            _4415 = _4393;
            _4416 = _4391;
        }
        else
        {
            float _4400 = _4277 + _4277;
            bool _4402 = _4375 < clamp(_4400, 0.0f, 1.0f);
            bool _4404 = _4402 && (4294967295u == _4391);
            bool _4410 = (_4402 && _4381) && _4364;
            _4415 = _4402 ? (_4410 ? 3u : (_4402 ? (_4404 ? 2u : _4393) : _4393)) : _4393;
            _4416 = _4402 ? (_4410 ? 2u : (_4402 ? (_4404 ? 0u : 2u) : _4391)) : _4391;
        }
        bool _4421 = 1u == (1u & (_4142 >> 3u));
        bool _4422 = 0.0f < _4079;
        bool _4424 = 0.0f < _4085;
        bool _4427 = 0.0f < _4091;
        uint _4434 = _4421 ? (((((_4421 && _4422) || (_4421 && _4424)) || (_4421 && _4427)) && (_4421 && (4294967295u == _4416))) ? 1u : _4415) : _4415;
        uint _4527;
        uint _4528;
        uint _4529;
        if (12u == (12u & _4142))
        {
            float _4437 = 25.0f * _4085;
            float _4439 = 25.0f * _4079;
            float _4440 = 25.0f * _4091;
            float _4441 = _4437 * _4125;
            float _4442 = clamp(_4441, 0.0f, 1.0f);
            float _4444 = _4439 * _4117;
            float _4445 = clamp(_4444, 0.0f, 1.0f);
            float _4447 = _4440 * _4133;
            float _4448 = clamp(_4447, 0.0f, 1.0f);
            uint _4479;
            uint _4480;
            uint _4481;
            uint _4482;
            if (0u != _3814)
            {
                float _4450 = 0.7153999805450439453125f * _4442;
                float _4452 = mad(0.07209999859333038330078125f, _4448, mad(0.2125000059604644775390625f, _4445, _4450));
                float _4453 = _4452 - _4445;
                float _4455 = _4452 - _4442;
                float _4456 = _4452 - _4448;
                uint _4464;
                if (_319)
                {
                    _4464 = _321;
                }
                else
                {
                    uint _4457 = min(_318, 2097151u);
                    _4464 = view_shifts.Load(((_4457) << 2u));
                }
                uint _4465 = 320u + _4464;
                float _4472 = asfloat(heap_ByteAddressBuffer(_322).Load(((((_4465 < _4464) ? 320u : _4465)) & 0xFFFFFFFCu)));
                _4479 = asuint(mad(_4472, _4456, _4448));
                _4480 = asuint(mad(_4472, _4455, _4442));
                _4481 = asuint(mad(_4472, _4453, _4445));
                _4482 = asuint(_4453);
            }
            else
            {
                _4479 = asuint(_4448);
                _4480 = asuint(_4442);
                _4481 = asuint(_4445);
                _4482 = _3818;
            }
            uint _4483 = 9248u & _4142;
            bool _4485 = 32u == _4483;
            float _4488 = asfloat(_4483);
            float _4490 = 33.33333587646484375f * (_4485 ? max(max(_4079, _4085), _4091) : _4488);
            float _4493 = _4485 ? clamp(_4490, 0.0f, 1.0f) : _4488;
            float _4494 = _4493 * _4493;
            float _4496 = _4485 ? _4494 : asfloat(_4482);
            float _4497 = (-2.0f) * _4493;
            float _4499 = _4497 + 3.0f;
            float _4501 = _4485 ? _4499 : _4488;
            float _4502 = _4496 * _4025;
            float _4507 = _4485 ? (_4502) : _4025;
            float _4508 = _4507 * _4501;
            float _4514 = _4485 ? (_4508) : _4025;
            float _4516 = asfloat(_4481) - _4117;
            float _4518 = asfloat(_4480) - _4125;
            float _4520 = asfloat(_4479) - _4133;
            _4527 = asuint(mad(_4514, _4516, _4117));
            _4528 = asuint(mad(_4514, _4518, _4125));
            _4529 = asuint(mad(_4514, _4520, _4133));
        }
        else
        {
            _4527 = asuint(_4117);
            _4528 = asuint(_4125);
            _4529 = asuint(_4133);
        }
        bool _4530 = !_4268;
        uint _4572;
        uint _4573;
        uint _4574;
        if (_4268)
        {
            _4572 = _4527;
            _4573 = _4528;
            _4574 = _4529;
        }
        else
        {
            float _4532 = sqrt(asfloat(_4093 ? _3811 : 1025758986u));
            float _4533 = asfloat(_4527);
            float _4534 = sqrt(_4533);
            float _4535 = 1.0f - _4532;
            float _4536 = 1.0f + _4532;
            float _4537 = asfloat(_4528);
            float _4538 = sqrt(_4537);
            float _4539 = 1.0f / _4535;
            float _4540 = asfloat(_4529);
            float _4541 = sqrt(_4540);
            float _4542 = (-0.0f) - _4536;
            float _4543 = mad(_4542, _4539, 1.0f);
            float _4544 = mad(_4536, _4539, 1.0f);
            float _4551 = 1.0f / mad(_4543, _4534, _4544);
            float _4552 = 1.0f / mad(_4541, _4543, _4544);
            float _4553 = 1.0f / mad(_4538, _4543, _4544);
            float _4554 = mad(_4544, _4534, _4543) * _4551;
            float _4555 = clamp(_4554, 0.0f, 1.0f);
            float _4556 = mad(_4541, _4544, _4543) * _4552;
            float _4557 = clamp(_4556, 0.0f, 1.0f);
            float _4558 = (-0.0f) - _4533;
            float _4560 = mad(_4538, _4544, _4543) * _4553;
            float _4561 = clamp(_4560, 0.0f, 1.0f);
            float _4562 = (-0.0f) - _4540;
            float _4566 = (-0.0f) - _4537;
            _4572 = asuint(mad(mad(_4555, _4555, _4558), _4277, _4533));
            _4573 = asuint(mad(mad(_4561, _4561, _4566), _4277, _4537));
            _4574 = asuint(mad(mad(_4557, _4557, _4562), _4277, _4540));
        }
        uint _4575 = 128u & _4142;
        bool _4576 = 0u == _4575;
        uint _4631;
        uint _4632;
        uint _4633;
        if (_4576 && _4364)
        {
            float _4578 = asfloat(_4572);
            float _4579 = sqrt(_4578);
            float _4580 = asfloat(_4573);
            float _4581 = sqrt(_4580);
            float _4582 = asfloat(_4574);
            float _4583 = sqrt(_4582);
            float _4588 = 1.0f / mad(-0.33000004291534423828125f, _4579, 2.3299999237060546875f);
            float _4590 = 1.0f / mad(-0.33000004291534423828125f, _4581, 2.3299999237060546875f);
            float _4593 = 1.0f / mad(-0.33000004291534423828125f, _4583, 2.3299999237060546875f);
            float _4595 = mad(2.3299999237060546875f, _4579, -0.33000004291534423828125f) * _4588;
            float _4596 = clamp(_4595, 0.0f, 1.0f);
            float _4597 = mad(2.3299999237060546875f, _4581, -0.33000004291534423828125f) * _4590;
            float _4598 = clamp(_4597, 0.0f, 1.0f);
            float _4599 = (-0.0f) - _4578;
            float _4600 = mad(_4596, _4596, _4599);
            float _4601 = mad(2.3299999237060546875f, _4583, -0.33000004291534423828125f) * _4593;
            float _4602 = clamp(_4601, 0.0f, 1.0f);
            float _4603 = (-0.0f) - _4580;
            float _4604 = mad(_4598, _4598, _4603);
            float _4605 = (-0.0f) - _4582;
            float _4606 = mad(_4602, _4602, _4605);
            float _4608 = _4268 ? mad(_4600, _4069, _4578) : _4578;
            float _4610 = _4268 ? mad(_4604, _4069, _4580) : _4580;
            float _4612 = _4268 ? mad(_4606, _4069, _4582) : _4582;
            float _4613 = 1.0f - _4277;
            float _4614 = _4530 ? _4613 : _4598;
            float _4615 = _4069 * _4614;
            float _4621 = _4530 ? (_4615) : _4598;
            _4631 = asuint(_4530 ? mad(_4600, _4621, _4608) : _4608);
            _4632 = asuint(_4530 ? mad(_4604, _4621, _4610) : _4610);
            _4633 = asuint(_4530 ? mad(_4606, _4621, _4612) : _4612);
        }
        else
        {
            _4631 = _4572;
            _4632 = _4573;
            _4633 = _4574;
        }
        uint _4683;
        uint _4684;
        uint _4685;
        if ((0.0f < _4066) && _4576)
        {
            float _4636 = asfloat(_4631);
            float _4637 = sqrt(_4636);
            float _4638 = asfloat(_4632);
            float _4639 = sqrt(_4638);
            float _4640 = asfloat(_4633);
            float _4641 = sqrt(_4640);
            float _4644 = 1.0f / mad(-0.33000004291534423828125f, _4637, 2.3299999237060546875f);
            float _4646 = 1.0f / mad(-0.33000004291534423828125f, _4639, 2.3299999237060546875f);
            float _4649 = 1.0f / mad(-0.33000004291534423828125f, _4641, 2.3299999237060546875f);
            float _4651 = mad(2.3299999237060546875f, _4637, -0.33000004291534423828125f) * _4644;
            float _4652 = clamp(_4651, 0.0f, 1.0f);
            float _4653 = mad(2.3299999237060546875f, _4639, -0.33000004291534423828125f) * _4646;
            float _4654 = clamp(_4653, 0.0f, 1.0f);
            float _4655 = _4652 * _4652;
            float _4656 = mad(2.3299999237060546875f, _4641, -0.33000004291534423828125f) * _4649;
            float _4657 = clamp(_4656, 0.0f, 1.0f);
            float _4658 = _4654 * _4654;
            float _4659 = _4657 * _4657;
            float _4660 = 1.0f - _4277;
            float _4661 = _4530 ? _4660 : _4644;
            float _4662 = _4659 - _4640;
            float _4663 = _4530 ? _4662 : _4659;
            float _4665 = _4658 - _4638;
            float _4666 = _4530 ? _4665 : _4658;
            float _4668 = _4655 - _4636;
            float _4669 = _4530 ? _4668 : _4655;
            _4683 = _4530 ? asuint(_4530 ? mad(_4669, _4661, _4636) : _4636) : asuint(_4669);
            _4684 = _4530 ? asuint(_4530 ? mad(_4666, _4661, _4638) : _4638) : asuint(_4666);
            _4685 = _4530 ? asuint(_4530 ? mad(_4663, _4661, _4640) : _4640) : asuint(_4663);
        }
        else
        {
            _4683 = _4631;
            _4684 = _4632;
            _4685 = _4633;
        }
        uint _4692 = (1u == (1u & (_4142 >> 13u))) ? ((1u == (1u & (_3641 >> 13u))) ? _3812 : 0u) : asuint(_4279);
        uint _4694 = ((_137 << 2u) & 4u) | (2u & (_135 << 1u));
        uint _4708 = _301 ? uint(_301 && (1u == (_301 ? (3u & _856) : _856))) : 0u;
        uint _4713 = _301 ? ((_301 ? (1u ^ (_301 ? (((_301 ? _4281 : 0u) & 1u) | (_301 ? (2u & (_301 ? (_4142 >> 6u) : 0u)) : 0u)) : 0u)) : 0u) << (_4694 & 31u)) : 0u;
        uint _4715 = (WaveGetLaneIndex() & 3u) << 1u;
        uint _4719 = WaveGetLaneIndex() & 4294967292u;
        uint _4721 = _4719 | ((177u >> _4715) & 3u);
        uint _4723 = WaveReadLaneAt(_4713, _4721);
        uint _4725 = WaveReadLaneAt(_4708, _4721) | _4708;
        uint _4729 = _4719 | ((78u >> _4715) & 3u);
        uint _4732 = _4723 | _4713;
        uint _4734 = WaveReadLaneAt(_4732, _4729);
        if ((0u == _4694) && (0u != (_4725 | WaveReadLaneAt(_4725, _4729))))
        {
            heap_RWTexture2D_float4(min(table_lists.Load((((((_69 + 32u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_135 >> 1u, _137 >> 1u)] = asfloat(_4732 | _4734).xxxx;
        }
        if (!_211)
        {
            bool _4758 = (1u == (1u & (_4142 >> 2u))) && (0u == _4434);
            uint _4772;
            uint _4773;
            uint _4774;
            uint _4775;
            if (0u != _4434)
            {
                uint _7456;
                uint _7457;
                uint _7458;
                uint _7459;
                if (1u != _4434)
                {
                    bool _4761 = 2u != _4434;
                    bool _4763 = _4761 && (3u == _4434);
                    _7456 = _4761 ? (_4763 ? _3631 : _3806) : _3628;
                    _7457 = _4761 ? (_4763 ? _3633 : _3804) : _3630;
                    _7458 = _4761 ? (_4763 ? _3632 : _3805) : _3629;
                    _7459 = _4761 ? (_4763 ? _4345 : _4692) : (_4269 ? asuint(_3849) : 0u);
                }
                else
                {
                    _7456 = _3806;
                    _7457 = _3804;
                    _7458 = _3805;
                    _7459 = _4265;
                }
                _4772 = _7456;
                _4773 = _7457;
                _4774 = _7458;
                _4775 = _7459;
            }
            else
            {
                _4772 = _3806;
                _4773 = _3804;
                _4774 = _3805;
                _4775 = _4692;
            }
            float _4777 = _3830 + asfloat(_4775);
            float _4778 = clamp(_4777, 0.0f, 1.0f);
            bool _4780 = 3u == _4434;
            bool _4781 = (0.5f > _4008) && _4780;
            float _4782 = 0.100000001490116119384765625f + _4778;
            float _4785 = 0.90909087657928466796875f * (_4781 ? _4782 : _4778);
            float _4788 = _4781 ? clamp(_4785, 0.0f, 1.0f) : _4778;
            uint _4791 = (_750 + 736u) >> 2u;
            float4 _4804 = asfloat(heap_ByteAddressBuffer(_751).Load4(((_4791) << 2u)));
            uint _4812 = asuint(_4804.w);
            uint _4813 = _4381 ? asuint(_4804.z) : asuint(_4804.x);
            float _4818 = clamp(mad(asfloat(_4813), _4788, asfloat(_4381 ? _4812 : asuint(_4804.y))), 0.0f, 1.0f);
            uint _4842;
            uint _4843;
            uint _4844;
            uint _4845;
            if (_4780)
            {
                uint _4820 = (_750 + 192u) >> 2u;
                float4 _4833 = asfloat(heap_ByteAddressBuffer(_751).Load4(((_4820) << 2u)));
                _4842 = asuint(_4833.w);
                _4843 = asuint(_4833.z);
                _4844 = asuint(_4833.y);
                _4845 = asuint(_4833.x);
            }
            else
            {
                _4842 = _4812;
                _4843 = _4813;
                _4844 = _3632;
                _4845 = _3633;
            }
            uint _4870;
            uint _4871;
            uint _4872;
            uint _4873;
            if (_4780)
            {
                _4870 = _4842;
                _4871 = _4843;
                _4872 = _4844;
                _4873 = _4845;
            }
            else
            {
                uint _4848 = (_750 + 304u) >> 2u;
                float4 _4861 = asfloat(heap_ByteAddressBuffer(_751).Load4(((_4848) << 2u)));
                _4870 = asuint(_4861.w);
                _4871 = asuint(_4861.z);
                _4872 = asuint(_4861.y);
                _4873 = asuint(_4861.x);
            }
            uint _6491;
            uint _6492;
            if (asuint(asfloat(uint4(_108, _108, _108, heap_ByteAddressBuffer(_751).Load(((((_750 + 496u) >> 2u) + 3u) << 2u)))).w) == 0u)
            {
                _6491 = _508;
                _6492 = 4294967295u;
            }
            else
            {
                uint _7350;
                uint _7358;
                if (0u == (1024u & _4142))
                {
                    uint _7349;
                    uint _7357;
                    if ((0u != _4575) || (1u == _4434))
                    {
                        _7349 = _508;
                        _7357 = 4294967295u;
                    }
                    else
                    {
                        uint _6431;
                        uint _6432;
                        uint _6433;
                        uint _6434;
                        bool _6435;
                        uint _6436;
                        uint _6437;
                        uint _6438;
                        uint _6439;
                        uint _6440;
                        uint _6441;
                        bool _7341;
                        uint _7347;
                        uint _7355;
                        if (asuint(asfloat(uint3(_108, _108, heap_ByteAddressBuffer(_751).Load(((((_750 + 688u) >> 2u) + 2u) << 2u)))).z) == 0u)
                        {
                            bool _5966 = 6u == _3832;
                            uint _6395;
                            uint _6396;
                            uint _6397;
                            uint _6398;
                            uint _6399;
                            uint _6400;
                            uint _6401;
                            if (_5966)
                            {
                                uint _5974;
                                if (_165)
                                {
                                    _5974 = _167;
                                }
                                else
                                {
                                    uint _5967 = min(_164, 2097151u);
                                    _5974 = view_shifts.Load(((_5967) << 2u));
                                }
                                uint _5975 = 16u + _5974;
                                uint _5978 = ((_5975 < _5974) ? 16u : _5975) >> 2u;
                                float3 _5988 = asfloat(heap_ByteAddressBuffer(_168).Load3(((_5978) << 2u)));
                                uint _5992 = 76u + _5974;
                                uint _5995 = ((_5992 < _5974) ? 76u : _5992) >> 2u;
                                float2 _6002 = asfloat(heap_ByteAddressBuffer(_168).Load2(((_5995) << 2u)));
                                uint _6005 = 28u + _5974;
                                uint _6008 = ((_6005 < _5974) ? 28u : _6005) >> 2u;
                                float4 _6021 = asfloat(heap_ByteAddressBuffer(_168).Load4(((_6008) << 2u)));
                                uint _6026 = 44u + _5974;
                                uint _6029 = ((_6026 < _5974) ? 44u : _6026) >> 2u;
                                float4 _6042 = asfloat(heap_ByteAddressBuffer(_168).Load4(((_6029) << 2u)));
                                float _6045 = _6042.z;
                                float _6046 = _6042.w;
                                uint _6054;
                                if (_522)
                                {
                                    _6054 = _524;
                                }
                                else
                                {
                                    uint _6047 = min(_521, 2097151u);
                                    _6054 = view_shifts.Load(((_6047) << 2u));
                                }
                                uint _6055 = 524u + _6054;
                                uint _6058 = ((_6055 < _6054) ? 524u : _6055) >> 2u;
                                float3 _6068 = asfloat(heap_ByteAddressBuffer(_525).Load3(((_6058) << 2u)));
                                uint _6072 = 540u + _6054;
                                float _6079 = mad(_735, _6002.x, -1.0f);
                                float _6080 = _6046 - _6045;
                                float _6081 = mad(_768, _6002.y, 1.0f);
                                float _6084 = _6046 * _6045;
                                float _6089 = _6084;
                                float _6090 = 1.0f / mad(_6080, _155, _6045);
                                float _6091 = mad(_5988.x, _6079, mad(_6081, _5988.y, _5988.z));
                                float _6092 = _6089 * _6090;
                                float _6097 = _6092;
                                float _6098 = _6091 * _6097;
                                float _6100 = abs(_6097);
                                float _6103 = _6098;
                                float _6106 = mad(_6021.x, _6079, mad(_6021.y, _6081, _6021.z));
                                float _6107 = mad(_6021.w, _6079, mad(_6042.x, _6081, _6042.y));
                                uint _6108 = 756u + _6054;
                                uint _6111 = ((_6108 < _6054) ? 756u : _6108) >> 2u;
                                float4 _6124 = asfloat(heap_ByteAddressBuffer(_525).Load4(((_6111) << 2u)));
                                float _6129 = _6106 * _6097;
                                float _6133 = _6129;
                                uint _6134 = asuint(_6133);
                                float _6135 = _6107 * _6097;
                                float _6139 = _6135;
                                uint _6175;
                                if (0.0f < mad(_6124.x, _6103, mad(_6124.y, _6133, mad(_6124.z, _6139, _6124.w))))
                                {
                                    uint _6149 = 772u + _6054;
                                    uint _6152 = ((_6149 < _6054) ? 772u : _6149) >> 2u;
                                    float4 _6165 = asfloat(heap_ByteAddressBuffer(_525).Load4(((_6152) << 2u)));
                                    _6175 = (0.0f < mad(_6165.x, _6103, mad(_6165.y, _6133, mad(_6165.z, _6139, _6165.w)))) ? 4294967295u : 0u;
                                }
                                else
                                {
                                    _6175 = 0u;
                                }
                                uint _6203;
                                if (4294967295u == _6175)
                                {
                                    uint _6177 = 788u + _6054;
                                    uint _6180 = ((_6177 < _6054) ? 788u : _6177) >> 2u;
                                    float4 _6193 = asfloat(heap_ByteAddressBuffer(_525).Load4(((_6180) << 2u)));
                                    _6203 = (0.0f < mad(_6193.x, _6103, mad(_6193.y, _6133, mad(_6193.z, _6139, _6193.w)))) ? 4294967295u : 0u;
                                }
                                else
                                {
                                    _6203 = 0u;
                                }
                                uint _6231;
                                if (4294967295u == _6203)
                                {
                                    uint _6205 = 804u + _6054;
                                    uint _6208 = ((_6205 < _6054) ? 804u : _6205) >> 2u;
                                    float4 _6221 = asfloat(heap_ByteAddressBuffer(_525).Load4(((_6208) << 2u)));
                                    _6231 = (0.0f < mad(_6221.x, _6103, mad(_6221.y, _6133, mad(_6221.z, _6139, _6221.w)))) ? 4294967295u : 0u;
                                }
                                else
                                {
                                    _6231 = 0u;
                                }
                                bool _6233 = (0.100000001490116119384765625f >= abs(mad(_6068.x, _6103, mad(_6068.y, _6133, mad(_6139, _6068.z, asfloat(heap_ByteAddressBuffer(_525).Load(((((_6072 < _6054) ? 540u : _6072)) & 0xFFFFFFFCu)))))))) && (4294967295u == _6231);
                                uint _6317;
                                uint _6318;
                                if (_6233)
                                {
                                    uint _6234 = 352u + _6054;
                                    float _6240 = asfloat(heap_ByteAddressBuffer(_525).Load(((((_6234 < _6054) ? 352u : _6234)) & 0xFFFFFFFCu)));
                                    uint _7411;
                                    uint _7412;
                                    if ((_6240 < 1.0f) || (_6240 > 1.0f))
                                    {
                                        uint _6245 = (_750 + 256u) >> 2u;
                                        float4 _6258 = asfloat(heap_ByteAddressBuffer(_751).Load4(((_6245) << 2u)));
                                        float _6268 = asfloat(_4772);
                                        float _6269 = _3862 * _6268;
                                        float _6277 = float(((_765 & 7u) + 4u) & 255u);
                                        float _6281 = asfloat(_4871);
                                        float _6282 = asfloat(_4873) - _6281;
                                        float _6288 = asfloat(_4870);
                                        float _6289 = asfloat(_4872) - _6288;
                                        float _6290 = 0.005837149918079376220703125f * mad(5.588237762451171875f, _6277, _728);
                                        float _6291 = asfloat(_984);
                                        float _6293 = mad(_3857, asfloat(_4773), mad(_3867, asfloat(_4774), _6269)) + _4788;
                                        float _6297 = clamp(mad(_6293, mad(_6282, _6291, _6281), mad(_6289, _6291, _6288)), 0.0f, 1.0f);
                                        float _6301 = 52.98291778564453125f * frac(mad(0.067110560834407806396484375f, mad(5.588237762451171875f, _6277, _731), _6290));
                                        float _6306 = _6297 * _4818;
                                        float _6313 = max(clamp(mad(asfloat(_939 ? asuint(_6258.x) : asuint(_6258.z)), _4788, asfloat(_939 ? asuint(_6258.y) : asuint(_6258.w))), 0.0f, 1.0f), _6306);
                                        _7411 = asuint(_6313);
                                        _7412 = (_6313 > frac(_6301)) ? 4294967295u : 0u;
                                    }
                                    else
                                    {
                                        _7411 = _6134;
                                        _7412 = 4294967295u;
                                    }
                                    _6317 = _7411;
                                    _6318 = _7412;
                                }
                                else
                                {
                                    _6317 = _6134;
                                    _6318 = 4294967295u;
                                }
                                uint _7404;
                                uint _7405;
                                uint _7406;
                                uint _7407;
                                uint _7408;
                                uint _7409;
                                uint _7410;
                                if (_6233)
                                {
                                    _7404 = _732;
                                    _7405 = _730;
                                    _7406 = _984;
                                    _7407 = _6317;
                                    _7408 = _4870;
                                    _7409 = _4871;
                                    _7410 = _6318;
                                }
                                else
                                {
                                    uint _6320 = (_750 + 256u) >> 2u;
                                    float4 _6333 = asfloat(heap_ByteAddressBuffer(_751).Load4(((_6320) << 2u)));
                                    uint _6341 = asuint(_6333.w);
                                    float _6343 = asfloat(_4772);
                                    float _6344 = _3862 * _6343;
                                    float _6352 = asfloat(_4871);
                                    float _6353 = asfloat(_4873) - _6352;
                                    float _6355 = float(((_765 & 7u) + 4u) & 255u);
                                    float _6357 = asfloat(_4870);
                                    float _6358 = asfloat(_4872) - _6357;
                                    float _6361 = asfloat(_984);
                                    float _6362 = mad(_6353, _6361, _6352);
                                    float _6369 = 0.005837149918079376220703125f * mad(5.588237762451171875f, _6355, _728);
                                    float _6370 = mad(_3857, asfloat(_4773), mad(_3867, asfloat(_4774), _6344)) + _4788;
                                    float _6373 = clamp(mad(_6370, _6362, mad(_6358, _6361, _6357)), 0.0f, 1.0f);
                                    uint _6377 = _939 ? asuint(_6333.x) : asuint(_6333.z);
                                    float _6378 = _6373 * _4818;
                                    float _6384 = 52.98291778564453125f * frac(mad(0.067110560834407806396484375f, mad(5.588237762451171875f, _6355, _731), _6369));
                                    float _6389 = frac(_6384);
                                    float _6391 = max(clamp(mad(asfloat(_6377), _4788, asfloat(_939 ? asuint(_6333.y) : _6341)), 0.0f, 1.0f), _6378);
                                    _7404 = asuint(_6391);
                                    _7405 = asuint(_6389);
                                    _7406 = _6341;
                                    _7407 = _6377;
                                    _7408 = asuint(_6373);
                                    _7409 = asuint(_6362);
                                    _7410 = (_6391 > _6389) ? 4294967295u : 0u;
                                }
                                _6395 = _7404;
                                _6396 = _7405;
                                _6397 = _7406;
                                _6398 = _7407;
                                _6399 = _7408;
                                _6400 = _7409;
                                _6401 = _7410;
                            }
                            else
                            {
                                _6395 = _732;
                                _6396 = _730;
                                _6397 = _984;
                                _6398 = _508;
                                _6399 = _4870;
                                _6400 = _4871;
                                _6401 = 4294967295u;
                            }
                            uint _7346;
                            uint _7354;
                            uint _7362;
                            uint _7366;
                            uint _7370;
                            uint _7374;
                            bool _7379;
                            uint _7383;
                            uint _7387;
                            uint _7391;
                            uint _7395;
                            uint _7399;
                            uint _7403;
                            bool _7949;
                            if (_5966)
                            {
                                _7346 = _6398;
                                _7354 = _6401;
                                _7362 = _108;
                                _7366 = _108;
                                _7370 = _108;
                                _7374 = _108;
                                _7379 = _7376;
                                _7383 = _108;
                                _7387 = _108;
                                _7391 = _108;
                                _7395 = _108;
                                _7399 = _108;
                                _7403 = _108;
                                _7949 = false;
                            }
                            else
                            {
                                uint _6404 = (_750 + 256u) >> 2u;
                                float4 _6417 = asfloat(heap_ByteAddressBuffer(_751).Load4(((_6404) << 2u)));
                                _7346 = _108;
                                _7354 = _108;
                                _7362 = asuint(_6417.x);
                                _7366 = asuint(_6417.y);
                                _7370 = asuint(_6417.z);
                                _7374 = asuint(_6417.w);
                                _7379 = !_5966;
                                _7383 = _6395;
                                _7387 = _6396;
                                _7391 = asuint(float(((_765 & 7u) + 4u) & 255u));
                                _7395 = _6397;
                                _7399 = _6399;
                                _7403 = _6400;
                                _7949 = true;
                            }
                            _7347 = _7346;
                            _7355 = _7354;
                            _6431 = _7362;
                            _6432 = _7366;
                            _6433 = _7370;
                            _6434 = _7374;
                            _6435 = _7379;
                            _6436 = _7383;
                            _6437 = _7387;
                            _6438 = _7391;
                            _6439 = _7395;
                            _6440 = _7399;
                            _6441 = _7403;
                            _7341 = _7949;
                        }
                        else
                        {
                            bool _4900 = 3u != _3832;
                            uint _7345;
                            uint _7353;
                            uint _7361;
                            uint _7365;
                            uint _7369;
                            uint _7373;
                            bool _7378;
                            uint _7382;
                            uint _7386;
                            uint _7390;
                            uint _7394;
                            uint _7398;
                            uint _7402;
                            bool _7948;
                            if (4294967295u == (_4900 ? ((((_4900 && (4u == _3832)) && (_4900 && (1u == (_4900 ? (1u & (_4900 ? (_4142 >> 4u) : _4142)) : _4142)))) && (_4900 && (0.0f < _4788))) ? 4294967295u : 0u) : 4294967295u))
                            {
                                _7345 = _508;
                                _7353 = 4294967295u;
                                _7361 = _108;
                                _7365 = _108;
                                _7369 = _108;
                                _7373 = _108;
                                _7378 = _7376;
                                _7382 = _108;
                                _7386 = _108;
                                _7390 = _108;
                                _7394 = _108;
                                _7398 = _108;
                                _7402 = _108;
                                _7948 = false;
                            }
                            else
                            {
                                uint _5482;
                                uint _5483;
                                uint _5484;
                                uint _5485;
                                uint _5486;
                                uint _5487;
                                uint _5488;
                                uint _5489;
                                uint _5490;
                                uint _5491;
                                uint _5492;
                                if (_587)
                                {
                                    uint _4923;
                                    if (_522)
                                    {
                                        _4923 = _524;
                                    }
                                    else
                                    {
                                        uint _4916 = min(_521, 2097151u);
                                        _4923 = view_shifts.Load(((_4916) << 2u));
                                    }
                                    uint _4924 = 900u + _4923;
                                    uint _4927 = ((_4924 < _4923) ? 900u : _4924) >> 2u;
                                    float2 _4934 = asfloat(heap_ByteAddressBuffer(_525).Load2(((_4927) << 2u)));
                                    uint _4959 = heap_Texture2D_uint4(min(table_lists.Load((((((_79 + 4064u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(min((asuint(_4934.x) + 4294967295u), _135), min((asuint(_4934.y) + 4294967295u), _508)), 0u)).x & _585;
                                    uint _7423;
                                    uint _7425;
                                    uint _7427;
                                    uint _7429;
                                    uint _7431;
                                    uint _7433;
                                    uint _7435;
                                    uint _7437;
                                    uint _7439;
                                    uint _7441;
                                    uint _7443;
                                    if (0u != _4959)
                                    {
                                        bool _4961 = 6u == _3832;
                                        uint _5397;
                                        uint _5398;
                                        uint _5399;
                                        uint _5400;
                                        uint _5401;
                                        uint _5402;
                                        if (_4961)
                                        {
                                            uint _4969;
                                            if (_165)
                                            {
                                                _4969 = _167;
                                            }
                                            else
                                            {
                                                uint _4962 = min(_164, 2097151u);
                                                _4969 = view_shifts.Load(((_4962) << 2u));
                                            }
                                            uint _4970 = 16u + _4969;
                                            uint _4973 = ((_4970 < _4969) ? 16u : _4970) >> 2u;
                                            float3 _4983 = asfloat(heap_ByteAddressBuffer(_168).Load3(((_4973) << 2u)));
                                            uint _4987 = 76u + _4969;
                                            uint _4990 = ((_4987 < _4969) ? 76u : _4987) >> 2u;
                                            float2 _4997 = asfloat(heap_ByteAddressBuffer(_168).Load2(((_4990) << 2u)));
                                            uint _5000 = 524u + _4923;
                                            uint _5004 = ((_5000 < _4923) ? 524u : _5000) >> 2u;
                                            float3 _5014 = asfloat(heap_ByteAddressBuffer(_525).Load3(((_5004) << 2u)));
                                            uint _5018 = 540u + _4923;
                                            float _5026 = mad(_768, _4997.y, 1.0f);
                                            float _5027 = mad(_735, _4997.x, -1.0f);
                                            uint _5028 = 28u + _4969;
                                            uint _5031 = ((_5028 < _4969) ? 28u : _5028) >> 2u;
                                            float4 _5044 = asfloat(heap_ByteAddressBuffer(_168).Load4(((_5031) << 2u)));
                                            uint _5049 = 44u + _4969;
                                            uint _5052 = ((_5049 < _4969) ? 44u : _5049) >> 2u;
                                            float4 _5065 = asfloat(heap_ByteAddressBuffer(_168).Load4(((_5052) << 2u)));
                                            float _5068 = _5065.z;
                                            float _5069 = _5065.w;
                                            float _5071 = mad(_4983.x, _5027, mad(_5026, _4983.y, _4983.z));
                                            float _5072 = _5069 - _5068;
                                            float _5074 = _5069 * _5068;
                                            float _5079 = _5074;
                                            float _5080 = 1.0f / mad(_5072, _155, _5068);
                                            float _5081 = _5079 * _5080;
                                            float _5086 = _5081;
                                            float _5087 = _5071 * _5086;
                                            float _5089 = abs(_5086);
                                            float _5092 = _5087;
                                            uint _5093 = asuint(_5092);
                                            float _5096 = mad(_5044.x, _5027, mad(_5044.y, _5026, _5044.z));
                                            float _5097 = mad(_5044.w, _5027, mad(_5065.x, _5026, _5065.y));
                                            uint _5098 = 756u + _4923;
                                            uint _5102 = ((_5098 < _4923) ? 756u : _5098) >> 2u;
                                            float4 _5115 = asfloat(heap_ByteAddressBuffer(_525).Load4(((_5102) << 2u)));
                                            float _5120 = _5096 * _5086;
                                            float _5124 = _5120;
                                            uint _5125 = asuint(_5124);
                                            float _5126 = _5097 * _5086;
                                            float _5130 = _5126;
                                            uint _5167;
                                            if (0.0f < mad(_5115.x, _5092, mad(_5115.y, _5124, mad(_5115.z, _5130, _5115.w))))
                                            {
                                                uint _5140 = 772u + _4923;
                                                uint _5144 = ((_5140 < _4923) ? 772u : _5140) >> 2u;
                                                float4 _5157 = asfloat(heap_ByteAddressBuffer(_525).Load4(((_5144) << 2u)));
                                                _5167 = (0.0f < mad(_5157.x, _5092, mad(_5157.y, _5124, mad(_5157.z, _5130, _5157.w)))) ? 4294967295u : 0u;
                                            }
                                            else
                                            {
                                                _5167 = 0u;
                                            }
                                            uint _5196;
                                            if (4294967295u == _5167)
                                            {
                                                uint _5169 = 788u + _4923;
                                                uint _5173 = ((_5169 < _4923) ? 788u : _5169) >> 2u;
                                                float4 _5186 = asfloat(heap_ByteAddressBuffer(_525).Load4(((_5173) << 2u)));
                                                _5196 = (0.0f < mad(_5186.x, _5092, mad(_5186.y, _5124, mad(_5186.z, _5130, _5186.w)))) ? 4294967295u : 0u;
                                            }
                                            else
                                            {
                                                _5196 = 0u;
                                            }
                                            uint _5225;
                                            if (4294967295u == _5196)
                                            {
                                                uint _5198 = 804u + _4923;
                                                uint _5202 = ((_5198 < _4923) ? 804u : _5198) >> 2u;
                                                float4 _5215 = asfloat(heap_ByteAddressBuffer(_525).Load4(((_5202) << 2u)));
                                                _5225 = (0.0f < mad(_5215.x, _5092, mad(_5215.y, _5124, mad(_5215.z, _5130, _5215.w)))) ? 4294967295u : 0u;
                                            }
                                            else
                                            {
                                                _5225 = 0u;
                                            }
                                            bool _5227 = (0.100000001490116119384765625f >= abs(mad(_5014.x, _5092, mad(_5014.y, _5124, mad(_5130, _5014.z, asfloat(heap_ByteAddressBuffer(_525).Load(((((_5018 < _4923) ? 540u : _5018)) & 0xFFFFFFFCu)))))))) && (4294967295u == _5225);
                                            uint _5315;
                                            uint _5316;
                                            uint _5317;
                                            uint _5318;
                                            uint _5319;
                                            uint _5320;
                                            if (_5227)
                                            {
                                                uint _5228 = 352u + _4923;
                                                float _5235 = asfloat(heap_ByteAddressBuffer(_525).Load(((((_5228 < _4923) ? 352u : _5228)) & 0xFFFFFFFCu)));
                                                uint _7450;
                                                uint _7451;
                                                uint _7452;
                                                uint _7453;
                                                uint _7454;
                                                uint _7455;
                                                if ((_5235 < 1.0f) || (_5235 > 1.0f))
                                                {
                                                    uint _5240 = (_750 + 256u) >> 2u;
                                                    float4 _5253 = asfloat(heap_ByteAddressBuffer(_751).Load4(((_5240) << 2u)));
                                                    uint _5261 = asuint(_5253.w);
                                                    float _5263 = asfloat(_4772);
                                                    float _5264 = _3862 * _5263;
                                                    float _5272 = float(((_765 & 7u) + 4u) & 255u);
                                                    float _5276 = asfloat(_4871);
                                                    float _5277 = asfloat(_4873) - _5276;
                                                    float _5284 = asfloat(_4870);
                                                    float _5285 = asfloat(_4872) - _5284;
                                                    float _5286 = 0.005837149918079376220703125f * mad(5.588237762451171875f, _5272, _728);
                                                    float _5287 = asfloat(_984);
                                                    float _5288 = mad(_5277, _5287, _5276);
                                                    float _5290 = mad(_3857, asfloat(_4773), mad(_3867, asfloat(_4774), _5264)) + _4788;
                                                    float _5294 = clamp(mad(_5290, _5288, mad(_5285, _5287, _5284)), 0.0f, 1.0f);
                                                    float _5298 = 52.98291778564453125f * frac(mad(0.067110560834407806396484375f, mad(5.588237762451171875f, _5272, _731), _5286));
                                                    float _5303 = _5294 * _4818;
                                                    float _5309 = frac(_5298);
                                                    float _5311 = max(clamp(mad(asfloat(_939 ? asuint(_5253.x) : asuint(_5253.z)), _4788, asfloat(_939 ? asuint(_5253.y) : _5261)), 0.0f, 1.0f), _5303);
                                                    _7450 = asuint(_5309);
                                                    _7451 = asuint(_5311);
                                                    _7452 = _5261;
                                                    _7453 = asuint(_5288);
                                                    _7454 = asuint(_5277);
                                                    _7455 = (_5311 > _5309) ? 4294967295u : 0u;
                                                }
                                                else
                                                {
                                                    _7450 = _5093;
                                                    _7451 = _5125;
                                                    _7452 = _5196;
                                                    _7453 = _5225;
                                                    _7454 = _5167;
                                                    _7455 = 4294967295u;
                                                }
                                                _5315 = _7450;
                                                _5316 = _7451;
                                                _5317 = _7452;
                                                _5318 = _7453;
                                                _5319 = _7454;
                                                _5320 = _7455;
                                            }
                                            else
                                            {
                                                _5315 = _5093;
                                                _5316 = _5125;
                                                _5317 = _5196;
                                                _5318 = _5225;
                                                _5319 = _5167;
                                                _5320 = 4294967295u;
                                            }
                                            uint _7444;
                                            uint _7445;
                                            uint _7446;
                                            uint _7447;
                                            uint _7448;
                                            uint _7449;
                                            if (_5227)
                                            {
                                                _7444 = _5315;
                                                _7445 = _5316;
                                                _7446 = _5317;
                                                _7447 = _5318;
                                                _7448 = _5319;
                                                _7449 = _5320;
                                            }
                                            else
                                            {
                                                uint _5322 = (_750 + 256u) >> 2u;
                                                float4 _5335 = asfloat(heap_ByteAddressBuffer(_751).Load4(((_5322) << 2u)));
                                                uint _5343 = asuint(_5335.w);
                                                float _5345 = asfloat(_4772);
                                                float _5346 = _3862 * _5345;
                                                float _5354 = float(((_765 & 7u) + 4u) & 255u);
                                                float _5358 = asfloat(_4871);
                                                float _5359 = asfloat(_4873) - _5358;
                                                float _5366 = asfloat(_4870);
                                                float _5367 = asfloat(_4872) - _5366;
                                                float _5368 = 0.005837149918079376220703125f * mad(5.588237762451171875f, _5354, _728);
                                                float _5369 = asfloat(_984);
                                                float _5370 = mad(_5359, _5369, _5358);
                                                float _5372 = mad(_3857, asfloat(_4773), mad(_3867, asfloat(_4774), _5346)) + _4788;
                                                float _5376 = clamp(mad(_5372, _5370, mad(_5367, _5369, _5366)), 0.0f, 1.0f);
                                                float _5380 = 52.98291778564453125f * frac(mad(0.067110560834407806396484375f, mad(5.588237762451171875f, _5354, _731), _5368));
                                                float _5385 = _5376 * _4818;
                                                float _5391 = frac(_5380);
                                                float _5393 = max(clamp(mad(asfloat(_939 ? asuint(_5335.x) : asuint(_5335.z)), _4788, asfloat(_939 ? asuint(_5335.y) : _5343)), 0.0f, 1.0f), _5385);
                                                _7444 = asuint(_5391);
                                                _7445 = asuint(_5393);
                                                _7446 = _5343;
                                                _7447 = asuint(_5370);
                                                _7448 = asuint(_5359);
                                                _7449 = (_5393 > _5391) ? 4294967295u : 0u;
                                            }
                                            _5397 = _7444;
                                            _5398 = _7445;
                                            _5399 = _7446;
                                            _5400 = _7447;
                                            _5401 = _7448;
                                            _5402 = _7449;
                                        }
                                        else
                                        {
                                            _5397 = _156;
                                            _5398 = _4959;
                                            _5399 = _734;
                                            _5400 = _736;
                                            _5401 = _3832;
                                            _5402 = 4294967295u;
                                        }
                                        uint _7422;
                                        uint _7424;
                                        uint _7426;
                                        uint _7428;
                                        uint _7430;
                                        uint _7432;
                                        uint _7434;
                                        uint _7436;
                                        uint _7438;
                                        uint _7440;
                                        uint _7442;
                                        if (_4961)
                                        {
                                            _7422 = _732;
                                            _7424 = _730;
                                            _7426 = _5397;
                                            _7428 = _984;
                                            _7430 = _5398;
                                            _7432 = _5399;
                                            _7434 = _5400;
                                            _7436 = _4870;
                                            _7438 = _4871;
                                            _7440 = _5401;
                                            _7442 = _5402;
                                        }
                                        else
                                        {
                                            uint _5404 = (_750 + 256u) >> 2u;
                                            float4 _5417 = asfloat(heap_ByteAddressBuffer(_751).Load4(((_5404) << 2u)));
                                            uint _5425 = asuint(_5417.w);
                                            float _5427 = asfloat(_4772);
                                            float _5428 = _3862 * _5427;
                                            float _5436 = asfloat(_4871);
                                            float _5437 = asfloat(_4873) - _5436;
                                            float _5440 = float(((_765 & 7u) + 4u) & 255u);
                                            float _5442 = asfloat(_4870);
                                            float _5443 = asfloat(_4872) - _5442;
                                            float _5447 = asfloat(_984);
                                            float _5448 = mad(_5437, _5447, _5436);
                                            float _5455 = 0.005837149918079376220703125f * mad(5.588237762451171875f, _5440, _728);
                                            float _5456 = mad(_3857, asfloat(_4773), mad(_3867, asfloat(_4774), _5428)) + _4788;
                                            float _5459 = clamp(mad(_5456, _5448, mad(_5443, _5447, _5442)), 0.0f, 1.0f);
                                            uint _5463 = _939 ? asuint(_5417.x) : asuint(_5417.z);
                                            float _5464 = _5459 * _4818;
                                            float _5469 = _5464;
                                            float _5471 = 52.98291778564453125f * frac(mad(0.067110560834407806396484375f, mad(5.588237762451171875f, _5440, _731), _5455));
                                            float _5476 = frac(_5471);
                                            float _5478 = max(clamp(mad(asfloat(_5463), _4788, asfloat(_939 ? asuint(_5417.y) : _5425)), 0.0f, 1.0f), _5469);
                                            _7422 = asuint(_5478);
                                            _7424 = asuint(_5476);
                                            _7426 = asuint(_5469);
                                            _7428 = _5425;
                                            _7430 = _5463;
                                            _7432 = asuint(_5443);
                                            _7434 = asuint(_5437);
                                            _7436 = asuint(_5459);
                                            _7438 = asuint(_5448);
                                            _7440 = _5401;
                                            _7442 = (_5478 > _5476) ? 4294967295u : 0u;
                                        }
                                        _7423 = _7422;
                                        _7425 = _7424;
                                        _7427 = _7426;
                                        _7429 = _7428;
                                        _7431 = _7430;
                                        _7433 = _7432;
                                        _7435 = _7434;
                                        _7437 = _7436;
                                        _7439 = _7438;
                                        _7441 = _7440;
                                        _7443 = _7442;
                                    }
                                    else
                                    {
                                        _7423 = _732;
                                        _7425 = _730;
                                        _7427 = _156;
                                        _7429 = _984;
                                        _7431 = _4959;
                                        _7433 = _734;
                                        _7435 = _736;
                                        _7437 = _4870;
                                        _7439 = _4871;
                                        _7441 = _3832;
                                        _7443 = 4294967295u;
                                    }
                                    _5482 = _7423;
                                    _5483 = _7425;
                                    _5484 = _7427;
                                    _5485 = _7429;
                                    _5486 = _7431;
                                    _5487 = _7433;
                                    _5488 = _7435;
                                    _5489 = _7437;
                                    _5490 = _7439;
                                    _5491 = _7441;
                                    _5492 = _7443;
                                }
                                else
                                {
                                    _5482 = _732;
                                    _5483 = _730;
                                    _5484 = _156;
                                    _5485 = _984;
                                    _5486 = _508;
                                    _5487 = _734;
                                    _5488 = _736;
                                    _5489 = _4870;
                                    _5490 = _4871;
                                    _5491 = _3832;
                                    _5492 = 4294967295u;
                                }
                                uint _7344;
                                uint _7352;
                                uint _7360;
                                uint _7364;
                                uint _7368;
                                uint _7372;
                                bool _7377;
                                uint _7381;
                                uint _7385;
                                uint _7389;
                                uint _7393;
                                uint _7397;
                                uint _7401;
                                bool _7947;
                                if (_587)
                                {
                                    _7344 = _5486;
                                    _7352 = _5492;
                                    _7360 = _108;
                                    _7364 = _108;
                                    _7368 = _108;
                                    _7372 = _108;
                                    _7377 = _7376;
                                    _7381 = _108;
                                    _7385 = _108;
                                    _7389 = _108;
                                    _7393 = _108;
                                    _7397 = _108;
                                    _7401 = _108;
                                    _7947 = false;
                                }
                                else
                                {
                                    bool _5493 = 6u == _5491;
                                    uint _5930;
                                    uint _5931;
                                    uint _5932;
                                    uint _5933;
                                    uint _5934;
                                    uint _5935;
                                    uint _5936;
                                    if (_5493)
                                    {
                                        uint _5501;
                                        if (_165)
                                        {
                                            _5501 = _167;
                                        }
                                        else
                                        {
                                            uint _5494 = min(_164, 2097151u);
                                            _5501 = view_shifts.Load(((_5494) << 2u));
                                        }
                                        uint _5502 = 16u + _5501;
                                        uint _5505 = ((_5502 < _5501) ? 16u : _5502) >> 2u;
                                        float3 _5515 = asfloat(heap_ByteAddressBuffer(_168).Load3(((_5505) << 2u)));
                                        uint _5519 = 76u + _5501;
                                        uint _5522 = ((_5519 < _5501) ? 76u : _5519) >> 2u;
                                        float2 _5529 = asfloat(heap_ByteAddressBuffer(_168).Load2(((_5522) << 2u)));
                                        uint _5539;
                                        if (_522)
                                        {
                                            _5539 = _524;
                                        }
                                        else
                                        {
                                            uint _5532 = min(_521, 2097151u);
                                            _5539 = view_shifts.Load(((_5532) << 2u));
                                        }
                                        uint _5540 = 524u + _5539;
                                        uint _5543 = ((_5540 < _5539) ? 524u : _5540) >> 2u;
                                        float3 _5553 = asfloat(heap_ByteAddressBuffer(_525).Load3(((_5543) << 2u)));
                                        uint _5557 = 540u + _5539;
                                        float _5565 = (-0.0f) - asfloat(_5487);
                                        float _5566 = mad(_5565, _5529.y, 1.0f);
                                        float _5568 = mad(asfloat(_5488), _5529.x, -1.0f);
                                        uint _5569 = 28u + _5501;
                                        uint _5572 = ((_5569 < _5501) ? 28u : _5569) >> 2u;
                                        float4 _5585 = asfloat(heap_ByteAddressBuffer(_168).Load4(((_5572) << 2u)));
                                        uint _5590 = 44u + _5501;
                                        uint _5593 = ((_5590 < _5501) ? 44u : _5590) >> 2u;
                                        float4 _5606 = asfloat(heap_ByteAddressBuffer(_168).Load4(((_5593) << 2u)));
                                        float _5609 = _5606.z;
                                        float _5610 = _5606.w;
                                        float _5612 = mad(_5515.x, _5568, mad(_5566, _5515.y, _5515.z));
                                        float _5613 = _5610 - _5609;
                                        float _5616 = _5610 * _5609;
                                        float _5621 = _5616;
                                        float _5622 = 1.0f / mad(_5613, asfloat(_5484), _5609);
                                        float _5623 = _5621 * _5622;
                                        float _5628 = _5623;
                                        float _5629 = _5612 * _5628;
                                        float _5631 = abs(_5628);
                                        float _5634 = _5629;
                                        float _5637 = mad(_5585.x, _5568, mad(_5585.y, _5566, _5585.z));
                                        float _5638 = mad(_5585.w, _5568, mad(_5606.x, _5566, _5606.y));
                                        uint _5639 = 756u + _5539;
                                        uint _5642 = ((_5639 < _5539) ? 756u : _5639) >> 2u;
                                        float4 _5655 = asfloat(heap_ByteAddressBuffer(_525).Load4(((_5642) << 2u)));
                                        float _5660 = _5637 * _5628;
                                        float _5664 = _5660;
                                        uint _5665 = asuint(_5664);
                                        float _5666 = _5638 * _5628;
                                        float _5670 = _5666;
                                        uint _5706;
                                        if (0.0f < mad(_5655.x, _5634, mad(_5655.y, _5664, mad(_5655.z, _5670, _5655.w))))
                                        {
                                            uint _5680 = 772u + _5539;
                                            uint _5683 = ((_5680 < _5539) ? 772u : _5680) >> 2u;
                                            float4 _5696 = asfloat(heap_ByteAddressBuffer(_525).Load4(((_5683) << 2u)));
                                            _5706 = (0.0f < mad(_5696.x, _5634, mad(_5696.y, _5664, mad(_5696.z, _5670, _5696.w)))) ? 4294967295u : 0u;
                                        }
                                        else
                                        {
                                            _5706 = 0u;
                                        }
                                        uint _5734;
                                        if (4294967295u == _5706)
                                        {
                                            uint _5708 = 788u + _5539;
                                            uint _5711 = ((_5708 < _5539) ? 788u : _5708) >> 2u;
                                            float4 _5724 = asfloat(heap_ByteAddressBuffer(_525).Load4(((_5711) << 2u)));
                                            _5734 = (0.0f < mad(_5724.x, _5634, mad(_5724.y, _5664, mad(_5724.z, _5670, _5724.w)))) ? 4294967295u : 0u;
                                        }
                                        else
                                        {
                                            _5734 = 0u;
                                        }
                                        uint _5762;
                                        if (4294967295u == _5734)
                                        {
                                            uint _5736 = 804u + _5539;
                                            uint _5739 = ((_5736 < _5539) ? 804u : _5736) >> 2u;
                                            float4 _5752 = asfloat(heap_ByteAddressBuffer(_525).Load4(((_5739) << 2u)));
                                            _5762 = (0.0f < mad(_5752.x, _5634, mad(_5752.y, _5664, mad(_5752.z, _5670, _5752.w)))) ? 4294967295u : 0u;
                                        }
                                        else
                                        {
                                            _5762 = 0u;
                                        }
                                        bool _5764 = (0.100000001490116119384765625f >= abs(mad(_5553.x, _5634, mad(_5553.y, _5664, mad(_5670, _5553.z, asfloat(heap_ByteAddressBuffer(_525).Load(((((_5557 < _5539) ? 540u : _5557)) & 0xFFFFFFFCu)))))))) && (4294967295u == _5762);
                                        uint _5850;
                                        uint _5851;
                                        if (_5764)
                                        {
                                            uint _5765 = 352u + _5539;
                                            float _5771 = asfloat(heap_ByteAddressBuffer(_525).Load(((((_5765 < _5539) ? 352u : _5765)) & 0xFFFFFFFCu)));
                                            uint _7420;
                                            uint _7421;
                                            if ((_5771 < 1.0f) || (_5771 > 1.0f))
                                            {
                                                uint _5776 = (_750 + 256u) >> 2u;
                                                float4 _5789 = asfloat(heap_ByteAddressBuffer(_751).Load4(((_5776) << 2u)));
                                                float _5799 = asfloat(_4772);
                                                float _5800 = _3862 * _5799;
                                                float _5808 = float(((_765 & 7u) + 4u) & 255u);
                                                float _5812 = asfloat(_5490);
                                                float _5813 = asfloat(_4873) - _5812;
                                                float _5821 = asfloat(_5489);
                                                float _5822 = asfloat(_4872) - _5821;
                                                float _5823 = 0.005837149918079376220703125f * mad(5.588237762451171875f, _5808, asfloat(_5483));
                                                float _5824 = asfloat(_5485);
                                                float _5826 = mad(_3857, asfloat(_4773), mad(_3867, asfloat(_4774), _5800)) + _4788;
                                                float _5830 = clamp(mad(_5826, mad(_5813, _5824, _5812), mad(_5822, _5824, _5821)), 0.0f, 1.0f);
                                                float _5834 = 52.98291778564453125f * frac(mad(0.067110560834407806396484375f, mad(5.588237762451171875f, _5808, asfloat(_5482)), _5823));
                                                float _5839 = _5830 * _4818;
                                                float _5846 = max(clamp(mad(asfloat(_939 ? asuint(_5789.x) : asuint(_5789.z)), _4788, asfloat(_939 ? asuint(_5789.y) : asuint(_5789.w))), 0.0f, 1.0f), _5839);
                                                _7420 = asuint(_5846);
                                                _7421 = (_5846 > frac(_5834)) ? 4294967295u : 0u;
                                            }
                                            else
                                            {
                                                _7420 = _5665;
                                                _7421 = 4294967295u;
                                            }
                                            _5850 = _7420;
                                            _5851 = _7421;
                                        }
                                        else
                                        {
                                            _5850 = _5665;
                                            _5851 = _5492;
                                        }
                                        uint _7413;
                                        uint _7414;
                                        uint _7415;
                                        uint _7416;
                                        uint _7417;
                                        uint _7418;
                                        uint _7419;
                                        if (_5764)
                                        {
                                            _7413 = _5482;
                                            _7414 = _5483;
                                            _7415 = _5485;
                                            _7416 = _5850;
                                            _7417 = _5489;
                                            _7418 = _5490;
                                            _7419 = _5851;
                                        }
                                        else
                                        {
                                            uint _5853 = (_750 + 256u) >> 2u;
                                            float4 _5866 = asfloat(heap_ByteAddressBuffer(_751).Load4(((_5853) << 2u)));
                                            uint _5874 = asuint(_5866.w);
                                            float _5876 = asfloat(_4772);
                                            float _5877 = _3862 * _5876;
                                            float _5885 = asfloat(_5490);
                                            float _5886 = asfloat(_4873) - _5885;
                                            float _5888 = float(((_765 & 7u) + 4u) & 255u);
                                            float _5890 = asfloat(_5489);
                                            float _5891 = asfloat(_4872) - _5890;
                                            float _5894 = asfloat(_5485);
                                            float _5895 = mad(_5886, _5894, _5885);
                                            float _5904 = 0.005837149918079376220703125f * mad(5.588237762451171875f, _5888, asfloat(_5483));
                                            float _5905 = mad(_3857, asfloat(_4773), mad(_3867, asfloat(_4774), _5877)) + _4788;
                                            float _5908 = clamp(mad(_5905, _5895, mad(_5891, _5894, _5890)), 0.0f, 1.0f);
                                            uint _5912 = _939 ? asuint(_5866.x) : asuint(_5866.z);
                                            float _5913 = _5908 * _4818;
                                            float _5919 = 52.98291778564453125f * frac(mad(0.067110560834407806396484375f, mad(5.588237762451171875f, _5888, asfloat(_5482)), _5904));
                                            float _5924 = frac(_5919);
                                            float _5926 = max(clamp(mad(asfloat(_5912), _4788, asfloat(_939 ? asuint(_5866.y) : _5874)), 0.0f, 1.0f), _5913);
                                            _7413 = asuint(_5926);
                                            _7414 = asuint(_5924);
                                            _7415 = _5874;
                                            _7416 = _5912;
                                            _7417 = asuint(_5908);
                                            _7418 = asuint(_5895);
                                            _7419 = (_5926 > _5924) ? 4294967295u : 0u;
                                        }
                                        _5930 = _7413;
                                        _5931 = _7414;
                                        _5932 = _7415;
                                        _5933 = _7416;
                                        _5934 = _7417;
                                        _5935 = _7418;
                                        _5936 = _7419;
                                    }
                                    else
                                    {
                                        _5930 = _5482;
                                        _5931 = _5483;
                                        _5932 = _5485;
                                        _5933 = _5486;
                                        _5934 = _5489;
                                        _5935 = _5490;
                                        _5936 = _5492;
                                    }
                                    uint _7343;
                                    uint _7351;
                                    uint _7359;
                                    uint _7363;
                                    uint _7367;
                                    uint _7371;
                                    bool _7375;
                                    uint _7380;
                                    uint _7384;
                                    uint _7388;
                                    uint _7392;
                                    uint _7396;
                                    uint _7400;
                                    bool _7946;
                                    if (_5493)
                                    {
                                        _7343 = _5933;
                                        _7351 = _5936;
                                        _7359 = _108;
                                        _7363 = _108;
                                        _7367 = _108;
                                        _7371 = _108;
                                        _7375 = _7376;
                                        _7380 = _108;
                                        _7384 = _108;
                                        _7388 = _108;
                                        _7392 = _108;
                                        _7396 = _108;
                                        _7400 = _108;
                                        _7946 = false;
                                    }
                                    else
                                    {
                                        uint _5939 = (_750 + 256u) >> 2u;
                                        float4 _5952 = asfloat(heap_ByteAddressBuffer(_751).Load4(((_5939) << 2u)));
                                        _7343 = _108;
                                        _7351 = _108;
                                        _7359 = asuint(_5952.x);
                                        _7363 = asuint(_5952.y);
                                        _7367 = asuint(_5952.z);
                                        _7371 = asuint(_5952.w);
                                        _7375 = !_5493;
                                        _7380 = _5930;
                                        _7384 = _5931;
                                        _7388 = asuint(float(((_765 & 7u) + 4u) & 255u));
                                        _7392 = _5932;
                                        _7396 = _5934;
                                        _7400 = _5935;
                                        _7946 = true;
                                    }
                                    _7344 = _7343;
                                    _7352 = _7351;
                                    _7360 = _7359;
                                    _7364 = _7363;
                                    _7368 = _7367;
                                    _7372 = _7371;
                                    _7377 = _7375;
                                    _7381 = _7380;
                                    _7385 = _7384;
                                    _7389 = _7388;
                                    _7393 = _7392;
                                    _7397 = _7396;
                                    _7401 = _7400;
                                    _7947 = _7946;
                                }
                                _7345 = _7344;
                                _7353 = _7352;
                                _7361 = _7360;
                                _7365 = _7364;
                                _7369 = _7368;
                                _7373 = _7372;
                                _7378 = _7377;
                                _7382 = _7381;
                                _7386 = _7385;
                                _7390 = _7389;
                                _7394 = _7393;
                                _7398 = _7397;
                                _7402 = _7401;
                                _7948 = _7947;
                            }
                            _7347 = _7345;
                            _7355 = _7353;
                            _6431 = _7361;
                            _6432 = _7365;
                            _6433 = _7369;
                            _6434 = _7373;
                            _6435 = _7378;
                            _6436 = _7382;
                            _6437 = _7386;
                            _6438 = _7390;
                            _6439 = _7394;
                            _6440 = _7398;
                            _6441 = _7402;
                            _7341 = _7948;
                        }
                        uint _7348;
                        uint _7356;
                        if (_7341)
                        {
                            float _6442 = asfloat(_4772);
                            float _6443 = _3862 * _6442;
                            float _6449 = asfloat(_6438);
                            float _6453 = asfloat(_6441);
                            float _6454 = asfloat(_4873) - _6453;
                            float _6456 = asfloat(_6440);
                            float _6457 = asfloat(_4872) - _6456;
                            float _6462 = 0.005837149918079376220703125f * mad(5.588237762451171875f, _6449, asfloat(_6437));
                            float _6463 = asfloat(_6439);
                            float _6469 = mad(_3857, asfloat(_4773), mad(_3867, asfloat(_4774), _6443)) + _4788;
                            float _6473 = clamp(mad(_6469, mad(_6454, _6463, _6453), mad(_6457, _6463, _6456)), 0.0f, 1.0f);
                            uint _6474 = _939 ? _6431 : _6433;
                            float _6475 = 52.98291778564453125f * frac(mad(0.067110560834407806396484375f, mad(5.588237762451171875f, _6449, asfloat(_6436)), _6462));
                            float _6476 = _6473 * _4818;
                            _7348 = _6474;
                            _7356 = (_6435 && (max(clamp(mad(asfloat(_6474), _4788, asfloat(_939 ? _6432 : _6434)), 0.0f, 1.0f), _6476) > frac(_6475))) ? 4294967295u : 0u;
                        }
                        else
                        {
                            _7348 = _7347;
                            _7356 = _7355;
                        }
                        _7349 = _7348;
                        _7357 = _7356;
                    }
                    _7350 = _7349;
                    _7358 = _7357;
                }
                else
                {
                    _7350 = _508;
                    _7358 = 0u;
                }
                _6491 = _7350;
                _6492 = _7358;
            }
            bool _6493 = 4294967295u == _6492;
            uint _6591;
            uint _6592;
            uint _6593;
            uint _6594;
            if (_4758 && _6493)
            {
                bool _6495 = 0.0f > _4031;
                float _6496 = _4778 * _4778;
                float _6500 = _6496 * _6496;
                float _6501 = asfloat(_6495 ? _3945 : _4006);
                float _6502 = _6501 * _3862;
                float _6503 = abs(_6501);
                float _6508 = asfloat(_6495 ? _3946 : _4005);
                float _6509 = _6508 * _3867;
                float _6510 = abs(_6508);
                float _6515 = asfloat(_6495 ? _3947 : _4004);
                float _6516 = _6515 * _3857;
                float _6517 = abs(_6515);
                float _6522 = 5.0f * _6500;
                float _6523 = clamp(_6522, 0.0f, 1.0f);
                float _6524 = (-0.0f) - (_6502);
                float _6525 = mad(_6508, _3857, _6524);
                float _6526 = (-0.0f) - (_6509);
                float _6527 = mad(_6515, _3862, _6526);
                float _6528 = (-0.0f) - (_6516);
                float _6529 = mad(_6501, _3867, _6528);
                float _6530 = _6525 * _6501;
                float _6535 = _6527 * _6508;
                float _6540 = (-0.0f) - (_6530);
                float _6542 = (-0.0f) - (_6535);
                float _6544 = _6529 * _6515;
                float _6548 = _6544;
                float _6550 = abs(_4031);
                float _6551 = _6523 * _6550;
                float _6556 = _6551;
                float _6557 = asfloat(_4772);
                float _6558 = mad(_6527, _6515, _6540) - _6557;
                float _6559 = asfloat(_4774);
                float _6560 = mad(_6529, _6501, _6542) - _6559;
                float _6561 = (-0.0f) - _6548;
                float _6563 = mad(_6556, _6558, _6557);
                float _6564 = mad(_6556, _6560, _6559);
                float _6565 = asfloat(_4773);
                float _6566 = mad(_6525, _6508, _6561) - _6565;
                float _6567 = _6563 * _6563;
                float _6568 = mad(_6556, _6566, _6565);
                float _6571 = rsqrt(mad(_6568, _6568, mad(_6564, _6564, _6567)));
                float _6572 = _6564 * _6571;
                float _6574 = abs(_6571);
                float _6579 = _6563 * _6571;
                float _6585 = _6568 * _6571;
                _6591 = asuint(_6548);
                _6592 = asuint(_6579);
                _6593 = asuint(_6585);
                _6594 = asuint(_6572);
            }
            else
            {
                _6591 = _6491;
                _6592 = _4772;
                _6593 = _4773;
                _6594 = _4774;
            }
            float _6595 = asfloat(_6592);
            float _6596 = abs(_6595);
            float _6597 = asfloat(_6594);
            float _6598 = abs(_6597);
            float _6599 = _6596 + _6598;
            float _6600 = asfloat(_6593);
            float _6602 = _6599 + abs(_6600);
            float _6603 = 1.0f / _6602;
            float _6604 = _6597 * _6603;
            float _6605 = abs(_6603);
            float _6609 = (-0.0f) - _6603;
            float _6610 = _6600 * _6609;
            float _6611 = clamp(_6610, 0.0f, 1.0f);
            float _6612 = _6595 * _6603;
            float _6617 = (-0.0f) - _6611;
            uint _6626 = uint(mad(2047.5f, mad(_6597, _6603, (0.0f <= (_6604)) ? _6611 : _6617), 2047.5f));
            bool _6632 = !(_4576 || (!_3836));
            uint _6634 = (uint(mad(2047.5f, mad(_6595, _6603, (0.0f <= (_6612)) ? _6611 : _6617), 2047.5f)) << 12u) | _6626;
            float _6635 = 0.0039215688593685626983642578125f * float(_6626 & 255u);
            float _6644 = 0.0039215688593685626983642578125f * float((_6634 >> 8u) & 255u);
            float _6645 = 0.0039215688593685626983642578125f * float((_6634 >> 16u) & 255u);
            heap_RWTexture2D_float4(min(table_lists.Load((((((_69 + 96u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_135, _137)] = float4(_6635, _6644, _6645, _4778);
            float _6663 = asfloat(_4108);
            float _6665 = _6632 ? mad(0.9900000095367431640625f, asfloat(_3806), _6663) : _6663;
            float _6667 = asfloat(_4109);
            float _6669 = _6632 ? mad(0.9900000095367431640625f, asfloat(_3805), _6667) : _6667;
            float _6671 = asfloat(_4135);
            float _6673 = _6632 ? mad(0.9900000095367431640625f, asfloat(_3804), _6671) : _6671;
            float _6674 = _6665 * _6665;
            float _6675 = asfloat(_6591);
            float _6682 = _6632 ? rsqrt(_6632 ? mad(_6673, _6673, _6632 ? mad(_6669, _6669, _6632 ? _6674 : _6675) : _6675) : _6675) : _6635;
            float _6683 = _6682 * _6669;
            float _6684 = abs(_6682);
            float _6690 = _6632 ? (_6683) : asfloat(_4576 ? (_3838 ? _3821 : _3818) : _4109);
            float _6691 = _6682 * _6665;
            float _6697 = _6632 ? (_6691) : asfloat(_4576 ? (_3838 ? _3820 : _3823) : _4108);
            float _6698 = _6682 * _6673;
            float _6704 = _6632 ? (_6698) : asfloat(_4576 ? (_3838 ? _3819 : _3822) : _4135);
            float _6705 = abs(_6697);
            float _6706 = abs(_6690);
            float _6707 = _6705 + _6706;
            float _6709 = _6707 + abs(_6704);
            float _6710 = 1.0f / _6709;
            float _6711 = _6690 * _6710;
            float _6712 = abs(_6710);
            float _6716 = _6697 * _6710;
            float _6720 = (-0.0f) - _6710;
            float _6721 = _6704 * _6720;
            float _6722 = clamp(_6721, 0.0f, 1.0f);
            float _6725 = (-0.0f) - _6722;
            uint _6732 = uint(mad(2047.5f, mad(_6690, _6710, (0.0f <= (_6711)) ? _6722 : _6725), 2047.5f));
            uint _6735 = (uint(mad(2047.5f, mad(_6697, _6710, (0.0f <= (_6716)) ? _6722 : _6725), 2047.5f)) << 12u) | _6732;
            float _6740 = float((_6735 >> 8u) & 255u);
            float _6741 = 0.0039215688593685626983642578125f * float(_6732 & 255u);
            float _6743 = 127.0f * asfloat(_4692);
            float _6748 = 0.0039215688593685626983642578125f * _6740;
            float _6750 = 0.0039215688593685626983642578125f * float((_6735 >> 16u) & 255u);
            float _6753 = 0.0039215688593685626983642578125f * float(uint(_6743) | _4575);
            uint _6754 = _4434 << 4u;
            heap_RWTexture2D_float4(min(table_lists.Load((((((_69 + 160u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_135, _137)] = float4(_6741, _6748, _6750, _6753);
            uint _6777 = _4364 ? ((_4285 || (_4364 && (_4375 < (_4364 ? _4378 : _6741)))) ? (_4364 ? (_4381 ? 3u : 0u) : 4294967295u) : 4294967295u) : 4294967295u;
            float _6778 = _4277 + _4277;
            float _6780 = _4399 ? clamp(_6778, 0.0f, 1.0f) : _6740;
            bool _6783 = _4399 && (_4375 < _6780);
            uint _6789 = _6783 ? (_4382 ? 2u : (_6783 ? ((_6783 && (4294967295u == _6777)) ? 0u : 2u) : _6777)) : _6777;
            bool _6790 = !(0u == (8u & _4142));
            uint _6804 = (4294967295u != (_6790 ? ((((_6790 && _4422) || (_6790 && _4424)) || (_6790 && _4427)) ? (_6790 ? uint(_6790 && (4294967295u != _6789)) : asuint(_6780)) : _6789) : _6789)) ? (8u | _6754) : _6754;
            uint _6806 = _6493 ? (4u | _6804) : _430;
            uint _6836;
            if (_6493)
            {
                _6836 = _6806;
            }
            else
            {
                float _6814 = (-0.07999999821186065673828125f) + max(max(asfloat(_4683), asfloat(_4684)), asfloat(_4685));
                uint _6816 = _4758 ? ((_68.z != 1u) ? _6806 : 30u) : 0u;
                float _6817 = 2.7027027606964111328125f * _6814;
                uint _6830 = _6804 | (((30u == _6816) || (2u == _6816)) ? 2u : ((13u == _6816) ? 3u : 1u));
                _6836 = ((1u < (4294967295u + _4434)) && ((0.0500000007450580596923828125f > _4788) && (1.0f == clamp(_6817, 0.0f, 1.0f)))) ? (128u | _6830) : _6830;
            }
            heap_RWTexture2D_float4(min(table_lists.Load((((((_69 + 192u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_135, _137)] = asfloat(_6836).xxxx;
        }
    }
}

[WaveSize(64)]
[numthreads(64, 1, 1)]
void main(SPIRV_Cross_Input stage_input)
{
    gl_WorkGroupID = stage_input.gl_WorkGroupID;
    gl_LocalInvocationIndex = stage_input.gl_LocalInvocationIndex;
    comp_main();
}
