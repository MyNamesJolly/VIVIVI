// 940c2635dc1312f4.compute.hlsl (Wave 14A native HLSL rebuild, mode=full)
// Restored via dxil-spirv + spirv-cross SM 6.6; bindings: ResourceDescriptorHeap + raw t252/t253.
// Optimizations: coalesced_loads=40, precise_removed=554, legacy_mul_removed=299, simp={'asuint_asfloat': 75, 't252_clamp': 40, 'byte_addr_mask': 25, 'double_clamp': 0, 'unmask_aligned': 0, 't253_clamp': 0}.

static uint _147;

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
SamplerState _39 : register(s1, space0);

static uint3 gl_WorkGroupID;
static uint3 gl_LocalInvocationID;
struct SPIRV_Cross_Input
{
    uint3 gl_WorkGroupID : SV_GroupID;
    uint3 gl_LocalInvocationID : SV_GroupThreadID;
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
    uint4 _52 = asuint(_35_m0[1u]);
    uint _54 = gl_WorkGroupID.x + _52.z;
    uint _60 = _52.y;
    uint _74 = table_lists.Load((((((_60 + 96u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _76 = int(_74) < int(0u);
    uint _81 = min((_76 ? 606783u : _74), 999999u);
    uint _86 = _52.x;
    uint _103;
    if (_76)
    {
        _103 = _74 << 4u;
    }
    else
    {
        uint _87 = min(_74, 2097151u);
        _103 = view_shifts.Load(((_87) << 2u));
    }
    uint _104 = 68u + _103;
    uint _108 = ((_104 < _103) ? 68u : _104) >> 2u;
    float4 _122 = asfloat(heap_ByteAddressBuffer(_81).Load4(((_108) << 2u)));
    float _123 = _122.x;
    float _124 = _122.y;
    float _125 = _122.z;
    float _126 = _122.w;
    uint _136 = table_lists.Load((((((_60 + 576u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _137 = int(_136) < int(0u);
    uint _140 = _137 ? (_136 << 4u) : 0u;
    uint _141 = min((_137 ? 606783u : _136), 999999u);
    uint _146 = (_140 + 496u) >> 2u;
    float4 _158 = asfloat(uint4(_147, heap_ByteAddressBuffer(_141).Load(((_146 + 1u) << 2u)), heap_ByteAddressBuffer(_141).Load(((_146 + 2u) << 2u)), heap_ByteAddressBuffer(_141).Load(((_146 + 3u) << 2u))));
    uint _160 = asuint(_158.y);
    uint _162 = asuint(_158.z);
    bool _165 = _162 != 0u;
    uint _203 = (((_165 ? 2u : 6u) & _54) << 1u) + gl_LocalInvocationID.y;
    uint _204 = ((_54 << 3u) & 8u) + gl_LocalInvocationID.x;
    uint _205 = WaveReadLaneFirst(asuint(heap_Buffer_float4(min(table_lists.Load((((((_60 + 32u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load((((WaveReadLaneFirst(uint(_124)) + 15u) >> 4u) * ((WaveReadLaneFirst(uint(_123)) + 15u) >> 4u)) + (_54 >> ((_165 ? 2u : 3u) & 31u))).x));
    uint _206 = _205 >> 16u;
    uint _215;
    if (_162 == 0u)
    {
        _215 = _206 + _203;
    }
    else
    {
        _215 = (_206 + (_203 << 1u)) + (1u & (_205 + _204));
    }
    uint _217 = (_140 + 16u) >> 2u;
    float4 _230 = asfloat(heap_ByteAddressBuffer(_141).Load4(((_217) << 2u)));
    uint _237 = (_205 & 65535u) + _204;
    float _238 = float(_237);
    float _240 = _230.x + (-1.0f);
    float _242 = _230.y + (-1.0f);
    float _244 = float(_215);
    if (!((_240 < _238) || (_242 < _244)))
    {
        uint _258 = min(table_lists.Load((((((_86 + 2752u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
        bool _266 = 0.0f == heap_Texture2D_float4(_258).Load(int3(uint2(_237, _215), 0u)).x;
        uint _278 = min(table_lists.Load((((((_60 + 448u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
        uint _309;
        uint _310;
        if (_266)
        {
            if (asuint(asfloat(uint4(_147, _147, _147, heap_ByteAddressBuffer(_141).Load(((((_140 + 32u) >> 2u) + 3u) << 2u)))).w) == 0u)
            {
                heap_RWTexture2D_float4(_278)[uint2(_237, _215)] = 0.0f.xxxx;
            }
            else
            {
                heap_RWTexture2D_float4(min(table_lists.Load((((((_60 + 480u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_237, _215)] = 0.0f.xxxx;
            }
            _309 = 0u;
            _310 = 0u;
        }
        else
        {
            _309 = asuint(_238);
            _310 = asuint(_244);
        }
        if (!_266)
        {
            float _312 = 0.5f + asfloat(_309);
            float _315 = 0.5f + asfloat(_310);
            float _316 = _312 * _230.z;
            float _319 = _315 * _230.w;
            uint _330 = table_lists.Load((((((_86 + 3936u) >> 5u) << 2u)) & 0xFFFFFFFCu));
            bool _331 = int(_330) < int(0u);
            uint _334 = _331 ? (_330 << 4u) : 0u;
            uint _335 = min((_331 ? 606783u : _330), 999999u);
            uint _340 = (_334 + 2512u) >> 2u;
            float4 _348 = asfloat(uint4(_147, _147, heap_ByteAddressBuffer(_335).Load(((_340 + 2u) << 2u)), heap_ByteAddressBuffer(_335).Load(((_340 + 3u) << 2u))));
            uint _377;
            if ((asuint(_348.w) == 0u) || (asuint(_348.z) == 0u))
            {
                _377 = 0u;
            }
            else
            {
                _377 = uint(0u != heap_Texture2D_uint4(min(table_lists.Load((((((_86 + 1792u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_237 >> 4u, _215 >> 4u), 0u)).x);
            }
            bool _378 = 0u == _377;
            uint _6683;
            uint _6684;
            if (_378)
            {
                float _379 = _124 * clamp(_319, 0.0f, 1.0f);
                float _380 = _123 * clamp(_316, 0.0f, 1.0f);
                uint _381 = 8u + _103;
                uint _384 = ((_381 < _103) ? 8u : _381) >> 2u;
                float4 _397 = asfloat(heap_ByteAddressBuffer(_81).Load4(((_384) << 2u)));
                float _398 = _397.x;
                float _400 = _397.z;
                float _401 = _397.w;
                uint _402 = 24u + _103;
                uint _406 = ((_402 < _103) ? 24u : _402) >> 2u;
                float4 _419 = asfloat(heap_ByteAddressBuffer(_81).Load4(((_406) << 2u)));
                float _420 = _419.x;
                float _421 = _419.y;
                float _422 = _419.z;
                float _423 = _419.w;
                uint _424 = 40u + _103;
                uint _428 = ((_424 < _103) ? 40u : _424) >> 2u;
                float3 _439 = asfloat(heap_ByteAddressBuffer(_81).Load3(((_428) << 2u)));
                float _440 = _439.x;
                float _441 = _439.y;
                float _442 = _439.z;
                uint _454 = uint(_379);
                uint _455 = uint(_380);
                float _456 = _126 + _126;
                float _458 = _125 + _125;
                float _459 = float(_454);
                float _461 = float(_455);
                uint _462 = asuint(_461);
                float _464 = 0.5f + _459;
                float _465 = 0.5f + _461;
                float _467 = (-0.0f) - asfloat(WaveReadLaneFirst(asuint(_456)));
                float _469 = mad(_467, _464, 1.0f);
                float _470 = mad(_458, _465, -1.0f);
                bool _475 = (asuint(asfloat(uint2(_147, heap_ByteAddressBuffer(_141).Load(((((_140 + 320u) >> 2u) + 1u) << 2u)))).y) & 1u) == 0u;
                float _476 = mad(_400, _470, mad(_401, _469, _420));
                float _477 = mad(_421, _470, mad(_422, _469, _423));
                float _478 = mad(_440, _470, mad(_469, _441, _442));
                uint _502;
                if (_475)
                {
                    _502 = asuint(heap_Texture2D_float4(_258).Load(int3(uint2(_455, _454), 0u)).x);
                }
                else
                {
                    _502 = 2147483647u & asuint(heap_Texture2D_float4(min(table_lists.Load((((((_86 + 3008u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_455, _454), 0u)).x);
                }
                uint4 _516 = heap_Texture2D_uint4(min(table_lists.Load((((((_86 + 1856u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_455, _454), 0u));
                uint _518 = _516.y;
                float4 _532 = heap_Texture2D_float4(min(table_lists.Load((((((_86 + 2240u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_455, _454), 0u));
                float _534 = _532.w;
                float4 _548 = heap_Texture2D_float4(min(table_lists.Load((((((_86 + 2496u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_455, _454), 0u));
                float _550 = _548.w;
                uint _551 = asuint(_550);
                float _569 = 255.0f * _534;
                uint _573 = 1u & (_518 >> 3u);
                bool _575 = 1u == _573;
                uint _576 = 31u & uint(_569);
                uint _653;
                if (0u != _576)
                {
                    uint _7221;
                    if (1u != _576)
                    {
                        uint _7220;
                        if (2u != _576)
                        {
                            uint _7219;
                            if (3u != _576)
                            {
                                uint _7218;
                                if (4u != _576)
                                {
                                    uint _7217;
                                    if (5u != _576)
                                    {
                                        uint _7216;
                                        if (6u != _576)
                                        {
                                            uint _7215;
                                            if (7u != _576)
                                            {
                                                uint _7214;
                                                if (8u != _576)
                                                {
                                                    uint _7213;
                                                    if (9u != _576)
                                                    {
                                                        uint _7212;
                                                        if (10u != _576)
                                                        {
                                                            uint _7211;
                                                            if (11u != _576)
                                                            {
                                                                uint _7210;
                                                                if (12u != _576)
                                                                {
                                                                    uint _7209;
                                                                    if (28u != _576)
                                                                    {
                                                                        uint _7208;
                                                                        if (29u != _576)
                                                                        {
                                                                            uint _7207;
                                                                            if (13u != _576)
                                                                            {
                                                                                uint _7206;
                                                                                if (14u != _576)
                                                                                {
                                                                                    uint _7205;
                                                                                    if (15u != _576)
                                                                                    {
                                                                                        uint _7204;
                                                                                        if (16u != _576)
                                                                                        {
                                                                                            uint _7203;
                                                                                            if (17u != _576)
                                                                                            {
                                                                                                uint _7202;
                                                                                                if (18u != _576)
                                                                                                {
                                                                                                    uint _7201;
                                                                                                    if (19u != _576)
                                                                                                    {
                                                                                                        uint _7200;
                                                                                                        if (20u != _576)
                                                                                                        {
                                                                                                            uint _7199;
                                                                                                            if (21u != _576)
                                                                                                            {
                                                                                                                uint _7198;
                                                                                                                if (22u != _576)
                                                                                                                {
                                                                                                                    uint _7197;
                                                                                                                    if (23u != _576)
                                                                                                                    {
                                                                                                                        bool _634 = 24u != _576;
                                                                                                                        bool _640 = _634 && (25u != _576);
                                                                                                                        _7197 = _640 ? ((_640 && (26u != _576)) ? (_640 ? ((_640 && (27u == _576)) ? 135184u : 0u) : _573) : 135168u) : (_634 ? 33280u : 32832u);
                                                                                                                    }
                                                                                                                    else
                                                                                                                    {
                                                                                                                        _7197 = 576u;
                                                                                                                    }
                                                                                                                    _7198 = _7197;
                                                                                                                }
                                                                                                                else
                                                                                                                {
                                                                                                                    _7198 = 1570u;
                                                                                                                }
                                                                                                                _7199 = _7198;
                                                                                                            }
                                                                                                            else
                                                                                                            {
                                                                                                                _7199 = 1058u;
                                                                                                            }
                                                                                                            _7200 = _7199;
                                                                                                        }
                                                                                                        else
                                                                                                        {
                                                                                                            _7200 = 10u;
                                                                                                        }
                                                                                                        _7201 = _7200;
                                                                                                    }
                                                                                                    else
                                                                                                    {
                                                                                                        _7201 = 44u;
                                                                                                    }
                                                                                                    _7202 = _7201;
                                                                                                }
                                                                                                else
                                                                                                {
                                                                                                    _7202 = 12u;
                                                                                                }
                                                                                                _7203 = _7202;
                                                                                            }
                                                                                            else
                                                                                            {
                                                                                                _7203 = 4097u;
                                                                                            }
                                                                                            _7204 = _7203;
                                                                                        }
                                                                                        else
                                                                                        {
                                                                                            _7204 = 3u;
                                                                                        }
                                                                                        _7205 = _7204;
                                                                                    }
                                                                                    else
                                                                                    {
                                                                                        _7205 = 98305u;
                                                                                    }
                                                                                    _7206 = _7205;
                                                                                }
                                                                                else
                                                                                {
                                                                                    _7206 = 32769u;
                                                                                }
                                                                                _7207 = _7206;
                                                                            }
                                                                            else
                                                                            {
                                                                                _7207 = 5u;
                                                                            }
                                                                            _7208 = _7207;
                                                                        }
                                                                        else
                                                                        {
                                                                            _7208 = 8224u;
                                                                        }
                                                                        _7209 = _7208;
                                                                    }
                                                                    else
                                                                    {
                                                                        _7209 = 262144u;
                                                                    }
                                                                    _7210 = _7209;
                                                                }
                                                                else
                                                                {
                                                                    _7210 = 98304u;
                                                                }
                                                                _7211 = _7210;
                                                            }
                                                            else
                                                            {
                                                                _7211 = 32768u;
                                                            }
                                                            _7212 = _7211;
                                                        }
                                                        else
                                                        {
                                                            _7212 = 16384u;
                                                        }
                                                        _7213 = _7212;
                                                    }
                                                    else
                                                    {
                                                        _7213 = 512u;
                                                    }
                                                    _7214 = _7213;
                                                }
                                                else
                                                {
                                                    _7214 = 4096u;
                                                }
                                                _7215 = _7214;
                                            }
                                            else
                                            {
                                                _7215 = 8u;
                                            }
                                            _7216 = _7215;
                                        }
                                        else
                                        {
                                            _7216 = 128u;
                                        }
                                        _7217 = _7216;
                                    }
                                    else
                                    {
                                        _7217 = 16u;
                                    }
                                    _7218 = _7217;
                                }
                                else
                                {
                                    _7218 = 64u;
                                }
                                _7219 = _7218;
                            }
                            else
                            {
                                _7219 = 2u;
                            }
                            _7220 = _7219;
                        }
                        else
                        {
                            _7220 = 4u;
                        }
                        _7221 = _7220;
                    }
                    else
                    {
                        _7221 = 1u;
                    }
                    _653 = _7221;
                }
                else
                {
                    _653 = 0u;
                }
                float _669 = _397.y + 1.0f;
                float _671 = _669 - asfloat(_502);
                float _672 = 1.0f - heap_Texture2D_float4(min(table_lists.Load((((((_86 + 3040u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_455, _454), 0u)).y;
                uint _673 = asuint(_672);
                float _675 = 1.0f / _671;
                float _676 = _398 * _675;
                float _677 = abs(_398);
                float _681 = _676;
                uint _682 = asuint(_681);
                float _683 = _681 * _476;
                float _684 = abs(_681);
                float _685 = abs(_476);
                float _688 = _683;
                float _689 = _681 * _477;
                float _690 = abs(_477);
                float _693 = _689;
                float _694 = _681 * _478;
                float _695 = abs(_478);
                float _698 = _694;
                uint _709 = table_lists.Load((((((_86 + 992u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                bool _710 = int(_709) < int(0u);
                uint _712 = _709 << 4u;
                uint _713 = min((_710 ? 606783u : _709), 999999u);
                uint _725 = table_lists.Load((((((_86 + 1632u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                bool _726 = int(_725) < int(0u);
                uint _728 = _725 << 4u;
                uint _729 = min((_726 ? 606783u : _725), 999999u);
                uint _1171;
                uint _1172;
                uint _1173;
                uint _1174;
                uint _1175;
                uint _1176;
                uint _1177;
                if (0u == (128u & _653))
                {
                    float4 _732 = heap_Texture2D_float4(min(table_lists.Load((((((_86 + 3616u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_455, _454), 0u));
                    float _734 = _732.x;
                    float _735 = _732.y;
                    float _736 = _732.z;
                    uint _739 = asuint(_732.w);
                    uint _740 = 9216u & _653;
                    bool _742 = 0u == _740;
                    uint _971;
                    uint _972;
                    uint _973;
                    uint _974;
                    uint _975;
                    uint _976;
                    uint _977;
                    uint _978;
                    uint _979;
                    if (_742)
                    {
                        uint _743 = 5u & _653;
                        bool _744 = 5u == _743;
                        uint _745;
                        uint _746;
                        uint _747;
                        if (_744)
                        {
                            _745 = 0u;
                            _746 = 0u;
                            _747 = 0u;
                        }
                        else
                        {
                            _745 = _739;
                            _746 = _740;
                            _747 = _551;
                        }
                        uint _7126;
                        uint _7134;
                        uint _7142;
                        uint _7150;
                        uint _7158;
                        uint _7166;
                        uint _7174;
                        uint _7182;
                        uint _7190;
                        if (_744)
                        {
                            _7126 = _551;
                            _7134 = _653;
                            _7142 = _743;
                            _7150 = _462;
                            _7158 = _745;
                            _7166 = _746;
                            _7174 = 0u;
                            _7182 = _747;
                            _7190 = 0u;
                        }
                        else
                        {
                            uint _748 = 32769u & _653;
                            bool _749 = 32769u == _748;
                            uint _750;
                            uint _751;
                            uint _752;
                            if (_749)
                            {
                                _750 = 0u;
                                _751 = 0u;
                                _752 = 0u;
                            }
                            else
                            {
                                _750 = _745;
                                _751 = _746;
                                _752 = _747;
                            }
                            uint _7125;
                            uint _7133;
                            uint _7141;
                            uint _7149;
                            uint _7157;
                            uint _7165;
                            uint _7173;
                            uint _7181;
                            uint _7189;
                            if (_749)
                            {
                                _7125 = _551;
                                _7133 = _653;
                                _7141 = _748;
                                _7149 = _462;
                                _7157 = _750;
                                _7165 = _751;
                                _7173 = 0u;
                                _7181 = _752;
                                _7189 = 0u;
                            }
                            else
                            {
                                uint _753 = 3u & _653;
                                bool _754 = 3u == _753;
                                uint _755;
                                uint _756;
                                uint _757;
                                if (_754)
                                {
                                    _755 = 0u;
                                    _756 = 0u;
                                    _757 = 0u;
                                }
                                else
                                {
                                    _755 = _750;
                                    _756 = _751;
                                    _757 = _752;
                                }
                                uint _7124;
                                uint _7132;
                                uint _7140;
                                uint _7148;
                                uint _7156;
                                uint _7164;
                                uint _7172;
                                uint _7180;
                                uint _7188;
                                if (_754)
                                {
                                    _7124 = _551;
                                    _7132 = _653;
                                    _7140 = _753;
                                    _7148 = _462;
                                    _7156 = _755;
                                    _7164 = _756;
                                    _7172 = 0u;
                                    _7180 = _757;
                                    _7188 = 0u;
                                }
                                else
                                {
                                    uint _758 = 4097u & _653;
                                    bool _759 = 4097u == _758;
                                    uint _760;
                                    uint _761;
                                    uint _762;
                                    if (_759)
                                    {
                                        _760 = 0u;
                                        _761 = 0u;
                                        _762 = 0u;
                                    }
                                    else
                                    {
                                        _760 = _755;
                                        _761 = _756;
                                        _762 = _757;
                                    }
                                    uint _7123;
                                    uint _7131;
                                    uint _7139;
                                    uint _7147;
                                    uint _7155;
                                    uint _7163;
                                    uint _7171;
                                    uint _7179;
                                    uint _7187;
                                    if (_759)
                                    {
                                        _7123 = _551;
                                        _7131 = _653;
                                        _7139 = _758;
                                        _7147 = _462;
                                        _7155 = _760;
                                        _7163 = _761;
                                        _7171 = 0u;
                                        _7179 = _762;
                                        _7187 = 0u;
                                    }
                                    else
                                    {
                                        uint _763 = 12u & _653;
                                        bool _764 = 12u == _763;
                                        uint _870;
                                        uint _871;
                                        uint _872;
                                        uint _873;
                                        uint _874;
                                        uint _875;
                                        uint _876;
                                        if (_764)
                                        {
                                            bool _766 = 0u == (32u & _653);
                                            uint _767;
                                            uint _768;
                                            if (_766)
                                            {
                                                _767 = 0u;
                                                _768 = 0u;
                                            }
                                            else
                                            {
                                                _767 = _760;
                                                _768 = _761;
                                            }
                                            uint _861;
                                            uint _862;
                                            uint _863;
                                            uint _864;
                                            uint _865;
                                            uint _866;
                                            if (_766)
                                            {
                                                _861 = _763;
                                                _862 = _462;
                                                _863 = _767;
                                                _864 = _768;
                                                _865 = 0u;
                                                _866 = 0u;
                                            }
                                            else
                                            {
                                                float _769 = 255.0f * _736;
                                                float _772 = asfloat(_767);
                                                float _773 = 255.0f * _772;
                                                bool _780 = 32767u < ((uint(_773) << 8u) + uint(_769));
                                                uint _799;
                                                if (_780)
                                                {
                                                    uint _789;
                                                    if (_710)
                                                    {
                                                        _789 = _712;
                                                    }
                                                    else
                                                    {
                                                        uint _782 = min(_709, 2097151u);
                                                        _789 = view_shifts.Load(((_782) << 2u));
                                                    }
                                                    uint _790 = 1504u + _789;
                                                    _799 = heap_ByteAddressBuffer(_713).Load(((((_790 < _789) ? 1504u : _790)) & 0xFFFFFFFCu));
                                                }
                                                else
                                                {
                                                    _799 = _768;
                                                }
                                                uint _817;
                                                if (_780)
                                                {
                                                    _817 = _799;
                                                }
                                                else
                                                {
                                                    uint _807;
                                                    if (_710)
                                                    {
                                                        _807 = _712;
                                                    }
                                                    else
                                                    {
                                                        uint _800 = min(_709, 2097151u);
                                                        _807 = view_shifts.Load(((_800) << 2u));
                                                    }
                                                    uint _808 = 1508u + _807;
                                                    _817 = heap_ByteAddressBuffer(_713).Load(((((_808 < _807) ? 1508u : _808)) & 0xFFFFFFFCu));
                                                }
                                                uint _820 = (_817 * 48u) + 16u;
                                                uint _828;
                                                if (_726)
                                                {
                                                    _828 = _728;
                                                }
                                                else
                                                {
                                                    uint _821 = min(_725, 2097151u);
                                                    _828 = view_shifts.Load(((_821) << 2u));
                                                }
                                                uint _829 = _820 + _828;
                                                uint _832 = ((_829 < _828) ? _820 : _829) >> 2u;
                                                float3 _842 = asfloat(heap_ByteAddressBuffer(_729).Load3(((_832) << 2u)));
                                                float _843 = _842.x;
                                                float _844 = _842.y;
                                                float _846 = _842.z;
                                                float _848 = 0.001000000047497451305389404296875f * _843;
                                                float _853 = 0.001000000047497451305389404296875f * _844;
                                                float _857 = 0.001000000047497451305389404296875f * _846;
                                                _861 = asuint(_844);
                                                _862 = asuint(_846);
                                                _863 = asuint(_857);
                                                _864 = _817;
                                                _865 = asuint(_853);
                                                _866 = asuint(_848);
                                            }
                                            _870 = (0.0f < _550) ? (16u | _653) : _653;
                                            _871 = _861;
                                            _872 = _862;
                                            _873 = _863;
                                            _874 = _864;
                                            _875 = _865;
                                            _876 = _866;
                                        }
                                        else
                                        {
                                            _870 = _576;
                                            _871 = _763;
                                            _872 = _462;
                                            _873 = _760;
                                            _874 = _761;
                                            _875 = 0u;
                                            _876 = 0u;
                                        }
                                        uint _7122;
                                        uint _7130;
                                        uint _7138;
                                        uint _7146;
                                        uint _7154;
                                        uint _7162;
                                        uint _7170;
                                        uint _7178;
                                        uint _7186;
                                        if (_764)
                                        {
                                            _7122 = _551;
                                            _7130 = _870;
                                            _7138 = _871;
                                            _7146 = _872;
                                            _7154 = _873;
                                            _7162 = _874;
                                            _7170 = _875;
                                            _7178 = _762;
                                            _7186 = _876;
                                        }
                                        else
                                        {
                                            uint _877 = 10u & _653;
                                            bool _878 = 10u == _877;
                                            uint _879 = 16u | _653;
                                            bool _881 = 0.0f < _550;
                                            uint _884 = _878 ? ((_878 && _881) ? (_878 ? _879 : _870) : _653) : _870;
                                            uint _7121;
                                            uint _7129;
                                            uint _7137;
                                            uint _7145;
                                            uint _7177;
                                            if (_878)
                                            {
                                                _7121 = _551;
                                                _7129 = _884;
                                                _7137 = _877;
                                                _7145 = _872;
                                                _7177 = _762;
                                            }
                                            else
                                            {
                                                uint _885 = 32832u & _653;
                                                uint _7120;
                                                uint _7128;
                                                uint _7136;
                                                uint _7144;
                                                uint _7176;
                                                if (32832u != _885)
                                                {
                                                    uint _887 = 4096u & _653;
                                                    bool _888 = 0u == _887;
                                                    uint _938;
                                                    uint _939;
                                                    uint _940;
                                                    if (_888)
                                                    {
                                                        uint _889 = 16u & _653;
                                                        bool _890 = 0u == _889;
                                                        uint _908;
                                                        uint _909;
                                                        uint _910;
                                                        if (_890)
                                                        {
                                                            uint _891 = 16896u & _653;
                                                            uint _7194;
                                                            uint _7195;
                                                            uint _7196;
                                                            if (0u == _891)
                                                            {
                                                                uint _894 = 1u & _653;
                                                                bool _895 = 0u == _894;
                                                                bool _900 = (_895 && _881) && (_895 && (0u != _653));
                                                                bool _905 = !_895;
                                                                _7194 = _905 ? _653 : (_895 ? (_900 ? (_895 ? _879 : _894) : _653) : _894);
                                                                _7195 = _905 ? 0u : (_895 ? (_900 ? _551 : 0u) : 0u);
                                                                _7196 = _891;
                                                            }
                                                            else
                                                            {
                                                                _7194 = _653;
                                                                _7195 = 0u;
                                                                _7196 = _891;
                                                            }
                                                            _908 = _7194;
                                                            _909 = _7195;
                                                            _910 = _7196;
                                                        }
                                                        else
                                                        {
                                                            _908 = _884;
                                                            _909 = _889;
                                                            _910 = _885;
                                                        }
                                                        uint _7191;
                                                        uint _7192;
                                                        uint _7193;
                                                        if (_890)
                                                        {
                                                            _7191 = _908;
                                                            _7192 = _909;
                                                            _7193 = _910;
                                                        }
                                                        else
                                                        {
                                                            bool _911 = 27u == _908;
                                                            float _912 = 255.0f * _550;
                                                            float _916 = _911 ? (_912) : asfloat(_908);
                                                            uint _917 = asuint(_916);
                                                            uint _921 = 4u & 31u;
                                                            uint _925 = _911 ? spvBitfieldUExtract(_911 ? uint(_916) : _917, _921, min((4u & 31u), (32u - _921))) : _917;
                                                            float _930 = _911 ? float(_925 & 255u) : asfloat(_925);
                                                            float _931 = 0.066666670143604278564453125f * _930;
                                                            _7191 = _653;
                                                            _7192 = asuint(_911 ? (_931) : asfloat(_762));
                                                            _7193 = _910;
                                                        }
                                                        _938 = _7191;
                                                        _939 = _7192;
                                                        _940 = _7193;
                                                    }
                                                    else
                                                    {
                                                        _938 = _884;
                                                        _939 = _887;
                                                        _940 = _885;
                                                    }
                                                    uint _7119;
                                                    uint _7127;
                                                    uint _7135;
                                                    uint _7143;
                                                    uint _7175;
                                                    if (_888)
                                                    {
                                                        _7119 = _551;
                                                        _7127 = _938;
                                                        _7135 = _939;
                                                        _7143 = _940;
                                                        _7175 = _939;
                                                    }
                                                    else
                                                    {
                                                        bool _947 = !((0u == (131072u & _653)) || (0u == (16u & _653)));
                                                        float _948 = 255.0f * _550;
                                                        float _951 = _947 ? (_948) : _550;
                                                        uint _952 = asuint(_951);
                                                        uint _956 = 4u & 31u;
                                                        uint _960 = _947 ? spvBitfieldUExtract(_947 ? uint(_951) : _952, _956, min((4u & 31u), (32u - _956))) : _952;
                                                        float _964 = _947 ? float(_960 & 255u) : asfloat(_960);
                                                        float _966 = 0.066666670143604278564453125f * _964;
                                                        uint _970 = asuint(_947 ? (_966) : 0.0f);
                                                        _7119 = asuint(_964);
                                                        _7127 = _653;
                                                        _7135 = _970;
                                                        _7143 = _940;
                                                        _7175 = _970;
                                                    }
                                                    _7120 = _7119;
                                                    _7128 = _7127;
                                                    _7136 = _7135;
                                                    _7144 = _7143;
                                                    _7176 = _7175;
                                                }
                                                else
                                                {
                                                    _7120 = _551;
                                                    _7128 = _653;
                                                    _7136 = 0u;
                                                    _7144 = _885;
                                                    _7176 = 0u;
                                                }
                                                _7121 = _7120;
                                                _7129 = _7128;
                                                _7137 = _7136;
                                                _7145 = _7144;
                                                _7177 = _7176;
                                            }
                                            _7122 = _7121;
                                            _7130 = _7129;
                                            _7138 = _7137;
                                            _7146 = _7145;
                                            _7154 = 0u;
                                            _7162 = 0u;
                                            _7170 = 0u;
                                            _7178 = _7177;
                                            _7186 = 0u;
                                        }
                                        _7123 = _7122;
                                        _7131 = _7130;
                                        _7139 = _7138;
                                        _7147 = _7146;
                                        _7155 = _7154;
                                        _7163 = _7162;
                                        _7171 = _7170;
                                        _7179 = _7178;
                                        _7187 = _7186;
                                    }
                                    _7124 = _7123;
                                    _7132 = _7131;
                                    _7140 = _7139;
                                    _7148 = _7147;
                                    _7156 = _7155;
                                    _7164 = _7163;
                                    _7172 = _7171;
                                    _7180 = _7179;
                                    _7188 = _7187;
                                }
                                _7125 = _7124;
                                _7133 = _7132;
                                _7141 = _7140;
                                _7149 = _7148;
                                _7157 = _7156;
                                _7165 = _7164;
                                _7173 = _7172;
                                _7181 = _7180;
                                _7189 = _7188;
                            }
                            _7126 = _7125;
                            _7134 = _7133;
                            _7142 = _7141;
                            _7150 = _7149;
                            _7158 = _7157;
                            _7166 = _7165;
                            _7174 = _7173;
                            _7182 = _7181;
                            _7190 = _7189;
                        }
                        _971 = _7126;
                        _972 = _7134;
                        _973 = _7142;
                        _974 = _7150;
                        _975 = _7158;
                        _976 = _7166;
                        _977 = _7174;
                        _978 = _7182;
                        _979 = _7190;
                    }
                    else
                    {
                        _971 = _551;
                        _972 = _653;
                        _973 = asuint(_459);
                        _974 = _462;
                        _975 = _739;
                        _976 = _740;
                        _977 = 0u;
                        _978 = _551;
                        _979 = 0u;
                    }
                    uint _7103;
                    uint _7104;
                    uint _7105;
                    uint _7106;
                    uint _7107;
                    uint _7108;
                    uint _7109;
                    if (_742)
                    {
                        _7103 = _972;
                        _7104 = _673;
                        _7105 = _975;
                        _7106 = _976;
                        _7107 = _977;
                        _7108 = _978;
                        _7109 = _979;
                    }
                    else
                    {
                        uint _983 = uint(mad(_123, asfloat(_973), asfloat(_974)));
                        uint _1004 = asuint(heap_Buffer_float4(min(table_lists.Load((((((_86 + 384u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(_983 >> 5u).x);
                        bool _1006 = 0u == (8192u & _972);
                        uint _1097;
                        uint _1098;
                        uint _1099;
                        uint _1100;
                        uint _1101;
                        uint _1102;
                        uint _1103;
                        uint _1104;
                        uint _1105;
                        if (_1006)
                        {
                            uint _1007 = 1024u & _972;
                            bool _1009 = 0u == _1007;
                            float _1012 = 1.0f - asfloat(_971);
                            uint _7110;
                            uint _7111;
                            uint _7112;
                            uint _7113;
                            uint _7114;
                            uint _7115;
                            uint _7116;
                            uint _7118;
                            if (_1009)
                            {
                                _7110 = _971;
                                _7111 = _972;
                                _7112 = _673;
                                _7113 = asuint(_1009 ? _1012 : asfloat(_1007));
                                _7114 = _1009 ? 0u : _975;
                                _7115 = _1009 ? 0u : _976;
                                _7116 = _1009 ? 0u : _977;
                                _7118 = _1009 ? 0u : _979;
                            }
                            else
                            {
                                uint _1026;
                                if (_710)
                                {
                                    _1026 = _712;
                                }
                                else
                                {
                                    uint _1019 = min(_709, 2097151u);
                                    _1026 = view_shifts.Load(((_1019) << 2u));
                                }
                                uint _1027 = 1500u + _1026;
                                uint _1035 = heap_ByteAddressBuffer(_713).Load(((((_1027 < _1026) ? 1500u : _1027)) & 0xFFFFFFFCu));
                                float _1036 = 255.0f * _735;
                                uint _1043 = asuint(_1012);
                                uint _1046 = (_1035 * 48u) + 16u;
                                uint _1054;
                                if (_726)
                                {
                                    _1054 = _728;
                                }
                                else
                                {
                                    uint _1047 = min(_725, 2097151u);
                                    _1054 = view_shifts.Load(((_1047) << 2u));
                                }
                                uint _1055 = _1046 + _1054;
                                uint _1058 = ((_1055 < _1054) ? _1046 : _1055) >> 2u;
                                float3 _1068 = asfloat(heap_ByteAddressBuffer(_729).Load3(((_1058) << 2u)));
                                float _1069 = _1068.x;
                                float _1070 = _1068.y;
                                float _1071 = _1068.z;
                                float _1073 = 1.0f - asfloat((0u == (8u & uint(_1036))) ? asuint(_736) : 0u);
                                float _1074 = 0.001000000047497451305389404296875f * _1073;
                                float _1076 = _1074;
                                float _1078 = _1069 * _1076;
                                float _1080 = abs(_1076);
                                float _1085 = _1070 * _1076;
                                float _1091 = _1071 * _1076;
                                _7110 = asuint(_1076);
                                _7111 = 1u | _972;
                                _7112 = _1043;
                                _7113 = _1043;
                                _7114 = asuint(_1091);
                                _7115 = _1035;
                                _7116 = asuint(_1085);
                                _7118 = asuint(_1078);
                            }
                            _1097 = _7110;
                            _1098 = _7111;
                            _1099 = _7112;
                            _1100 = _7113;
                            _1101 = _7114;
                            _1102 = _7115;
                            _1103 = _7116;
                            _1104 = 0u;
                            _1105 = _7118;
                        }
                        else
                        {
                            _1097 = _971;
                            _1098 = _972;
                            _1099 = _673;
                            _1100 = _1004;
                            _1101 = _975;
                            _1102 = _976;
                            _1103 = _977;
                            _1104 = _978;
                            _1105 = _979;
                        }
                        uint _1155;
                        uint _1156;
                        uint _1157;
                        uint _1158;
                        uint _1159;
                        uint _1160;
                        uint _1161;
                        uint _1162;
                        if (_1006)
                        {
                            _1155 = _1098;
                            _1156 = _1099;
                            _1157 = _1100;
                            _1158 = _1101;
                            _1159 = _1102;
                            _1160 = _1103;
                            _1161 = _1104;
                            _1162 = _1105;
                        }
                        else
                        {
                            float _1106 = 255.0f * _734;
                            uint _1111 = 127u & uint(_1106);
                            float _1114 = 1.0f - asfloat(_1097);
                            uint _1115 = asuint(_1114);
                            uint _1117 = (_1111 * 48u) + 16u;
                            uint _1125;
                            if (_726)
                            {
                                _1125 = _728;
                            }
                            else
                            {
                                uint _1118 = min(_725, 2097151u);
                                _1125 = view_shifts.Load(((_1118) << 2u));
                            }
                            uint _1126 = _1117 + _1125;
                            uint _1129 = ((_1126 < _1125) ? _1117 : _1126) >> 2u;
                            float3 _1139 = asfloat(heap_ByteAddressBuffer(_729).Load3(((_1129) << 2u)));
                            float _1140 = _1139.x;
                            float _1141 = _1139.y;
                            float _1142 = _1139.z;
                            float _1143 = 0.001000000047497451305389404296875f * _1142;
                            float _1147 = 0.001000000047497451305389404296875f * _1141;
                            float _1151 = 0.001000000047497451305389404296875f * _1140;
                            _1155 = 16u | _1098;
                            _1156 = _1115;
                            _1157 = _1115;
                            _1158 = asuint(_1143);
                            _1159 = _1111;
                            _1160 = asuint(_1147);
                            _1161 = _1101;
                            _1162 = asuint(_1151);
                        }
                        _7103 = _1155;
                        _7104 = (0u == ((_1155 & 1024u) | ((1u << (_983 & 31u)) & _1004))) ? _1156 : ((1u == (1u & (_1155 >> 10u))) ? _1157 : _1156);
                        _7105 = _1158;
                        _7106 = _1159;
                        _7107 = _1160;
                        _7108 = _1161;
                        _7109 = _1162;
                    }
                    _1171 = _7103;
                    _1172 = _7104;
                    _1173 = _7105;
                    _1174 = _7106;
                    _1175 = _7107;
                    _1176 = _7108;
                    _1177 = _7109;
                }
                else
                {
                    _1171 = _653;
                    _1172 = _673;
                    _1173 = 0u;
                    _1174 = 0u;
                    _1175 = 0u;
                    _1176 = _551;
                    _1177 = 0u;
                }
                float _1178 = _477 * _477;
                float _1182 = rsqrt(mad(_478, _478, mad(_476, _476, _1178)));
                uint _1193 = table_lists.Load((((((_60 + 544u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                bool _1194 = int(_1193) < int(0u);
                uint _1197 = _1194 ? (_1193 << 4u) : 0u;
                uint _1198 = min((_1194 ? 606783u : _1193), 999999u);
                uint _1203 = (_1197 + 192u) >> 2u;
                float3 _1213 = asfloat(heap_ByteAddressBuffer(_1198).Load3(((_1203) << 2u)));
                uint _1217 = 1u & (_1171 >> 10u);
                float _1218 = _1182 * _476;
                float _1219 = abs(_1182);
                float _1222 = _1218;
                float _1223 = _1182 * _477;
                float _1226 = _1223;
                float _1227 = _1182 * _478;
                float _1230 = _1227;
                float _1232 = _688 - _1213.x;
                float _1233 = _693 - _1213.y;
                float _1234 = _698 - _1213.z;
                bool _1235 = 0u == (32u & _1171);
                uint _1304;
                uint _1305;
                if (_1235)
                {
                    uint _7100;
                    uint _7102;
                    if (0u == (128u & _1171))
                    {
                        uint _7099;
                        uint _7101;
                        if (1u == (1u & (_1171 >> 4u)))
                        {
                            float _1241 = asfloat(_1172);
                            float _1242 = asfloat(_1176);
                            float _1243 = _1241 * _1242;
                            float _1249 = clamp(_1243, 0.0f, 1.0f);
                            float _1251 = 0.20000000298023223876953125f * _1249;
                            float _1254 = _1251;
                            uint _1255 = asuint(_1254);
                            bool _1256 = 0.0f < _1254;
                            float _1267 = _1249 + _1249;
                            float _1269 = asfloat(_1217);
                            float _1270 = _1256 ? clamp(_1267, 0.0f, 1.0f) : _1269;
                            float _1271 = 1.0f / (_1256 ? ((((953267991u | _1255) & 2147483647u) == 0u) ? asfloat(953267991u & _1255) : max(9.9999997473787516355514526367188e-05f, _1254)) : _1254);
                            float _1272 = _1256 ? _1271 : _1254;
                            float _1273 = _1270 * _1270;
                            float _1278 = _1256 ? mad(_1256 ? _1273 : _1269, 0.09137068688869476318359375f, -0.096179671585559844970703125f) : _1269;
                            float _1279 = _1272 * _1278;
                            float _1287 = _1256 ? exp2(_1256 ? (_1279) : _1254) : _1254;
                            float _1288 = 0.25f * _1287;
                            float _1292 = _1256 ? (_1288) : _1269;
                            float _1295 = _1256 ? mad(_1287, _1287, 3.0f) : _1254;
                            float _1296 = _1292 * _1295;
                            _7099 = asuint(_1249);
                            _7101 = asuint(_1256 ? (_1296) : 0.0f);
                        }
                        else
                        {
                            _7099 = 0u;
                            _7101 = 0u;
                        }
                        _7100 = _7099;
                        _7102 = _7101;
                    }
                    else
                    {
                        _7100 = _1176;
                        _7102 = 0u;
                    }
                    _1304 = _7100;
                    _1305 = _7102;
                }
                else
                {
                    _1304 = _1176;
                    _1305 = 0u;
                }
                uint _1440;
                uint _1441;
                uint _1442;
                if (_1235)
                {
                    _1440 = _1305;
                    _1441 = _1305;
                    _1442 = _1305;
                }
                else
                {
                    float _1306 = asfloat(_1177);
                    float _1308 = asfloat(_1175);
                    float _1310 = asfloat(_1173);
                    uint _7096;
                    uint _7097;
                    uint _7098;
                    if (((0.0f < _1306) || (0.0f < _1308)) || (0.0f < _1310))
                    {
                        uint _1314 = _1174 * 48u;
                        uint _1315 = _1314 + 36u;
                        uint _1324;
                        if (_726)
                        {
                            _1324 = _728;
                        }
                        else
                        {
                            uint _1317 = min(_725, 2097151u);
                            _1324 = view_shifts.Load(((_1317) << 2u));
                        }
                        uint _1325 = _1315 + _1324;
                        float _1331 = asfloat(heap_ByteAddressBuffer(_729).Load(((((_1325 < _1324) ? _1315 : _1325)) & 0xFFFFFFFCu)));
                        uint _1332 = _1314 + 40u;
                        uint _1333 = _1332 + _1324;
                        float _1339 = asfloat(heap_ByteAddressBuffer(_729).Load(((((_1333 < _1324) ? _1332 : _1333)) & 0xFFFFFFFCu)));
                        uint _1340 = _1314 + 44u;
                        uint _1341 = _1340 + _1324;
                        float _1349 = 1.0f - asfloat(_1304);
                        float _1371 = log2(_1349);
                        float _1372 = 1.0f / ((((953267991u | _1177) & 2147483647u) == 0u) ? asfloat(953267991u & _1177) : max(9.9999997473787516355514526367188e-05f, _1306));
                        float _1373 = 1.0f / ((((953267991u | _1175) & 2147483647u) == 0u) ? asfloat(953267991u & _1175) : max(9.9999997473787516355514526367188e-05f, _1308));
                        float _1374 = 1.0f / ((((953267991u | _1173) & 2147483647u) == 0u) ? asfloat(953267991u & _1173) : max(9.9999997473787516355514526367188e-05f, _1310));
                        float _1375 = _1331 * _1371;
                        float _1381 = asfloat(heap_ByteAddressBuffer(_729).Load(((((_1341 < _1324) ? _1340 : _1341)) & 0xFFFFFFFCu))) - _1339;
                        float _1383 = mad(_1381, exp2(_1375), _1339);
                        float _1384 = (-0.4808983504772186279296875f) * _1383;
                        float _1387 = _1384;
                        float _1388 = _1387 * _1372;
                        float _1389 = abs(_1387);
                        float _1394 = _1387 * _1373;
                        float _1399 = _1374 * _1387;
                        float _1404 = exp2(_1388);
                        float _1405 = exp2(_1394);
                        float _1406 = exp2(_1399);
                        float _1407 = 0.25f * _1404;
                        float _1409 = _1407;
                        float _1410 = mad(_1404, _1404, 3.0f);
                        float _1411 = 0.25f * _1405;
                        float _1413 = _1411;
                        float _1414 = mad(_1405, _1405, 3.0f);
                        float _1415 = _1409 * _1410;
                        float _1422 = 0.25f * _1406;
                        float _1424 = _1422;
                        float _1425 = mad(_1406, _1406, 3.0f);
                        float _1426 = _1413 * _1414;
                        float _1433 = _1424 * _1425;
                        _7096 = asuint(_1433);
                        _7097 = asuint(_1426);
                        _7098 = asuint(_1415);
                    }
                    else
                    {
                        _7096 = 0u;
                        _7097 = 0u;
                        _7098 = 0u;
                    }
                    _1440 = _7096;
                    _1441 = _7097;
                    _1442 = _7098;
                }
                uint _1454;
                if (_710)
                {
                    _1454 = _712;
                }
                else
                {
                    uint _1447 = min(_709, 2097151u);
                    _1454 = view_shifts.Load(((_1447) << 2u));
                }
                uint _1455 = 1772u + _1454;
                uint _1459 = ((_1455 < _1454) ? 1772u : _1455) >> 2u;
                float2 _1466 = asfloat(heap_ByteAddressBuffer(_713).Load2(((_1459) << 2u)));
                uint _1469 = 1744u + _1454;
                float _1476 = asfloat(heap_ByteAddressBuffer(_713).Load(((((_1469 < _1454) ? 1744u : _1469)) & 0xFFFFFFFCu)));
                uint _1477 = 1756u + _1454;
                uint _1481 = ((_1477 < _1454) ? 1756u : _1477) >> 2u;
                float3 _1491 = asfloat(heap_ByteAddressBuffer(_713).Load3(((_1481) << 2u)));
                uint _1496 = ((1.0f > asfloat(_1172)) && (1u == _1217)) ? (522239u & _1171) : _1171;
                uint _1497 = 7u & _518;
                uint _1513 = table_lists.Load((((((_86 + 896u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                bool _1514 = int(_1513) < int(0u);
                uint _1516 = _1513 << 4u;
                uint _1517 = min((_1514 ? 606783u : _1513), 999999u);
                uint _1527;
                if (_1514)
                {
                    _1527 = _1516;
                }
                else
                {
                    uint _1520 = min(_1513, 2097151u);
                    _1527 = view_shifts.Load(((_1520) << 2u));
                }
                uint _1528 = 1944u + _1527;
                uint _1532 = ((_1528 < _1527) ? 1944u : _1528) >> 2u;
                float4 _1545 = asfloat(heap_ByteAddressBuffer(_1517).Load4(((_1532) << 2u)));
                float _1548 = _1545.z;
                float _1549 = _1545.w;
                uint _1550 = 1960u + _1527;
                uint _1554 = ((_1550 < _1527) ? 1960u : _1550) >> 2u;
                float3 _1564 = asfloat(heap_ByteAddressBuffer(_1517).Load3(((_1554) << 2u)));
                float _1565 = _1564.x;
                float _1566 = _1564.y;
                float _1567 = _1564.z;
                float4 _1581 = heap_Texture2D_float4(min(table_lists.Load((((((_60 + 160u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_237, _215), 0u));
                float _1583 = _1581.x;
                float _1584 = _1581.y;
                float _1585 = _1581.z;
                float _1586 = _1581.w;
                uint _1587 = 1972u + _1527;
                uint _1591 = ((_1587 < _1527) ? 1972u : _1587) >> 2u;
                float3 _1601 = asfloat(heap_ByteAddressBuffer(_1517).Load3(((_1591) << 2u)));
                float _1605 = asfloat(_575 ? 1065353216u : 0u);
                float _1606 = 1.0f - _1605;
                float _1608 = mad(_1491.y, _1232, _1466.x);
                float _1610 = _1491.x - _1476;
                float _1611 = mad(_1491.z, _1233, _1466.y);
                float _1612 = _1234 - _1476;
                uint _1613 = 1988u + _1527;
                float4 _1655 = heap_Texture2D_float4(min(table_lists.Load((((((_86 + 3424u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_38, float2(_1608, _1611), 0.0f);
                float _1657 = _1655.x;
                float _1660 = 1.0f / _1548;
                float _1664 = _1601.x - _1565;
                float _1665 = _1601.y - _1566;
                float _1666 = _1601.z - _1567;
                float _1667 = _1606 - clamp(mad(_681, _1545.x, _1545.y), 0.0f, 1.0f);
                uint _1669 = WaveReadLaneFirst(asuint(_1660));
                float _1673 = ((asuint(_1667) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _1667);
                float _1675 = mad(_1664, _1673, _1565);
                float _1676 = mad(_1665, _1673, _1566);
                float _1677 = mad(_1666, _1673, _1567);
                float _1678 = 1.0f - _1675;
                float _1679 = (-1.0f) + _1675;
                float _1680 = 1.0f - _1676;
                float _1681 = (-1.0f) + _1676;
                float _1682 = 255.0f * _1583;
                float _1685 = 255.0f * _1584;
                float _1688 = 255.0f * _1585;
                float _1691 = 255.0f * _1586;
                uint _1699 = (uint(_1685) << 8u) | uint(_1682);
                float _1700 = (-0.0f) - _1610;
                float _1703 = _1657 * _1549;
                float _1709 = clamp(_1703, 0.0f, 1.0f);
                float _1714 = float(127u & uint(_1691));
                uint _1716 = 12u & 31u;
                float _1721 = 0.0078740157186985015869140625f * _1714;
                float _1724 = _1721;
                float _1726 = mad(0.0004884005174972116947174072265625f, float(4095u & _1699), -1.0f);
                float _1728 = mad(0.0004884005174972116947174072265625f, float(spvBitfieldUExtract((uint(_1688) << 16u) | _1699, _1716, min((12u & 31u), (32u - _1716)))), -1.0f);
                float _1730 = 1.0f - abs(_1726);
                float _1733 = _1730 - abs(_1728);
                float _1734 = (-0.0f) - _1733;
                float _1740 = clamp(((asuint(_1734) & 2147483647u) == 0u) ? _1734 : max(_1734, _1734), 0.0f, 1.0f);
                float _1741 = (-0.0f) - _1740;
                float _1744 = ((0.0f <= _1728) ? _1741 : _1740) + _1728;
                float _1746 = mad(_1700, heap_Texture2D_float4(min(table_lists.Load((((((_86 + 1664u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_38, float2(_1608, _1611), 0.0f).x, _1612) - asfloat(heap_ByteAddressBuffer(_1517).Load(((((_1613 < _1527) ? 1988u : _1613)) & 0xFFFFFFFCu)));
                uint _1748 = (_1669 >> 23u) & 255u;
                bool _1753 = _1748 == 255u;
                bool _1754 = (_1669 & 8388607u) == 0u;
                uint _1760 = _1753 ? 9u : ((_1748 == 0u) ? (_1754 ? 6u : 7u) : 8u);
                float _1772 = (-1.0f) + _1677;
                float _1773 = ((0.0f <= _1726) ? _1741 : _1740) + _1726;
                float _1774 = _1744 * _1744;
                float _1776 = (-0.0f) - _1548;
                float _1777 = mad(_1776, _1657, _1746);
                float _1778 = 1.0f - _1677;
                bool _1781 = (!((4u == _1497) || ((0u != (11264u & _1496)) || (0u == (262168u & _1496))))) && (1u != (3u & _518));
                float _1782 = asfloat((((516u >> (((!_1754) && _1753) ? uint((_1669 & 4194304u) != 0u) : (((_1669 >> 31u) != 0u) ? (11u - _1760) : _1760))) & 1u) != 0u) ? (_1669 & 2147483647u) : _1669);
                float _1783 = _1782 * _1777;
                float _1789 = clamp(_1783, 0.0f, 1.0f);
                float _1794 = rsqrt(mad(_1733, _1733, mad(_1773, _1773, _1774)));
                float _1795 = _1724 * _1724;
                uint _1796 = asuint(_1795);
                float _1797 = mad(mad(_1678, _1789, _1679), _1709, 1.0f);
                float _1798 = mad(mad(_1680, _1789, _1681), _1709, 1.0f);
                float _1799 = mad(mad(_1778, _1789, _1772), _1709, 1.0f);
                float _1808 = _1773 * _1794;
                float _1810 = abs(_1794);
                float _1813 = _1808;
                uint _1814 = asuint(_1813);
                float _1815 = _1744 * _1794;
                float _1819 = _1815;
                uint _1820 = asuint(_1819);
                float _1821 = _1794 * _1733;
                float _1825 = _1821;
                uint _1826 = asuint(_1825);
                uint _1847;
                uint _1848;
                uint _1849;
                uint _1850;
                if (_1781)
                {
                    float _1827 = asfloat(_1442);
                    float _1828 = 0.954929530620574951171875f * _1827;
                    float _1833 = asfloat(_1441);
                    float _1834 = 0.954929530620574951171875f * _1833;
                    float _1838 = asfloat(_1440);
                    float _1839 = 0.954929530620574951171875f * _1838;
                    _1847 = uint(4294967295u == ((3u != _1497) ? 0u : 4294967295u));
                    _1848 = asuint(_1839);
                    _1849 = asuint(_1834);
                    _1850 = asuint(_1828);
                }
                else
                {
                    _1847 = 0u;
                    _1848 = 0u;
                    _1849 = 0u;
                    _1850 = 0u;
                }
                uint _1852 = (_140 + 32u) >> 2u;
                float4 _1860 = asfloat(uint4(_147, _147, heap_ByteAddressBuffer(_141).Load(((_1852 + 2u) << 2u)), heap_ByteAddressBuffer(_141).Load(((_1852 + 3u) << 2u))));
                uint _1867 = 1796u + _1527;
                uint _1871 = ((_1867 < _1527) ? 1796u : _1867) >> 2u;
                float3 _1881 = asfloat(heap_ByteAddressBuffer(_1517).Load3(((_1871) << 2u)));
                uint _1883 = asuint(_1881.x);
                uint _1885 = asuint(_1881.y);
                float3 _1894 = asfloat(uint3(_147, _147, heap_ByteAddressBuffer(_141).Load(((((_140 + 96u) >> 2u) + 2u) << 2u))));
                float _1895 = _1894.z;
                float _1904 = float(asuint(_1881.z));
                uint _1920 = asuint(heap_Buffer_float4(min(table_lists.Load((((((_86 + 1536u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(((16256u & (_215 << 7u)) | (127u & (_205 + _204))) | ((asuint(_1860.z) << 14u) & 114688u)).x);
                float _1929 = 0.5f + float((_1920 >> 8u) & 255u);
                float _1930 = 0.5f + float(_1920 & 255u);
                float _1931 = 0.5f + float((_1920 >> 16u) & 255u);
                float _1932 = 0.00390625f * _1929;
                float _1934 = 0.00390625f * _1930;
                float _1935 = 0.00390625f * _1931;
                uint _1936 = asuint(_1935);
                float _1937 = _1932 * 2.0f;
                float _1939 = _1937 + (-1.0f);
                float _1940 = _1934 * 2.0f;
                float _1941 = _1940 + (-1.0f);
                float _1942 = _1895 * _1939;
                float _1943 = _1895 * _1941;
                float _1944 = _1904 * _1942;
                float _1945 = _1944 + _379;
                float _1946 = _1904 * _1943;
                float _1947 = _1946 + _380;
                uint _1948 = uint(_1945);
                uint _1949 = uint(_1947);
                float _1952 = 0.5f + float(_1948);
                float _1953 = 0.5f + float(_1949);
                float _1954 = mad(_467, _1952, 1.0f);
                float _1955 = mad(_458, _1953, -1.0f);
                float _1959 = mad(_400, _1955, mad(_401, _1954, _420));
                float _1960 = mad(_421, _1955, mad(_422, _1954, _423));
                float _1961 = mad(_440, _1955, mad(_1954, _441, _442));
                uint _1983;
                if (_475)
                {
                    _1983 = asuint(heap_Texture2D_float4(_258).Load(int3(uint2(_1949, _1948), 0u)).x);
                }
                else
                {
                    _1983 = 2147483647u & asuint(heap_Texture2D_float4(min(table_lists.Load((((((_86 + 3008u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_1949, _1948), 0u)).x);
                }
                float _1985 = _669 - asfloat(_1983);
                float _1986 = _693 * _1819;
                float _1988 = abs(_1819);
                float _1992 = 1.0f / _1985;
                float _1994 = (-0.0f) - _698;
                float _1995 = (-0.0f) - mad(_688, _1813, _1986);
                float _1996 = mad(_1994, _1825, _1995);
                float _1997 = _398 * _1992;
                float _2001 = _1997;
                float _2002 = _2001 * _1961;
                float _2003 = abs(_2001);
                float _2008 = _2001 * _1960;
                float _2013 = _2001 * _1959;
                float _2019 = 1.0f / _1904;
                float _2022 = 1.0f / _681;
                float _2023 = _380 * _2019;
                float _2025 = abs(_2019);
                float _2029 = abs(mad(_2013, _1813, mad(_2008, _1819, mad(_2002, _1825, _1996))));
                float _2030 = _2029 * _2022;
                float _2032 = abs(_2022);
                float _2035 = _2030;
                float _2036 = _2035 * _2035;
                float _2037 = (-10000.0f) * _2036;
                float _2042 = mad(exp2(_2037), 0.75f, 0.25f);
                float _2044 = mad(_2042, _1943, _2023);
                float _2045 = _379 * _2019;
                float _2050 = (-0.5f) + _2044;
                float _2052 = mad(_2042, _1942, _2045);
                float _2053 = (-0.5f) + _2052;
                uint _2063 = table_lists.Load((((((_86 + 1120u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                bool _2064 = int(_2063) < int(0u);
                uint _2066 = _2063 << 4u;
                uint _2067 = min((_2064 ? 606783u : _2063), 999999u);
                uint _2071;
                uint _2110;
                uint _2111;
                uint _2113;
                uint _2073;
                uint _2075;
                uint _2077;
                uint _2079;
                uint _2081;
                uint _2083;
                uint _2085;
                uint _2087;
                uint _2089;
                uint _2091;
                uint _2093;
                uint _2095;
                uint _2096;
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
                uint _2070 = 0u;
                uint _2072 = 4294967295u;
                uint _2074 = 4294967295u;
                uint _2076 = 0u;
                uint _2078 = 4294967295u;
                uint _2080 = 0u;
                uint _2082 = 4294967295u;
                uint _2084 = 0u;
                uint _2086 = 0u;
                uint _2088 = 4294967295u;
                uint _2090 = 4294967295u;
                uint _2092 = 0u;
                uint _2094 = 0u;
                for (;;)
                {
                    _2096 = 0u;
                    _2098 = _2072;
                    _2099 = _2074;
                    _2100 = _2076;
                    _2101 = _2078;
                    _2102 = _2080;
                    _2103 = _2082;
                    _2104 = _2084;
                    _2105 = _2086;
                    _2106 = _2088;
                    _2107 = _2090;
                    _2108 = _2092;
                    _2109 = _2094;
                    bool _2114;
                    for (;;)
                    {
                        _2110 = _1883 + 4294967295u;
                        _2111 = _1885 + 4294967295u;
                        _2113 = (int(_160) > int(0u)) ? 4294967295u : 0u;
                        _2114 = int(_160) < int(1u);
                        if (_2114)
                        {
                            _2073 = _2098;
                            _2075 = _2099;
                            _2077 = _2100;
                            _2079 = _2101;
                            _2081 = _2102;
                            _2083 = _2103;
                            _2085 = _2104;
                            _2087 = _2105;
                            _2089 = _2106;
                            _2091 = _2107;
                            _2093 = _2108;
                            _2095 = _2109;
                        }
                        else
                        {
                            uint _2117 = _2096 + uint(int(_2053));
                            uint _2118 = _2070 + uint(int(_2050));
                            uint _2128 = (_1883 * uint(max(int(uint(min(int(_2117), int(0u)))), int(uint(min(int(uint(max(int(_2117), int(0u)))), int(_2111))))))) + uint(max(int(uint(min(int(_2118), int(0u)))), int(uint(min(int(uint(max(int(_2118), int(0u)))), int(_2110))))));
                            bool _2134;
                            uint _2152;
                            uint _2158;
                            uint _2136;
                            uint _2138;
                            uint _2140;
                            uint _2142;
                            uint _2144;
                            uint _2146;
                            uint _2148;
                            uint _2150;
                            uint _2154;
                            uint _2156;
                            uint _7084;
                            uint _7085;
                            uint _7086;
                            uint _7087;
                            uint _7088;
                            uint _7089;
                            uint _7090;
                            uint _7091;
                            uint _7092;
                            uint _7093;
                            uint _7094;
                            uint _7095;
                            uint _2129 = 0u;
                            uint _2131 = 0u;
                            bool _2133 = _378;
                            uint _2135 = _2098;
                            uint _2137 = _2099;
                            uint _2139 = _2100;
                            uint _2141 = _2101;
                            uint _2143 = _2102;
                            uint _2145 = _2103;
                            uint _2147 = _2104;
                            uint _2149 = _2105;
                            uint _2151 = _2106;
                            uint _2153 = _2107;
                            uint _2155 = _2108;
                            uint _2157 = _2109;
                            uint _2161;
                            uint _2162;
                            for (;;)
                            {
                                _2161 = ((_1883 * _2131) * _1885) + _2128;
                                _2162 = _2161 * 12u;
                                uint _2170;
                                if (_2064)
                                {
                                    _2170 = _2066;
                                }
                                else
                                {
                                    uint _2163 = min(_2063, 2097151u);
                                    _2170 = view_shifts.Load(((_2163) << 2u));
                                }
                                uint _2171 = _2162 + _2170;
                                uint _2174 = ((_2171 < _2170) ? _2162 : _2171) >> 2u;
                                float3 _2184 = asfloat(heap_ByteAddressBuffer(_2067).Load3(((_2174) << 2u)));
                                uint _2186 = asuint(_2184.x);
                                float _2187 = _2184.y;
                                uint _2189 = asuint(_2184.z);
                                if (_2133 && (!(0.0f > _2187)))
                                {
                                    uint _2194 = 13u & 31u;
                                    float _2210 = mad(0.007843137718737125396728515625f, float((_2189 >> 8u) & 255u), -1.0f);
                                    float _2212 = mad(0.007843137718737125396728515625f, float(_2189 & 255u), -1.0f);
                                    float _2213 = mad(0.007843137718737125396728515625f, float((_2189 >> 16u) & 255u), -1.0f);
                                    float _2214 = 0.5f + float(spvBitfieldUExtract(_2186, _2194, min((13u & 31u), (32u - _2194))));
                                    float _2215 = 0.5f + float(8191u & _2186);
                                    float _2216 = _2210 * _2210;
                                    float _2218 = _126 * _2214;
                                    float _2223 = _2218;
                                    float _2224 = _125 * _2215;
                                    float _2229 = _2224;
                                    float _2232 = mad(_2223, -2.0f, 1.0f);
                                    float _2234 = mad(_2229, 2.0f, -1.0f);
                                    float _2236 = (-0.0f) - _2052;
                                    float _2240 = rsqrt(mad(_2213, _2213, mad(_2212, _2212, _2216)));
                                    float _2242 = (-0.0f) - _2044;
                                    float _2244 = mad(_440, _2234, mad(_2232, _441, _442));
                                    float _2245 = mad(_421, _2234, mad(_422, _2232, _423));
                                    float _2246 = abs(mad(float(_1885), _2223, _2236));
                                    float _2247 = _2246 * _2246;
                                    float _2248 = mad(_400, _2234, mad(_401, _2232, _420));
                                    float _2249 = _2244 * _2187;
                                    float _2251 = abs(_2187);
                                    float _2255 = _2245 * _2187;
                                    float _2260 = _2240 * _2210;
                                    float _2261 = abs(_2240);
                                    float _2265 = _2260;
                                    float _2266 = _2248 * _2187;
                                    float _2271 = _2240 * _2212;
                                    float _2277 = abs(mad(float(_1883), _2229, _2242));
                                    float _2278 = mad(_2277, _2277, _2247);
                                    float _2279 = _2265 * _1819;
                                    float _2284 = _2213 * _2240;
                                    float _2289 = _2187 - _681;
                                    float _2291 = (-2.8853900432586669921875f) * _2278;
                                    float _2306 = exp2(_2291);
                                    float _2307 = mad(_2284, _1825, mad(_2271, _1813, _2279));
                                    float _2309 = abs(mad(_2266, _1813, mad(_2255, _1819, mad(_2249, _1825, _1996))));
                                    float _2310 = _2309 * _2022;
                                    float _2314 = _2310;
                                    float _2318 = ((asuint(_2307) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2307);
                                    uint _2319 = asuint(_2318);
                                    float _2320 = _2314 * _2314;
                                    float _2321 = 1.0f / ((((925353388u | _682) & 2147483647u) == 0u) ? asfloat(925353388u & _682) : max(9.9999997473787516355514526367188e-06f, _681));
                                    float _2322 = abs(_2289);
                                    float _2323 = _2322 + 1.0f;
                                    float _2324 = _2318 * _2318;
                                    float _2325 = (-500000.0f) * _2320;
                                    float _2329 = 1.0f / _2323;
                                    float _2330 = _2324 * _2306;
                                    float _2335 = _2330;
                                    float _2336 = _2322 * _2321;
                                    float _2342 = exp2(_2325);
                                    float _2350 = (((1056964608u | _2319) & 2147483647u) == 0u) ? asfloat(1056964608u & _2319) : max(0.5f, _2318);
                                    float _2351 = (-0.0f) - (_2336);
                                    float _2352 = 1.33333337306976318359375f * _2351;
                                    float _2356 = (_2352) + 1.0f;
                                    float _2357 = clamp(_2356, 0.0f, 1.0f);
                                    float _2358 = _2335 * _2342;
                                    float _2363 = _2358;
                                    float _2364 = _2350 * _2329;
                                    float _2369 = _2364;
                                    uint _2370 = asuint(_2369);
                                    float _2371 = _2363 * _2357;
                                    float _2376 = _2371;
                                    uint _2377 = asuint(_2376);
                                    float _2378 = asfloat(_2157);
                                    _2158 = asuint((((_2370 | _2157) & 2147483647u) == 0u) ? asfloat(_2370 & _2157) : max(_2369, _2378));
                                    _2152 = (_2369 > _2378) ? _2161 : _2151;
                                    if (0.0f < _2376)
                                    {
                                        bool _2391 = asfloat(_2147) < asfloat(_2149);
                                        float _2393 = _2376 + asfloat(_2155);
                                        uint _2399 = (((_2161 + _1936) & 16777215u) * 12616645u) + 1013904223u;
                                        float _2402 = 1.0f / _2393;
                                        uint _2407 = ((((_2399 >> 12u) ^ _2399) & 16777215u) * 12616645u) + 1289706101u;
                                        bool _2414 = asfloat(_2143) < asfloat(_2391 ? _2147 : _2149);
                                        uint _2417 = ((((_2407 >> 12u) ^ _2407) & 16777215u) * 12616645u) + 1640531513u;
                                        uint _2419 = _2414 ? 2u : uint(_2391);
                                        float _2425 = float((16777215u & _2417) ^ (_2417 >> 12u));
                                        bool _2429 = asfloat(_2139) < asfloat(_2414 ? _2143 : ((1u == _2419) ? _2147 : _2149));
                                        float _2430 = 5.9604644775390625e-08f * _2425;
                                        float _2433 = _2430;
                                        uint _2434 = _2429 ? 3u : _2419;
                                        float _2435 = 1.0f / _2376;
                                        bool _2436 = 1u == _2434;
                                        float _2437 = log2(_2433);
                                        bool _2438 = 2u == _2434;
                                        float _2440 = _2437 * _2435;
                                        float _2446 = _2376 * _2402;
                                        bool _2458 = exp2(_2440) > asfloat(_2429 ? _2139 : (_2438 ? _2143 : (_2436 ? _2147 : _2149)));
                                        bool _2460 = _2458 && (0u == _2434);
                                        _2136 = _2458 ? (_2429 ? _2161 : _2135) : _2135;
                                        _2138 = _2458 ? (_2438 ? _2161 : _2137) : _2137;
                                        _2140 = _2458 ? (_2429 ? _2377 : _2139) : _2139;
                                        _2142 = _2458 ? (_2436 ? _2161 : _2141) : _2141;
                                        _2144 = _2458 ? (_2438 ? _2377 : _2143) : _2143;
                                        _2146 = _2458 ? (_2460 ? _2161 : _2145) : _2145;
                                        _2148 = _2458 ? (_2436 ? _2377 : _2147) : _2147;
                                        _2150 = _2458 ? (_2460 ? _2377 : _2149) : _2149;
                                        _2154 = (_2433 < (_2446)) ? _2161 : _2153;
                                        _2156 = asuint(_2393);
                                    }
                                    else
                                    {
                                        _2136 = _2135;
                                        _2138 = _2137;
                                        _2140 = _2139;
                                        _2142 = _2141;
                                        _2144 = _2143;
                                        _2146 = _2145;
                                        _2148 = _2147;
                                        _2150 = _2149;
                                        _2154 = _2153;
                                        _2156 = _2155;
                                    }
                                    bool _2477 = int(4294967295u) < int(_2186);
                                    _2134 = !_2477;
                                    if (!_2477)
                                    {
                                        uint _2132 = _2131 + 1u;
                                        uint _2130 = _2129 + 1u;
                                        if ((int(_2132) >= int(_160)) || (_2130 >= 4096u))
                                        {
                                            _7084 = _2136;
                                            _7085 = _2138;
                                            _7086 = _2140;
                                            _7087 = _2142;
                                            _7088 = _2144;
                                            _7089 = _2146;
                                            _7090 = _2148;
                                            _7091 = _2150;
                                            _7092 = _2152;
                                            _7093 = _2154;
                                            _7094 = _2156;
                                            _7095 = _2158;
                                            break;
                                        }
                                        else
                                        {
                                            _2129 = _2130;
                                            _2131 = _2132;
                                            _2133 = _2134;
                                            _2135 = _2136;
                                            _2137 = _2138;
                                            _2139 = _2140;
                                            _2141 = _2142;
                                            _2143 = _2144;
                                            _2145 = _2146;
                                            _2147 = _2148;
                                            _2149 = _2150;
                                            _2151 = _2152;
                                            _2153 = _2154;
                                            _2155 = _2156;
                                            _2157 = _2158;
                                            continue;
                                        }
                                    }
                                    _7084 = _2136;
                                    _7085 = _2138;
                                    _7086 = _2140;
                                    _7087 = _2142;
                                    _7088 = _2144;
                                    _7089 = _2146;
                                    _7090 = _2148;
                                    _7091 = _2150;
                                    _7092 = _2152;
                                    _7093 = _2154;
                                    _7094 = _2156;
                                    _7095 = _2158;
                                    break;
                                }
                                else
                                {
                                    _7084 = _2135;
                                    _7085 = _2137;
                                    _7086 = _2139;
                                    _7087 = _2141;
                                    _7088 = _2143;
                                    _7089 = _2145;
                                    _7090 = _2147;
                                    _7091 = _2149;
                                    _7092 = _2151;
                                    _7093 = _2153;
                                    _7094 = _2155;
                                    _7095 = _2157;
                                    break;
                                }
                            }
                            _2073 = _7084;
                            _2075 = _7085;
                            _2077 = _7086;
                            _2079 = _7087;
                            _2081 = _7088;
                            _2083 = _7089;
                            _2085 = _7090;
                            _2087 = _7091;
                            _2089 = _7092;
                            _2091 = _7093;
                            _2093 = _7094;
                            _2095 = _7095;
                        }
                        uint _2097 = _2096 + 1u;
                        if (_2097 == 2u)
                        {
                            break;
                        }
                        else
                        {
                            _2096 = _2097;
                            _2098 = _2073;
                            _2099 = _2075;
                            _2100 = _2077;
                            _2101 = _2079;
                            _2102 = _2081;
                            _2103 = _2083;
                            _2104 = _2085;
                            _2105 = _2087;
                            _2106 = _2089;
                            _2107 = _2091;
                            _2108 = _2093;
                            _2109 = _2095;
                            continue;
                        }
                    }
                    _2071 = _2070 + 1u;
                    if (_2071 == 2u)
                    {
                        break;
                    }
                    else
                    {
                        _2070 = _2071;
                        _2072 = _2073;
                        _2074 = _2075;
                        _2076 = _2077;
                        _2078 = _2079;
                        _2080 = _2081;
                        _2082 = _2083;
                        _2084 = _2085;
                        _2086 = _2087;
                        _2088 = _2089;
                        _2090 = _2091;
                        _2092 = _2093;
                        _2094 = _2095;
                        continue;
                    }
                }
                bool _2484 = 0.0f == asfloat(_2093);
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
                if (_2484)
                {
                    float _2486 = 0.5f - _2052;
                    uint _2488 = uint(int(_2052));
                    float _2490 = _2486 + floor(_2052);
                    uint _2491 = uint(int(_2044));
                    bool _2492 = uint(_2113 == 4294967295u) != 1u;
                    uint _2849;
                    uint _2850;
                    uint _2851;
                    uint _2852;
                    uint _2853;
                    uint _2854;
                    uint _2855;
                    uint _2856;
                    uint _2857;
                    uint _2858;
                    uint _2859;
                    uint _2860;
                    if (_2492)
                    {
                        _2849 = _2073;
                        _2850 = _2075;
                        _2851 = _2077;
                        _2852 = _2079;
                        _2853 = _2081;
                        _2854 = _2083;
                        _2855 = _2085;
                        _2856 = _2087;
                        _2857 = _2089;
                        _2858 = _2091;
                        _2859 = 0u;
                        _2860 = _2095;
                    }
                    else
                    {
                        float _2494 = 0.5f - _2044;
                        float _2499 = _2494 + floor(_2044);
                        uint _2505 = (((0.0f > _2499) ? 4294967295u : 0u) + _2491) + uint(0.0f < _2499);
                        uint _2511 = (_1883 * uint(max(int(uint(min(int(_2488), int(0u)))), int(uint(min(int(uint(max(int(_2488), int(0u)))), int(_2111))))))) + uint(max(int(uint(min(int(_2505), int(0u)))), int(uint(min(int(uint(max(int(_2505), int(0u)))), int(_2110))))));
                        bool _2515;
                        uint _2535;
                        uint _2541;
                        uint _2519;
                        uint _2521;
                        uint _2523;
                        uint _2525;
                        uint _2527;
                        uint _2529;
                        uint _2531;
                        uint _2533;
                        uint _2537;
                        uint _2539;
                        uint _7072;
                        uint _7073;
                        uint _7074;
                        uint _7075;
                        uint _7076;
                        uint _7077;
                        uint _7078;
                        uint _7079;
                        uint _7080;
                        uint _7081;
                        uint _7082;
                        uint _7083;
                        uint _2512 = 0u;
                        bool _2514 = _2484;
                        uint _2516 = 0u;
                        uint _2518 = _2073;
                        uint _2520 = _2075;
                        uint _2522 = _2077;
                        uint _2524 = _2079;
                        uint _2526 = _2081;
                        uint _2528 = _2083;
                        uint _2530 = _2085;
                        uint _2532 = _2087;
                        uint _2534 = _2089;
                        uint _2536 = _2091;
                        uint _2538 = 0u;
                        uint _2540 = _2095;
                        uint _2544;
                        uint _2545;
                        for (;;)
                        {
                            _2544 = ((_1883 * _2516) * _1885) + _2511;
                            _2545 = _2544 * 12u;
                            uint _2553;
                            if (_2064)
                            {
                                _2553 = _2066;
                            }
                            else
                            {
                                uint _2546 = min(_2063, 2097151u);
                                _2553 = view_shifts.Load(((_2546) << 2u));
                            }
                            uint _2554 = _2545 + _2553;
                            uint _2557 = ((_2554 < _2553) ? _2545 : _2554) >> 2u;
                            float3 _2567 = asfloat(heap_ByteAddressBuffer(_2067).Load3(((_2557) << 2u)));
                            uint _2569 = asuint(_2567.x);
                            float _2570 = _2567.y;
                            uint _2572 = asuint(_2567.z);
                            if (_2514 && (!(0.0f > _2570)))
                            {
                                uint _2577 = 13u & 31u;
                                float _2592 = mad(0.007843137718737125396728515625f, float((_2572 >> 8u) & 255u), -1.0f);
                                float _2593 = mad(0.007843137718737125396728515625f, float(_2572 & 255u), -1.0f);
                                float _2594 = mad(0.007843137718737125396728515625f, float((_2572 >> 16u) & 255u), -1.0f);
                                float _2595 = 0.5f + float(spvBitfieldUExtract(_2569, _2577, min((13u & 31u), (32u - _2577))));
                                float _2596 = 0.5f + float(8191u & _2569);
                                float _2597 = _2592 * _2592;
                                float _2599 = _126 * _2595;
                                float _2604 = _2599;
                                float _2605 = _125 * _2596;
                                float _2610 = _2605;
                                float _2613 = mad(_2604, -2.0f, 1.0f);
                                float _2614 = mad(_2610, 2.0f, -1.0f);
                                float _2616 = (-0.0f) - _2052;
                                float _2620 = rsqrt(mad(_2594, _2594, mad(_2593, _2593, _2597)));
                                float _2622 = (-0.0f) - _2044;
                                float _2624 = mad(_440, _2614, mad(_2613, _441, _442));
                                float _2625 = mad(_421, _2614, mad(_422, _2613, _423));
                                float _2626 = abs(mad(float(_1885), _2604, _2616));
                                float _2627 = _2626 * _2626;
                                float _2628 = mad(_400, _2614, mad(_401, _2613, _420));
                                float _2629 = _2624 * _2570;
                                float _2631 = abs(_2570);
                                float _2635 = _2625 * _2570;
                                float _2640 = _2620 * _2592;
                                float _2641 = abs(_2620);
                                float _2645 = _2640;
                                float _2646 = _2628 * _2570;
                                float _2651 = _2620 * _2593;
                                float _2657 = abs(mad(float(_1883), _2610, _2622));
                                float _2658 = mad(_2657, _2657, _2627);
                                float _2659 = _2645 * _1819;
                                float _2664 = _2594 * _2620;
                                float _2669 = _2570 - _681;
                                float _2671 = (-2.8853900432586669921875f) * _2658;
                                float _2683 = exp2(_2671);
                                float _2684 = mad(_2664, _1825, mad(_2651, _1813, _2659));
                                float _2686 = abs(mad(_2646, _1813, mad(_2635, _1819, mad(_2629, _1825, _1996))));
                                float _2687 = _2686 * _2022;
                                float _2691 = _2687;
                                float _2695 = ((asuint(_2684) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2684);
                                uint _2696 = asuint(_2695);
                                float _2697 = _2691 * _2691;
                                float _2698 = 1.0f / ((((925353388u | _682) & 2147483647u) == 0u) ? asfloat(925353388u & _682) : max(9.9999997473787516355514526367188e-06f, _681));
                                float _2699 = abs(_2669);
                                float _2700 = _2699 + 1.0f;
                                float _2701 = _2695 * _2695;
                                float _2702 = (-500000.0f) * _2697;
                                float _2705 = 1.0f / _2700;
                                float _2706 = _2701 * _2683;
                                float _2711 = _2706;
                                float _2712 = _2699 * _2698;
                                float _2718 = exp2(_2702);
                                float _2725 = (((1056964608u | _2696) & 2147483647u) == 0u) ? asfloat(1056964608u & _2696) : max(0.5f, _2695);
                                float _2726 = (-0.0f) - (_2712);
                                float _2727 = 1.33333337306976318359375f * _2726;
                                float _2730 = (_2727) + 1.0f;
                                float _2731 = clamp(_2730, 0.0f, 1.0f);
                                float _2732 = _2711 * _2718;
                                float _2737 = _2732;
                                float _2738 = _2725 * _2705;
                                float _2743 = _2738;
                                uint _2744 = asuint(_2743);
                                float _2745 = _2737 * _2731;
                                float _2750 = _2745;
                                uint _2751 = asuint(_2750);
                                float _2752 = asfloat(_2540);
                                _2541 = asuint((((_2744 | _2540) & 2147483647u) == 0u) ? asfloat(_2744 & _2540) : max(_2743, _2752));
                                _2535 = (_2743 > _2752) ? _2544 : _2534;
                                if (0.0f < _2750)
                                {
                                    bool _2765 = asfloat(_2530) < asfloat(_2532);
                                    float _2767 = _2750 + asfloat(_2538);
                                    uint _2771 = (((_2544 + _1936) & 16777215u) * 12616645u) + 1013904223u;
                                    float _2773 = 1.0f / _2767;
                                    uint _2778 = ((((_2771 >> 12u) ^ _2771) & 16777215u) * 12616645u) + 1289706101u;
                                    bool _2784 = asfloat(_2526) < asfloat(_2765 ? _2530 : _2532);
                                    uint _2787 = ((((_2778 >> 12u) ^ _2778) & 16777215u) * 12616645u) + 1640531513u;
                                    uint _2788 = _2784 ? 2u : uint(_2765);
                                    float _2794 = float((16777215u & _2787) ^ (_2787 >> 12u));
                                    bool _2798 = asfloat(_2522) < asfloat(_2784 ? _2526 : ((1u == _2788) ? _2530 : _2532));
                                    float _2799 = 5.9604644775390625e-08f * _2794;
                                    float _2801 = _2799;
                                    uint _2802 = _2798 ? 3u : _2788;
                                    float _2803 = 1.0f / _2750;
                                    bool _2804 = 1u == _2802;
                                    float _2805 = log2(_2801);
                                    bool _2806 = 2u == _2802;
                                    float _2808 = _2805 * _2803;
                                    float _2814 = _2750 * _2773;
                                    bool _2826 = exp2(_2808) > asfloat(_2798 ? _2522 : (_2806 ? _2526 : (_2804 ? _2530 : _2532)));
                                    bool _2828 = _2826 && (0u == _2802);
                                    _2519 = _2826 ? (_2798 ? _2544 : _2518) : _2518;
                                    _2521 = _2826 ? (_2806 ? _2544 : _2520) : _2520;
                                    _2523 = _2826 ? (_2798 ? _2751 : _2522) : _2522;
                                    _2525 = _2826 ? (_2804 ? _2544 : _2524) : _2524;
                                    _2527 = _2826 ? (_2806 ? _2751 : _2526) : _2526;
                                    _2529 = _2826 ? (_2828 ? _2544 : _2528) : _2528;
                                    _2531 = _2826 ? (_2804 ? _2751 : _2530) : _2530;
                                    _2533 = _2826 ? (_2828 ? _2751 : _2532) : _2532;
                                    _2537 = (_2801 < (_2814)) ? _2544 : _2536;
                                    _2539 = asuint(_2767);
                                }
                                else
                                {
                                    _2519 = _2518;
                                    _2521 = _2520;
                                    _2523 = _2522;
                                    _2525 = _2524;
                                    _2527 = _2526;
                                    _2529 = _2528;
                                    _2531 = _2530;
                                    _2533 = _2532;
                                    _2537 = _2536;
                                    _2539 = _2538;
                                }
                                bool _2845 = int(4294967295u) < int(_2569);
                                _2515 = !_2845;
                                if (!_2845)
                                {
                                    uint _2517 = _2516 + 1u;
                                    uint _2513 = _2512 + 1u;
                                    if ((int(_2517) >= int(_160)) || (_2513 >= 4096u))
                                    {
                                        _7072 = _2519;
                                        _7073 = _2521;
                                        _7074 = _2523;
                                        _7075 = _2525;
                                        _7076 = _2527;
                                        _7077 = _2529;
                                        _7078 = _2531;
                                        _7079 = _2533;
                                        _7080 = _2535;
                                        _7081 = _2537;
                                        _7082 = _2539;
                                        _7083 = _2541;
                                        break;
                                    }
                                    else
                                    {
                                        _2512 = _2513;
                                        _2514 = _2515;
                                        _2516 = _2517;
                                        _2518 = _2519;
                                        _2520 = _2521;
                                        _2522 = _2523;
                                        _2524 = _2525;
                                        _2526 = _2527;
                                        _2528 = _2529;
                                        _2530 = _2531;
                                        _2532 = _2533;
                                        _2534 = _2535;
                                        _2536 = _2537;
                                        _2538 = _2539;
                                        _2540 = _2541;
                                        continue;
                                    }
                                }
                                _7072 = _2519;
                                _7073 = _2521;
                                _7074 = _2523;
                                _7075 = _2525;
                                _7076 = _2527;
                                _7077 = _2529;
                                _7078 = _2531;
                                _7079 = _2533;
                                _7080 = _2535;
                                _7081 = _2537;
                                _7082 = _2539;
                                _7083 = _2541;
                                break;
                            }
                            else
                            {
                                _7072 = _2518;
                                _7073 = _2520;
                                _7074 = _2522;
                                _7075 = _2524;
                                _7076 = _2526;
                                _7077 = _2528;
                                _7078 = _2530;
                                _7079 = _2532;
                                _7080 = _2534;
                                _7081 = _2536;
                                _7082 = _2538;
                                _7083 = _2540;
                                break;
                            }
                        }
                        _2849 = _7072;
                        _2850 = _7073;
                        _2851 = _7074;
                        _2852 = _7075;
                        _2853 = _7076;
                        _2854 = _7077;
                        _2855 = _7078;
                        _2856 = _7079;
                        _2857 = _7080;
                        _2858 = _7081;
                        _2859 = _7082;
                        _2860 = _7083;
                    }
                    bool _2862 = 0.0f == asfloat(_2859);
                    uint _7041;
                    uint _7044;
                    uint _7047;
                    uint _7050;
                    uint _7053;
                    uint _7056;
                    uint _7059;
                    uint _7062;
                    uint _7065;
                    uint _7068;
                    uint _7071;
                    if (_2862)
                    {
                        uint _7040;
                        uint _7043;
                        uint _7046;
                        uint _7049;
                        uint _7052;
                        uint _7055;
                        uint _7058;
                        uint _7061;
                        uint _7064;
                        uint _7067;
                        uint _7070;
                        if (_2492)
                        {
                            _7040 = _2849;
                            _7043 = _2850;
                            _7046 = _2851;
                            _7049 = _2852;
                            _7052 = _2853;
                            _7055 = _2854;
                            _7058 = _2855;
                            _7061 = _2856;
                            _7064 = _2857;
                            _7067 = _2858;
                            _7070 = _2859;
                        }
                        else
                        {
                            uint _2872 = (((0.0f > _2490) ? 4294967295u : 0u) + _2488) + uint(0.0f < _2490);
                            uint _2878 = (_1883 * uint(max(int(uint(min(int(_2872), int(0u)))), int(uint(min(int(uint(max(int(_2872), int(0u)))), int(_2111))))))) + uint(max(int(uint(min(int(_2491), int(0u)))), int(uint(min(int(uint(max(int(_2491), int(0u)))), int(_2110))))));
                            bool _2882;
                            uint _2902;
                            uint _2908;
                            uint _2886;
                            uint _2888;
                            uint _2890;
                            uint _2892;
                            uint _2894;
                            uint _2896;
                            uint _2898;
                            uint _2900;
                            uint _2904;
                            uint _2906;
                            uint _7039;
                            uint _7042;
                            uint _7045;
                            uint _7048;
                            uint _7051;
                            uint _7054;
                            uint _7057;
                            uint _7060;
                            uint _7063;
                            uint _7066;
                            uint _7069;
                            uint _2879 = 0u;
                            bool _2881 = _2862;
                            uint _2883 = 0u;
                            uint _2885 = _2849;
                            uint _2887 = _2850;
                            uint _2889 = _2851;
                            uint _2891 = _2852;
                            uint _2893 = _2853;
                            uint _2895 = _2854;
                            uint _2897 = _2855;
                            uint _2899 = _2856;
                            uint _2901 = _2857;
                            uint _2903 = _2858;
                            uint _2905 = 0u;
                            uint _2907 = _2860;
                            uint _2911;
                            uint _2912;
                            for (;;)
                            {
                                _2911 = ((_1883 * _2883) * _1885) + _2878;
                                _2912 = _2911 * 12u;
                                uint _2920;
                                if (_2064)
                                {
                                    _2920 = _2066;
                                }
                                else
                                {
                                    uint _2913 = min(_2063, 2097151u);
                                    _2920 = view_shifts.Load(((_2913) << 2u));
                                }
                                uint _2921 = _2912 + _2920;
                                uint _2924 = ((_2921 < _2920) ? _2912 : _2921) >> 2u;
                                float3 _2934 = asfloat(heap_ByteAddressBuffer(_2067).Load3(((_2924) << 2u)));
                                uint _2936 = asuint(_2934.x);
                                float _2937 = _2934.y;
                                uint _2939 = asuint(_2934.z);
                                if (_2881 && (!(0.0f > _2937)))
                                {
                                    uint _2944 = 13u & 31u;
                                    float _2959 = mad(0.007843137718737125396728515625f, float((_2939 >> 8u) & 255u), -1.0f);
                                    float _2960 = mad(0.007843137718737125396728515625f, float(_2939 & 255u), -1.0f);
                                    float _2961 = mad(0.007843137718737125396728515625f, float((_2939 >> 16u) & 255u), -1.0f);
                                    float _2962 = 0.5f + float(spvBitfieldUExtract(_2936, _2944, min((13u & 31u), (32u - _2944))));
                                    float _2963 = 0.5f + float(8191u & _2936);
                                    float _2964 = _2959 * _2959;
                                    float _2966 = _126 * _2962;
                                    float _2971 = _2966;
                                    float _2972 = _125 * _2963;
                                    float _2977 = _2972;
                                    float _2980 = mad(_2971, -2.0f, 1.0f);
                                    float _2981 = mad(_2977, 2.0f, -1.0f);
                                    float _2983 = (-0.0f) - _2052;
                                    float _2987 = rsqrt(mad(_2961, _2961, mad(_2960, _2960, _2964)));
                                    float _2989 = (-0.0f) - _2044;
                                    float _2991 = mad(_440, _2981, mad(_2980, _441, _442));
                                    float _2992 = mad(_421, _2981, mad(_422, _2980, _423));
                                    float _2993 = abs(mad(float(_1885), _2971, _2983));
                                    float _2994 = _2993 * _2993;
                                    float _2995 = mad(_400, _2981, mad(_401, _2980, _420));
                                    float _2996 = _2991 * _2937;
                                    float _2998 = abs(_2937);
                                    float _3002 = _2992 * _2937;
                                    float _3007 = _2987 * _2959;
                                    float _3008 = abs(_2987);
                                    float _3012 = _3007;
                                    float _3013 = _2995 * _2937;
                                    float _3018 = _2987 * _2960;
                                    float _3024 = abs(mad(float(_1883), _2977, _2989));
                                    float _3025 = mad(_3024, _3024, _2994);
                                    float _3026 = _3012 * _1819;
                                    float _3031 = _2961 * _2987;
                                    float _3036 = _2937 - _681;
                                    float _3038 = (-2.8853900432586669921875f) * _3025;
                                    float _3050 = exp2(_3038);
                                    float _3051 = mad(_3031, _1825, mad(_3018, _1813, _3026));
                                    float _3053 = abs(mad(_3013, _1813, mad(_3002, _1819, mad(_2996, _1825, _1996))));
                                    float _3054 = _3053 * _2022;
                                    float _3058 = _3054;
                                    float _3062 = ((asuint(_3051) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3051);
                                    uint _3063 = asuint(_3062);
                                    float _3064 = _3058 * _3058;
                                    float _3065 = 1.0f / ((((925353388u | _682) & 2147483647u) == 0u) ? asfloat(925353388u & _682) : max(9.9999997473787516355514526367188e-06f, _681));
                                    float _3066 = abs(_3036);
                                    float _3067 = _3066 + 1.0f;
                                    float _3068 = _3062 * _3062;
                                    float _3069 = (-500000.0f) * _3064;
                                    float _3072 = 1.0f / _3067;
                                    float _3073 = _3068 * _3050;
                                    float _3078 = _3073;
                                    float _3079 = _3066 * _3065;
                                    float _3085 = exp2(_3069);
                                    float _3092 = (((1056964608u | _3063) & 2147483647u) == 0u) ? asfloat(1056964608u & _3063) : max(0.5f, _3062);
                                    float _3093 = (-0.0f) - (_3079);
                                    float _3094 = 1.33333337306976318359375f * _3093;
                                    float _3097 = (_3094) + 1.0f;
                                    float _3098 = clamp(_3097, 0.0f, 1.0f);
                                    float _3099 = _3078 * _3085;
                                    float _3104 = _3099;
                                    float _3105 = _3092 * _3072;
                                    float _3110 = _3105;
                                    uint _3111 = asuint(_3110);
                                    float _3112 = _3104 * _3098;
                                    float _3117 = _3112;
                                    uint _3118 = asuint(_3117);
                                    float _3119 = asfloat(_2907);
                                    _2908 = asuint((((_3111 | _2907) & 2147483647u) == 0u) ? asfloat(_3111 & _2907) : max(_3110, _3119));
                                    _2902 = (_3110 > _3119) ? _2911 : _2901;
                                    if (0.0f < _3117)
                                    {
                                        bool _3132 = asfloat(_2897) < asfloat(_2899);
                                        float _3134 = _3117 + asfloat(_2905);
                                        uint _3138 = (((_2911 + _1936) & 16777215u) * 12616645u) + 1013904223u;
                                        uint _3144 = ((((_3138 >> 12u) ^ _3138) & 16777215u) * 12616645u) + 1289706101u;
                                        bool _3150 = asfloat(_2893) < asfloat(_3132 ? _2897 : _2899);
                                        uint _3153 = ((((_3144 >> 12u) ^ _3144) & 16777215u) * 12616645u) + 1640531513u;
                                        uint _3154 = _3150 ? 2u : uint(_3132);
                                        float _3160 = float((16777215u & _3153) ^ (_3153 >> 12u));
                                        float _3162 = 5.9604644775390625e-08f * _3160;
                                        float _3164 = _3162;
                                        bool _3167 = asfloat(_2889) < asfloat(_3150 ? _2893 : ((1u == _3154) ? _2897 : _2899));
                                        float _3168 = 1.0f / _3134;
                                        uint _3169 = _3167 ? 3u : _3154;
                                        float _3170 = 1.0f / _3117;
                                        bool _3171 = 1u == _3169;
                                        float _3172 = log2(_3164);
                                        bool _3173 = 2u == _3169;
                                        float _3175 = _3172 * _3170;
                                        float _3181 = _3117 * _3168;
                                        bool _3193 = exp2(_3175) > asfloat(_3167 ? _2889 : (_3173 ? _2893 : (_3171 ? _2897 : _2899)));
                                        bool _3195 = _3193 && (0u == _3169);
                                        _2886 = _3193 ? (_3167 ? _2911 : _2885) : _2885;
                                        _2888 = _3193 ? (_3173 ? _2911 : _2887) : _2887;
                                        _2890 = _3193 ? (_3167 ? _3118 : _2889) : _2889;
                                        _2892 = _3193 ? (_3171 ? _2911 : _2891) : _2891;
                                        _2894 = _3193 ? (_3173 ? _3118 : _2893) : _2893;
                                        _2896 = _3193 ? (_3195 ? _2911 : _2895) : _2895;
                                        _2898 = _3193 ? (_3171 ? _3118 : _2897) : _2897;
                                        _2900 = _3193 ? (_3195 ? _3118 : _2899) : _2899;
                                        _2904 = (_3164 < (_3181)) ? _2911 : _2903;
                                        _2906 = asuint(_3134);
                                    }
                                    else
                                    {
                                        _2886 = _2885;
                                        _2888 = _2887;
                                        _2890 = _2889;
                                        _2892 = _2891;
                                        _2894 = _2893;
                                        _2896 = _2895;
                                        _2898 = _2897;
                                        _2900 = _2899;
                                        _2904 = _2903;
                                        _2906 = _2905;
                                    }
                                    bool _3212 = int(4294967295u) < int(_2936);
                                    _2882 = !_3212;
                                    if (!_3212)
                                    {
                                        uint _2884 = _2883 + 1u;
                                        uint _2880 = _2879 + 1u;
                                        if ((int(_2884) >= int(_160)) || (_2880 >= 4096u))
                                        {
                                            _7039 = _2886;
                                            _7042 = _2888;
                                            _7045 = _2890;
                                            _7048 = _2892;
                                            _7051 = _2894;
                                            _7054 = _2896;
                                            _7057 = _2898;
                                            _7060 = _2900;
                                            _7063 = _2902;
                                            _7066 = _2904;
                                            _7069 = _2906;
                                            break;
                                        }
                                        else
                                        {
                                            _2879 = _2880;
                                            _2881 = _2882;
                                            _2883 = _2884;
                                            _2885 = _2886;
                                            _2887 = _2888;
                                            _2889 = _2890;
                                            _2891 = _2892;
                                            _2893 = _2894;
                                            _2895 = _2896;
                                            _2897 = _2898;
                                            _2899 = _2900;
                                            _2901 = _2902;
                                            _2903 = _2904;
                                            _2905 = _2906;
                                            _2907 = _2908;
                                            continue;
                                        }
                                    }
                                    _7039 = _2886;
                                    _7042 = _2888;
                                    _7045 = _2890;
                                    _7048 = _2892;
                                    _7051 = _2894;
                                    _7054 = _2896;
                                    _7057 = _2898;
                                    _7060 = _2900;
                                    _7063 = _2902;
                                    _7066 = _2904;
                                    _7069 = _2906;
                                    break;
                                }
                                else
                                {
                                    _7039 = _2885;
                                    _7042 = _2887;
                                    _7045 = _2889;
                                    _7048 = _2891;
                                    _7051 = _2893;
                                    _7054 = _2895;
                                    _7057 = _2897;
                                    _7060 = _2899;
                                    _7063 = _2901;
                                    _7066 = _2903;
                                    _7069 = _2905;
                                    break;
                                }
                            }
                            _7040 = _7039;
                            _7043 = _7042;
                            _7046 = _7045;
                            _7049 = _7048;
                            _7052 = _7051;
                            _7055 = _7054;
                            _7058 = _7057;
                            _7061 = _7060;
                            _7064 = _7063;
                            _7067 = _7066;
                            _7070 = _7069;
                        }
                        _7041 = _7040;
                        _7044 = _7043;
                        _7047 = _7046;
                        _7050 = _7049;
                        _7053 = _7052;
                        _7056 = _7055;
                        _7059 = _7058;
                        _7062 = _7061;
                        _7065 = _7064;
                        _7068 = _7067;
                        _7071 = _7070;
                    }
                    else
                    {
                        _7041 = _2849;
                        _7044 = _2850;
                        _7047 = _2851;
                        _7050 = _2852;
                        _7053 = _2853;
                        _7056 = _2854;
                        _7059 = _2855;
                        _7062 = _2856;
                        _7065 = _2857;
                        _7068 = _2858;
                        _7071 = _2859;
                    }
                    _3216 = _7041;
                    _3217 = _7044;
                    _3218 = _7047;
                    _3219 = _7050;
                    _3220 = _7053;
                    _3221 = _7056;
                    _3222 = _7059;
                    _3223 = _7062;
                    _3224 = _7065;
                    _3225 = _7068;
                    _3226 = _7071;
                }
                else
                {
                    _3216 = _2073;
                    _3217 = _2075;
                    _3218 = _2077;
                    _3219 = _2079;
                    _3220 = _2081;
                    _3221 = _2083;
                    _3222 = _2085;
                    _3223 = _2087;
                    _3224 = _2089;
                    _3225 = _2091;
                    _3226 = _2093;
                }
                uint _3227 = 1u + _237;
                uint _3229 = 1u + _215;
                uint _3243 = min(table_lists.Load((((((_86 + 3200u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                float4 _3246 = heap_Texture2D_float4(_3243).Load(int3(uint2(_3227, _215), 0u));
                float4 _3251 = heap_Texture2D_float4(_3243).Load(int3(uint2(4294967295u + _237, _215), 0u));
                float4 _3256 = heap_Texture2D_float4(_3243).Load(int3(uint2(_237, _3229), 0u));
                float4 _3261 = heap_Texture2D_float4(_3243).Load(int3(uint2(_237, 4294967295u + _215), 0u));
                float4 _3266 = heap_Texture2D_float4(_3243).Load(int3(uint2(_237, _215), 0u));
                float _3271 = mad(_3246.y, 2.0f, -1.0f);
                float _3272 = mad(_3251.y, 2.0f, -1.0f);
                float _3273 = mad(_3246.x, 2.0f, -1.0f);
                float _3274 = mad(_3256.y, 2.0f, -1.0f);
                float _3275 = mad(_3246.z, 2.0f, -1.0f);
                float _3276 = _1819 * _3271;
                float _3281 = mad(_3251.x, 2.0f, -1.0f);
                float _3282 = _1819 * _3272;
                float _3287 = mad(_3251.z, 2.0f, -1.0f);
                float _3288 = mad(_3261.y, 2.0f, -1.0f);
                float _3290 = mad(_3256.x, 2.0f, -1.0f);
                float _3292 = _1819 * _3274;
                float _3297 = mad(_3256.z, 2.0f, -1.0f);
                float _3299 = mad(_3261.x, 2.0f, -1.0f);
                float _3302 = mad(_3261.z, 2.0f, -1.0f);
                float _3304 = _1819 * _3288;
                float _3309 = mad(_3266.y, 2.0f, -1.0f);
                float _3311 = mad(_3266.x, 2.0f, -1.0f);
                float _3315 = _3309 * _3309;
                float _3316 = mad(_3266.z, 2.0f, -1.0f);
                float _3317 = asfloat((0.0f < mad(_1825, _3275, mad(_1813, _3273, _3276))) ? 1065353216u : 0u);
                float _3323 = _3271 * _3271;
                float _3324 = 0.800000011920928955078125f * _3317;
                float _3326 = _3324;
                float _3327 = asfloat((0.0f < mad(_1825, _3287, mad(_1813, _3281, _3282))) ? 1065353216u : 0u);
                float _3333 = _3272 * _3272;
                float _3335 = 0.800000011920928955078125f * _3327;
                float _3337 = _3335;
                float _3339 = asfloat((0.0f < mad(_1825, _3297, mad(_1813, _3290, _3292))) ? 1065353216u : 0u);
                float _3343 = _3274 * _3274;
                float _3345 = asfloat((0.0f < mad(_1825, _3302, mad(_1813, _3299, _3304))) ? 1065353216u : 0u);
                float _3349 = 0.800000011920928955078125f * _3339;
                float _3351 = _3349;
                float _3355 = _3288 * _3288;
                float _3359 = 0.800000011920928955078125f * _3345;
                float _3361 = _3359;
                float _3367 = mad(_3361, _3288, mad(_3351, _3274, mad(_3337, _3272, mad(_3326, _3271, _3309))));
                float _3368 = 1.0f / mad(0.800000011920928955078125f, _3345, mad(0.800000011920928955078125f, _3339, mad(0.800000011920928955078125f, _3327, mad(0.800000011920928955078125f, _3317, 1.0f))));
                float _3371 = mad(_3361, _3299, mad(_3351, _3290, mad(_3337, _3281, mad(_3326, _3273, _3311))));
                float _3375 = mad(_3361, _3302, mad(_3351, _3297, mad(_3337, _3287, mad(_3326, _3275, _3316))));
                uint _3376 = (4294967295u != _3225) ? _3225 : _3224;
                float _3378 = _3367 * _3368;
                float _3380 = abs(_3368);
                float _3383 = _3378;
                float _3386 = _3371 * _3368;
                float _3390 = _3386;
                float _3391 = _3383 * _3383;
                float _3393 = _3375 * _3368;
                float _3397 = _3393;
                float _3399 = mad(_3361, sqrt(mad(_3302, _3302, mad(_3299, _3299, _3355))), mad(_3351, sqrt(mad(_3297, _3297, mad(_3290, _3290, _3343))), mad(_3337, sqrt(mad(_3287, _3287, mad(_3281, _3281, _3333))), mad(_3326, sqrt(mad(_3275, _3275, mad(_3273, _3273, _3323))), sqrt(mad(_3316, _3316, mad(_3311, _3311, _3315)))))));
                float _3401 = _3399 * _3368;
                float _3405 = _3401;
                float _3406 = rsqrt(mad(_3397, _3397, mad(_3390, _3390, _3391)));
                float _3407 = _3405 * _3383;
                float _3408 = abs(_3405);
                float _3412 = _3407;
                float _3413 = _3405 * _3390;
                float _3417 = _3413;
                float _3418 = _3405 * _3397;
                float _3422 = _3418;
                float _3423 = _3412 * _3406;
                float _3425 = abs(_3406);
                float _3428 = _3423;
                float _3429 = _3417 * _3406;
                float _3433 = _3429;
                float _3434 = _3422 * _3406;
                float _3438 = _3434;
                float _3439 = _3428 * _3428;
                float _3442 = sqrt(mad(_3438, _3438, mad(_3433, _3433, _3439)));
                uint _3587;
                uint _3588;
                uint _3589;
                uint _3590;
                uint _3591;
                if (1.0f > _3442)
                {
                    float2 _3452 = asfloat(uint2(_147, heap_ByteAddressBuffer(_1198).Load(((((_1197 + 80u) >> 2u) + 1u) << 2u))));
                    float _3453 = _3452.y;
                    float _3454 = 0.0500000007450580596923828125f * _3453;
                    float _3457 = _3454;
                    float _3458 = _124 * _3457;
                    float _3463 = _3458;
                    float _3465 = _3463 * _2022;
                    uint _3481;
                    if (_575)
                    {
                        _3481 = asuint(asfloat(uint2(_147, heap_ByteAddressBuffer(_141).Load(((((_140 + 224u) >> 2u) + 1u) << 2u)))).y);
                    }
                    else
                    {
                        _3481 = asuint(_3463);
                    }
                    uint _3484;
                    if (_575)
                    {
                        _3484 = _3481;
                    }
                    else
                    {
                        _3484 = asuint(_158.w);
                    }
                    float4 _3492 = asfloat(uint4(_147, _147, _147, heap_ByteAddressBuffer(_141).Load(((((_140 + 208u) >> 2u) + 3u) << 2u))));
                    float _3493 = _3492.w;
                    float _3499 = asfloat(heap_ByteAddressBuffer(_141).Load((((_140 + 224u)) & 0xFFFFFFFCu)));
                    float _3500 = log2(_3442);
                    float _3502 = asfloat(_3484) - _3499;
                    float _3503 = mad(_3502, clamp(_3465, 0.0f, 1.0f), _3499);
                    float _3504 = _3503 * _3500;
                    float _3510 = exp2(_3504);
                    uint _3527;
                    if (_1781)
                    {
                        float _3521 = asfloat(_1304);
                        float _3522 = _3521 + _3521;
                        float _3524 = asfloat(uint3(_147, _147, heap_ByteAddressBuffer(_141).Load(((((_140 + 240u) >> 2u) + 2u) << 2u)))).z - _3493;
                        _3527 = asuint(mad(_3524, clamp(_3522, 0.0f, 1.0f), _3493));
                    }
                    else
                    {
                        _3527 = asuint(_3493);
                    }
                    float _3528 = (-1.0f) + _3510;
                    float _3530 = mad(asfloat(_3527), _3528, 1.0f);
                    uint _3581;
                    uint _3582;
                    uint _3583;
                    if (0.0f < _3530)
                    {
                        float _3532 = 1.0f / _3510;
                        float _3533 = _3428 * _3532;
                        float _3535 = abs(_3532);
                        float _3539 = (-0.0f) - _3428;
                        float _3541 = _3433 * _3532;
                        float _3546 = (-0.0f) - _3433;
                        float _3548 = _3438 * _3532;
                        float _3553 = (-0.0f) - _3438;
                        float _3555 = mad(mad(_3532, _3539, _1819), _3530, _3533);
                        float _3556 = mad(mad(_3532, _3546, _1813), _3530, _3541);
                        float _3557 = mad(mad(_3532, _3553, _1825), _3530, _3548);
                        float _3558 = _3555 * _3555;
                        float _3561 = rsqrt(mad(_3557, _3557, mad(_3556, _3556, _3558)));
                        float _3562 = _3561 * _3556;
                        float _3563 = abs(_3561);
                        float _3569 = _3555 * _3561;
                        float _3575 = _3557 * _3561;
                        _3581 = asuint(_3575);
                        _3582 = asuint(_3562);
                        _3583 = asuint(_3569);
                    }
                    else
                    {
                        _3581 = _1826;
                        _3582 = _1814;
                        _3583 = _1820;
                    }
                    float _3584 = 1.0f - _3530;
                    _3587 = _3581;
                    _3588 = asuint(_3510);
                    _3589 = _3582;
                    _3590 = _3583;
                    _3591 = asuint(clamp(_3584, 0.0f, 1.0f));
                }
                else
                {
                    _3587 = _1826;
                    _3588 = asuint(_3442);
                    _3589 = _1814;
                    _3590 = _1820;
                    _3591 = 3212836864u;
                }
                float _3593 = asfloat(_3591);
                float _3594 = _3593 * _3593;
                float _3595 = (-0.0f) - _3593;
                float _3596 = mad(_3595, _3593, 1.0f);
                float _3597 = asfloat(_3587);
                float _3598 = 2.094395160675048828125f * _3597;
                float _3601 = _3598;
                float _3602 = asfloat(_3589);
                float _3603 = 2.094395160675048828125f * _3602;
                bool _3604 = _3602 == 0.0f;
                float _3605 = _3604 ? 0.0f : _3603;
                float _3606 = (-0.0f) - _3594;
                float _3607 = mad(_3606, _3593, 1.0f);
                float _3608 = _3596 + _3596;
                float _3610 = asfloat(_3590);
                float _3611 = 0.85808551311492919921875f * _3610;
                bool _3613 = _3610 == 0.0f;
                float _3614 = _3613 ? 0.0f : _3611;
                float _3615 = _3597 * _3597;
                float _3616 = 0.48860251903533935546875f * _3607;
                float _3619 = _3616;
                float _3620 = 2.094395160675048828125f * _3610;
                float _3621 = _3613 ? 0.0f : _3620;
                float _3622 = _3614 * _3597;
                float _3624 = abs(_3597);
                float _3627 = _3622;
                float _3628 = _3601 * _3619;
                float _3630 = abs(_3619);
                float _3633 = _3628;
                float _3635 = _3621 * _3619;
                float _3639 = _3635;
                float _3641 = _3605 * _3619;
                float _3645 = _3641;
                float _3646 = (-0.0f) - _3608;
                float _3647 = mad(3.0f, mad(_3606, _3594, 1.0f), _3646);
                float _3648 = 0.85808551311492919921875f * _3602;
                float _3649 = _3604 ? 0.0f : _3648;
                float _3650 = mad(_3615, 0.74312388896942138671875f, -0.24770796298980712890625f);
                float _3653 = 0.88622701168060302734375f * _3596;
                float _3656 = _3653;
                float _3657 = _3627 * _3647;
                float _3659 = abs(_3647);
                float _3662 = _3657;
                float _3663 = _3649 * _3597;
                float _3664 = abs(_3649);
                float _3667 = _3663;
                float _3668 = _3649 * _3610;
                float _3669 = abs(_3610);
                float _3672 = _3668;
                float _3673 = _3667 * _3647;
                float _3677 = _3673;
                float _3679 = _3610 * _3610;
                float _3680 = _3672 * _3647;
                float _3684 = _3680;
                float _3686 = (-0.0f) - _3679;
                float _3687 = mad(_3602, _3602, _3686);
                float _3688 = 0.429042756557464599609375f * _3687;
                float _3691 = _3688;
                float _3692 = _3691 * _3647;
                float _3696 = _3692;
                float _3698 = _3650 * _3647;
                float _3702 = _3698;
                uint _3713 = table_lists.Load((((((_86 + 1056u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                bool _3714 = int(_3713) < int(0u);
                uint _3716 = _3713 << 4u;
                uint _3717 = min((_3714 ? 606783u : _3713), 999999u);
                uint _3723;
                uint _3725;
                uint _3727;
                uint _3729;
                uint _3720 = 0u;
                uint _3722 = 0u;
                uint _3724 = 0u;
                uint _3726 = 0u;
                uint _3728 = 0u;
                uint _3730 = _3223;
                float _3732;
                bool _3733;
                for (;;)
                {
                    _3732 = asfloat(_3730);
                    _3733 = 0.0f < _3732;
                    uint _3981;
                    uint _3982;
                    uint _3983;
                    uint _3984;
                    if (_3733)
                    {
                        uint _3737 = (_3720 == 3u) ? _3216 : ((_3720 == 2u) ? _3217 : _3221);
                        uint _7035;
                        uint _7036;
                        uint _7037;
                        uint _7038;
                        if (4294967295u != _3737)
                        {
                            uint _3739 = _3737 * 56u;
                            uint _3748;
                            if (_3714)
                            {
                                _3748 = _3716;
                            }
                            else
                            {
                                uint _3741 = min(_3713, 2097151u);
                                _3748 = view_shifts.Load(((_3741) << 2u));
                            }
                            uint _3749 = _3739 + _3748;
                            uint _3752 = ((_3749 < _3748) ? _3739 : _3749) >> 2u;
                            float4 _3765 = asfloat(heap_ByteAddressBuffer(_3717).Load4(((_3752) << 2u)));
                            uint _3767 = asuint(_3765.x);
                            uint _3769 = asuint(_3765.y);
                            uint _3771 = asuint(_3765.z);
                            uint _3773 = asuint(_3765.w);
                            uint _3774 = _3739 + 16u;
                            uint _3775 = _3774 + _3748;
                            uint _3778 = ((_3775 < _3748) ? _3774 : _3775) >> 2u;
                            float4 _3791 = asfloat(heap_ByteAddressBuffer(_3717).Load4(((_3778) << 2u)));
                            uint _3793 = asuint(_3791.x);
                            uint _3795 = asuint(_3791.y);
                            uint _3797 = asuint(_3791.z);
                            uint _3799 = asuint(_3791.w);
                            float _3801 = _3732 + asfloat(_3722);
                            uint _3851 = _3739 + 48u;
                            uint _3852 = _3851 + _3748;
                            uint _3855 = ((_3852 < _3748) ? _3851 : _3852) >> 2u;
                            float2 _3862 = asfloat(heap_ByteAddressBuffer(_3717).Load2(((_3855) << 2u)));
                            uint _3864 = asuint(_3862.x);
                            uint _3875 = _3739 + 32u;
                            uint _3876 = _3875 + _3748;
                            uint _3879 = ((_3876 < _3748) ? _3875 : _3876) >> 2u;
                            float4 _3892 = asfloat(heap_ByteAddressBuffer(_3717).Load4(((_3879) << 2u)));
                            uint _3894 = asuint(_3892.x);
                            uint _3896 = asuint(_3892.y);
                            uint _3898 = asuint(_3892.z);
                            uint _3900 = asuint(_3892.w);
                            float _3927 = mad(spvUnpackHalf2x16(_3864).x, _3702, mad(spvUnpackHalf2x16(_3898).x, _3684, mad(spvUnpackHalf2x16(_3894).x, _3662, mad(spvUnpackHalf2x16(_3799 >> 16u).x, _3696, mad(spvUnpackHalf2x16(_3797).x, _3677, mad(spvUnpackHalf2x16(_3793).x, _3633, mad(spvUnpackHalf2x16(_3771).x, _3639, mad(spvUnpackHalf2x16(_3769 >> 16u).x, _3645, mad(spvUnpackHalf2x16(_3767).x, _3656, 0.0f)))))))));
                            float _3936 = mad(spvUnpackHalf2x16(_3864 >> 16u).x, _3702, mad(spvUnpackHalf2x16(_3898 >> 16u).x, _3684, mad(spvUnpackHalf2x16(_3896 >> 16u).x, _3696, mad(spvUnpackHalf2x16(_3894 >> 16u).x, _3662, mad(spvUnpackHalf2x16(_3797 >> 16u).x, _3677, mad(spvUnpackHalf2x16(_3793 >> 16u).x, _3633, mad(spvUnpackHalf2x16(_3773 >> 16u).x, _3645, mad(spvUnpackHalf2x16(_3771 >> 16u).x, _3639, mad(spvUnpackHalf2x16(_3767 >> 16u).x, _3656, 0.0f)))))))));
                            float _3941 = ((asuint(_3927) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3927);
                            float _3945 = mad(spvUnpackHalf2x16(asuint(_3862.y)).x, _3702, mad(spvUnpackHalf2x16(_3900 >> 16u).x, _3696, mad(spvUnpackHalf2x16(_3900).x, _3684, mad(spvUnpackHalf2x16(_3896).x, _3662, mad(spvUnpackHalf2x16(_3799).x, _3677, mad(spvUnpackHalf2x16(_3795 >> 16u).x, _3645, mad(spvUnpackHalf2x16(_3795).x, _3633, mad(spvUnpackHalf2x16(_3773).x, _3639, mad(spvUnpackHalf2x16(_3769).x, _3656, 0.0f)))))))));
                            float _3950 = ((asuint(_3936) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3936);
                            float _3958 = ((asuint(_3945) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3945);
                            _7035 = asuint(_3801);
                            _7036 = asuint(mad(asfloat((1.0f < _3958) ? asuint(sqrt(_3958)) : asuint(_3958)), _3732, asfloat(_3724)));
                            _7037 = asuint(mad(asfloat((1.0f < _3950) ? asuint(sqrt(_3950)) : asuint(_3950)), _3732, asfloat(_3726)));
                            _7038 = asuint(mad(asfloat((1.0f < _3941) ? asuint(sqrt(_3941)) : asuint(_3941)), _3732, asfloat(_3728)));
                        }
                        else
                        {
                            _7035 = _3722;
                            _7036 = _3724;
                            _7037 = _3726;
                            _7038 = _3728;
                        }
                        _3981 = _7035;
                        _3982 = _7036;
                        _3983 = _7037;
                        _3984 = _7038;
                    }
                    else
                    {
                        _3981 = _3722;
                        _3982 = _3724;
                        _3983 = _3726;
                        _3984 = _3728;
                    }
                    uint _3985 = _3720 + 1u;
                    bool _3986 = _3985 == 2u;
                    bool _3987 = _3985 == 3u;
                    float _3990 = asfloat(_3987 ? _3218 : (_3986 ? _3220 : _3222));
                    if (0.0f < _3990)
                    {
                        uint _3993 = _3987 ? _3216 : (_3986 ? _3217 : _3219);
                        uint _7031;
                        uint _7032;
                        uint _7033;
                        uint _7034;
                        if (4294967295u != _3993)
                        {
                            uint _3995 = _3993 * 56u;
                            uint _4003;
                            if (_3714)
                            {
                                _4003 = _3716;
                            }
                            else
                            {
                                uint _3996 = min(_3713, 2097151u);
                                _4003 = view_shifts.Load(((_3996) << 2u));
                            }
                            uint _4004 = _3995 + _4003;
                            uint _4007 = ((_4004 < _4003) ? _3995 : _4004) >> 2u;
                            float4 _4020 = asfloat(heap_ByteAddressBuffer(_3717).Load4(((_4007) << 2u)));
                            uint _4022 = asuint(_4020.x);
                            uint _4024 = asuint(_4020.y);
                            uint _4026 = asuint(_4020.z);
                            uint _4028 = asuint(_4020.w);
                            uint _4029 = _3995 + 16u;
                            uint _4030 = _4029 + _4003;
                            uint _4033 = ((_4030 < _4003) ? _4029 : _4030) >> 2u;
                            float4 _4046 = asfloat(heap_ByteAddressBuffer(_3717).Load4(((_4033) << 2u)));
                            uint _4048 = asuint(_4046.x);
                            uint _4050 = asuint(_4046.y);
                            uint _4052 = asuint(_4046.z);
                            uint _4054 = asuint(_4046.w);
                            float _4056 = _3990 + asfloat(_3981);
                            uint _4106 = _3995 + 48u;
                            uint _4107 = _4106 + _4003;
                            uint _4110 = ((_4107 < _4003) ? _4106 : _4107) >> 2u;
                            float2 _4117 = asfloat(heap_ByteAddressBuffer(_3717).Load2(((_4110) << 2u)));
                            uint _4119 = asuint(_4117.x);
                            uint _4130 = _3995 + 32u;
                            uint _4131 = _4130 + _4003;
                            uint _4134 = ((_4131 < _4003) ? _4130 : _4131) >> 2u;
                            float4 _4147 = asfloat(heap_ByteAddressBuffer(_3717).Load4(((_4134) << 2u)));
                            uint _4149 = asuint(_4147.x);
                            uint _4151 = asuint(_4147.y);
                            uint _4153 = asuint(_4147.z);
                            uint _4155 = asuint(_4147.w);
                            float _4182 = mad(spvUnpackHalf2x16(_4119).x, _3702, mad(spvUnpackHalf2x16(_4153).x, _3684, mad(spvUnpackHalf2x16(_4149).x, _3662, mad(spvUnpackHalf2x16(_4054 >> 16u).x, _3696, mad(spvUnpackHalf2x16(_4052).x, _3677, mad(spvUnpackHalf2x16(_4048).x, _3633, mad(spvUnpackHalf2x16(_4026).x, _3639, mad(spvUnpackHalf2x16(_4024 >> 16u).x, _3645, mad(spvUnpackHalf2x16(_4022).x, _3656, 0.0f)))))))));
                            float _4191 = mad(spvUnpackHalf2x16(_4119 >> 16u).x, _3702, mad(spvUnpackHalf2x16(_4153 >> 16u).x, _3684, mad(spvUnpackHalf2x16(_4151 >> 16u).x, _3696, mad(spvUnpackHalf2x16(_4149 >> 16u).x, _3662, mad(spvUnpackHalf2x16(_4052 >> 16u).x, _3677, mad(spvUnpackHalf2x16(_4048 >> 16u).x, _3633, mad(spvUnpackHalf2x16(_4028 >> 16u).x, _3645, mad(spvUnpackHalf2x16(_4026 >> 16u).x, _3639, mad(spvUnpackHalf2x16(_4022 >> 16u).x, _3656, 0.0f)))))))));
                            float _4196 = ((asuint(_4182) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4182);
                            float _4200 = mad(spvUnpackHalf2x16(asuint(_4117.y)).x, _3702, mad(spvUnpackHalf2x16(_4155 >> 16u).x, _3696, mad(spvUnpackHalf2x16(_4155).x, _3684, mad(spvUnpackHalf2x16(_4151).x, _3662, mad(spvUnpackHalf2x16(_4054).x, _3677, mad(spvUnpackHalf2x16(_4050 >> 16u).x, _3645, mad(spvUnpackHalf2x16(_4050).x, _3633, mad(spvUnpackHalf2x16(_4028).x, _3639, mad(spvUnpackHalf2x16(_4024).x, _3656, 0.0f)))))))));
                            float _4205 = ((asuint(_4191) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4191);
                            float _4213 = ((asuint(_4200) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4200);
                            _7031 = asuint(_4056);
                            _7032 = asuint(mad(asfloat((1.0f < _4213) ? asuint(sqrt(_4213)) : asuint(_4213)), _3990, asfloat(_3982)));
                            _7033 = asuint(mad(asfloat((1.0f < _4205) ? asuint(sqrt(_4205)) : asuint(_4205)), _3990, asfloat(_3983)));
                            _7034 = asuint(mad(asfloat((1.0f < _4196) ? asuint(sqrt(_4196)) : asuint(_4196)), _3990, asfloat(_3984)));
                        }
                        else
                        {
                            _7031 = _3981;
                            _7032 = _3982;
                            _7033 = _3983;
                            _7034 = _3984;
                        }
                        _3723 = _7031;
                        _3725 = _7032;
                        _3727 = _7033;
                        _3729 = _7034;
                    }
                    else
                    {
                        _3723 = _3981;
                        _3725 = _3982;
                        _3727 = _3983;
                        _3729 = _3984;
                    }
                    uint _3721 = _3720 + 2u;
                    if (_3721 == 4u)
                    {
                        break;
                    }
                    else
                    {
                        _3720 = _3721;
                        _3722 = _3723;
                        _3724 = _3725;
                        _3726 = _3727;
                        _3728 = _3729;
                        _3730 = (_3721 == 3u) ? _3218 : _3220;
                        continue;
                    }
                }
                float _4238 = asfloat(_3723);
                bool _4239 = 0.0f < _4238;
                uint _4249 = table_lists.Load((((((_86 + 736u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                bool _4250 = int(_4249) < int(0u);
                uint _4252 = _4249 << 4u;
                uint _4253 = min((_4250 ? 606783u : _4249), 999999u);
                uint _4336;
                uint _4337;
                uint _4338;
                uint _4339;
                uint _4340;
                uint _4341;
                if (_4239)
                {
                    float _4256 = 1.0f / _4238;
                    uint _4264;
                    if (_4250)
                    {
                        _4264 = _4252;
                    }
                    else
                    {
                        uint _4257 = min(_4249, 2097151u);
                        _4264 = view_shifts.Load(((_4257) << 2u));
                    }
                    float _4268 = asfloat(heap_ByteAddressBuffer(_4253).Load(((_4264) & 0xFFFFFFFCu)));
                    float _4269 = asfloat(_3729);
                    float _4270 = _4269 * _4256;
                    float _4272 = abs(_4256);
                    float _4275 = _4270;
                    float _4277 = asfloat(_3727);
                    float _4278 = _4277 * _4256;
                    float _4282 = _4278;
                    float _4284 = asfloat(_3725);
                    float _4285 = _4284 * _4256;
                    float _4289 = _4285;
                    float _4291 = _4275 * _4275;
                    float _4294 = _4282 * _4282;
                    uint _4295 = asuint(_4294);
                    float _4296 = _4289 * _4289;
                    uint _4297 = asuint(_4296);
                    float _4300 = asfloat((1.0f < _4275) ? asuint(_4291) : asuint(_4275));
                    float _4301 = 0.3183098733425140380859375f * _4300;
                    float _4304 = _4301;
                    float _4307 = asfloat((1.0f < _4282) ? _4295 : asuint(_4282));
                    float _4308 = 0.3183098733425140380859375f * _4307;
                    float _4310 = _4308;
                    float _4312 = asfloat((1.0f < _4289) ? _4297 : asuint(_4289));
                    float _4313 = 0.3183098733425140380859375f * _4312;
                    float _4315 = _4313;
                    float _4317 = _4268 * _4304;
                    float _4318 = abs(_4268);
                    float _4324 = _4268 * _4310;
                    float _4330 = _4268 * _4315;
                    _4336 = asuint(_4317);
                    _4337 = asuint(_4324);
                    _4338 = asuint(_4330);
                    _4339 = asuint(_4315);
                    _4340 = _4295;
                    _4341 = _4297;
                }
                else
                {
                    _4336 = asuint(_3639);
                    _4337 = asuint(_3633);
                    _4338 = asuint(_3684);
                    _4339 = asuint(_3696);
                    _4340 = asuint(_3677);
                    _4341 = asuint(_3702);
                }
                uint _4599;
                uint _4600;
                uint _4601;
                if (_4239)
                {
                    _4599 = _4336;
                    _4600 = _4337;
                    _4601 = _4338;
                }
                else
                {
                    uint _4342 = _3376 * 56u;
                    uint _4350;
                    if (_3714)
                    {
                        _4350 = _3716;
                    }
                    else
                    {
                        uint _4343 = min(_3713, 2097151u);
                        _4350 = view_shifts.Load(((_4343) << 2u));
                    }
                    uint _4351 = _4342 + _4350;
                    uint _4354 = ((_4351 < _4350) ? _4342 : _4351) >> 2u;
                    float4 _4367 = asfloat(heap_ByteAddressBuffer(_3717).Load4(((_4354) << 2u)));
                    uint _4369 = asuint(_4367.x);
                    uint _4371 = asuint(_4367.y);
                    uint _4373 = asuint(_4367.z);
                    uint _4375 = asuint(_4367.w);
                    uint _4376 = _4342 + 16u;
                    uint _4377 = _4376 + _4350;
                    uint _4380 = ((_4377 < _4350) ? _4376 : _4377) >> 2u;
                    float4 _4393 = asfloat(heap_ByteAddressBuffer(_3717).Load4(((_4380) << 2u)));
                    uint _4395 = asuint(_4393.x);
                    uint _4397 = asuint(_4393.y);
                    uint _4399 = asuint(_4393.z);
                    uint _4401 = asuint(_4393.w);
                    uint _4402 = _4342 + 32u;
                    uint _4403 = _4402 + _4350;
                    uint _4406 = ((_4403 < _4350) ? _4402 : _4403) >> 2u;
                    float4 _4419 = asfloat(heap_ByteAddressBuffer(_3717).Load4(((_4406) << 2u)));
                    uint _4421 = asuint(_4419.x);
                    uint _4423 = asuint(_4419.y);
                    uint _4425 = asuint(_4419.z);
                    uint _4427 = asuint(_4419.w);
                    uint _4428 = _4342 + 48u;
                    uint _4429 = _4428 + _4350;
                    uint _4432 = ((_4429 < _4350) ? _4428 : _4429) >> 2u;
                    float2 _4439 = asfloat(heap_ByteAddressBuffer(_3717).Load2(((_4432) << 2u)));
                    uint _4441 = asuint(_4439.x);
                    uint _4451;
                    if (_4250)
                    {
                        _4451 = _4252;
                    }
                    else
                    {
                        uint _4444 = min(_4249, 2097151u);
                        _4451 = view_shifts.Load(((_4444) << 2u));
                    }
                    float _4455 = asfloat(heap_ByteAddressBuffer(_4253).Load(((_4451) & 0xFFFFFFFCu)));
                    float _4473 = asfloat(_4336);
                    float _4487 = asfloat(_4337);
                    float _4502 = asfloat(_4340);
                    float _4514 = asfloat(_4339);
                    float _4532 = asfloat(_4338);
                    float _4547 = asfloat(_4341);
                    float _4548 = mad(spvUnpackHalf2x16(_4441).x, _4547, mad(spvUnpackHalf2x16(_4425).x, _4532, mad(spvUnpackHalf2x16(_4421).x, _3662, mad(spvUnpackHalf2x16(_4401 >> 16u).x, _4514, mad(spvUnpackHalf2x16(_4399).x, _4502, mad(spvUnpackHalf2x16(_4395).x, _4487, mad(spvUnpackHalf2x16(_4373).x, _4473, mad(spvUnpackHalf2x16(_4371 >> 16u).x, _3645, mad(spvUnpackHalf2x16(_4369).x, _3656, 0.0f)))))))));
                    float _4553 = mad(spvUnpackHalf2x16(_4441 >> 16u).x, _4547, mad(spvUnpackHalf2x16(_4425 >> 16u).x, _4532, mad(spvUnpackHalf2x16(_4423 >> 16u).x, _4514, mad(spvUnpackHalf2x16(_4421 >> 16u).x, _3662, mad(spvUnpackHalf2x16(_4399 >> 16u).x, _4502, mad(spvUnpackHalf2x16(_4395 >> 16u).x, _4487, mad(spvUnpackHalf2x16(_4375 >> 16u).x, _3645, mad(spvUnpackHalf2x16(_4373 >> 16u).x, _4473, mad(spvUnpackHalf2x16(_4369 >> 16u).x, _3656, 0.0f)))))))));
                    float _4557 = mad(spvUnpackHalf2x16(asuint(_4439.y)).x, _4547, mad(spvUnpackHalf2x16(_4427 >> 16u).x, _4514, mad(spvUnpackHalf2x16(_4427).x, _4532, mad(spvUnpackHalf2x16(_4423).x, _3662, mad(spvUnpackHalf2x16(_4401).x, _4502, mad(spvUnpackHalf2x16(_4397 >> 16u).x, _3645, mad(spvUnpackHalf2x16(_4397).x, _4487, mad(spvUnpackHalf2x16(_4375).x, _4473, mad(spvUnpackHalf2x16(_4371).x, _3656, 0.0f)))))))));
                    float _4562 = ((asuint(_4548) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4548);
                    float _4566 = ((asuint(_4553) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4553);
                    float _4570 = ((asuint(_4557) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4557);
                    float _4571 = 0.3183098733425140380859375f * _4562;
                    float _4573 = _4571;
                    float _4574 = 0.3183098733425140380859375f * _4566;
                    float _4576 = _4574;
                    float _4577 = 0.3183098733425140380859375f * _4570;
                    float _4579 = _4577;
                    float _4580 = _4455 * _4573;
                    float _4581 = abs(_4455);
                    float _4587 = _4455 * _4576;
                    float _4593 = _4455 * _4579;
                    _4599 = asuint(_4580);
                    _4600 = asuint(_4587);
                    _4601 = asuint(_4593);
                }
                uint _4933;
                uint _4934;
                uint _4935;
                if (_1781)
                {
                    float _4602 = asfloat(_3223);
                    uint _4613 = min(table_lists.Load((((((_60 + 128u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                    uint _4663;
                    uint _4664;
                    uint _4665;
                    uint _4666;
                    if (0.0f < _4602)
                    {
                        uint _4618 = asuint(heap_Buffer_float4(_4613).Load(_3221).x);
                        uint _4621 = 9u & 31u;
                        float _4626 = float(spvBitfieldUExtract(_4618, _4621, min((9u & 31u), (32u - _4621))));
                        float _4628 = exp2(float(int((_4618 >> 27u) - 24u)));
                        float _4629 = _4628 * _4602;
                        float _4634 = _4629;
                        float _4635 = _4634 * _4626;
                        float _4636 = abs(_4634);
                        uint _4645 = 18u & 31u;
                        float _4649 = float(511u & _4618);
                        float _4650 = float(spvBitfieldUExtract(_4618, _4645, min((9u & 31u), (32u - _4645))));
                        float _4651 = _4634 * _4649;
                        float _4657 = _4634 * _4650;
                        _4663 = _3223;
                        _4664 = asuint(_4657);
                        _4665 = asuint(_4635);
                        _4666 = asuint(_4651);
                    }
                    else
                    {
                        _4663 = 0u;
                        _4664 = 0u;
                        _4665 = 0u;
                        _4666 = 0u;
                    }
                    float _4667 = asfloat(_3222);
                    uint _4708;
                    uint _4709;
                    uint _4710;
                    uint _4711;
                    uint _4712;
                    uint _4713;
                    if (0.0f < _4667)
                    {
                        uint _4671 = asuint(heap_Buffer_float4(_4613).Load(_3219).x);
                        float _4673 = _4667 + asfloat(_4663);
                        uint _4677 = 9u & 31u;
                        float _4684 = exp2(float(int((_4671 >> 27u) - 24u)));
                        float _4685 = _4684 * _4667;
                        float _4690 = _4685;
                        uint _4691 = 511u & _4671;
                        uint _4693 = 18u & 31u;
                        uint _4696 = spvBitfieldUExtract(_4671, _4693, min((9u & 31u), (32u - _4693)));
                        _4708 = _4696;
                        _4709 = _4691;
                        _4710 = asuint(_4673);
                        _4711 = asuint(mad(_4690, float(_4696), asfloat(_4664)));
                        _4712 = asuint(mad(_4690, float(spvBitfieldUExtract(_4671, _4677, min((9u & 31u), (32u - _4677)))), asfloat(_4665)));
                        _4713 = asuint(mad(_4690, float(_4691), asfloat(_4666)));
                    }
                    else
                    {
                        _4708 = _3219;
                        _4709 = _3222;
                        _4710 = _4663;
                        _4711 = _4664;
                        _4712 = _4665;
                        _4713 = _4666;
                    }
                    float _4714 = asfloat(_3220);
                    uint _4756;
                    uint _4757;
                    uint _4758;
                    uint _4759;
                    uint _4760;
                    if (0.0f < _4714)
                    {
                        uint _4718 = asuint(heap_Buffer_float4(_4613).Load(_3217).x);
                        float _4720 = _4714 + asfloat(_4710);
                        uint _4724 = 9u & 31u;
                        float _4731 = exp2(float(int((_4718 >> 27u) - 24u)));
                        float _4732 = _4731 * _4714;
                        float _4737 = _4732;
                        uint _4741 = 18u & 31u;
                        _4756 = asuint(_4737);
                        _4757 = asuint(_4720);
                        _4758 = asuint(mad(_4737, float(spvBitfieldUExtract(_4718, _4741, min((9u & 31u), (32u - _4741)))), asfloat(_4711)));
                        _4759 = asuint(mad(_4737, float(spvBitfieldUExtract(_4718, _4724, min((9u & 31u), (32u - _4724)))), asfloat(_4712)));
                        _4760 = asuint(mad(_4737, float(511u & _4718), asfloat(_4713)));
                    }
                    else
                    {
                        _4756 = _4708;
                        _4757 = _4710;
                        _4758 = _4711;
                        _4759 = _4712;
                        _4760 = _4713;
                    }
                    float _4761 = asfloat(_3218);
                    uint _4805;
                    uint _4806;
                    uint _4807;
                    uint _4808;
                    uint _4809;
                    uint _4810;
                    uint _4811;
                    if (0.0f < _4761)
                    {
                        uint _4765 = asuint(heap_Buffer_float4(_4613).Load(_3216).x);
                        float _4767 = _4761 + asfloat(_4757);
                        uint _4771 = 9u & 31u;
                        float _4776 = float(spvBitfieldUExtract(_4765, _4771, min((9u & 31u), (32u - _4771))));
                        float _4779 = exp2(float(int((_4765 >> 27u) - 24u)));
                        float _4780 = _4779 * _4761;
                        float _4785 = _4780;
                        uint _4788 = 18u & 31u;
                        float _4795 = float(511u & _4765);
                        float _4797 = float(spvBitfieldUExtract(_4765, _4788, min((9u & 31u), (32u - _4788))));
                        _4805 = asuint(_4797);
                        _4806 = asuint(_4795);
                        _4807 = asuint(_4776);
                        _4808 = asuint(_4767);
                        _4809 = asuint(mad(_4785, _4797, asfloat(_4758)));
                        _4810 = asuint(mad(_4785, _4776, asfloat(_4759)));
                        _4811 = asuint(mad(_4785, _4795, asfloat(_4760)));
                    }
                    else
                    {
                        _4805 = _3216;
                        _4806 = _3218;
                        _4807 = _4756;
                        _4808 = _4757;
                        _4809 = _4758;
                        _4810 = _4759;
                        _4811 = _4760;
                    }
                    float _4812 = asfloat(_4808);
                    bool _4813 = 0.0f < _4812;
                    float _4814 = 1.0f / _4812;
                    float _4816 = _4813 ? _4814 : asfloat(_4807);
                    float _4817 = asfloat(_4811);
                    float _4818 = _4817 * _4816;
                    float _4820 = abs(_4816);
                    float _4827 = asfloat(_4810);
                    float _4828 = _4827 * _4816;
                    float _4836 = asfloat(_4809);
                    float _4837 = _4836 * _4816;
                    uint _4885;
                    uint _4886;
                    uint _4887;
                    if (_4813)
                    {
                        _4885 = asuint(_4813 ? (_4818) : asfloat(_4805));
                        _4886 = asuint(_4813 ? (_4837) : asfloat(_4806));
                        _4887 = asuint(_4813 ? (_4828) : asfloat(_4709));
                    }
                    else
                    {
                        uint _4847 = asuint(heap_Buffer_float4(_4613).Load(_3376).x);
                        float _4851 = float(511u & _4847);
                        float _4853 = exp2(float(int((_4847 >> 27u) - 24u)));
                        uint _4855 = 9u & 31u;
                        uint _4860 = 18u & 31u;
                        float _4864 = float(spvBitfieldUExtract(_4847, _4855, min((9u & 31u), (32u - _4855))));
                        float _4865 = float(spvBitfieldUExtract(_4847, _4860, min((9u & 31u), (32u - _4860))));
                        float _4866 = _4851 * _4853;
                        float _4868 = abs(_4853);
                        float _4873 = _4864 * _4853;
                        float _4879 = _4865 * _4853;
                        _4885 = asuint(_4866);
                        _4886 = asuint(_4879);
                        _4887 = asuint(_4873);
                    }
                    uint _4895;
                    if (_4250)
                    {
                        _4895 = _4252;
                    }
                    else
                    {
                        uint _4888 = min(_4249, 2097151u);
                        _4895 = view_shifts.Load(((_4888) << 2u));
                    }
                    float _4899 = asfloat(heap_ByteAddressBuffer(_4253).Load(((_4895) & 0xFFFFFFFCu)));
                    float _4900 = asfloat(_4885);
                    float _4901 = asfloat(_1850);
                    float _4902 = _4900 * _4901;
                    float _4908 = asfloat(_4887);
                    float _4909 = asfloat(_1849);
                    float _4910 = _4908 * _4909;
                    float _4916 = asfloat(_4886);
                    float _4917 = asfloat(_1848);
                    float _4918 = _4916 * _4917;
                    _4933 = asuint(mad(_4899, _4902, asfloat(_4599)));
                    _4934 = asuint(mad(_4899, _4910, asfloat(_4600)));
                    _4935 = asuint(mad(_4899, _4918, asfloat(_4601)));
                }
                else
                {
                    _4933 = _4599;
                    _4934 = _4600;
                    _4935 = _4601;
                }
                uint _4943;
                if (_1514)
                {
                    _4943 = _1516;
                }
                else
                {
                    uint _4936 = min(_1513, 2097151u);
                    _4943 = view_shifts.Load(((_4936) << 2u));
                }
                uint _4944 = 1860u + _4943;
                float _4951 = asfloat(heap_ByteAddressBuffer(_1517).Load(((((_4944 < _4943) ? 1860u : _4944)) & 0xFFFFFFFCu)));
                uint _4954 = (_140 + 416u) >> 2u;
                float4 _4967 = asfloat(heap_ByteAddressBuffer(_141).Load4(((_4954) << 2u)));
                float _4984 = clamp(mad(_681, _4967.x, _4967.y), 0.0f, 1.0f);
                uint _4985 = 2016u + _4943;
                uint _4989 = ((_4985 < _4943) ? 2016u : _4985) >> 2u;
                float3 _4999 = asfloat(heap_ByteAddressBuffer(_1517).Load3(((_4989) << 2u)));
                float _5003 = clamp(mad(_681, _4967.z, _4967.w), 0.0f, 1.0f) - _4984;
                float _5004 = mad(asfloat(uint3(_147, _147, heap_ByteAddressBuffer(_141).Load(((((_140 + 464u) >> 2u) + 2u) << 2u)))).z, _5003, _4984);
                float _5006 = _5004 * _1605;
                float _5007 = abs(_5004);
                float _5011 = _5006;
                float _5013 = mad(_4999.x, _5011, asfloat(_4933));
                float _5016 = mad(_4999.y, _5011, asfloat(_4934));
                float _5019 = mad(_4999.z, _5011, asfloat(_4935));
                uint _5263;
                uint _5264;
                uint _5265;
                if (_4951 <= 0.0f)
                {
                    _5263 = asuint(_5013);
                    _5264 = asuint(_5016);
                    _5265 = asuint(_5019);
                }
                else
                {
                    uint _5023 = (_140 + 432u) >> 2u;
                    float2 _5030 = asfloat(heap_ByteAddressBuffer(_141).Load2(((_5023) << 2u)));
                    uint _5040;
                    if (_710)
                    {
                        _5040 = _712;
                    }
                    else
                    {
                        uint _5033 = min(_709, 2097151u);
                        _5040 = view_shifts.Load(((_5033) << 2u));
                    }
                    uint _5041 = 1276u + _5040;
                    uint _5045 = ((_5041 < _5040) ? 1276u : _5041) >> 2u;
                    float3 _5055 = asfloat(heap_ByteAddressBuffer(_713).Load3(((_5045) << 2u)));
                    float _5056 = _5055.x;
                    float _5057 = _5055.y;
                    float _5058 = _5055.z;
                    uint _5059 = 1868u + _4943;
                    float _5066 = asfloat(heap_ByteAddressBuffer(_1517).Load(((((_5059 < _4943) ? 1868u : _5059)) & 0xFFFFFFFCu)));
                    float4 _5074 = asfloat(uint4(_147, _147, _147, heap_ByteAddressBuffer(_335).Load(((((_334 + 2208u) >> 2u) + 3u) << 2u))));
                    float _5075 = _5074.w;
                    uint _5078 = (_334 + 2224u) >> 2u;
                    float4 _5091 = asfloat(heap_ByteAddressBuffer(_335).Load4(((_5078) << 2u)));
                    float _5096 = 0.100000001490116119384765625f - _1825;
                    float _5107 = log2(clamp(mad(_1234, _5030.x, _5030.y), 0.0f, 1.0f));
                    float _5109 = _5066 * _5107;
                    float _5115 = exp2(_5109);
                    float _5116 = 1.0f - _5115;
                    float _5117 = clamp(_5116, 0.0f, 1.0f);
                    float _5118 = _5075 * _5117;
                    float _5124 = asfloat(_3588);
                    float _5125 = _5004 * _5124;
                    float _5129 = _5125;
                    float4 _5145 = heap_Texture2D_float4(min(table_lists.Load((((((_86 + 2944u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_39, float2(mad(_5091.z, _1232, _5091.x), mad(_5091.w, _1233, _5091.y)), _5118);
                    uint _5152 = (_334 + 2256u) >> 2u;
                    float4 _5165 = asfloat(heap_ByteAddressBuffer(_335).Load4(((_5152) << 2u)));
                    float _5168 = _5165.z;
                    float _5169 = _5165.w;
                    uint _5172 = (_334 + 2880u) >> 2u;
                    float4 _5183 = asfloat(uint4(_147, heap_ByteAddressBuffer(_335).Load(((_5172 + 1u) << 2u)), heap_ByteAddressBuffer(_335).Load(((_5172 + 2u) << 2u)), heap_ByteAddressBuffer(_335).Load(((_5172 + 3u) << 2u))));
                    float _5187 = _4951 * _5129;
                    float _5192 = _5187;
                    float _5193 = 1.0f - _5096;
                    float _5195 = mad(clamp(_5193, 0.0f, 1.0f), _5115, clamp(((asuint(_5096) & 2147483647u) == 0u) ? _5096 : max(_5096, _5096), 0.0f, 1.0f));
                    float _5197 = mad(_5145.z, _5192, _5183.w);
                    float _5198 = mad(_5145.y, _5192, _5183.z);
                    float _5199 = mad(_5145.x, _5192, _5183.y);
                    float _5200 = _5058 * _5197;
                    float _5205 = _5200;
                    float _5206 = _5056 * _5199;
                    float _5211 = _5206;
                    float _5212 = _5057 * _5198;
                    float _5217 = _5212;
                    float _5218 = _5205 * _5195;
                    float _5220 = abs(_5195);
                    float _5224 = _5211 * _5195;
                    float _5229 = _5217 * _5195;
                    uint _5255;
                    if (_5168 == (-1.0f))
                    {
                        _5255 = 1065353216u;
                    }
                    else
                    {
                        float _5234 = _1233 - _5165.y;
                        float _5235 = _1232 - _5165.x;
                        float _5236 = 1.0f - _5169;
                        float _5237 = _5234 * _5234;
                        float _5240 = 1.0f / _5236;
                        float _5241 = (-0.0f) - _5169;
                        float _5242 = mad(_5168, sqrt(mad(_5235, _5235, _5237)), _5241);
                        float _5243 = _5242 * _5240;
                        float _5249 = clamp(_5243, 0.0f, 1.0f);
                        float _5250 = (-2.0f) * _5249;
                        float _5251 = _5250 + 3.0f;
                        float _5252 = _5249 * _5249;
                        _5255 = asuint(mad(_5252, _5251, 9.9999997473787516355514526367188e-05f));
                    }
                    float _5256 = asfloat(_5255);
                    _5263 = asuint(mad(_5224, _5256, _5013));
                    _5264 = asuint(mad(_5229, _5256, _5016));
                    _5265 = asuint(mad(_5218, _5256, _5019));
                }
                uint _5273;
                if (_4250)
                {
                    _5273 = _4252;
                }
                else
                {
                    uint _5266 = min(_4249, 2097151u);
                    _5273 = view_shifts.Load(((_5266) << 2u));
                }
                uint _5274 = 4u + _5273;
                float _5280 = asfloat(heap_ByteAddressBuffer(_4253).Load(((((_5274 < _5273) ? 4u : _5274)) & 0xFFFFFFFCu)));
                float _5281 = asfloat(_5263);
                float _5282 = _5281 * _1797;
                float _5287 = _5282;
                float _5288 = asfloat(_5264);
                float _5289 = _5288 * _1798;
                float _5294 = _5289;
                float _5295 = asfloat(_5265);
                float _5296 = _5295 * _1799;
                float _5301 = _5296;
                float _5303 = _5280 * _5287;
                float _5304 = abs(_5280);
                float _5308 = _5303;
                float _5310 = _5280 * _5294;
                float _5314 = _5310;
                float _5316 = _5280 * _5301;
                float _5320 = _5316;
                if (asuint(_1860.w) == 0u)
                {
                    heap_RWTexture2D_float4(_278)[uint2(_237, _215)] = float4(_5308, _5314, _5320, 0.0f);
                }
                else
                {
                    float _5322 = min(_5308, 0.0f);
                    float _5331 = ((asuint(_5308) & 2147483647u) > 2139095040u) ? min(_5322, 65408.0f) : max(_5322, min(max(_5308, 0.0f), 65408.0f));
                    uint _5332 = asuint(_5331);
                    float _5333 = min(_5314, 0.0f);
                    float _5340 = ((asuint(_5314) & 2147483647u) > 2139095040u) ? min(_5333, 65408.0f) : max(_5333, min(max(_5314, 0.0f), 65408.0f));
                    uint _5341 = asuint(_5340);
                    float _5342 = min(_5320, 0.0f);
                    float _5349 = ((asuint(_5320) & 2147483647u) > 2139095040u) ? min(_5342, 65408.0f) : max(_5342, min(max(_5320, 0.0f), 65408.0f));
                    uint _5350 = asuint(_5349);
                    float _5359 = (((931135488u | _5332) & 2147483647u) == 0u) ? asfloat(931135488u & _5332) : max(1.52587890625e-05f, _5331);
                    uint _5361 = asuint(_5359);
                    float _5367 = (((_5361 | _5341) & 2147483647u) == 0u) ? asfloat(_5361 & _5341) : max(_5359, _5340);
                    uint _5368 = asuint(_5367);
                    uint _5379 = 2139095040u & (125845504u + asuint((((_5368 | _5350) & 2147483647u) == 0u) ? asfloat(_5368 & _5350) : max(_5367, _5349)));
                    float _5380 = asfloat(_5379);
                    float _5381 = _5380 + _5340;
                    float _5383 = _5380 + _5331;
                    float _5385 = _5380 + _5349;
                    heap_RWTexture2D_float4(min(table_lists.Load((((((_60 + 480u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_237, _215)] = asfloat((((asuint(_5385) << 18u) | ((_5379 << 4u) + 268435456u)) | (asuint(_5381) << 9u)) | (511u & asuint(_5383))).xxxx;
                }
                float _5417 = asfloat(heap_ByteAddressBuffer(_141).Load((((_140 + 128u)) & 0xFFFFFFFCu)));
                float _5418 = _3602 * _3442;
                float _5420 = abs(_3442);
                float _5424 = _3597 * _3442;
                uint4 _5458 = heap_Texture2D_uint4(min(table_lists.Load((((((_60 + 256u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_237, _215), 0u));
                uint _5460 = _5458.y;
                float _5462 = _3610 * _3442;
                float _5465 = _5462;
                float _5468 = _5465 * _1819;
                float _5473 = log2(mad(-0.0039215688593685626983642578125f, float(asuint(heap_Buffer_float4(min(table_lists.Load((((((_86 + 1472u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(_3376).y)), 1.0f));
                float _5477 = mad(_5424, _1825, mad(_5418, _1813, _5468));
                float _5479 = _5417 * _5473;
                float _5485 = 1.1764705181121826171875f * _5477;
                float _5489 = clamp(_5485, 0.0f, 1.0f);
                float _5492 = exp2(_5479);
                float _5493 = 7.0f * _5489;
                float _5498 = 15.0f * _5492;
                heap_RWTexture2D_float4(min(table_lists.Load((((((_60 + 352u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_237, _215)] = float4(asfloat((uint(_5498) | ((0.0f == asfloat(_3226)) ? 128u : 0u)) | (uint(_5493) << 4u)), 0.0f, 0.0f, 0.0f);
                bool _5522 = 0u == (4u & _5460);
                uint _5532 = min(table_lists.Load((((((_60 + 384u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                uint _5545 = min(table_lists.Load((((((_86 + 2528u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                uint _5550;
                if (_5522)
                {
                    heap_RWTexture2D_float4(_5532)[uint2(_237, _215)] = 0.0f.xxxx;
                    _5550 = 0u;
                }
                else
                {
                    _5550 = _1847;
                }
                if (!_5522)
                {
                    float _5551 = 0.0199999995529651641845703125f * _681;
                    float _5554 = _5551;
                    uint _5563 = 1092616192u | asuint(_5554);
                    float _5568 = ((_5563 & 2147483647u) == 0u) ? asfloat(_5563) : min(10.0f, _5554);
                    float _5569 = 1.44269502162933349609375f * _5568;
                    float _5573 = exp2(_5569);
                    float _5574 = exp2(mad(-1.44269502162933349609375f, _5568, 0.0f));
                    float _5575 = _5573 + _5574;
                    float _5576 = _5573 - _5574;
                    float4 _5589 = heap_Texture2D_float4(min(table_lists.Load((((((_60 + 320u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_237, _215), 0u));
                    float _5591 = _5589.x;
                    float _5592 = _5589.y;
                    float _5593 = _5589.z;
                    float _5594 = _5589.w;
                    float _5595 = 1.0f / _5575;
                    float _5596 = _5576 * _5595;
                    float _5597 = clamp(_5596, 0.0f, 1.0f);
                    float _5598 = _5597 * _5597;
                    float _5600 = 255.0f * _5591;
                    float _5603 = 255.0f * _5592;
                    float _5606 = _5594 * _5594;
                    uint _5607 = asuint(_5606);
                    uint _5611 = (uint(_5603) << 8u) | uint(_5600);
                    float _5612 = 255.0f * _5593;
                    uint _5627 = 12u & 31u;
                    float _5633 = mad(0.0004884005174972116947174072265625f, float(4095u & _5611), -1.0f);
                    float _5634 = mad(0.0004884005174972116947174072265625f, float(spvBitfieldUExtract((uint(_5612) << 16u) | _5611, _5627, min((12u & 31u), (32u - _5627)))), -1.0f);
                    float _5636 = 1.0f - abs(_5633);
                    float _5639 = _5636 - abs(_5634);
                    float _5640 = (-0.0f) - _5639;
                    float _5646 = clamp(((asuint(_5640) & 2147483647u) == 0u) ? _5640 : max(_5640, _5640), 0.0f, 1.0f);
                    float _5647 = (-0.0f) - _5646;
                    float _5650 = ((0.0f <= _5634) ? _5647 : _5646) + _5634;
                    float _5652 = ((0.0f <= _5633) ? _5647 : _5646) + _5633;
                    float _5653 = _5650 * _5650;
                    float _5656 = rsqrt(mad(_5639, _5639, mad(_5652, _5652, _5653)));
                    float _5657 = _5650 * _5656;
                    float _5659 = abs(_5656);
                    float _5662 = _5657;
                    float _5663 = _5652 * _5656;
                    float _5667 = _5663;
                    float _5668 = _5656 * _5639;
                    float _5672 = _5668;
                    bool _5673 = 0u == _5550;
                    uint _5702;
                    if (_5673)
                    {
                        uint _5675 = (_140 + 224u) >> 2u;
                        float4 _5683 = asfloat(uint4(_147, _147, heap_ByteAddressBuffer(_141).Load(((_5675 + 2u) << 2u)), heap_ByteAddressBuffer(_141).Load(((_5675 + 3u) << 2u))));
                        float _5684 = _5683.z;
                        uint _5685 = asuint(_5684);
                        float _5686 = _5683.w;
                        float _5687 = _5686 * _5598;
                        float _5692 = _5687;
                        uint _5693 = asuint(_5692);
                        _5702 = asuint((((_5685 | _5693) & 2147483647u) == 0u) ? asfloat(_5685 & _5693) : max(_5684, _5692));
                    }
                    else
                    {
                        _5702 = asuint(_5598);
                    }
                    uint _5731;
                    if (_5673)
                    {
                        _5731 = _5702;
                    }
                    else
                    {
                        uint _5704 = (_140 + 240u) >> 2u;
                        float2 _5711 = asfloat(heap_ByteAddressBuffer(_141).Load2(((_5704) << 2u)));
                        float _5712 = _5711.x;
                        uint _5713 = asuint(_5712);
                        float _5714 = _5711.y;
                        float _5715 = asfloat(_5702);
                        float _5716 = _5714 * _5715;
                        float _5721 = _5716;
                        uint _5722 = asuint(_5721);
                        _5731 = asuint((((_5713 | _5722) & 2147483647u) == 0u) ? asfloat(_5713 & _5722) : max(_5712, _5721));
                    }
                    float _5733 = _1226 * _5662;
                    float _5745 = float(134217720u & (_3376 >> 5u));
                    uint _5747 = (_3376 * 12u) + 8u;
                    uint _5755;
                    if (_2064)
                    {
                        _5755 = _2066;
                    }
                    else
                    {
                        uint _5748 = min(_2063, 2097151u);
                        _5755 = view_shifts.Load(((_5748) << 2u));
                    }
                    uint _5756 = _5747 + _5755;
                    uint _5763 = heap_ByteAddressBuffer(_2067).Load(((((_5756 < _5755) ? _5747 : _5756)) & 0xFFFFFFFCu));
                    float _5765 = mad(_1230, _5672, mad(_1222, _5667, _5733)) * 2.0f;
                    float _5766 = float(2040u & (_3376 << 3u));
                    float _5767 = log2(clamp(((asuint(_5489) & 2147483647u) == 0u) ? _5489 : max(_5489, _5489), 0.0f, 1.0f));
                    float _5768 = (-0.0f) - _5765;
                    float _5769 = mad(_5667, _5768, _1222);
                    float _5770 = mad(_5662, _5768, _1226);
                    float _5771 = mad(_5672, _5768, _1230);
                    float _5772 = asfloat(_5731);
                    float _5773 = _5767 * _5772;
                    float _5779 = exp2(_5773);
                    float _5788 = mad(0.007843137718737125396728515625f, float((_5763 >> 8u) & 255u), -1.0f);
                    float _5789 = mad(0.007843137718737125396728515625f, float(_5763 & 255u), -1.0f);
                    float _5790 = mad(0.007843137718737125396728515625f, float((_5763 >> 16u) & 255u), -1.0f);
                    float _5791 = _5788 * _5788;
                    float _5794 = rsqrt(mad(_5790, _5790, mad(_5789, _5789, _5791)));
                    float _5795 = _5790 * _5794;
                    float _5797 = abs(_5794);
                    float _5800 = _5795;
                    float _5801 = _5794 * _5789;
                    float _5805 = _5801;
                    float _5806 = _5794 * _5788;
                    float _5810 = _5806;
                    float _5813 = asfloat((0.0f <= _5800) ? 1065353216u : 3212836864u);
                    float _5815 = _5813 * _5805;
                    float _5816 = abs(_5813);
                    float _5817 = abs(_5805);
                    float _5820 = _5815;
                    float _5821 = 1.0f / mad(_5790, _5794, _5813);
                    float _5822 = _5810 * _5821;
                    float _5824 = abs(_5821);
                    float _5827 = _5822;
                    float _5828 = _5821 * _5805;
                    float _5832 = _5827 * _5805;
                    float _5836 = _5832;
                    float _5837 = mad(_5828, _5820, -1.0f);
                    float _5838 = (-0.0f) - _5813;
                    float _5840 = _5836 * _5769;
                    float _5841 = abs(_5836);
                    float _5842 = abs(_5769);
                    float _5846 = _5837 * _5769;
                    float _5851 = _5813 * _5836;
                    float _5855 = _5805 * _5769;
                    float _5862 = mad(_5810, _5771, mad(mad(_5827, _5810, _5838), _5770, _5840));
                    float _5864 = mad(_5820, _5771, mad(_5851, _5770, _5846));
                    float _5866 = mad(_5800, _5771, mad(_5810, _5770, _5855));
                    float _5867 = abs(_5864);
                    float _5868 = abs(_5862);
                    uint _5870 = asuint(_5867);
                    uint _5871 = asuint(_5868);
                    uint _5872 = _5870 | _5871;
                    bool _5874 = (_5872 & 2147483647u) == 0u;
                    float _5880 = _5874 ? asfloat(_5872) : min(_5867, _5868);
                    float _5882 = 1.0f - abs(_5866);
                    float _5886 = 5.4210108624275221700372640043497e-20f + (_5874 ? asfloat(_5870 & _5871) : max(_5867, _5868));
                    float _5888 = sqrt(_5882);
                    float _5889 = 1.0f / _5886;
                    float _5890 = _5880 * _5889;
                    float _5895 = _5890;
                    bool _5899 = 0.0f > _5866;
                    float _5906 = mad(mad(mad(mad(mad(_5895, -0.0251390971243381500244140625f, 0.0419038832187652587890625f), _5895, 0.08817707002162933349609375f), _5895, -0.2473337352275848388671875f), _5895, 0.006157201714813709259033203125f), _5895, 0.63622653484344482421875f);
                    float _5911 = (-0.0f) - _5906;
                    float _5917 = asfloat((_5867 < _5868) ? asuint(mad(_5911, _5895, 0.9999959468841552734375f)) : asuint(mad(_5906, _5895, 4.0675854506844189018011093139648e-06f)));
                    float _5918 = (-0.0f) - _5917;
                    float _5919 = mad(_5888, _5918, _5888);
                    float _5921 = _5917 * _5888;
                    float _5930 = 1.0f - _5919;
                    float _5944 = asfloat((_5899 ? asuint(_5930) : asuint(_5921)) ^ (2147483648u & asuint(_5862)));
                    float _5945 = asfloat((_5899 ? asuint(mad(_5918, _5888, 1.0f)) : asuint(_5919)) ^ (2147483648u & asuint(_5864)));
                    float _5946 = _5944 + _5945;
                    float _5947 = _5945 - _5944;
                    float _5948 = mad(_5946, 0.5f, 0.5f);
                    float _5949 = mad(_5947, 0.5f, 0.5f);
                    float _5950 = mad(asfloat(uint2(_147, heap_ByteAddressBuffer(_141).Load(((((_140 + 256u) >> 2u) + 1u) << 2u)))).y, (((981668463u | _5607) & 2147483647u) == 0u) ? asfloat(981668463u & _5607) : max(0.001000000047497451305389404296875f, _5606), -0.125f);
                    uint _5953 = 1812u + _4943;
                    uint _5957 = ((_5953 < _4943) ? 1812u : _5953) >> 2u;
                    float2 _5964 = asfloat(heap_ByteAddressBuffer(_1517).Load2(((_5957) << 2u)));
                    float _5965 = _5964.x;
                    float _5966 = _5964.y;
                    float _5973 = log2(mad(8.0f, ((asuint(_5950) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5950), 1.0f));
                    uint _5976 = 1073741824u | asuint(_5973);
                    float _5981 = ((_5976 & 2147483647u) == 0u) ? asfloat(_5976) : min(2.0f, _5973);
                    float _5982 = floor(_5981);
                    float _5984 = frac(_5981);
                    float _5986 = (_5984 >= 1.0f) ? 0.999999940395355224609375f : _5984;
                    uint _5989 = 1077936128u | asuint(_5982);
                    float _5994 = ((_5989 & 2147483647u) == 0u) ? asfloat(_5989) : min(3.0f, _5982);
                    float _5996 = 1.0f + _5994;
                    uint _6001 = 1077936128u | asuint(_5996);
                    float _6005 = ((_6001 & 2147483647u) == 0u) ? asfloat(_6001) : min(3.0f, _5996);
                    float _6006 = float(8u >> (uint(_5994) & 31u));
                    float _6007 = _5949 * _6006;
                    float _6008 = abs(_5949);
                    float _6009 = abs(_6006);
                    float _6012 = _6007;
                    float _6014 = (-0.5f) + _6006;
                    float _6016 = _5948 * _6006;
                    float _6017 = abs(_5948);
                    float _6020 = _6016;
                    float _6022 = 1.0f / _6006;
                    float _6023 = min(_6012, 0.5f);
                    bool _6031 = (asuint(_6014) & 2147483647u) > 2139095040u;
                    float _6033 = (((asuint(_6012) & 2147483647u) > 2139095040u) || _6031) ? min(_6023, _6014) : max(_6023, min(max(_6012, 0.5f), _6014));
                    float _6034 = min(_6020, 0.5f);
                    float _6042 = (((asuint(_6020) & 2147483647u) > 2139095040u) || _6031) ? min(_6034, _6014) : max(_6034, min(max(_6020, 0.5f), _6014));
                    float _6043 = 8.0f * _6033;
                    float _6046 = 8.0f * _6042;
                    float _6049 = mad(_6046, _6022, _5766);
                    float _6050 = mad(_6043, _6022, _5745);
                    float _6051 = _5965 * _6049;
                    float _6052 = abs(_5965);
                    float _6057 = _5966 * _6050;
                    float _6058 = abs(_5966);
                    float4 _6064 = heap_Texture2D_float4(_5545).SampleLevel(_38, float2(_6051, _6057), _5994);
                    float _6066 = _6064.x;
                    float _6067 = _6064.y;
                    float _6068 = _6064.z;
                    float _6072 = float(8u >> (uint(_6005) & 31u));
                    float _6073 = _5948 * _6072;
                    float _6074 = abs(_6072);
                    float _6077 = _6073;
                    float _6079 = (-0.5f) + _6072;
                    float _6081 = _5949 * _6072;
                    float _6084 = _6081;
                    float _6086 = 1.0f / _6072;
                    float _6087 = min(_6077, 0.5f);
                    bool _6095 = (asuint(_6079) & 2147483647u) > 2139095040u;
                    float _6097 = (((asuint(_6077) & 2147483647u) > 2139095040u) || _6095) ? min(_6087, _6079) : max(_6087, min(max(_6077, 0.5f), _6079));
                    float _6098 = min(_6084, 0.5f);
                    float _6106 = (((asuint(_6084) & 2147483647u) > 2139095040u) || _6095) ? min(_6098, _6079) : max(_6098, min(max(_6084, 0.5f), _6079));
                    float _6107 = 8.0f * _6097;
                    float _6110 = mad(_6107, _6086, _5766);
                    float _6111 = 8.0f * _6106;
                    float _6114 = _5965 * _6110;
                    float _6119 = mad(_6111, _6086, _5745);
                    float _6120 = _5966 * _6119;
                    float4 _6125 = heap_Texture2D_float4(_5545).SampleLevel(_38, float2(_6114, _6120), _6005);
                    float _6130 = _6125.x - _6066;
                    float _6131 = _6125.y - _6067;
                    float _6132 = _6125.z - _6068;
                    float _6133 = mad(_6130, _5986, _6066);
                    float _6134 = mad(_6131, _5986, _6067);
                    float _6135 = mad(_6132, _5986, _6068);
                    float _6136 = _6133 * _5779;
                    float _6138 = abs(_5779);
                    float _6142 = _6134 * _5779;
                    float _6147 = _6135 * _5779;
                    heap_RWTexture2D_float4(_5532)[uint2(_237, _215)] = float4(_6136, _6142, _6147, 0.0f);
                }
                if (1u == (1u & (_5460 >> 3u)))
                {
                    float _6156 = _1226 * _1819;
                    uint _6161 = 1812u + _4943;
                    uint _6164 = ((_6161 < _4943) ? 1812u : _6161) >> 2u;
                    float2 _6171 = asfloat(heap_ByteAddressBuffer(_1517).Load2(((_6164) << 2u)));
                    float _6172 = _6171.x;
                    float _6173 = _6171.y;
                    float _6177 = float(134217720u & (_3376 >> 5u));
                    uint _6179 = (_3376 * 12u) + 8u;
                    uint _6187;
                    if (_2064)
                    {
                        _6187 = _2066;
                    }
                    else
                    {
                        uint _6180 = min(_2063, 2097151u);
                        _6187 = view_shifts.Load(((_6180) << 2u));
                    }
                    uint _6188 = _6179 + _6187;
                    uint _6195 = heap_ByteAddressBuffer(_2067).Load(((((_6188 < _6187) ? _6179 : _6188)) & 0xFFFFFFFCu));
                    float _6196 = float(2040u & (_3376 << 3u));
                    float _6198 = mad(_1230, _1825, mad(_1222, _1813, _6156)) * 2.0f;
                    float _6199 = (-0.0f) - _6198;
                    float _6200 = mad(_6199, _1813, _1222);
                    float _6201 = mad(_6199, _1819, _1226);
                    float _6202 = mad(_6199, _1825, _1230);
                    float _6211 = mad(0.007843137718737125396728515625f, float((_6195 >> 8u) & 255u), -1.0f);
                    float _6212 = mad(0.007843137718737125396728515625f, float(_6195 & 255u), -1.0f);
                    float _6213 = mad(0.007843137718737125396728515625f, float((_6195 >> 16u) & 255u), -1.0f);
                    float _6214 = _6211 * _6211;
                    float _6217 = rsqrt(mad(_6213, _6213, mad(_6212, _6212, _6214)));
                    float _6218 = _6213 * _6217;
                    float _6220 = abs(_6217);
                    float _6223 = _6218;
                    float _6224 = _6217 * _6212;
                    float _6228 = _6224;
                    float _6229 = _6217 * _6211;
                    float _6233 = _6229;
                    float _6236 = asfloat((0.0f <= _6223) ? 1065353216u : 3212836864u);
                    float _6238 = _6236 * _6228;
                    float _6239 = abs(_6236);
                    float _6240 = abs(_6228);
                    float _6243 = _6238;
                    float _6244 = 1.0f / mad(_6213, _6217, _6236);
                    float _6245 = _6233 * _6244;
                    float _6247 = abs(_6244);
                    float _6250 = _6245;
                    float _6251 = _6244 * _6228;
                    float _6255 = _6250 * _6228;
                    float _6259 = _6255;
                    float _6260 = mad(_6251, _6243, -1.0f);
                    float _6261 = (-0.0f) - _6236;
                    float _6263 = _6236 * _6259;
                    float _6264 = abs(_6259);
                    float _6268 = _6259 * _6200;
                    float _6269 = abs(_6200);
                    float _6273 = _6260 * _6200;
                    float _6278 = _6228 * _6200;
                    float _6285 = mad(_6233, _6202, mad(mad(_6250, _6233, _6261), _6201, _6268));
                    float _6287 = mad(_6243, _6202, mad(_6263, _6201, _6273));
                    float _6289 = mad(_6223, _6202, mad(_6233, _6201, _6278));
                    float _6290 = abs(_6287);
                    float _6291 = abs(_6285);
                    uint _6293 = asuint(_6290);
                    uint _6294 = asuint(_6291);
                    uint _6295 = _6293 | _6294;
                    bool _6297 = (_6295 & 2147483647u) == 0u;
                    float _6303 = _6297 ? asfloat(_6295) : min(_6290, _6291);
                    float _6305 = 1.0f - abs(_6289);
                    bool _6306 = 0.0f > _6289;
                    float _6307 = 5.4210108624275221700372640043497e-20f + (_6297 ? asfloat(_6293 & _6294) : max(_6290, _6291));
                    float _6308 = sqrt(_6305);
                    float _6309 = 1.0f / _6307;
                    float _6310 = _6303 * _6309;
                    float _6315 = _6310;
                    float _6322 = mad(mad(mad(mad(mad(_6315, -0.0251390971243381500244140625f, 0.0419038832187652587890625f), _6315, 0.08817707002162933349609375f), _6315, -0.2473337352275848388671875f), _6315, 0.006157201714813709259033203125f), _6315, 0.63622653484344482421875f);
                    float _6325 = (-0.0f) - _6322;
                    float _6338 = asfloat((_6290 < _6291) ? asuint(mad(_6325, _6315, 0.9999959468841552734375f)) : asuint(mad(_6322, _6315, 4.0675854506844189018011093139648e-06f)));
                    float _6339 = (-0.0f) - _6338;
                    float _6340 = mad(_6308, _6339, _6308);
                    float _6342 = _6338 * _6308;
                    float _6351 = 1.0f - _6340;
                    float _6356 = mad(asfloat(uint2(_147, heap_ByteAddressBuffer(_141).Load(((((_140 + 256u) >> 2u) + 1u) << 2u)))).y, (((981668463u | _1796) & 2147483647u) == 0u) ? asfloat(981668463u & _1796) : max(0.001000000047497451305389404296875f, _1795), -0.125f);
                    float _6359 = asfloat((_6306 ? asuint(_6351) : asuint(_6342)) ^ (2147483648u & asuint(_6285)));
                    float _6360 = asfloat((_6306 ? asuint(mad(_6339, _6308, 1.0f)) : asuint(_6340)) ^ (2147483648u & asuint(_6287)));
                    float _6361 = _6359 + _6360;
                    float _6362 = _6360 - _6359;
                    float _6367 = mad(_6361, 0.5f, 0.5f);
                    float _6368 = mad(_6362, 0.5f, 0.5f);
                    float _6370 = log2(mad(8.0f, ((asuint(_6356) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6356), 1.0f));
                    uint _6373 = 1073741824u | asuint(_6370);
                    float _6377 = ((_6373 & 2147483647u) == 0u) ? asfloat(_6373) : min(2.0f, _6370);
                    float _6378 = floor(_6377);
                    float _6380 = frac(_6377);
                    float _6382 = (_6380 >= 1.0f) ? 0.999999940395355224609375f : _6380;
                    uint _6384 = 1077936128u | asuint(_6378);
                    float _6388 = ((_6384 & 2147483647u) == 0u) ? asfloat(_6384) : min(3.0f, _6378);
                    float _6390 = 1.0f + _6388;
                    uint _6395 = 1077936128u | asuint(_6390);
                    float _6399 = ((_6395 & 2147483647u) == 0u) ? asfloat(_6395) : min(3.0f, _6390);
                    float _6400 = float(8u >> (uint(_6388) & 31u));
                    float _6401 = _6367 * _6400;
                    float _6402 = abs(_6367);
                    float _6403 = abs(_6400);
                    float _6406 = _6401;
                    float _6408 = (-0.5f) + _6400;
                    float _6410 = _6368 * _6400;
                    float _6411 = abs(_6368);
                    float _6414 = _6410;
                    float _6416 = 1.0f / _6400;
                    float _6417 = min(_6406, 0.5f);
                    bool _6425 = (asuint(_6408) & 2147483647u) > 2139095040u;
                    float _6427 = (((asuint(_6406) & 2147483647u) > 2139095040u) || _6425) ? min(_6417, _6408) : max(_6417, min(max(_6406, 0.5f), _6408));
                    float _6428 = min(_6414, 0.5f);
                    float _6436 = (((asuint(_6414) & 2147483647u) > 2139095040u) || _6425) ? min(_6428, _6408) : max(_6428, min(max(_6414, 0.5f), _6408));
                    float _6437 = 8.0f * _6427;
                    float _6440 = 8.0f * _6436;
                    float _6443 = mad(_6437, _6416, _6196);
                    float _6444 = mad(_6440, _6416, _6177);
                    float _6445 = _6172 * _6443;
                    float _6446 = abs(_6172);
                    float _6452 = _6173 * _6444;
                    float _6453 = abs(_6173);
                    float4 _6461 = heap_Texture2D_float4(_5545).SampleLevel(_38, float2(_6445, _6452), _6388);
                    float _6463 = _6461.x;
                    float _6464 = _6461.y;
                    float _6465 = _6461.z;
                    float _6466 = float(8u >> (uint(_6399) & 31u));
                    float _6467 = _6367 * _6466;
                    float _6468 = abs(_6466);
                    float _6471 = _6467;
                    float _6473 = (-0.5f) + _6466;
                    float _6475 = _6368 * _6466;
                    float _6478 = _6475;
                    float _6480 = 1.0f / _6466;
                    float _6481 = min(_6471, 0.5f);
                    bool _6489 = (asuint(_6473) & 2147483647u) > 2139095040u;
                    float _6491 = (((asuint(_6471) & 2147483647u) > 2139095040u) || _6489) ? min(_6481, _6473) : max(_6481, min(max(_6471, 0.5f), _6473));
                    float _6492 = min(_6478, 0.5f);
                    float _6500 = (((asuint(_6478) & 2147483647u) > 2139095040u) || _6489) ? min(_6492, _6473) : max(_6492, min(max(_6478, 0.5f), _6473));
                    float _6501 = 8.0f * _6491;
                    float _6504 = mad(_6501, _6480, _6196);
                    float _6505 = 8.0f * _6500;
                    float _6508 = _6172 * _6504;
                    float _6513 = mad(_6505, _6480, _6177);
                    float _6514 = _6173 * _6513;
                    float4 _6519 = heap_Texture2D_float4(_5545).SampleLevel(_38, float2(_6508, _6514), _6399);
                    float _6524 = _6519.y - _6464;
                    float _6525 = _6519.x - _6463;
                    float _6527 = _6519.z - _6465;
                    heap_RWTexture2D_float4(min(table_lists.Load((((((_60 + 416u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_237, _215)] = float4(mad(_6525, _6382, _6463), mad(_6524, _6382, _6464), mad(_6527, _6382, _6465), 0.0f);
                }
                uint _6545 = 1u & (_237 | _215);
                uint _7029;
                uint _7030;
                if (0u == _6545)
                {
                    uint _6547 = _3376 * 12u;
                    uint _6555;
                    if (_2064)
                    {
                        _6555 = _2066;
                    }
                    else
                    {
                        uint _6548 = min(_2063, 2097151u);
                        _6555 = view_shifts.Load(((_6548) << 2u));
                    }
                    uint _6556 = _6547 + _6555;
                    uint _6559 = ((_6556 < _6555) ? _6547 : _6556) >> 2u;
                    float2 _6566 = asfloat(heap_ByteAddressBuffer(_2067).Load2(((_6559) << 2u)));
                    uint _6568 = asuint(_6566.x);
                    float4 _6576 = asfloat(uint4(_147, _147, _147, heap_ByteAddressBuffer(_335).Load(((((_334 + 2752u) >> 2u) + 3u) << 2u))));
                    float _6577 = _6576.w;
                    uint _6592 = asuint(heap_Buffer_float4(min(table_lists.Load(((min(((_60 >> 5u) << 2u), 2147483584u)) & 0xFFFFFFFCu)), 999999u)).Load(_3376).x);
                    float _6593 = 1.0f / _6577;
                    uint _6596 = 13u & 31u;
                    float _6602 = 0.5f + float(8191u & _6568);
                    float _6603 = 0.5f + float(spvBitfieldUExtract(_6568, _6596, min((13u & 31u), (32u - _6596))));
                    uint _6609 = 6u & 31u;
                    uint _6614 = 11u & 31u;
                    float _6619 = float(63u & _6592);
                    float _6621 = float(spvBitfieldUExtract(_6592, _6614, min((5u & 31u), (32u - _6614))) & 255u);
                    float _6624 = float(spvBitfieldUExtract(_6592, _6609, min((5u & 31u), (32u - _6609))) & 255u);
                    float _6625 = 0.01587301678955554962158203125f * _6619;
                    float _6631 = (-0.0f) - mad(_440, mad(_458, _6602, -1.0f), mad(mad(_467, _6603, 1.0f), _441, _442));
                    float _6633 = 0.0322580635547637939453125f * _6624;
                    float _6637 = clamp(_6633, 0.0f, 1.0f);
                    float _6638 = 0.0322580635547637939453125f * _6621;
                    float _6641 = clamp(_6638, 0.0f, 1.0f);
                    float _6642 = mad(_6577, clamp(_6625, 0.0f, 1.0f), mad(_6631, _6566.y, _698));
                    float _6643 = 31.0f * _6637;
                    float _6647 = 31.0f * _6641;
                    float _6650 = _6642 * _6593;
                    float _6656 = clamp(_6650, 0.0f, 1.0f);
                    float _6659 = 63.0f * _6656;
                    uint _6667 = ((uint(_6643) << 6u) | uint(_6659)) | (uint(_6647) << 11u);
                    heap_RWTexture2D_float4(min(table_lists.Load((((((_60 + 512u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_3227 >> 1u, _3229 >> 1u)] = asfloat(_6667).xxxx;
                    _7029 = _6667;
                    _7030 = _6667;
                }
                else
                {
                    _7029 = _6545;
                    _7030 = _215;
                }
                _6683 = _7029;
                _6684 = _7030;
            }
            else
            {
                _6683 = _237;
                _6684 = _215;
            }
            if (!_378)
            {
                if (asuint(asfloat(uint4(_147, _147, _147, heap_ByteAddressBuffer(_141).Load(((((_140 + 32u) >> 2u) + 3u) << 2u)))).w) == 0u)
                {
                    heap_RWTexture2D_float4(_278)[uint2(_6683, _6684)] = 0.0f.xxxx;
                }
                else
                {
                    heap_RWTexture2D_float4(min(table_lists.Load((((((_60 + 480u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_6683, _6684)] = 0.0f.xxxx;
                    return;
                }
            }
        }
    }
}

[numthreads(8, 4, 1)]
void main(SPIRV_Cross_Input stage_input)
{
    gl_WorkGroupID = stage_input.gl_WorkGroupID;
    gl_LocalInvocationID = stage_input.gl_LocalInvocationID;
    comp_main();
}
