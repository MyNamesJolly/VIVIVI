// 87df99711607dd60.compute.hlsl (Wave 14A native HLSL rebuild, mode=full)
// Restored via dxil-spirv + spirv-cross SM 6.6; bindings: ResourceDescriptorHeap + raw t252/t253.
// Optimizations: coalesced_loads=106, precise_removed=1066, legacy_mul_removed=566, simp={'asuint_asfloat': 100, 't252_clamp': 66, 'byte_addr_mask': 14, 'double_clamp': 0, 'unmask_aligned': 0, 't253_clamp': 0}.

static uint _764;

static const uint _78[75] = { 0u, 2u, 1u, 3u, 0u, 0u, 0u, 1056964608u, 0u, 0u, 0u, 1056964608u, 0u, 0u, 0u, 1056964608u, 1056964608u, 1056964608u, 0u, 1056964608u, 0u, 1056964608u, 0u, 1056964608u, 1056964608u, 1056964608u, 1056964608u, 1056964608u, 0u, 0u, 0u, 3212902400u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u };

cbuffer _57_59 : register(b0, space0)
{
    float4 _59_m0[2] : packoffset(c0);
};












ByteAddressBuffer table_lists : register(t252, space1);
ByteAddressBuffer view_shifts : register(t253, space1);

Buffer<float4> heap_Buffer_float4(uint i) { Buffer<float4> r = ResourceDescriptorHeap[i]; return r; }
ByteAddressBuffer heap_ByteAddressBuffer(uint i) { ByteAddressBuffer r = ResourceDescriptorHeap[i]; return r; }
RWTexture2D<float4> heap_RWTexture2D_float4(uint i) { RWTexture2D<float4> r = ResourceDescriptorHeap[i]; return r; }
RWTexture3D<float4> heap_RWTexture3D_float4(uint i) { RWTexture3D<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture1D<float4> heap_Texture1D_float4(uint i) { Texture1D<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture2DArray<float4> heap_Texture2DArray_float4(uint i) { Texture2DArray<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture2D<float4> heap_Texture2D_float4(uint i) { Texture2D<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture2D<uint4> heap_Texture2D_uint4(uint i) { Texture2D<uint4> r = ResourceDescriptorHeap[i]; return r; }
Texture3D<float4> heap_Texture3D_float4(uint i) { Texture3D<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture3D<uint4> heap_Texture3D_uint4(uint i) { Texture3D<uint4> r = ResourceDescriptorHeap[i]; return r; }

SamplerState _62 : register(s0, space0);
SamplerState _63 : register(s1, space0);
SamplerState _64 : register(s2, space0);
SamplerState _65 : register(s3, space0);
SamplerState _66 : register(s4, space0);
SamplerState _67 : register(s5, space0);
SamplerState _68 : register(s6, space0);
SamplerComparisonState _69 : register(s7, space0);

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

uint ByteAddressMask(uint index, uint stride)
{
    return index & (4294967295u / stride);
}

void comp_main()
{
    uint4 _91 = asuint(_59_m0[1u]);
    uint _96 = WaveReadLaneFirst(gl_LocalInvocationIndex);
    uint _101 = (_96 & 4294967264u) + WaveGetLaneIndex();
    uint _106 = _91.y;
    uint _107 = _91.x;
    uint _121 = table_lists.Load((((((_107 + 3232u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _123 = int(_121) < int(0u);
    uint _128 = _123 ? (_121 << 4u) : 0u;
    uint _129 = min((_123 ? 606783u : _121), 999999u);
    uint _135 = (_128 + 432u) >> 2u;
    float2 _144 = asfloat(heap_ByteAddressBuffer(_129).Load2(((_135) << 2u)));
    uint _149 = (_128 + 2400u) >> 2u;
    float4 _162 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_149) << 2u)));
    uint _164 = asuint(_162.w);
    uint _167 = (_128 + 2416u) >> 2u;
    float2 _174 = asfloat(heap_ByteAddressBuffer(_129).Load2(((_167) << 2u)));
    uint _188 = table_lists.Load((((((_106 + 64u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _189 = int(_188) < int(0u);
    uint _192 = min((_189 ? 606783u : _188), 999999u);
    uint _212;
    if (_189)
    {
        _212 = _188 << 4u;
    }
    else
    {
        uint _196 = min(_188, 2097151u);
        _212 = view_shifts.Load(((_196) << 2u));
    }
    uint _213 = 40u + _212;
    uint _217 = ((_213 < _212) ? 40u : _213) >> 2u;
    float3 _228 = asfloat(heap_ByteAddressBuffer(_192).Load3(((_217) << 2u)));
    uint _232 = 68u + _212;
    uint _236 = ((_232 < _212) ? 68u : _232) >> 2u;
    float2 _243 = asfloat(heap_ByteAddressBuffer(_192).Load2(((_236) << 2u)));
    uint _255 = table_lists.Load((((((_107 + 288u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _256 = int(_255) < int(0u);
    uint _258 = _255 << 4u;
    uint _259 = min((_256 ? 606783u : _255), 999999u);
    uint _269;
    if (_256)
    {
        _269 = _258;
    }
    else
    {
        uint _262 = min(_255, 2097151u);
        _269 = view_shifts.Load(((_262) << 2u));
    }
    uint _270 = 900u + _269;
    uint _274 = ((_270 < _269) ? 900u : _270) >> 2u;
    float2 _281 = asfloat(heap_ByteAddressBuffer(_259).Load2(((_274) << 2u)));
    uint _286 = 16u + _212;
    uint _290 = ((_286 < _212) ? 16u : _286) >> 2u;
    float3 _300 = asfloat(heap_ByteAddressBuffer(_192).Load3(((_290) << 2u)));
    uint _304 = 28u + _212;
    uint _308 = ((_304 < _212) ? 28u : _304) >> 2u;
    float3 _318 = asfloat(heap_ByteAddressBuffer(_192).Load3(((_308) << 2u)));
    uint _345 = WaveReadLaneFirst(asuint(heap_Buffer_float4(min(table_lists.Load((((((_106 + 32u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(((asuint(_174.x) * asuint(_174.y)) * 19u) + (gl_WorkGroupID.x + _91.w)).x));
    uint _354 = (((_345 >> 8u) & 255u) << 2u) + ((_101 >> 3u) & 3u);
    uint _355 = ((_345 << 3u) & 2040u) + (_101 & 7u);
    uint _356 = _354 << 1u;
    uint _367 = min(table_lists.Load((((((_106 + 160u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
    float4 _371 = heap_Texture2D_float4(_367).Load(int3(uint2(_355, _354), 0u));
    float _374 = _371.y;
    uint _375 = asuint(_374);
    uint _376 = _355 << 1u;
    uint _383 = uint((2863311531ull * uint64_t(_355)) >> 32ull);
    uint _387 = uint((2863311531ull * uint64_t(_354)) >> 32ull);
    uint _390 = _383 >> 1u;
    uint _391 = _387 >> 1u;
    uint _394 = (_383 & 4294967294u) + _390;
    uint _396 = (_387 & 4294967294u) + _391;
    uint _397 = 1u + _394;
    float4 _398 = heap_Texture2D_float4(_367).Load(int3(uint2(_394, _396), 0u));
    float _400 = _398.y;
    uint _402 = 2u + _394;
    uint _403 = 1u + _396;
    uint _404 = 2u + _396;
    float4 _405 = heap_Texture2D_float4(_367).Load(int3(uint2(_397, _396), 0u));
    float _407 = _405.y;
    uint _408 = asuint(_407);
    float4 _409 = heap_Texture2D_float4(_367).Load(int3(uint2(_402, _396), 0u));
    float _411 = _409.y;
    uint _412 = asuint(_411);
    float4 _413 = heap_Texture2D_float4(_367).Load(int3(uint2(_394, _403), 0u));
    float _415 = _413.y;
    uint _416 = asuint(_415);
    float4 _417 = heap_Texture2D_float4(_367).Load(int3(uint2(_397, _403), 0u));
    float _419 = _417.y;
    uint _420 = asuint(_419);
    uint _421 = uint(_371.x);
    bool _423 = 2u == _421;
    bool _424 = 3u == _421;
    uint _428 = (_424 || _423) ? (1u | _356) : _356;
    float4 _429 = heap_Texture2D_float4(_367).Load(int3(uint2(_394, _404), 0u));
    float _431 = _429.y;
    uint _432 = asuint(_431);
    float4 _433 = heap_Texture2D_float4(_367).Load(int3(uint2(_402, _403), 0u));
    float _435 = _433.y;
    uint _436 = asuint(_435);
    float4 _437 = heap_Texture2D_float4(_367).Load(int3(uint2(_397, _404), 0u));
    float _439 = _437.y;
    uint _440 = asuint(_439);
    uint _441 = _424 ? _376 : ((_423 || (1u == _421)) ? (1u | _376) : _376);
    float4 _443 = heap_Texture2D_float4(_367).Load(int3(uint2(_402, _404), 0u));
    float _445 = _443.y;
    uint _446 = asuint(_445);
    float _452 = ((asuint(_400) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _400);
    uint _453 = asuint(_452);
    float _455 = 0.5f + float(_428);
    float _463 = (((_453 | _408) & 2147483647u) == 0u) ? asfloat(_453 & _408) : max(_452, _407);
    uint _465 = asuint(_463);
    float _471 = (((_465 | _412) & 2147483647u) == 0u) ? asfloat(_465 & _412) : max(_463, _411);
    uint _472 = asuint(_471);
    float _473 = 0.5f + float(_441);
    float _474 = _144.y * _455;
    float _481 = (((_472 | _416) & 2147483647u) == 0u) ? asfloat(_472 & _416) : max(_471, _415);
    uint _483 = asuint(_481);
    float _489 = (((_483 | _420) & 2147483647u) == 0u) ? asfloat(_483 & _420) : max(_481, _419);
    uint _490 = asuint(_489);
    float _491 = _144.x * _473;
    float _492 = _243.y * _474;
    float _493 = _243.x * _491;
    uint _494 = uint(_492);
    float _495 = mad(_491, 2.0f, -1.0f);
    float _527 = (((_490 | _436) & 2147483647u) == 0u) ? asfloat(_490 & _436) : max(_489, _435);
    uint _529 = asuint(_527);
    float _535 = (((_529 | _432) & 2147483647u) == 0u) ? asfloat(_529 & _432) : max(_527, _431);
    uint _536 = asuint(_535);
    float _537 = mad(_474, -2.0f, 1.0f);
    float _546 = (((_536 | _440) & 2147483647u) == 0u) ? asfloat(_536 & _440) : max(_535, _439);
    uint _548 = asuint(_546);
    bool _559 = _374 == ((((_548 | _446) & 2147483647u) == 0u) ? asfloat(_548 & _446) : max(_546, _445));
    float _560 = mad(_300.x, _495, mad(_537, _300.y, _300.z));
    float _561 = mad(_318.x, _495, mad(_537, _318.y, _318.z));
    float _562 = mad(_228.x, _495, mad(_537, _228.y, _228.z));
    uint _666;
    if (0u != (heap_Texture2D_uint4(min(table_lists.Load((((((_107 + 2272u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(min((asuint(_281.x) + 4294967295u), uint(_493)), min((asuint(_281.y) + 4294967295u), (_494 >> 4u))), 0u)).x & (1u << (15u & _494))))
    {
        float4 _608 = heap_Texture2D_float4(min(table_lists.Load((((((_106 + 128u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).GatherRed(_62, float2(_491, _474));
        float _609 = _608.x;
        float _611 = _608.y;
        float _613 = _608.z;
        float _615 = _608.w;
        uint _618 = asuint(_609) | asuint(_611);
        float _622 = ((_618 & 2147483647u) == 0u) ? asfloat(_618) : min(_609, _611);
        uint _625 = asuint(_622) | asuint(_613);
        float _629 = ((_625 & 2147483647u) == 0u) ? asfloat(_625) : min(_622, _613);
        uint _632 = asuint(_629) | asuint(_615);
        float _636 = ((_632 & 2147483647u) == 0u) ? asfloat(_632) : min(_629, _615);
        uint _11914;
        if (0.0f < _636)
        {
            uint _638 = 8u + _212;
            uint _641 = ((_638 < _212) ? 8u : _638) >> 2u;
            float2 _648 = asfloat(heap_ByteAddressBuffer(_192).Load2(((_641) << 2u)));
            float _649 = _648.x;
            float _651 = _648.y + 1.0f;
            float _652 = _651 - _636;
            float _653 = 1.0f / _652;
            float _654 = _649 * _653;
            float _659 = _654;
            _11914 = asuint(((asuint(_659) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _659));
        }
        else
        {
            _11914 = 0u;
        }
        _666 = _11914;
    }
    else
    {
        _666 = 0u;
    }
    float _667 = _561 * _561;
    float _669 = mad(_562, _562, mad(_560, _560, _667));
    float _670 = 4.0f * _669;
    float _673 = _670;
    bool _674 = 0.0f == _669;
    uint _684 = table_lists.Load((((((_106 + 640u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _685 = int(_684) < int(0u);
    uint _688 = _685 ? (_684 << 4u) : 0u;
    uint _689 = min((_685 ? 606783u : _684), 999999u);
    uint _693 = (_688 + 192u) >> 2u;
    float3 _703 = asfloat(heap_ByteAddressBuffer(_689).Load3(((_693) << 2u)));
    float _704 = _703.x;
    float _705 = _703.y;
    float _706 = _703.z;
    uint _716 = table_lists.Load((((((_107 + 256u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _717 = int(_716) < int(0u);
    uint _719 = _716 << 4u;
    uint _720 = min((_717 ? 606783u : _716), 999999u);
    uint _730;
    if (_717)
    {
        _730 = _719;
    }
    else
    {
        uint _723 = min(_716, 2097151u);
        _730 = view_shifts.Load(((_723) << 2u));
    }
    uint _731 = 600u + _730;
    uint _735 = ((_731 < _730) ? 600u : _731) >> 2u;
    float2 _742 = asfloat(heap_ByteAddressBuffer(_720).Load2(((_735) << 2u)));
    float _743 = _742.x;
    float _744 = _742.y;
    uint _747 = (_128 + 992u) >> 2u;
    float3 _757 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_747) << 2u)));
    float _758 = _757.x;
    float _760 = _757.z;
    uint _763 = (_128 + 2320u) >> 2u;
    float4 _775 = asfloat(uint4(_764, heap_ByteAddressBuffer(_129).Load(((_763 + 1u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_763 + 2u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_763 + 3u) << 2u))));
    uint _777 = asuint(_775.y);
    float _778 = _775.z;
    float _779 = _775.w;
    float _780 = 0.0f - _704;
    float _782 = (-0.0f) - _705;
    float _784 = _782 - _744;
    float _785 = (-0.0f) - _704;
    float _786 = _785 - _743;
    float _787 = (-0.0f) - _706;
    float _788 = _778 + _787;
    float _789 = _757.y + _778;
    uint _790 = WaveReadLaneFirst(asuint(_780));
    float _791 = _784 * _784;
    float _792 = _786 * _786;
    float _793 = _788 * _788;
    float _794 = _784 * _561;
    float _796 = abs(_561);
    float _800 = _789 * _789;
    float _801 = 0.0f - _705;
    float _802 = _791 + _792;
    float _803 = 0.0f - _706;
    float _805 = _793 + _802;
    float _807 = mad(_788, _562, mad(_786, _560, _794)) * 2.0f;
    float _808 = _805 - _800;
    float _809 = _808 * _673;
    float _811 = abs(_673);
    float _815 = (-0.0f) - (_809);
    float _816 = mad(_807, _807, _815);
    bool _819 = !(_674 || (0.0f > _816));
    float _821 = _819 ? sqrt(_816) : (-1.0f);
    float _822 = _669 + _669;
    float _824 = 1.0f / (_819 ? _822 : (-1.0f));
    float _825 = _819 ? _824 : _816;
    float _826 = (-0.0f) - _807;
    float _827 = _826 - _821;
    float _828 = _819 ? _827 : _784;
    float _829 = _821 - _807;
    float _830 = _819 ? _829 : (-1.0f);
    float _831 = _828 * _825;
    float _833 = abs(_825);
    float _837 = _819 ? (_831) : (-1.0f);
    uint _838 = asuint(_837);
    float _839 = _830 * _825;
    float _844 = _819 ? (_839) : (-1.0f);
    uint _845 = asuint(_844);
    float _846 = 0.001000000047497451305389404296875f * _803;
    float _850 = asfloat(_790);
    float _851 = 0.001000000047497451305389404296875f * _850;
    float _854 = 0.001000000047497451305389404296875f * _801;
    uint _866 = table_lists.Load((((((_107 + 3168u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _867 = int(_866) < int(0u);
    uint _870 = _867 ? (_866 << 4u) : 0u;
    uint _871 = min((_867 ? 606783u : _866), 999999u);
    uint _875 = (_870 + 32u) >> 2u;
    float4 _888 = asfloat(heap_ByteAddressBuffer(_871).Load4(((_875) << 2u)));
    float _889 = _888.x;
    float _893 = (_846) - _888.w;
    float _894 = (_851) - _888.y;
    float _895 = (_854) - _888.z;
    float _896 = _889 + _893;
    float _897 = _894 * _894;
    float _898 = _895 * _895;
    float _899 = _895 * _561;
    float _904 = _896 * _896;
    float _905 = _898 + _897;
    float _906 = _889 * _889;
    float _908 = _904 + _905;
    float _910 = mad(_896, _562, mad(_894, _560, _899)) * 2.0f;
    float _911 = _908 - _906;
    float _912 = _911 * _673;
    float _917 = (-0.0f) - (_912);
    float _918 = mad(_910, _910, _917);
    bool _921 = !(_674 || (0.0f > _918));
    float _923 = _921 ? sqrt(_918) : (-1000.0f);
    float _926 = 1.0f / (_921 ? _822 : (-1000.0f));
    float _927 = _921 ? _926 : (-1000.0f);
    float _928 = (-0.0f) - _910;
    float _929 = _928 - _923;
    float _930 = _921 ? _929 : _918;
    float _931 = _923 - _910;
    float _932 = _921 ? _931 : (-1000.0f);
    float _933 = _932 * _927;
    float _935 = abs(_927);
    float _940 = _930 * _927;
    float _946 = 1000.0f * (_921 ? (_933) : (-1000.0f));
    float _948 = _921 ? _946 : (-1000.0f);
    uint _949 = asuint(_948);
    float _950 = 1000.0f * (_921 ? (_940) : _910);
    float _951 = _921 ? _950 : (-1000.0f);
    uint _952 = asuint(_951);
    bool _955 = (0.0f < _951) && (0.0f < _948);
    uint _983;
    uint _984;
    if (_955)
    {
        uint _956 = 56u + _212;
        bool _964 = asfloat(heap_ByteAddressBuffer(_192).Load(((((_956 < _212) ? 56u : _956)) & 0xFFFFFFFCu))) < _374;
        uint _966 = _375 | _952;
        float _970 = ((_966 & 2147483647u) == 0u) ? asfloat(_966) : min(_374, _951);
        uint _973 = asuint(_970) | _949;
        _983 = asuint(_964 ? (((_973 & 2147483647u) == 0u) ? asfloat(_973) : min(_970, _948)) : _948);
        _984 = (!_964) ? 1u : (_964 ? 0u : _952);
    }
    else
    {
        _983 = _949;
        _984 = _952;
    }
    bool _987 = 0u != ((!_955) ? 1u : _984);
    float _996 = _987 ? ((((_838 | _845) & 2147483647u) == 0u) ? asfloat(_838 & _845) : max(_837, _844)) : asfloat(_983);
    uint _997 = asuint(_996);
    uint _1003 = _375 | _997;
    uint _1012 = _987 ? (((_987 && (0.0f < _837)) || (_987 && (0.0f < _844))) ? asuint(_987 ? (((_1003 & 2147483647u) == 0u) ? asfloat(_1003) : min(_374, _996)) : _844) : 0u) : _997;
    uint _1028 = table_lists.Load((((((_107 + 3200u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _1029 = int(_1028) < int(0u);
    uint _1032 = _1029 ? (_1028 << 4u) : 0u;
    uint _1033 = min((_1029 ? 606783u : _1028), 999999u);
    uint _1036 = _1032 >> 2u;
    float4 _1044 = asfloat(uint4(_764, _764, heap_ByteAddressBuffer(_1033).Load(((_1036 + 2u) << 2u)), heap_ByteAddressBuffer(_1033).Load(((_1036 + 3u) << 2u))));
    float _1045 = _1044.z;
    float _1046 = _1044.w;
    uint _1055 = (_128 + 2048u) >> 2u;
    float4 _1066 = asfloat(uint4(_764, heap_ByteAddressBuffer(_129).Load(((_1055 + 1u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_1055 + 2u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_1055 + 3u) << 2u))));
    float _1067 = _1066.y;
    float _1068 = _1066.z;
    float _1070 = _1066.w;
    float _1071 = _1045 * _491;
    float _1073 = abs(_491);
    float _1077 = _1046 * _474;
    float _1079 = abs(_474);
    uint _1085 = asuint(_1068) | _1012;
    float _1089 = ((_1085 & 2147483647u) == 0u) ? asfloat(_1085) : min(_1068, asfloat(_1012));
    uint _1090 = asuint(_1089);
    uint _1091 = uint(_1071);
    uint _1092 = uint(_1077);
    float4 _1094 = heap_Texture2D_float4(min(table_lists.Load((((((_106 + 192u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_1091, _1092), 0u));
    float _1096 = _1094.x;
    uint _1097 = WaveReadLaneFirst(uint(int(asfloat(heap_ByteAddressBuffer(_129).Load((((_128 + 1200u)) & 0xFFFFFFFCu))))));
    uint _1110 = ((uint((uint64_t(_1097) | (uint64_t(uint(int(_1097) >> int(31u))) << 32ull)) << 2ull) + 19796u) - 19796u) >> 2u;
    float _1119 = float(int(_78[(_1110 > 74u) ? 74u : _1110]));
    uint _1122 = (_164 >> 9u) & 1u;
    float _1124 = 0.25f * _1119;
    float _1128 = (_1124) + heap_Texture2DArray_float4(min(table_lists.Load((((((_107 + 2400u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int4(uint3(63u & _441, 63u & _428, 0u), 0u)).x;
    float _1129 = frac(_1128);
    float _1131 = (_1129 >= 1.0f) ? 0.999999940395355224609375f : _1129;
    uint _1152;
    uint _1153;
    if ((_164 & 512u) == 0u)
    {
        _1152 = 4294967295u;
        _1153 = _1122;
    }
    else
    {
        uint _1148 = asuint(heap_Texture2D_float4(min(table_lists.Load((((((_106 + 256u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_355, _354), 0u)).x);
        _1152 = _1148;
        _1153 = _1122 & uint(4294967295u != _1148);
    }
    float _1154 = asfloat(_666);
    uint _1158 = (_128 + 1040u) >> 2u;
    float4 _1166 = asfloat(uint4(_764, _764, heap_ByteAddressBuffer(_129).Load(((_1158 + 2u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_1158 + 3u) << 2u))));
    float _1167 = _1166.z;
    float _1168 = _1166.w;
    bool _1170 = (_1154 <= _1089) && (_1167 < 1.0f);
    uint _10520;
    uint _10521;
    uint _10522;
    uint _10523;
    uint _10524;
    uint _10525;
    uint _10526;
    uint _10527;
    uint _10528;
    uint _10529;
    uint _10530;
    uint _10531;
    uint _10532;
    uint _10533;
    uint _10534;
    uint _10535;
    uint _10536;
    uint _10537;
    uint _10538;
    uint _10539;
    uint _10540;
    uint _10541;
    uint _10542;
    uint _10543;
    uint _10544;
    if (_1170)
    {
        float _1171 = rsqrt(_669);
        float _1172 = _1171 * _561;
        float _1173 = abs(_1171);
        float _1176 = _1172;
        float _1177 = _1171 * _560;
        float _1181 = _1177;
        float _1182 = _1171 * _562;
        float _1186 = _1182;
        uint _1189 = (_128 + 1168u) >> 2u;
        float3 _1199 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_1189) << 2u)));
        float _1200 = _1199.x;
        float _1201 = _1199.y;
        float _1202 = _1199.z;
        uint _1205 = (_128 + 2016u) >> 2u;
        float4 _1218 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_1205) << 2u)));
        float _1219 = _1218.x;
        float _1220 = _1218.y;
        float _1221 = _1218.z;
        float _1222 = _1218.w;
        float4 _1236 = heap_Texture2D_float4(min(table_lists.Load((((((_107 + 1728u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_1091, _1092), 0u));
        float _1238 = _1236.y;
        uint _1242 = (_128 + 2560u) >> 2u;
        float4 _1255 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_1242) << 2u)));
        float _1256 = _1255.x;
        float _1257 = _1255.y;
        float _1258 = _1255.z;
        float _1259 = _1255.w;
        uint _1262 = (_128 + 1136u) >> 2u;
        float2 _1269 = asfloat(heap_ByteAddressBuffer(_129).Load2(((_1262) << 2u)));
        uint _1276 = (_128 + 2848u) >> 2u;
        float2 _1283 = asfloat(heap_ByteAddressBuffer(_129).Load2(((_1276) << 2u)));
        float _1284 = _1283.x;
        float _1285 = _1283.y;
        uint _1288 = (_128 + 2448u) >> 2u;
        float3 _1298 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_1288) << 2u)));
        float _1299 = _1298.x;
        float _1300 = _1298.y;
        float _1301 = _1298.z;
        float4 _1309 = asfloat(uint4(_764, _764, _764, heap_ByteAddressBuffer(_871).Load(((((_870 + 96u) >> 2u) + 3u) << 2u))));
        float _1310 = _1309.w;
        float _1311 = _1201 * _1176;
        float _1312 = abs(_1201);
        float _1313 = abs(_1176);
        float _1317 = 3.9102900028228759765625f + _1222;
        float _1319 = (-1.6715400218963623046875f) + _1222;
        float _1321 = 5.528250217437744140625f + _1222;
        float _1323 = (-0.641583025455474853515625f) + _1222;
        float _1326 = 1.0f / _1317;
        float _1327 = _1256 * _1256;
        float _1329 = 1.0f / _1319;
        float _1330 = _1310 * _1310;
        float _1331 = 1.0f - _1327;
        float _1332 = 1.0f + _1327;
        float _1334 = min(max(mad(_1202, _1186, mad(_1200, _1181, _1311)), -1.0f), 1.0f);
        float _1335 = 3.183724880218505859375f * _1326;
        float _1339 = 1.0f / _1321;
        float _1340 = 2.0f + _1330;
        float _1341 = 1.0f - _1330;
        float _1342 = abs(_1334);
        float _1346 = 1.0f - _1342;
        bool _1348 = 0.0f < _1334;
        float _1349 = (-0.618820965290069580078125f) - (_1335);
        float _1353 = sqrt(_1346);
        float _1354 = (-0.1429086029529571533203125f) * _1329;
        float _1361 = 11.96409702301025390625f * _1339;
        float _1365 = mad(_1342, mad(_1342, mad(_1342, -0.0187292993068695068359375f, 0.074261002242565155029296875f), -0.212114393711090087890625f), 1.570728778839111328125f);
        float _1367 = exp2(_1349);
        float _1368 = _1334 + _1334;
        float _1369 = 0.119366206228733062744140625f * _1341;
        float _1372 = _1369;
        float _1373 = 5.229610919952392578125f - (_1361);
        float _1375 = 1.0f + _1330;
        float _1376 = _1353 * _1365;
        uint _1377 = asuint(_1376);
        float _1378 = (-0.0f) - _1353;
        uint _1381 = asuint(mad(_1378, _1365, 3.1415927410125732421875f));
        float _1382 = exp2(_1354);
        float _1383 = (-0.0f) - _1368;
        float _1386 = _1367 * _1367;
        float _1388 = 1.0f / _1323;
        uint _1390 = (_1032 + 16u) >> 2u;
        float2 _1397 = asfloat(heap_ByteAddressBuffer(_1033).Load2(((_1390) << 2u)));
        float _1398 = _1397.x;
        float _1399 = _1397.y;
        uint _1401 = 52u + _212;
        float _1408 = asfloat(heap_ByteAddressBuffer(_192).Load(((((_1401 < _212) ? 52u : _1401)) & 0xFFFFFFFCu)));
        float _1410 = 1.0f + _1386;
        float _1411 = asfloat((!(_1342 >= 0.0f)) ? _1381 : _1377);
        float _1412 = 2.86478900909423828125f * _1411;
        float _1417 = _1382 * _1382;
        float _1418 = 1.0f / _1340;
        float _1419 = mad(_1334, _1334, 1.0f);
        uint _1431 = min(table_lists.Load((((((_107 + 1088u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
        float4 _1437 = heap_Texture2D_float4(_1431).SampleLevel(_62, float2(asfloat(_1348 ? 1054867456u : 1058013184u), clamp(_1412, 0.0f, 1.0f)), 0.0f);
        float _1439 = _1437.x;
        float _1440 = _1437.y;
        float _1441 = _1437.z;
        float _1442 = 1.0f + _1417;
        float _1443 = 0.86429691314697265625f * _1388;
        float _1447 = log2(mad(_1256, _1383, _1332));
        float _1448 = 0.0596831031143665313720703125f * _1419;
        float _1451 = _1448;
        float _1454 = _1372 * _1418;
        float _1459 = _1454;
        float _1460 = log2(mad(_1383, _1367, _1410));
        float _1461 = _1386 + _1386;
        float _1462 = (-0.96067333221435546875f) - (_1443);
        float _1464 = _1334 * _1334;
        float _1465 = _1459 * _1419;
        float _1470 = _1465;
        float _1471 = exp2(_1373);
        float _1472 = 1.5f * _1447;
        float _1476 = 1.0f + _1461;
        float _1477 = 1.0f - _1386;
        float _1479 = log2(mad(_1383, _1382, _1442));
        float _1480 = 1.5f * _1460;
        float _1483 = 0.079577468335628509521484375f * _1477;
        float _1486 = _1483;
        float _1489 = 0.3333333432674407958984375f * _1471;
        float _1492 = _1489;
        float _1493 = mad(_1464, _1471, 1.0f);
        float _1495 = (-0.52359879016876220703125f) + asfloat((!((-0.0f) >= _1334)) ? _1381 : _1377);
        float _1497 = log2(mad(_1310, _1383, _1375));
        float _1498 = _1476 * _1492;
        float _1504 = 1.5f * _1479;
        float _1508 = 1.0f - _1417;
        float _1509 = 1.0f + (_1498);
        float _1511 = 1.5f * _1497;
        float _1514 = 0.079577468335628509521484375f * _1508;
        float _1516 = _1514;
        float _1518 = 1.0f / exp2(_1472);
        float _1519 = 1.0f / exp2(_1480);
        float _1521 = _1331 * _1518;
        float _1526 = _1521;
        float _1527 = 1.0f / exp2(_1504);
        float _1528 = 1.0f / _1509;
        float _1529 = _1486 * _1519;
        float _1534 = _1529;
        float _1535 = 1.0f / exp2(_1511);
        float _1536 = _1534 * _1493;
        float _1542 = _1516 * _1527;
        float _1547 = _1542;
        float _1548 = 0.079577468335628509521484375f * _1526;
        float _1550 = _1548;
        float _1551 = (-0.0f) - _1547;
        float _1553 = _1257 * _1550;
        float _1558 = _1553;
        float _1559 = 1.90985929965972900390625f * _1495;
        float _1563 = clamp(_1559, 0.0f, 1.0f);
        float _1564 = mad(exp2(_1462), mad(_1536, _1528, _1551), _1547);
        float _1565 = min(_1238, _1408);
        float _1580 = (((((asuint(_1238) & 2147483647u) > 2139095040u) || ((asuint(_1408) & 2147483647u) > 2139095040u)) || ((asuint(_1399) & 2147483647u) > 2139095040u)) ? min(_1565, _1399) : max(_1565, min(max(_1238, _1408), _1399))) - _1398;
        float _1581 = _1470 * _1535;
        float _1586 = _1581;
        float _1587 = 1.0f / _1580;
        float _1588 = asfloat(_1348 ? asuint(_1269.x) : asuint(_1269.y));
        float _1589 = _1588 * _1439;
        float _1590 = abs(_1588);
        float _1594 = _1589;
        float _1595 = _1588 * _1440;
        float _1599 = _1595;
        float _1600 = _1588 * _1441;
        float _1604 = _1600;
        uint _1610;
        uint _1614;
        uint _1616;
        uint _1618;
        uint _1620;
        uint _1622;
        uint _1624;
        uint _1626;
        uint _1628;
        uint _1630;
        uint _1632;
        uint _1634;
        uint _1636;
        uint _1647;
        uint _1649;
        uint _1651;
        uint _1665;
        float _9791;
        float _9825;
        uint _9826;
        float _10044;
        float _10089;
        float _10113;
        uint _1638;
        uint _1640;
        uint _1642;
        uint _1644;
        uint _1654;
        uint _1656;
        uint _1658;
        uint _1660;
        uint _1662;
        uint _1667;
        uint _1605 = 0u;
        bool _1607 = _1170;
        uint _1609 = 0u;
        uint _1611 = 0u;
        uint _1613 = 0u;
        uint _1615 = 0u;
        uint _1617 = 0u;
        uint _1619 = 0u;
        uint _1621 = _666;
        uint _1623 = 0u;
        uint _1625 = 0u;
        uint _1627 = 0u;
        uint _1629 = 0u;
        uint _1631 = 0u;
        uint _1633 = 0u;
        uint _1635 = _666;
        uint _1637 = 0u;
        uint _1639 = 0u;
        uint _1641 = 0u;
        uint _1643 = 0u;
        uint _1645 = 1065353216u;
        uint _1648 = 1065353216u;
        uint _1650 = 1065353216u;
        uint _1652 = 0u;
        uint _1653 = 0u;
        uint _1655 = 1065353216u;
        uint _1657 = 1065353216u;
        uint _1659 = 1065353216u;
        uint _1661 = _777;
        uint _1663 = 1036831949u;
        uint _1666 = 0u;
        float _1668;
        float _1689;
        uint _1690;
        float _1691;
        float _1698;
        float _1699;
        float _1700;
        float _1701;
        float _1704;
        uint _1705;
        float _1708;
        uint _1709;
        float _1711;
        uint _1712;
        float _1720;
        float _1722;
        float _1727;
        float _1731;
        bool _1732;
        for (;;)
        {
            _1668 = asfloat(_1621);
            float _1669 = _1089 - _1668;
            uint _1670 = asuint(_1669);
            float _1671 = 0.0500000007450580596923828125f + _889;
            float _1681 = (((1008981770u | _1670) & 2147483647u) == 0u) ? asfloat(1008981770u & _1670) : max(0.00999999977648258209228515625f, _1669);
            uint _1685 = _1663 | asuint(_1681);
            _1689 = ((_1685 & 2147483647u) == 0u) ? asfloat(_1685) : min(asfloat(_1663), _1681);
            _1690 = asuint(_1689);
            _1691 = mad(_1689, _1131, _1668);
            uint _1694 = asuint(_1691) | _1090;
            _1698 = ((_1694 & 2147483647u) == 0u) ? asfloat(_1694) : min(_1691, _1089);
            _1699 = mad(_1698, _561, _801);
            _1700 = mad(_1698, _560, _850);
            _1701 = mad(_1698, _562, _803);
            float _1702 = 0.001000000047497451305389404296875f * _1699;
            _1704 = _1702;
            _1705 = asuint(_1704);
            float _1706 = 0.001000000047497451305389404296875f * _1700;
            _1708 = _1706;
            _1709 = asuint(_1708);
            float _1710 = _778 + _1701;
            _1711 = mad(0.001000000047497451305389404296875f, _1701, _889);
            _1712 = asuint(_1711);
            float _1713 = _1699 - _744;
            float _1714 = _1700 - _743;
            float _1715 = _1713 * _1713;
            float _1717 = _1704 * _1704;
            _1720 = sqrt(mad(_1710, _1710, mad(_1714, _1714, _1715)));
            _1722 = sqrt(mad(_1711, _1711, mad(_1708, _1708, _1717)));
            float _1723 = _1720 - _778;
            float _1724 = _1723 - _758;
            float _1725 = _1724 * _760;
            _1727 = abs(_760);
            _1731 = clamp(_1725, 0.0f, 1.0f);
            _1732 = _1671 >= _1722;
            uint _1791;
            uint _1792;
            uint _1793;
            if (_1732)
            {
                float _1733 = _1722 - _889;
                float _1735 = 1.0f / _1722;
                float _1736 = _1704 * _1735;
                float _1738 = abs(_1735);
                float _1741 = _1736;
                float _1748 = asfloat(heap_ByteAddressBuffer(_871).Load((((_870 + 80u)) & 0xFFFFFFFCu))) - _889;
                float _1750 = min(_1733, 0.0500000007450580596923828125f);
                float _1761 = _1708 * _1735;
                float _1765 = _1761;
                float _1766 = _1711 * _1735;
                float _1770 = _1766;
                float _1771 = _889 + ((((asuint(_1733) & 2147483647u) > 2139095040u) || ((asuint(_1748) & 2147483647u) > 2139095040u)) ? min(_1750, _1748) : max(_1750, min(max(_1733, 0.0500000007450580596923828125f), _1748)));
                float _1772 = _1771 * _1765;
                float _1773 = abs(_1771);
                float _1779 = _1771 * _1741;
                float _1785 = _1771 * _1770;
                _1791 = asuint(_1785);
                _1792 = asuint(_1772);
                _1793 = asuint(_1779);
            }
            else
            {
                _1791 = _1712;
                _1792 = _1709;
                _1793 = _1705;
            }
            float _1794 = _1070 * _1698;
            float _1796 = abs(_1698);
            float _1800 = sqrt(_1794);
            float _1801 = asfloat(_1793);
            float _1802 = _1201 * _1801;
            float _1807 = asfloat(_1792);
            float4 _1826 = heap_Texture3D_float4(min(table_lists.Load((((((_107 + 2784u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_63, float3(_491, _474, _1800), 0.0f);
            float _1828 = _1826.x;
            float _1829 = _1826.y;
            float _1830 = _1826.z;
            float4 _1845 = heap_Texture3D_float4(min(table_lists.Load((((((_107 + 1280u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_63, float3(_491, _474, _1800), 0.0f);
            float _1847 = _1845.x;
            float _1848 = _1845.y;
            float _1849 = _1845.z;
            float _1850 = asfloat(_1791);
            float _1851 = mad(_1202, _1850, mad(_1200, _1807, _1802));
            float4 _1865 = heap_Texture3D_float4(min(table_lists.Load((((((_107 + 2560u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_63, float3(_491, _474, _1800), 0.0f);
            float _1867 = _1865.x;
            float _1868 = _1865.y;
            float _1869 = _1865.z;
            float4 _1884 = heap_Texture3D_float4(min(table_lists.Load((((((_107 + 2944u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_63, float3(_491, _474, _1800), 0.0f);
            float _1886 = _1884.x;
            float _1887 = _1884.y;
            float _1888 = _1884.z;
            float4 _1903 = heap_Texture3D_float4(min(table_lists.Load((((((_107 + 2656u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_63, float3(_491, _474, _1800), 0.0f);
            float _1908 = (-0.0f) - _1851;
            float _1909 = mad(_1908, _1201, _1801);
            float _1910 = mad(_1908, _1200, _1807);
            float _1911 = mad(_1908, _1202, _1850);
            float _1913 = _1909 * _1909;
            float _1916 = 1.0f - _889;
            uint _1919 = (_870 + 176u) >> 2u;
            float4 _1930 = asfloat(uint4(_764, heap_ByteAddressBuffer(_871).Load(((_1919 + 1u) << 2u)), heap_ByteAddressBuffer(_871).Load(((_1919 + 2u) << 2u)), heap_ByteAddressBuffer(_871).Load(((_1919 + 3u) << 2u))));
            float _1932 = _1930.z;
            float _1933 = _1930.w;
            uint _1935 = (_870 + 192u) >> 2u;
            float2 _1942 = asfloat(heap_ByteAddressBuffer(_871).Load2(((_1935) << 2u)));
            float _1943 = _1942.x;
            uint _1946 = (_870 + 224u) >> 2u;
            float3 _1956 = asfloat(heap_ByteAddressBuffer(_871).Load3(((_1946) << 2u)));
            float _1957 = _1956.x;
            uint _1961 = (0.0f < _1851) ? 1065353216u : 0u;
            float _1962 = _1916 + sqrt(mad(_1911, _1911, mad(_1910, _1910, _1913)));
            float _1963 = clamp(_1962, 0.0f, 1.0f);
            uint _1964 = asuint(_1963);
            float _1972 = (((_1961 | _1964) & 2147483647u) == 0u) ? asfloat(_1961 & _1964) : max(asfloat(_1961), _1963);
            float _1973 = _1957 * _1698;
            float _1978 = clamp(_1973, 0.0f, 1.0f);
            float _1979 = _1932 - _1978;
            float _1980 = _1933 * _1979;
            float _1985 = _1980;
            float _1986 = _1828 * _1451;
            float _1988 = abs(_1451);
            float _1992 = _1829 * _1451;
            float _1997 = _1830 * _1451;
            float _2002 = _1847 * _1586;
            float _2004 = abs(_1586);
            float _2008 = _1848 * _1586;
            float _2013 = _1849 * _1586;
            bool _2018 = _1932 > _1978;
            float _2019 = _1985 + _1978;
            float _2021 = _1932 * _1978;
            float _2027 = _2018 ? (_2021) : _1978;
            float _2028 = 1.0f / (_2018 ? _2019 : _1985);
            float _2029 = _2018 ? _2028 : _1985;
            float _2030 = _2027 * _2029;
            float _2036 = _2018 ? (_2030) : _1978;
            bool _2037 = !_2018;
            float _2038 = 1.00000095367431640625f - _2036;
            float _2042 = 1.0f - _1932;
            float _2043 = _2037 ? _2042 : _1847;
            float _2044 = (-1.0f) + _2036;
            float _2045 = _2037 ? _2044 : _2036;
            float _2046 = (_2037 ? _2038 : asfloat(_1666)) - _2029;
            float _2048 = _2043 * _2045;
            float _2055 = 1.0f / (_2037 ? _2046 : _2029);
            float _2058 = _2037 ? mad(_2037 ? (_2048) : _2036, _2037 ? _2055 : _2029, 1.0f) : _2036;
            float _2060 = (_2002) + (_1986);
            float _2061 = (_2013) + (_1997);
            float _2062 = (_2008) + (_1992);
            float _2068 = _1930.y + (-1.0f);
            float _2071 = mad(_2060, _1972, _1903.x);
            float _2072 = mad(_2062, _1972, _1903.y);
            float _2073 = mad(_2061, _1972, _1903.z);
            float _2074 = mad(_2068, clamp(((asuint(_2058) & 2147483647u) == 0u) ? _2058 : max(_2058, _2058), 0.0f, 1.0f), 1.0f);
            float _2077 = 9.9999997473787516355514526367188e-05f * _2074;
            float _2080 = _2077;
            uint _2084 = (_128 + 2592u) >> 2u;
            float4 _2097 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_2084) << 2u)));
            float _2098 = _2097.x;
            float _2099 = _2097.y;
            float _2100 = _2097.z;
            float _2101 = _2097.w;
            uint _2104 = (_128 + 1152u) >> 2u;
            float2 _2111 = asfloat(heap_ByteAddressBuffer(_129).Load2(((_2104) << 2u)));
            float _2112 = _2111.x;
            float _2115 = _1942.y - _1943;
            float _2116 = _2098 * _2071;
            float _2121 = _2116;
            float _2122 = _2099 * _2072;
            float _2127 = _2122;
            float _2128 = _2100 * _2073;
            float _2133 = _2128;
            float _2134 = mad(_2115, clamp(mad(_1720, _1956.y, _1956.z), 0.0f, 1.0f), _1943);
            float _2135 = _2080 * _2134;
            float _2140 = _2135;
            float _2141 = _2140 * _1867;
            float _2142 = abs(_2140);
            float _2146 = _2141;
            uint _2147 = asuint(_2146);
            float _2148 = _2140 * _1868;
            float _2152 = _2148;
            uint _2153 = asuint(_2152);
            float _2154 = _2140 * _1869;
            float _2158 = _2154;
            uint _2159 = asuint(_2158);
            float _2160 = _2140 * _1886;
            float _2164 = _2160;
            float _2166 = _2140 * _1887;
            float _2170 = _2166;
            float _2172 = _2140 * _1888;
            float _2176 = _2172;
            float _2178 = _2133 * _2140;
            float _2182 = _2178;
            float _2189 = (((_2147 | _2153) & 2147483647u) == 0u) ? asfloat(_2147 & _2153) : max(_2146, _2152);
            uint _2191 = asuint(_2189);
            float _2197 = (((_2191 | _2159) & 2147483647u) == 0u) ? asfloat(_2191 & _2159) : max(_2189, _2158);
            float _2199 = _2121 * _2140;
            float _2203 = _2199;
            float _2204 = _2127 * _2140;
            float _2208 = _2204;
            float _2209 = _2112 * _2197;
            uint _3486;
            uint _3487;
            uint _3488;
            uint _3489;
            uint _3490;
            uint _3491;
            uint _3492;
            uint _3493;
            uint _3494;
            uint _3495;
            uint _3496;
            uint _3497;
            uint _3498;
            uint _3499;
            uint _3500;
            if ((0.0f < _1731) && (_1284 > _1731))
            {
                float _2220 = asfloat(heap_ByteAddressBuffer(_129).Load((((_128 + 1008u)) & 0xFFFFFFFCu)));
                float4 _2238 = heap_Texture3D_float4(min(table_lists.Load((((((_107 + 832u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_64, float3(mad(_2220, _1700, 0.5f), mad(_2220, _1699, 0.5f), _1731), 0.0f);
                float _2240 = _2238.x;
                float _2241 = _2238.y;
                float _2242 = _2238.z;
                float _2243 = _2238.w;
                uint _3311;
                if ((0.0f < _2243) || ((0.0f < _2242) || ((0.0f < _2240) || (0.0f < _2241))))
                {
                    float _2251 = _705 + _1699;
                    float _2252 = _704 + _1700;
                    float _2253 = _706 + _1701;
                    float _2254 = _2251 * _2251;
                    uint _2259 = (_128 + 2624u) >> 2u;
                    float3 _2269 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_2259) << 2u)));
                    float _2272 = _2269.z;
                    float _2273 = sqrt(mad(_2253, _2253, mad(_2252, _2252, _2254)));
                    float _2274 = 32.0f * _1731;
                    float _2278 = clamp(_2274, 0.0f, 1.0f);
                    float _2279 = _2278 * _2240;
                    float _2280 = abs(_2278);
                    float _2284 = _2279;
                    float _2285 = _2278 * _2241;
                    float _2289 = _2285;
                    float _2290 = _2278 * _2242;
                    float _2294 = _2290;
                    float _2295 = _2278 * _2243;
                    float _2299 = _2295;
                    float _2301 = clamp(mad(_2273, _2269.x, _2269.y), 0.0f, 1.0f);
                    bool _2302 = 0.0f < _2301;
                    uint _2386;
                    uint _2387;
                    if (_2302)
                    {
                        float _2306 = _2294 + _2299;
                        float4 _2322 = heap_Texture3D_float4(min(table_lists.Load((((((_107 + 768u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_65, float3(mad(_2272, _1700, _1219), mad(_2272, _1699, _1220), mad(_2272, _1701, _1221)), 0.0f);
                        float _2326 = _2284 + _2289;
                        float _2327 = _2326 + _2306;
                        float _2328 = 1.0f / _2327;
                        uint _2331 = (_128 + 2608u) >> 2u;
                        float4 _2344 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_2331) << 2u)));
                        float _2346 = _2344.y;
                        float _2349 = _2346 * _2289;
                        float _2357 = mad(_2344.z, _2294, mad(_2344.w, _2299, mad(_2344.x, _2284, _2349)));
                        float _2358 = _2357 * _2328;
                        float _2363 = _2358;
                        float _2364 = _2363 * _2301;
                        float _2369 = _2364;
                        float _2370 = (-0.5f) + _2322.x;
                        float _2372 = (-0.5f) + _2322.y;
                        float _2373 = _2370 * _2369;
                        float _2375 = abs(_2369);
                        float _2380 = _2372 * _2369;
                        _2386 = asuint(_2380);
                        _2387 = asuint(_2373);
                    }
                    else
                    {
                        _2386 = 0u;
                        _2387 = 0u;
                    }
                    bool _2388 = !_2302;
                    float _2391 = asfloat(_2388 ? 0u : _2387);
                    float _2392 = _2391 + _1701;
                    float _2394 = asfloat(_2388 ? 0u : _2386) + _1699;
                    float _2395 = _2391 + _1700;
                    uint _2398 = (_128 + 1968u) >> 2u;
                    float3 _2408 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_2398) << 2u)));
                    uint _2414 = (_128 + 1984u) >> 2u;
                    float3 _2424 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_2414) << 2u)));
                    float _2428 = _162.x;
                    float _2429 = _162.y;
                    float _2430 = _162.z;
                    uint _2446 = min(table_lists.Load((((((_107 + 768u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                    float4 _2451 = heap_Texture3D_float4(_2446).SampleLevel(_66, float3(mad(_2429, _2395, _2424.x), mad(_2429, _2394, _2424.y), mad(_2429, _2392, _2424.z)), 0.0f);
                    float4 _2455 = heap_Texture3D_float4(_2446).SampleLevel(_66, float3(mad(_2428, _2395, _2408.x), mad(_2428, _2394, _2408.y), mad(_2428, _2392, _2408.z)), 0.0f);
                    uint _2487;
                    uint _2488;
                    if (_2273 < abs(_1067))
                    {
                        uint _2463 = (_128 + 2000u) >> 2u;
                        float3 _2473 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_2463) << 2u)));
                        float4 _2481 = heap_Texture3D_float4(_2446).SampleLevel(_66, float3(mad(_2430, _2395, _2473.x), mad(_2430, _2394, _2473.y), mad(_2430, _2392, _2473.z)), 0.0f);
                        _2487 = asuint(_2481.x);
                        _2488 = asuint(_2481.y);
                    }
                    else
                    {
                        _2487 = 1056964608u;
                        _2488 = 1056964608u;
                    }
                    float _2489 = mad(_2455.x, 2.0f, -1.0f);
                    float _2490 = mad(_2451.x, 2.0f, -1.0f);
                    float _2492 = mad(asfloat(_2487), 2.0f, -1.0f);
                    float _2493 = mad(_2455.y, 2.0f, -1.0f);
                    float _2494 = mad(_2451.y, 2.0f, -1.0f);
                    float _2496 = mad(asfloat(_2488), 2.0f, -1.0f);
                    uint _2698;
                    if (0.0f < _2284)
                    {
                        uint _2500 = (_128 + 2384u) >> 2u;
                        float4 _2513 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_2500) << 2u)));
                        float _2516 = _2513.z;
                        uint _2520 = (_128 + 2976u) >> 2u;
                        float4 _2533 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_2520) << 2u)));
                        float _2534 = _2533.x;
                        float _2535 = _2533.y;
                        float _2536 = _2533.z;
                        float _2537 = _2533.w;
                        uint _2540 = (_128 + 2992u) >> 2u;
                        float4 _2553 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_2540) << 2u)));
                        uint _2560 = (_128 + 3008u) >> 2u;
                        float4 _2570 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_2560) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_2560 + 2u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_2560 + 3u) << 2u))));
                        float _2571 = _2570.x;
                        uint _2576 = (_128 + 3024u) >> 2u;
                        float4 _2589 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_2576) << 2u)));
                        float _2590 = _2589.x;
                        float _2591 = _2589.y;
                        float _2592 = _2589.z;
                        float _2593 = _2589.w;
                        uint _2596 = (_128 + 3040u) >> 2u;
                        float4 _2609 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_2596) << 2u)));
                        float _2614 = _2513.w - _2516;
                        float _2615 = _2591 * _2490;
                        float _2621 = _2553.y - _2535;
                        float _2623 = clamp(mad(_1731, _2570.w, _2570.z), 0.0f, 1.0f);
                        float _2624 = _2553.x - _2534;
                        float _2625 = _2590 * _2489;
                        float _2631 = mad(_2609.y, _2494, _2615);
                        float _2632 = _2592 * _2492;
                        float _2638 = mad(_2621, _2623, _2535);
                        float _2639 = _2553.z - _2536;
                        float _2642 = _2609.w - _2593;
                        float _2643 = _2631 * _2638;
                        float _2650 = _2553.w - _2537;
                        float _2654 = _2571 * _2284;
                        float _2660 = clamp(_2654, 0.0f, 1.0f);
                        float _2661 = mad(_2650, _2623, _2537);
                        float _2663 = _2661 * _2660;
                        float _2668 = _2663;
                        float _2669 = mad(_2642, _2284, _2593) + mad(mad(_2609.z, _2496, _2632), mad(_2639, _2623, _2536), mad(mad(_2609.x, _2493, _2625), mad(_2624, _2623, _2534), _2643));
                        float _2670 = _2668 * _2669;
                        float _2675 = _2670;
                        float _2680 = ((asuint(_2675) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2675);
                        float _2681 = _2284 - _2680;
                        float _2685 = mad(_2614, clamp(mad(abs(_2681), _2513.y, _2513.x), 0.0f, 1.0f), _2516);
                        float _2686 = _2685 * _2680;
                        float _2691 = _2686;
                        _2698 = asuint(((asuint(_2691) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2691));
                    }
                    else
                    {
                        _2698 = 0u;
                    }
                    uint _2903;
                    if (0.0f < _2289)
                    {
                        uint _2701 = (_128 + 2384u) >> 2u;
                        float4 _2714 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_2701) << 2u)));
                        float _2717 = _2714.z;
                        uint _2721 = (_128 + 3088u) >> 2u;
                        float4 _2734 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_2721) << 2u)));
                        float _2735 = _2734.x;
                        float _2736 = _2734.y;
                        float _2737 = _2734.z;
                        float _2738 = _2734.w;
                        uint _2741 = (_128 + 3104u) >> 2u;
                        float4 _2754 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_2741) << 2u)));
                        uint _2761 = (_128 + 3120u) >> 2u;
                        float4 _2771 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_2761) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_2761 + 2u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_2761 + 3u) << 2u))));
                        float _2772 = _2771.x;
                        uint _2777 = (_128 + 3136u) >> 2u;
                        float4 _2790 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_2777) << 2u)));
                        float _2791 = _2790.x;
                        float _2792 = _2790.y;
                        float _2793 = _2790.z;
                        float _2794 = _2790.w;
                        uint _2797 = (_128 + 3152u) >> 2u;
                        float4 _2810 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_2797) << 2u)));
                        float _2815 = _2714.w - _2717;
                        float _2816 = _2792 * _2490;
                        float _2822 = _2754.y - _2736;
                        float _2824 = clamp(mad(_1731, _2771.w, _2771.z), 0.0f, 1.0f);
                        float _2825 = _2754.x - _2735;
                        float _2826 = _2791 * _2489;
                        float _2832 = mad(_2810.y, _2494, _2816);
                        float _2833 = _2793 * _2492;
                        float _2839 = mad(_2822, _2824, _2736);
                        float _2840 = _2754.z - _2737;
                        float _2843 = _2810.w - _2794;
                        float _2844 = _2832 * _2839;
                        float _2851 = _2754.w - _2738;
                        float _2855 = _2772 * _2289;
                        float _2861 = clamp(_2855, 0.0f, 1.0f);
                        float _2862 = mad(_2851, _2824, _2738);
                        float _2864 = _2862 * _2861;
                        float _2869 = _2864;
                        float _2870 = mad(_2843, _2289, _2794) + mad(mad(_2810.z, _2496, _2833), mad(_2840, _2824, _2737), mad(mad(_2810.x, _2493, _2826), mad(_2825, _2824, _2735), _2844));
                        float _2871 = _2869 * _2870;
                        float _2876 = _2871;
                        float _2881 = ((asuint(_2876) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2876);
                        float _2882 = _2289 - _2881;
                        float _2886 = mad(_2815, clamp(mad(abs(_2882), _2714.y, _2714.x), 0.0f, 1.0f), _2717);
                        float _2887 = _2886 * _2881;
                        float _2892 = _2887;
                        uint _2893 = asuint(_2892);
                        _2903 = asuint((((_2698 | _2893) & 2147483647u) == 0u) ? asfloat(_2698 & _2893) : max(asfloat(_2698), _2892));
                    }
                    else
                    {
                        _2903 = _2698;
                    }
                    uint _3106;
                    if (0.0f < _2294)
                    {
                        uint _2906 = (_128 + 2384u) >> 2u;
                        float4 _2919 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_2906) << 2u)));
                        float _2922 = _2919.z;
                        uint _2925 = (_128 + 3200u) >> 2u;
                        float4 _2938 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_2925) << 2u)));
                        float _2939 = _2938.x;
                        float _2940 = _2938.y;
                        float _2941 = _2938.z;
                        float _2942 = _2938.w;
                        uint _2945 = (_128 + 3216u) >> 2u;
                        float4 _2958 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_2945) << 2u)));
                        uint _2964 = (_128 + 3232u) >> 2u;
                        float4 _2974 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_2964) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_2964 + 2u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_2964 + 3u) << 2u))));
                        float _2975 = _2974.x;
                        uint _2980 = (_128 + 3248u) >> 2u;
                        float4 _2993 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_2980) << 2u)));
                        float _2994 = _2993.x;
                        float _2995 = _2993.y;
                        float _2996 = _2993.z;
                        float _2997 = _2993.w;
                        uint _3000 = (_128 + 3264u) >> 2u;
                        float4 _3013 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_3000) << 2u)));
                        float _3018 = _2919.w - _2922;
                        float _3019 = _2995 * _2490;
                        float _3025 = _2958.y - _2940;
                        float _3027 = clamp(mad(_1731, _2974.w, _2974.z), 0.0f, 1.0f);
                        float _3028 = _2958.x - _2939;
                        float _3029 = _2994 * _2489;
                        float _3035 = mad(_3013.y, _2494, _3019);
                        float _3036 = _2996 * _2492;
                        float _3042 = mad(_3025, _3027, _2940);
                        float _3043 = _2958.z - _2941;
                        float _3046 = _3013.w - _2997;
                        float _3047 = _3035 * _3042;
                        float _3054 = _2958.w - _2942;
                        float _3058 = _2975 * _2294;
                        float _3064 = clamp(_3058, 0.0f, 1.0f);
                        float _3065 = mad(_3054, _3027, _2942);
                        float _3067 = _3065 * _3064;
                        float _3072 = _3067;
                        float _3073 = mad(_3046, _2294, _2997) + mad(mad(_3013.z, _2496, _3036), mad(_3043, _3027, _2941), mad(mad(_3013.x, _2493, _3029), mad(_3028, _3027, _2939), _3047));
                        float _3074 = _3072 * _3073;
                        float _3079 = _3074;
                        float _3084 = ((asuint(_3079) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3079);
                        float _3085 = _2294 - _3084;
                        float _3089 = mad(_3018, clamp(mad(abs(_3085), _2919.y, _2919.x), 0.0f, 1.0f), _2922);
                        float _3090 = _3089 * _3084;
                        float _3095 = _3090;
                        uint _3096 = asuint(_3095);
                        _3106 = asuint((((_2903 | _3096) & 2147483647u) == 0u) ? asfloat(_2903 & _3096) : max(asfloat(_2903), _3095));
                    }
                    else
                    {
                        _3106 = _2903;
                    }
                    uint _11913;
                    if (0.0f < _2299)
                    {
                        uint _3109 = (_128 + 2384u) >> 2u;
                        float4 _3122 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_3109) << 2u)));
                        float _3125 = _3122.z;
                        uint _3129 = (_128 + 3312u) >> 2u;
                        float4 _3142 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_3129) << 2u)));
                        float _3143 = _3142.x;
                        float _3144 = _3142.y;
                        float _3145 = _3142.z;
                        float _3146 = _3142.w;
                        uint _3149 = (_128 + 3328u) >> 2u;
                        float4 _3162 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_3149) << 2u)));
                        uint _3169 = (_128 + 3344u) >> 2u;
                        float4 _3179 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_3169) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_3169 + 2u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_3169 + 3u) << 2u))));
                        float _3180 = _3179.x;
                        uint _3185 = (_128 + 3360u) >> 2u;
                        float4 _3198 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_3185) << 2u)));
                        float _3199 = _3198.x;
                        float _3200 = _3198.y;
                        float _3201 = _3198.z;
                        float _3202 = _3198.w;
                        uint _3205 = (_128 + 3376u) >> 2u;
                        float4 _3218 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_3205) << 2u)));
                        float _3223 = _3122.w - _3125;
                        float _3224 = _3200 * _2490;
                        float _3230 = _3162.y - _3144;
                        float _3232 = clamp(mad(_1731, _3179.w, _3179.z), 0.0f, 1.0f);
                        float _3233 = _3162.x - _3143;
                        float _3234 = _3199 * _2489;
                        float _3240 = mad(_3218.y, _2494, _3224);
                        float _3241 = _3201 * _2492;
                        float _3247 = mad(_3230, _3232, _3144);
                        float _3248 = _3162.z - _3145;
                        float _3252 = _3240 * _3247;
                        float _3258 = _3162.w - _3146;
                        float _3259 = _3218.w - _3202;
                        float _3261 = _3180 * _2299;
                        float _3267 = clamp(_3261, 0.0f, 1.0f);
                        float _3269 = mad(_3258, _3232, _3146);
                        float _3272 = _3269 * _3267;
                        float _3277 = _3272;
                        float _3278 = mad(_3259, _2299, _3202) + mad(mad(_3218.z, _2496, _3241), mad(_3248, _3232, _3145), mad(mad(_3218.x, _2493, _3234), mad(_3233, _3232, _3143), _3252));
                        float _3279 = _3277 * _3278;
                        float _3284 = _3279;
                        float _3289 = ((asuint(_3284) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3284);
                        float _3290 = _2299 - _3289;
                        float _3294 = mad(_3223, clamp(mad(abs(_3290), _3122.y, _3122.x), 0.0f, 1.0f), _3125);
                        float _3295 = _3294 * _3289;
                        float _3300 = _3295;
                        uint _3301 = asuint(_3300);
                        _11913 = asuint((((_3106 | _3301) & 2147483647u) == 0u) ? asfloat(_3106 & _3301) : max(asfloat(_3106), _3300));
                    }
                    else
                    {
                        _11913 = _3106;
                    }
                    _3311 = _11913;
                }
                else
                {
                    _3311 = 0u;
                }
                float _3312 = asfloat(_3311);
                float _3317 = clamp(((_3311 & 2147483647u) == 0u) ? _3312 : max(_3312, _3312), 0.0f, 1.0f);
                uint _3321 = (_128 + 656u) >> 2u;
                float3 _3331 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_3321) << 2u)));
                float _3332 = _3331.x;
                float _3333 = _3331.y;
                float _3334 = _3331.z;
                uint _3337 = (_128 + 848u) >> 2u;
                float3 _3347 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_3337) << 2u)));
                float _3348 = _3347.x;
                float _3349 = _3347.y;
                float _3350 = _3347.z;
                uint _3353 = (_128 + 944u) >> 2u;
                float3 _3363 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_3353) << 2u)));
                float _3364 = _3363.x;
                float _3365 = _3363.y;
                float _3366 = _3363.z;
                uint _3369 = (_128 + 1952u) >> 2u;
                float3 _3379 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_3369) << 2u)));
                float _3383 = _3348 * _3317;
                float _3385 = abs(_3317);
                float _3388 = _3383;
                uint _3389 = asuint(_3388);
                float _3390 = _3349 * _3317;
                float _3394 = _3390;
                uint _3395 = asuint(_3394);
                float _3396 = _3350 * _3317;
                float _3400 = _3396;
                uint _3401 = asuint(_3400);
                float _3414 = (((_3389 | _3395) & 2147483647u) == 0u) ? asfloat(_3389 & _3395) : max(_3388, _3394);
                uint _3416 = asuint(_3414);
                float _3422 = (((_3416 | _3401) & 2147483647u) == 0u) ? asfloat(_3416 & _3401) : max(_3414, _3400);
                float _3423 = _3365 * _3422;
                float _3425 = abs(_3422);
                float _3428 = _3423;
                float _3429 = _3364 * _3422;
                float _3433 = _3429;
                float _3434 = _3366 * _3422;
                float _3438 = _3434;
                float _3439 = _3332 * _3422;
                float _3445 = _3333 * _3422;
                float _3451 = _3428 * _3428;
                float _3452 = _3334 * _3422;
                float _3458 = _3422 + _2197;
                float _3462 = sqrt(mad(_3438, _3438, mad(_3433, _3433, _3451)));
                float _3464 = (-0.0f) - _3379.x;
                float _3465 = _3462 * _3464;
                float _3466 = abs(_3462);
                float _3472 = (-0.0f) - _3379.y;
                float _3473 = _3462 * _3472;
                float _3479 = (-0.0f) - _3379.z;
                float _3480 = _3462 * _3479;
                _3486 = asuint(mad(_3365, _3317, _2170));
                _3487 = asuint(mad(_3364, _3317, _2164));
                _3488 = asuint(mad(_3366, _3317, _2176));
                _3489 = asuint(_3480);
                _3490 = asuint(_3462);
                _3491 = asuint(_3473);
                _3492 = asuint(_3465);
                _3493 = _3401;
                _3494 = _3395;
                _3495 = _3389;
                _3496 = asuint(_3458);
                _3497 = asuint(_3452);
                _3498 = asuint(_3439);
                _3499 = asuint(_3445);
                _3500 = asuint(_3317);
            }
            else
            {
                _3486 = asuint(_2170);
                _3487 = asuint(_2164);
                _3488 = asuint(_2176);
                _3489 = 0u;
                _3490 = 0u;
                _3491 = 0u;
                _3492 = 0u;
                _3493 = 0u;
                _3494 = 0u;
                _3495 = 0u;
                _3496 = asuint(_2197);
                _3497 = 0u;
                _3498 = 0u;
                _3499 = 0u;
                _3500 = 0u;
            }
            uint _3501 = 1756u + _269;
            uint _3829;
            uint _3830;
            uint _3831;
            uint _3832;
            uint _3833;
            uint _3834;
            uint _3835;
            uint _3836;
            uint _3837;
            uint _3838;
            uint _3839;
            uint _3840;
            uint _3841;
            if (asfloat(heap_ByteAddressBuffer(_259).Load(((((_3501 < _269) ? 1756u : _3501)) & 0xFFFFFFFCu))) > _1701)
            {
                float4 _3516 = asfloat(uint4(_764, _764, _764, heap_ByteAddressBuffer(_129).Load(((((_128 + 1968u) >> 2u) + 3u) << 2u))));
                float _3517 = _3516.w;
                uint _3519 = (_128 + 2624u) >> 2u;
                float2 _3526 = asfloat(heap_ByteAddressBuffer(_129).Load2(((_3519) << 2u)));
                float _3530 = clamp(mad(_1698, _3526.x, _3526.y), 0.0f, 1.0f);
                float _3531 = _3517 * _3530;
                float _3536 = _3531;
                uint _3599;
                uint _3600;
                if (0.0f < _3536)
                {
                    uint _3540 = (_128 + 2032u) >> 2u;
                    float3 _3550 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_3540) << 2u)));
                    float3 _3561 = asfloat(uint3(_764, _764, heap_ByteAddressBuffer(_129).Load(((((_128 + 2640u) >> 2u) + 2u) << 2u))));
                    float _3562 = _3561.z;
                    float4 _3580 = heap_Texture3D_float4(min(table_lists.Load((((((_107 + 768u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_65, float3(mad(_3562, _1700, _3550.x), mad(_3562, _1699, _3550.y), mad(_3562, _1701, _3550.z)), 0.0f);
                    float _3584 = (-0.5f) + _3580.x;
                    float _3585 = (-0.5f) + _3580.y;
                    float _3586 = _3584 * _3536;
                    float _3588 = abs(_3536);
                    float _3593 = _3585 * _3536;
                    _3599 = asuint(_3586);
                    _3600 = asuint(_3593);
                }
                else
                {
                    _3599 = 0u;
                    _3600 = 0u;
                }
                float _3601 = asfloat(_3599);
                float _3602 = _3601 + _1700;
                float _3604 = asfloat(_3600) + _1699;
                float _3605 = _3601 + _1701;
                uint _3608 = (_128 + 528u) >> 2u;
                float2 _3615 = asfloat(heap_ByteAddressBuffer(_129).Load2(((_3608) << 2u)));
                uint _3620 = (_128 + 544u) >> 2u;
                float2 _3627 = asfloat(heap_ByteAddressBuffer(_129).Load2(((_3620) << 2u)));
                uint _3645 = 56u + _212;
                float _3652 = 1.0f - _3627.y;
                float _3654 = 1.0000000116860974230803549289703e-07f + asfloat(uint4(_764, _764, _764, heap_ByteAddressBuffer(_129).Load(((((_128 + 2672u) >> 2u) + 3u) << 2u)))).w;
                float _3656 = (-0.0f) - _3615.y;
                float _3658 = 1.0f / _3654;
                float4 _3674 = heap_Texture2D_float4(min(table_lists.Load((((((_107 + 800u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_67, float2(mad(_3615.x, _3602, _3627.x), mad(_3604, _3656, _3652)), 0.0f);
                float _3677 = _3674.y;
                float _3678 = _3674.z;
                float _3681 = _3677 - asfloat(heap_ByteAddressBuffer(_129).Load((((_128 + 2864u)) & 0xFFFFFFFCu)));
                float _3682 = _3674.x - _3605;
                float _3685 = _3682 * _3658;
                float _3691 = clamp(_3685, 0.0f, 1.0f);
                uint _3693 = (_1701 < _3681) ? 0u : 1065353216u;
                float _3695 = _3691 * _3678;
                float _3700 = _3695;
                uint _3701 = (asfloat(heap_ByteAddressBuffer(_192).Load(((((_3645 < _212) ? 56u : _3645)) & 0xFFFFFFFCu))) < _1668) ? (((0.0f < _3677) && (_3605 < _3677)) ? 1065353216u : 0u) : _1653;
                uint _11899;
                uint _11900;
                uint _11901;
                uint _11902;
                uint _11903;
                uint _11904;
                uint _11905;
                uint _11906;
                uint _11907;
                uint _11908;
                uint _11909;
                uint _11910;
                uint _11911;
                uint _11912;
                if (0.0f < _3700)
                {
                    uint _3705 = (_128 + 624u) >> 2u;
                    float3 _3715 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_3705) << 2u)));
                    uint _3721 = (_128 + 720u) >> 2u;
                    float2 _3728 = asfloat(heap_ByteAddressBuffer(_129).Load2(((_3721) << 2u)));
                    float _3729 = _3728.x;
                    float _3730 = _3728.y;
                    uint _3733 = (_128 + 816u) >> 2u;
                    float3 _3743 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_3733) << 2u)));
                    float _3744 = _3743.x;
                    float _3745 = _3743.y;
                    float _3746 = _3743.z;
                    uint _3749 = (_128 + 912u) >> 2u;
                    float3 _3759 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_3749) << 2u)));
                    float _3763 = _3744 * _3700;
                    float _3765 = abs(_3700);
                    float _3768 = _3763;
                    uint _3769 = asuint(_3768);
                    float _3770 = _3745 * _3700;
                    float _3774 = _3770;
                    uint _3775 = asuint(_3774);
                    float _3776 = _3746 * _3700;
                    float _3780 = _3776;
                    uint _3781 = asuint(_3780);
                    float _3797 = (((_3769 | _3775) & 2147483647u) == 0u) ? asfloat(_3769 & _3775) : max(_3768, _3774);
                    uint _3799 = asuint(_3797);
                    float _3805 = (((_3799 | _3781) & 2147483647u) == 0u) ? asfloat(_3799 & _3781) : max(_3797, _3780);
                    float _3816 = _3729 * _3805;
                    float _3818 = abs(_3805);
                    float _3823 = _3730 * _3805;
                    _11899 = _3701;
                    _11900 = asuint(mad(_3759.y, _3700, asfloat(_3486)));
                    _11901 = asuint(mad(_3759.x, _3700, asfloat(_3487)));
                    _11902 = asuint(mad(_3759.z, _3700, asfloat(_3488)));
                    _11903 = _3781;
                    _11904 = _3693;
                    _11905 = _3775;
                    _11906 = _3769;
                    _11907 = asuint(_3805);
                    _11908 = asuint(mad(_3715.z, _3805, asfloat(_3497)));
                    _11909 = asuint(mad(_3715.x, _3805, asfloat(_3498)));
                    _11910 = asuint(mad(_3715.y, _3805, asfloat(_3499)));
                    _11911 = asuint(_3823);
                    _11912 = asuint(_3816);
                }
                else
                {
                    _11899 = _3701;
                    _11900 = _3486;
                    _11901 = _3487;
                    _11902 = _3488;
                    _11903 = 0u;
                    _11904 = _3693;
                    _11905 = 0u;
                    _11906 = 0u;
                    _11907 = 0u;
                    _11908 = _3497;
                    _11909 = _3498;
                    _11910 = _3499;
                    _11911 = 0u;
                    _11912 = 0u;
                }
                _1654 = _11899;
                _3829 = _11900;
                _3830 = _11901;
                _3831 = _11902;
                _3832 = _11903;
                _3833 = _11904;
                _3834 = _11905;
                _3835 = _11906;
                _3836 = _11907;
                _3837 = _11908;
                _3838 = _11909;
                _3839 = _11910;
                _3840 = _11911;
                _3841 = _11912;
            }
            else
            {
                _1654 = _1653;
                _3829 = _3486;
                _3830 = _3487;
                _3831 = _3488;
                _3832 = 0u;
                _3833 = 1065353216u;
                _3834 = 0u;
                _3835 = 0u;
                _3836 = 0u;
                _3837 = _3497;
                _3838 = _3498;
                _3839 = _3499;
                _3840 = 0u;
                _3841 = 0u;
            }
            float _3842 = asfloat(_3836);
            float _3844 = _3842 + asfloat(_3496);
            uint _3845 = asuint(_3844);
            float _3846 = _1698 - _1398;
            float _3847 = _705 + _1699;
            float _3848 = _704 + _1700;
            float _3849 = _3846 * _1587;
            float _3855 = clamp(_3849, 0.0f, 1.0f);
            float _3856 = _706 + _1701;
            uint _3858 = asuint(mad(_2111.y, _3842, _2209));
            uint _3861 = (_128 + 496u) >> 2u;
            float4 _3874 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_3861) << 2u)));
            float _3879 = _3874.w;
            uint _3881 = (_128 + 512u) >> 2u;
            float4 _3894 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_3881) << 2u)));
            float _3895 = _3894.x;
            float _3896 = _3894.y;
            float _3897 = _3894.z;
            float _3898 = _3894.w;
            float _3899 = _3898 * _3842;
            uint _3905 = asuint(_3899);
            uint _4943;
            uint _4944;
            uint _4945;
            uint _4946;
            uint _4947;
            uint _4948;
            uint _4949;
            uint _4950;
            uint _4951;
            uint _4952;
            uint _4953;
            uint _4954;
            uint _4955;
            uint _4956;
            uint _4957;
            uint _4958;
            uint _4959;
            uint _4960;
            uint _4961;
            uint _4962;
            uint _4963;
            uint _4964;
            if (1.00000011920928955078125f > _3855)
            {
                float _3908 = 32.0f * _3855;
                uint _3911 = uint(_3908);
                uint _3914 = (_3911 << 2u) + (_3911 << 1u);
                uint _3926 = min(table_lists.Load((((((_107 + 1856u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                uint _3933 = WaveActiveBitOr(heap_Texture3D_uint4(_3926).Load(int4(uint3(_1091, _1092, 5u + _3914), 0u)).x);
                uint _11856;
                uint _11858;
                uint _11860;
                uint _11862;
                uint _11864;
                uint _11866;
                uint _11868;
                uint _11870;
                uint _11872;
                uint _11874;
                uint _11876;
                uint _11878;
                uint _11880;
                uint _11882;
                uint _11884;
                uint _11886;
                uint _11888;
                uint _11890;
                uint _11892;
                uint _11894;
                uint _11896;
                uint _11898;
                if (_3933 == 0u)
                {
                    _11856 = _3829;
                    _11858 = _3830;
                    _11860 = _3831;
                    _11862 = _2159;
                    _11864 = _2153;
                    _11866 = _2147;
                    _11868 = _3493;
                    _11870 = _3494;
                    _11872 = _3495;
                    _11874 = _3832;
                    _11876 = _3834;
                    _11878 = _3835;
                    _11880 = _3858;
                    _11882 = _3837;
                    _11884 = _3838;
                    _11886 = _3839;
                    _11888 = _3840;
                    _11890 = _3841;
                    _11892 = _3905;
                    _11894 = 0u;
                    _11896 = _3845;
                    _11898 = _3845;
                }
                else
                {
                    uint _3935 = firstbithigh(_3933);
                    uint _3939 = firstbitlow(_3933);
                    uint _3940 = 31u - ((_3935 == 4294967295u) ? 4294967295u : (31u - _3935));
                    uint _11855;
                    uint _11857;
                    uint _11859;
                    uint _11861;
                    uint _11863;
                    uint _11865;
                    uint _11867;
                    uint _11869;
                    uint _11871;
                    uint _11873;
                    uint _11875;
                    uint _11877;
                    uint _11879;
                    uint _11881;
                    uint _11883;
                    uint _11885;
                    uint _11887;
                    uint _11889;
                    uint _11891;
                    uint _11893;
                    uint _11895;
                    uint _11897;
                    if (_3939 > _3940)
                    {
                        _11855 = _3829;
                        _11857 = _3830;
                        _11859 = _3831;
                        _11861 = _2159;
                        _11863 = _2153;
                        _11865 = _2147;
                        _11867 = _3493;
                        _11869 = _3494;
                        _11871 = _3495;
                        _11873 = _3832;
                        _11875 = _3834;
                        _11877 = _3835;
                        _11879 = _3858;
                        _11881 = _3837;
                        _11883 = _3838;
                        _11885 = _3839;
                        _11887 = _3840;
                        _11889 = _3841;
                        _11891 = _3905;
                        _11893 = 0u;
                        _11895 = _3845;
                        _11897 = _3845;
                    }
                    else
                    {
                        uint _3945;
                        uint _3947;
                        uint _3949;
                        uint _3951;
                        uint _3953;
                        uint _3955;
                        uint _3957;
                        uint _3959;
                        uint _3961;
                        uint _3963;
                        uint _3965;
                        uint _3967;
                        uint _3969;
                        uint _3971;
                        uint _3973;
                        uint _3975;
                        uint _3977;
                        uint _3979;
                        uint _3981;
                        uint _3983;
                        uint _3985;
                        uint _3987;
                        uint _3942 = 0u;
                        uint _3944 = _3829;
                        uint _3946 = _3830;
                        uint _3948 = _3831;
                        uint _3950 = _2159;
                        uint _3952 = _2153;
                        uint _3954 = _2147;
                        uint _3956 = _3493;
                        uint _3958 = _3494;
                        uint _3960 = _3495;
                        uint _3962 = _3832;
                        uint _3964 = _3834;
                        uint _3966 = _3835;
                        uint _3968 = _3858;
                        uint _3970 = _3837;
                        uint _3972 = _3838;
                        uint _3974 = _3839;
                        uint _3976 = _3840;
                        uint _3978 = _3841;
                        uint _3980 = _3905;
                        uint _3982 = 0u;
                        uint _3984 = _3845;
                        uint _3986 = _3845;
                        uint _3988 = _3939;
                        uint _3990;
                        uint _3995;
                        bool _3996;
                        for (;;)
                        {
                            _3990 = WaveReadLaneFirst(_3988);
                            _3995 = WaveActiveBitOr(heap_Texture3D_uint4(_3926).Load(int4(uint3(_1091, _1092, _3990 + _3914), 0u)).x);
                            _3996 = _3995 == 0u;
                            if (_3996)
                            {
                                _3945 = _3944;
                                _3947 = _3946;
                                _3949 = _3948;
                                _3951 = _3950;
                                _3953 = _3952;
                                _3955 = _3954;
                                _3957 = _3956;
                                _3959 = _3958;
                                _3961 = _3960;
                                _3963 = _3962;
                                _3965 = _3964;
                                _3967 = _3966;
                                _3969 = _3968;
                                _3971 = _3970;
                                _3973 = _3972;
                                _3975 = _3974;
                                _3977 = _3976;
                                _3979 = _3978;
                                _3981 = _3980;
                                _3983 = _3982;
                                _3985 = _3984;
                                _3987 = _3986;
                            }
                            else
                            {
                                uint _4000;
                                uint _4002;
                                uint _4004;
                                uint _4018;
                                uint _4020;
                                uint _4022;
                                uint _4024;
                                uint _4028;
                                uint _4030;
                                uint _4032;
                                uint _4034;
                                uint _4036;
                                uint _4038;
                                uint _4040;
                                uint _4042;
                                uint _4044;
                                float _4438;
                                float _4657;
                                float _4666;
                                uint _4006;
                                uint _4008;
                                uint _4010;
                                uint _4012;
                                uint _4014;
                                uint _4016;
                                uint _4026;
                                uint _4873;
                                uint _4874;
                                uint _4875;
                                uint _4876;
                                uint _4877;
                                uint _4878;
                                uint _4879;
                                uint _4880;
                                uint _4881;
                                uint _4882;
                                uint _4883;
                                uint _4884;
                                uint _4885;
                                uint _4886;
                                uint _3997 = 0u;
                                uint _3999 = _3944;
                                uint _4001 = _3946;
                                uint _4003 = _3948;
                                uint _4005 = _3950;
                                uint _4007 = _3952;
                                uint _4009 = _3954;
                                uint _4011 = _3956;
                                uint _4013 = _3958;
                                uint _4015 = _3960;
                                uint _4017 = _3962;
                                uint _4019 = _3964;
                                uint _4021 = _3966;
                                uint _4023 = _3968;
                                uint _4025 = _3970;
                                uint _4027 = _3972;
                                uint _4029 = _3974;
                                uint _4031 = _3976;
                                uint _4033 = _3978;
                                uint _4035 = _3980;
                                uint _4037 = _3982;
                                uint _4039 = _3984;
                                uint _4041 = _3986;
                                uint _4043 = _3995;
                                uint _4045;
                                uint _4051;
                                uint _4057;
                                float _4071;
                                float _4072;
                                float _4073;
                                float _4075;
                                float _4076;
                                float _4077;
                                uint _4107;
                                uint _4115;
                                uint _4124;
                                uint _4133;
                                uint _4141;
                                float _4168;
                                float _4196;
                                float _4226;
                                bool _4287;
                                float _4309;
                                uint _4310;
                                float _4319;
                                uint _4320;
                                float _4328;
                                uint _4329;
                                for (;;)
                                {
                                    _4045 = WaveReadLaneFirst(_4043);
                                    uint _4047 = firstbitlow(_4045);
                                    uint _4048 = _4047 + (_3990 << 5u);
                                    uint _4050 = _4048 << 1u;
                                    _4051 = _4048 * 9u;
                                    uint _4055 = (_4051 + 2u) << 4u;
                                    uint _4056 = (_4051 + 7u) << 4u;
                                    _4057 = 1u << (_4047 & 31u);
                                    uint _4067 = min(table_lists.Load((((((_107 + 160u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                                    float4 _4070 = heap_Buffer_float4(_4067).Load(_4050);
                                    _4071 = _4070.x;
                                    _4072 = _4070.y;
                                    _4073 = _4070.z;
                                    float4 _4074 = heap_Buffer_float4(_4067).Load(_4050 | 1u);
                                    _4075 = _4074.x;
                                    _4076 = _4074.y;
                                    _4077 = _4074.z;
                                    _4107 = heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4055 + 12u) & 4294967292u))) & 0xFFFFFFFCu));
                                    _4115 = heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4055 + 16u) & 4294967292u))) & 0xFFFFFFFCu));
                                    _4124 = heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4055 + 20u) & 4294967292u))) & 0xFFFFFFFCu));
                                    _4133 = heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4055 + 24u) & 4294967292u))) & 0xFFFFFFFCu));
                                    _4141 = heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4055 + 28u) & 4294967292u))) & 0xFFFFFFFCu));
                                    float _4147 = asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + (_4056 & 4294967292u))) & 0xFFFFFFFCu)));
                                    float _4154 = asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4056 + 4u) & 4294967292u))) & 0xFFFFFFFCu)));
                                    float _4161 = asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4056 + 8u) & 4294967292u))) & 0xFFFFFFFCu)));
                                    _4168 = asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4056 + 12u) & 4294967292u))) & 0xFFFFFFFCu)));
                                    _4196 = asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4056 + 28u) & 4294967292u))) & 0xFFFFFFFCu)));
                                    _4226 = asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4056 + 44u) & 4294967292u))) & 0xFFFFFFFCu)));
                                    float _4248 = asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4056 + 56u) & 4294967292u))) & 0xFFFFFFFCu)));
                                    float _4258 = _3848 - asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + (_4055 & 4294967292u))) & 0xFFFFFFFCu)));
                                    float _4259 = _3847 - asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4055 + 4u) & 4294967292u))) & 0xFFFFFFFCu)));
                                    float _4260 = _3856 - asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4055 + 8u) & 4294967292u))) & 0xFFFFFFFCu)));
                                    float _4264 = _4161 * _4258;
                                    float _4266 = abs(_4258);
                                    float _4270 = _4154 * _4258;
                                    float _4275 = _4147 * _4258;
                                    _4287 = ((_4141 >> 2u) & 1u) != 1u;
                                    float _4288 = asfloat(((_4248 < 0.0f) || (_4248 > 0.0f)) ? asuint(_4248) : 953267991u);
                                    float _4289 = _4288 + _4288;
                                    float _4290 = mad(asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4056 + 40u) & 4294967292u))) & 0xFFFFFFFCu))), _4260, mad(asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4056 + 24u) & 4294967292u))) & 0xFFFFFFFCu))), _4259, _4264));
                                    float _4291 = mad(asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4056 + 36u) & 4294967292u))) & 0xFFFFFFFCu))), _4260, mad(asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4056 + 20u) & 4294967292u))) & 0xFFFFFFFCu))), _4259, _4270));
                                    float _4292 = mad(asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4056 + 32u) & 4294967292u))) & 0xFFFFFFFCu))), _4260, mad(asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4056 + 16u) & 4294967292u))) & 0xFFFFFFFCu))), _4259, _4275));
                                    float _4293 = 1.0f / _4289;
                                    float _4295 = 4.0f * _4291;
                                    float _4298 = (-0.0f) - _4248;
                                    float _4299 = mad(_4298, _4291, mad(asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4056 + 52u) & 4294967292u))) & 0xFFFFFFFCu))), _4290, 1.0f));
                                    float _4300 = _4299 * _4299;
                                    float _4303 = sqrt(mad(_4288, _4295, _4300)) - _4299;
                                    float _4304 = _4303 * _4293;
                                    _4309 = _4304;
                                    _4310 = asuint(_4309);
                                    float _4313 = 1.0f / mad(_4309, _4248, 1.0f);
                                    float _4314 = _4290 * _4313;
                                    _4319 = _4314;
                                    _4320 = asuint(_4319);
                                    float _4322 = 1.0f / mad(asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4056 + 48u) & 4294967292u))) & 0xFFFFFFFCu))), _4319, mad(_4309, asfloat(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4056 + 60u) & 4294967292u))) & 0xFFFFFFFCu))), 1.0f));
                                    float _4323 = _4292 * _4322;
                                    _4328 = _4323;
                                    _4329 = asuint(_4328);
                                    uint _4338;
                                    uint _4339;
                                    uint _4340;
                                    if (_4287)
                                    {
                                        float _4333 = _4309 * _4309;
                                        uint _4337 = asuint(sqrt(mad(_4328, _4328, mad(_4319, _4319, _4333))));
                                        _4338 = _4337;
                                        _4339 = _4337;
                                        _4340 = _4337;
                                    }
                                    else
                                    {
                                        _4338 = 2147483647u & _4320;
                                        _4339 = 2147483647u & _4310;
                                        _4340 = 2147483647u & _4329;
                                    }
                                    _4044 = _4057 ^ _4045;
                                    float _4342 = (-0.0f) - asfloat(_4340);
                                    float _4346 = (-0.0f) - asfloat(_4339);
                                    float _4351 = (-0.0f) - asfloat(_4338);
                                    float2 _4356 = spvUnpackHalf2x16((_4107 >> 16u) & 65535u);
                                    float _4357 = _4356.x;
                                    float _4358 = log2(clamp(mad(_4168, _4342, _4168), 0.0f, 1.0f));
                                    float2 _4362 = spvUnpackHalf2x16(_4107 & 65535u);
                                    float _4363 = _4362.x;
                                    float _4366 = log2(clamp(mad(_4196, _4346, _4196), 0.0f, 1.0f));
                                    float2 _4369 = spvUnpackHalf2x16((_4141 >> 16u) & 65535u);
                                    float _4370 = _4369.x;
                                    float _4379 = log2(clamp(mad(_4226, _4351, _4226), 0.0f, 1.0f));
                                    float _4380 = _4357 * _4358;
                                    float _4386 = _4363 * _4366;
                                    float _4393 = clamp(exp2(_4380), 0.0f, 1.0f);
                                    float _4394 = _4370 * _4379;
                                    float _4401 = clamp(exp2(_4386), 0.0f, 1.0f);
                                    float2 _4403 = spvUnpackHalf2x16(_4124 & 65535u);
                                    float _4404 = _4403.x;
                                    float _4405 = 0.0039215688593685626983642578125f * _4393;
                                    float _4408 = _4405;
                                    float _4410 = clamp(exp2(_4394), 0.0f, 1.0f);
                                    float2 _4412 = spvUnpackHalf2x16((_4124 >> 16u) & 65535u);
                                    float _4413 = _4412.x;
                                    float _4415 = float(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((((_4051 + 6u) << 4u) | 12u) & 4294967292u))) & 0xFFFFFFFCu)) & 255u);
                                    float _4417 = _4408 * _4401;
                                    float _4422 = _4417;
                                    float _4425 = _4422 * _4410;
                                    float _4430 = _4425;
                                    float _4433 = _4415 * _4430;
                                    _4438 = _4433;
                                    uint _4440 = (_4051 + 4u) << 4u;
                                    uint _4550;
                                    if ((10000.0f <= _4413) || (0.0f == _4404))
                                    {
                                        _4550 = asuint(_4438);
                                    }
                                    else
                                    {
                                        uint _4447 = heap_ByteAddressBuffer(_1033).Load((((_1032 + (_4440 & 4294967292u))) & 0xFFFFFFFCu));
                                        uint _4455 = heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4440 + 4u) & 4294967292u))) & 0xFFFFFFFCu));
                                        uint _4463 = heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4440 + 12u) & 4294967292u))) & 0xFFFFFFFCu));
                                        float _4506 = (-1.0f) + _4438;
                                        float _4508 = clamp(mad(heap_Texture3D_float4(min(table_lists.Load((((((_107 + 1376u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_66, float3(mad(spvUnpackHalf2x16((_4447 >> 16u) & 65535u).x, _4328, spvUnpackHalf2x16(_4447 & 65535u).x), mad(spvUnpackHalf2x16((_4463 >> 16u) & 65535u).x, _4309, spvUnpackHalf2x16((_4455 >> 16u) & 65535u).x), mad(spvUnpackHalf2x16(_4463 & 65535u).x, _4319, spvUnpackHalf2x16(_4455 & 65535u).x)), 0.0f).x, _4413, _4404), 0.0f, 1.0f);
                                        float _4509 = 1.0f / _4508;
                                        uint _4510 = asuint(_4509);
                                        float _4511 = _4506 + _4508;
                                        uint _4515 = (_4510 >> 23u) & 255u;
                                        bool _4520 = _4515 == 255u;
                                        bool _4521 = (_4510 & 8388607u) == 0u;
                                        uint _4527 = _4520 ? 9u : ((_4515 == 0u) ? (_4521 ? 6u : 7u) : 8u);
                                        float _4541 = asfloat((((516u >> (((!_4521) && _4520) ? uint((_4510 & 4194304u) != 0u) : (((_4510 >> 31u) != 0u) ? (11u - _4527) : _4527))) & 1u) != 0u) ? (2147483647u & _4510) : _4510);
                                        float _4542 = _4541 * _4511;
                                        _4550 = asuint(clamp(_4542, 0.0f, 1.0f));
                                    }
                                    float _4554 = asfloat(_4550);
                                    float _4555 = _4071 * _4554;
                                    float _4557 = abs(_4554);
                                    float _4560 = _4555;
                                    uint _4561 = asuint(_4560);
                                    float _4563 = _4072 * _4554;
                                    float _4567 = _4563;
                                    uint _4568 = asuint(_4567);
                                    float _4569 = _4073 * _4554;
                                    float _4573 = _4569;
                                    uint _4574 = asuint(_4573);
                                    float _4575 = _4075 * _4554;
                                    float _4579 = _4575;
                                    float _4581 = _4076 * _4554;
                                    float _4585 = _4581;
                                    float _4587 = _4077 * _4554;
                                    float _4591 = _4587;
                                    float _4599 = (((_4561 | _4568) & 2147483647u) == 0u) ? asfloat(_4561 & _4568) : max(_4560, _4567);
                                    uint _4601 = asuint(_4599);
                                    float _4607 = (((_4601 | _4574) & 2147483647u) == 0u) ? asfloat(_4601 & _4574) : max(_4599, _4573);
                                    float2 _4610 = spvUnpackHalf2x16(_4115 & 65535u);
                                    float _4611 = _4610.x;
                                    uint _4625 = heap_ByteAddressBuffer(_1033).Load((((_1032 + ((((_4051 + 5u) << 4u) | 12u) & 4294967292u))) & 0xFFFFFFFCu));
                                    float _4628 = float((_4133 >> 8u) & 255u);
                                    float _4630 = float(_4133 & 255u);
                                    float _4636 = float((_4141 >> 3u) & 31u);
                                    float2 _4638 = spvUnpackHalf2x16((_4133 >> 16u) & 65535u);
                                    float _4639 = _4638.x;
                                    float _4640 = 0.0039215688593685626983642578125f * _4630;
                                    float _4642 = _4640;
                                    float _4643 = float((_4141 >> 8u) & 31u);
                                    float _4644 = 0.0039215688593685626983642578125f * _4628;
                                    float _4646 = _4644;
                                    float _4647 = _4611 * _4607;
                                    float _4649 = abs(_4607);
                                    float _4652 = _4647;
                                    float _4654 = 0.0322580635547637939453125f * _4636;
                                    _4657 = _4654;
                                    float _4658 = _4639 * _4607;
                                    float _4662 = _4658;
                                    float _4664 = 0.0322580635547637939453125f * _4643;
                                    _4666 = _4664;
                                    float _4667 = _4646 * _4607;
                                    float _4671 = _4667;
                                    float _4673 = _4642 * _4607;
                                    float _4677 = _4673;
                                    float2 _4681 = spvUnpackHalf2x16(heap_ByteAddressBuffer(_1033).Load((((_1032 + ((_4440 + 8u) & 4294967292u))) & 0xFFFFFFFCu)) & 65535u);
                                    float _4682 = _4681.x;
                                    float2 _4685 = spvUnpackHalf2x16(_4625 & 65535u);
                                    float _4686 = _4685.x;
                                    float2 _4688 = spvUnpackHalf2x16((_4625 >> 16u) & 65535u);
                                    float _4689 = _4688.x;
                                    float _4691 = _4686 * _4607;
                                    float _4695 = _4691;
                                    float _4697 = _4689 * _4607;
                                    float _4701 = _4697;
                                    float _4703 = _4682 * _4607;
                                    float _4707 = _4703;
                                    if ((_4141 & 3u) == 0u)
                                    {
                                        _4006 = _4005;
                                        _4008 = _4007;
                                        _4010 = _4009;
                                        _4012 = _4011;
                                        _4014 = _4013;
                                        _4016 = _4015;
                                        _4026 = _4025;
                                        _4873 = asuint(_4579);
                                        _4874 = asuint(_4585);
                                        _4875 = asuint(_4591);
                                        _4876 = asuint(_4607);
                                        _4877 = _4568;
                                        _4878 = _4574;
                                        _4879 = _4561;
                                        _4880 = asuint(_4652);
                                        _4881 = asuint(_4662);
                                        _4882 = asuint(_4671);
                                        _4883 = asuint(_4677);
                                        _4884 = asuint(_4695);
                                        _4885 = asuint(_4701);
                                        _4886 = asuint(_4707);
                                    }
                                    else
                                    {
                                        float _4709 = 1.0f - _4438;
                                        float _4711 = _4560 - asfloat(_4021);
                                        float _4713 = _4567 - asfloat(_4019);
                                        float _4715 = _4573 - asfloat(_4017);
                                        float _4717 = _4579 - asfloat(_4001);
                                        float _4719 = _4585 - asfloat(_3999);
                                        float _4721 = _4591 - asfloat(_4003);
                                        float _4723 = _4652 - asfloat(_4041);
                                        float _4725 = _4662 - asfloat(_4023);
                                        float _4727 = _4671 - asfloat(_4029);
                                        float _4729 = _4677 - asfloat(_4027);
                                        float _4731 = _4701 - asfloat(_4033);
                                        float _4733 = _4695 - asfloat(_4031);
                                        float _4735 = _4707 - asfloat(_4035);
                                        float _4737 = _4607 - asfloat(_4039);
                                        float _4738 = _4711 * _4438;
                                        float _4740 = abs(_4438);
                                        float _4745 = _4713 * _4438;
                                        float _4751 = _4715 * _4438;
                                        float _4757 = asfloat(_4015);
                                        float _4758 = _4709 * _4757;
                                        float _4759 = abs(_4709);
                                        float _4765 = asfloat(_4013);
                                        float _4766 = _4709 * _4765;
                                        float _4772 = asfloat(_4011);
                                        float _4773 = _4709 * _4772;
                                        float _4779 = asfloat(_4009);
                                        float _4780 = _4709 * _4779;
                                        float _4786 = asfloat(_4007);
                                        float _4787 = _4709 * _4786;
                                        float _4793 = asfloat(_4005);
                                        float _4794 = _4709 * _4793;
                                        float _4800 = asfloat(_4025);
                                        float _4801 = _4709 * _4800;
                                        float _4807 = _4717 * _4438;
                                        float _4813 = _4719 * _4438;
                                        float _4819 = _4721 * _4438;
                                        float _4825 = _4723 * _4438;
                                        float _4831 = _4725 * _4438;
                                        float _4837 = _4727 * _4438;
                                        float _4843 = _4729 * _4438;
                                        float _4849 = _4731 * _4438;
                                        float _4855 = _4733 * _4438;
                                        float _4861 = _4735 * _4438;
                                        float _4867 = _4737 * _4438;
                                        _4006 = asuint(_4794);
                                        _4008 = asuint(_4787);
                                        _4010 = asuint(_4780);
                                        _4012 = asuint(_4773);
                                        _4014 = asuint(_4766);
                                        _4016 = asuint(_4758);
                                        _4026 = asuint(_4801);
                                        _4873 = asuint(_4807);
                                        _4874 = asuint(_4813);
                                        _4875 = asuint(_4819);
                                        _4876 = asuint(_4867);
                                        _4877 = asuint(_4745);
                                        _4878 = asuint(_4751);
                                        _4879 = asuint(_4738);
                                        _4880 = asuint(_4825);
                                        _4881 = asuint(_4831);
                                        _4882 = asuint(_4837);
                                        _4883 = asuint(_4843);
                                        _4884 = asuint(_4855);
                                        _4885 = asuint(_4849);
                                        _4886 = asuint(_4861);
                                    }
                                    float _4889 = asfloat(_4017) + asfloat(_4878);
                                    _4018 = asuint(_4889);
                                    float _4892 = asfloat(_4019) + asfloat(_4877);
                                    _4020 = asuint(_4892);
                                    float _4893 = asfloat(_4037);
                                    float _4894 = _4893 - _4657;
                                    float _4895 = _4657 - _4893;
                                    float _4898 = asfloat(_4021) + asfloat(_4879);
                                    _4022 = asuint(_4898);
                                    float _4901 = asfloat(_4031) + asfloat(_4884);
                                    _4032 = asuint(_4901);
                                    float _4904 = asfloat(_4033) + asfloat(_4885);
                                    _4034 = asuint(_4904);
                                    float _4907 = asfloat(_4035) + asfloat(_4886);
                                    _4036 = asuint(_4907);
                                    float _4911 = asfloat(_4029) + asfloat(_4882);
                                    _4030 = asuint(_4911);
                                    float _4914 = asfloat(_4027) + asfloat(_4883);
                                    _4028 = asuint(_4914);
                                    float _4917 = asfloat(_4041) + asfloat(_4880);
                                    _4042 = asuint(_4917);
                                    float _4920 = asfloat(_4023) + asfloat(_4881);
                                    _4024 = asuint(_4920);
                                    float _4923 = asfloat(_4003) + asfloat(_4875);
                                    _4004 = asuint(_4923);
                                    float _4926 = asfloat(_3999) + asfloat(_4874);
                                    _4000 = asuint(_4926);
                                    float _4929 = asfloat(_4001) + asfloat(_4873);
                                    _4002 = asuint(_4929);
                                    float _4932 = asfloat(_4876) + asfloat(_4039);
                                    _4040 = asuint(_4932);
                                    _4038 = asuint(mad(mad(_4666, _4894, _4895), _4438, _4893));
                                    uint _3998 = _3997 + 1u;
                                    if ((!(_4045 == _4057)) && (_3998 < 4096u))
                                    {
                                        _3997 = _3998;
                                        _3999 = _4000;
                                        _4001 = _4002;
                                        _4003 = _4004;
                                        _4005 = _4006;
                                        _4007 = _4008;
                                        _4009 = _4010;
                                        _4011 = _4012;
                                        _4013 = _4014;
                                        _4015 = _4016;
                                        _4017 = _4018;
                                        _4019 = _4020;
                                        _4021 = _4022;
                                        _4023 = _4024;
                                        _4025 = _4026;
                                        _4027 = _4028;
                                        _4029 = _4030;
                                        _4031 = _4032;
                                        _4033 = _4034;
                                        _4035 = _4036;
                                        _4037 = _4038;
                                        _4039 = _4040;
                                        _4041 = _4042;
                                        _4043 = _4044;
                                        continue;
                                    }
                                    else
                                    {
                                        break;
                                    }
                                }
                                _3945 = _4000;
                                _3947 = _4002;
                                _3949 = _4004;
                                _3951 = _4006;
                                _3953 = _4008;
                                _3955 = _4010;
                                _3957 = _4012;
                                _3959 = _4014;
                                _3961 = _4016;
                                _3963 = _4018;
                                _3965 = _4020;
                                _3967 = _4022;
                                _3969 = _4024;
                                _3971 = _4026;
                                _3973 = _4028;
                                _3975 = _4030;
                                _3977 = _4032;
                                _3979 = _4034;
                                _3981 = _4036;
                                _3983 = _4038;
                                _3985 = _4040;
                                _3987 = _4042;
                            }
                            uint _3989 = _3990 + 1u;
                            uint _3943 = _3942 + 1u;
                            if ((!(_3989 > _3940)) && (_3943 < 4096u))
                            {
                                _3942 = _3943;
                                _3944 = _3945;
                                _3946 = _3947;
                                _3948 = _3949;
                                _3950 = _3951;
                                _3952 = _3953;
                                _3954 = _3955;
                                _3956 = _3957;
                                _3958 = _3959;
                                _3960 = _3961;
                                _3962 = _3963;
                                _3964 = _3965;
                                _3966 = _3967;
                                _3968 = _3969;
                                _3970 = _3971;
                                _3972 = _3973;
                                _3974 = _3975;
                                _3976 = _3977;
                                _3978 = _3979;
                                _3980 = _3981;
                                _3982 = _3983;
                                _3984 = _3985;
                                _3986 = _3987;
                                _3988 = _3989;
                                continue;
                            }
                            else
                            {
                                break;
                            }
                        }
                        _11855 = _3945;
                        _11857 = _3947;
                        _11859 = _3949;
                        _11861 = _3951;
                        _11863 = _3953;
                        _11865 = _3955;
                        _11867 = _3957;
                        _11869 = _3959;
                        _11871 = _3961;
                        _11873 = _3963;
                        _11875 = _3965;
                        _11877 = _3967;
                        _11879 = _3969;
                        _11881 = _3971;
                        _11883 = _3973;
                        _11885 = _3975;
                        _11887 = _3977;
                        _11889 = _3979;
                        _11891 = _3981;
                        _11893 = _3983;
                        _11895 = _3985;
                        _11897 = _3987;
                    }
                    _11856 = _11855;
                    _11858 = _11857;
                    _11860 = _11859;
                    _11862 = _11861;
                    _11864 = _11863;
                    _11866 = _11865;
                    _11868 = _11867;
                    _11870 = _11869;
                    _11872 = _11871;
                    _11874 = _11873;
                    _11876 = _11875;
                    _11878 = _11877;
                    _11880 = _11879;
                    _11882 = _11881;
                    _11884 = _11883;
                    _11886 = _11885;
                    _11888 = _11887;
                    _11890 = _11889;
                    _11892 = _11891;
                    _11894 = _11893;
                    _11896 = _11895;
                    _11898 = _11897;
                }
                _4943 = _11856;
                _4944 = _11858;
                _4945 = _11860;
                _4946 = _11862;
                _4947 = _11864;
                _4948 = _11866;
                _4949 = _11868;
                _4950 = _11870;
                _4951 = _11872;
                _4952 = _11874;
                _4953 = _11876;
                _4954 = _11878;
                _4955 = _11880;
                _4956 = _11882;
                _4957 = _11884;
                _4958 = _11886;
                _4959 = _11888;
                _4960 = _11890;
                _4961 = _11892;
                _4962 = _11894;
                _4963 = _11896;
                _4964 = _11898;
            }
            else
            {
                _4943 = _3829;
                _4944 = _3830;
                _4945 = _3831;
                _4946 = _2159;
                _4947 = _2153;
                _4948 = _2147;
                _4949 = _3493;
                _4950 = _3494;
                _4951 = _3495;
                _4952 = _3832;
                _4953 = _3834;
                _4954 = _3835;
                _4955 = _3858;
                _4956 = _3837;
                _4957 = _3838;
                _4958 = _3839;
                _4959 = _3840;
                _4960 = _3841;
                _4961 = _3905;
                _4962 = 0u;
                _4963 = _3845;
                _4964 = _3845;
            }
            float _4965 = asfloat(_4963);
            bool _4966 = 0.0f < _4965;
            float _4967 = 1.0f / _4965;
            float _4968 = _4966 ? _4967 : _4965;
            float _4969 = asfloat(_4955);
            float _4970 = _4968 * _4969;
            float _4971 = abs(_4968);
            float _4976 = _4966 ? (_4970) : _4969;
            float _4977 = asfloat(_4964);
            float _4978 = _4968 * _4977;
            float _4983 = _4966 ? (_4978) : 1.0f;
            uint _4984 = asuint(_4983);
            float _4985 = asfloat(_4961);
            float _4986 = _4968 * _4985;
            float _4991 = _4966 ? (_4986) : _4985;
            float _4992 = asfloat(_4960);
            float _4993 = _4968 * _4992;
            float _4998 = _4966 ? (_4993) : _4992;
            float _4999 = asfloat(_4959);
            float _5000 = _4968 * _4999;
            float _5005 = _4966 ? (_5000) : _4999;
            float _5006 = asfloat(_4957);
            float _5007 = _4968 * _5006;
            float _5012 = _4966 ? (_5007) : _5006;
            float _5013 = asfloat(_4958);
            float _5014 = _4968 * _5013;
            float _5019 = _4966 ? (_5014) : _5013;
            float _5020 = asfloat(_4956);
            float _5021 = _4968 * _5020;
            float _5026 = _4966 ? (_5021) : _5020;
            float _5028 = clamp(mad(_3874.x, _1668, _3874.y), 0.0f, 1.0f);
            uint _5315;
            uint _5316;
            uint _5317;
            uint _5318;
            uint _5319;
            if (1.0f > _5028)
            {
                uint _11849;
                uint _11850;
                uint _11851;
                uint _11852;
                uint _11853;
                uint _11854;
                if (((0.0f < _4998) || (0.0f > _4998)) && ((0.0f < _5005) || (0.0f > _5005)))
                {
                    float _5037 = 1.0f / _5005;
                    uint _5040 = (_128 + 480u) >> 2u;
                    float4 _5048 = asfloat(uint4(_764, _764, heap_ByteAddressBuffer(_129).Load(((_5040 + 2u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_5040 + 3u) << 2u))));
                    float _5049 = _5048.z;
                    float _5050 = _5048.w;
                    float _5051 = _5049 * _1700;
                    float _5052 = abs(_5049);
                    float _5056 = _5051;
                    uint _5057 = asuint(_3874.z) * 3u;
                    float _5058 = _5049 * _1699;
                    float _5062 = _5058;
                    float _5064 = _5050 * _1701;
                    float _5069 = _5064;
                    float _5078 = _3895 * _4991;
                    float _5080 = abs(_4991);
                    float _5083 = _5078;
                    uint _5085 = ((uint((uint64_t(_5057) | (uint64_t(uint(int(_5057) >> int(31u))) << 32ull)) << 2ull) + 19812u) - 19796u) >> 2u;
                    uint _5090 = _5057 + 1u;
                    float _5091 = _3879 + (-1.0f);
                    float _5093 = _3896 * _4991;
                    float _5097 = _5093;
                    float _5104 = _3897 * _4991;
                    float _5108 = _5104;
                    float _5110 = _5091 * _5083;
                    float _5111 = abs(_5091);
                    float _5112 = abs(_5083);
                    uint _5117 = ((uint((uint64_t(_5090) | (uint64_t(uint(int(_5090) >> int(31u))) << 32ull)) << 2ull) + 19812u) - 19796u) >> 2u;
                    uint _5122 = _5057 + 2u;
                    float _5123 = _5091 * _5097;
                    float _5124 = abs(_5097);
                    float _5129 = (-0.0f) - (_5110);
                    float _5137 = _5091 * _5108;
                    float _5138 = abs(_5108);
                    float _5143 = _3879 * _5083;
                    float _5144 = abs(_3879);
                    uint _5149 = ((uint((uint64_t(_5122) | (uint64_t(uint(int(_5122) >> int(31u))) << 32ull)) << 2ull) + 19812u) - 19796u) >> 2u;
                    uint _5154 = _5057 + 3u;
                    float _5155 = _3879 * _5097;
                    float _5160 = _3879 * _5108;
                    float _5170 = (-0.0f) - (_5143);
                    float _5173 = (-0.0f) - (_5123);
                    uint _5176 = ((uint((uint64_t(_5154) | (uint64_t(uint(int(_5154) >> int(31u))) << 32ull)) << 2ull) + 19812u) - 19796u) >> 2u;
                    uint _5181 = _5057 + 4u;
                    float _5182 = (-0.0f) - (_5155);
                    float _5185 = (-0.0f) - (_5137);
                    float _5193 = (-0.0f) - (_5160);
                    uint _5196 = _5057 + 5u;
                    uint _5198 = ((uint((uint64_t(_5181) | (uint64_t(uint(int(_5181) >> int(31u))) << 32ull)) << 2ull) + 19812u) - 19796u) >> 2u;
                    uint _5218 = ((uint((uint64_t(_5196) | (uint64_t(uint(int(_5196) >> int(31u))) << 32ull)) << 2ull) + 19812u) - 19796u) >> 2u;
                    uint _5238 = min(table_lists.Load((((((_107 + 1376u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                    float4 _5243 = heap_Texture3D_float4(_5238).SampleLevel(_66, float3(mad(asfloat(_78[(_5085 > 74u) ? 74u : _5085]), _4991, mad(_5056, 4.0f, _5170)), mad(asfloat(_78[(_5117 > 74u) ? 74u : _5117]), _4991, mad(_5062, 4.0f, _5182)), mad(asfloat(_78[(_5149 > 74u) ? 74u : _5149]), _4991, mad(_5069, 4.0f, _5193))), 0.0f);
                    float _5245 = _5243.x;
                    float _5249 = _5245 - _4998;
                    float _5250 = heap_Texture3D_float4(_5238).SampleLevel(_66, float3(mad(asfloat(_78[(_5176 > 74u) ? 74u : _5176]), _4991, mad(_5056, 4.0f, _5129)), mad(asfloat(_78[(_5198 > 74u) ? 74u : _5198]), _4991, mad(_5062, 4.0f, _5173)), mad(asfloat(_78[(_5218 > 74u) ? 74u : _5218]), _4991, mad(_5069, 4.0f, _5185))), 0.0f).x - _5245;
                    float _5251 = mad(_3879, _5250, _5249);
                    float _5252 = _5251 * _5037;
                    float _5258 = clamp(_5252, 0.0f, 1.0f);
                    float _5259 = _5258 * _5258;
                    float _5260 = (-2.0f) * _5258;
                    float _5261 = _5260 + 3.0f;
                    float _5263 = _5259 * _5261;
                    float _5269 = (-0.0f) - _5259;
                    float _5271 = mad(mad(_5269, _5261, 1.0f), _5028, _5263);
                    float _5272 = asfloat(_4954);
                    float _5273 = _5271 * _5272;
                    float _5274 = abs(_5271);
                    float _5280 = asfloat(_4953);
                    float _5281 = _5271 * _5280;
                    float _5287 = asfloat(_4952);
                    float _5288 = _5271 * _5287;
                    float _5294 = asfloat(_4944);
                    float _5295 = _5271 * _5294;
                    float _5301 = asfloat(_4943);
                    float _5302 = _5271 * _5301;
                    float _5308 = asfloat(_4945);
                    float _5309 = _5271 * _5308;
                    _11849 = asuint(_5302);
                    _11850 = asuint(_5295);
                    _11851 = asuint(_5309);
                    _11852 = asuint(_5288);
                    _11853 = asuint(_5281);
                    _11854 = asuint(_5273);
                }
                else
                {
                    _11849 = _4943;
                    _11850 = _4944;
                    _11851 = _4945;
                    _11852 = _4952;
                    _11853 = _4953;
                    _11854 = _4954;
                }
                _5315 = _11849;
                _5316 = _11850;
                _5317 = _11851;
                _5318 = _11852;
                _5319 = _11853;
                _1667 = _11854;
            }
            else
            {
                _5315 = _4943;
                _5316 = _4944;
                _5317 = _4945;
                _5318 = _4952;
                _5319 = _4953;
                _1667 = _4954;
            }
            uint _5329 = table_lists.Load((((((_106 + 608u) >> 5u) << 2u)) & 0xFFFFFFFCu));
            bool _5330 = int(_5329) < int(0u);
            uint _5333 = _5330 ? (_5329 << 4u) : 0u;
            uint _5334 = min((_5330 ? 606783u : _5329), 999999u);
            uint _5338 = (_5333 + 528u) >> 2u;
            float4 _5351 = asfloat(heap_ByteAddressBuffer(_5334).Load4(((_5338) << 2u)));
            float _5352 = _5351.x;
            uint _5357 = (_5333 + 544u) >> 2u;
            float4 _5370 = asfloat(heap_ByteAddressBuffer(_5334).Load4(((_5357) << 2u)));
            float _5371 = _5370.x;
            uint _5377 = (_5333 + 560u) >> 2u;
            float4 _5390 = asfloat(heap_ByteAddressBuffer(_5334).Load4(((_5377) << 2u)));
            float _5391 = _5390.x;
            float _5395 = _5352 * _3848;
            float _5397 = abs(_3848);
            float _5401 = _5371 * _3848;
            float _5406 = _5391 * _3848;
            float _5417 = _5351.w + mad(_5351.z, _3856, mad(_5351.y, _3847, _5395));
            float _5418 = _5370.w + mad(_5370.z, _3856, mad(_5370.y, _3847, _5401));
            float _5419 = _5390.w + mad(_5390.z, _3856, mad(_5390.y, _3847, _5406));
            float _5420 = mad(_5417, 2.0f, -1.0f);
            float _5422 = mad(_5418, 2.0f, -1.0f);
            uint _5428 = 2147483647u & asuint(_5420);
            uint _5429 = 2147483647u & asuint(_5422);
            uint _5469;
            uint _5470;
            uint _5471;
            uint _5472;
            if ((abs(_5420) > 1.0f) || (abs(_5422) > 1.0f))
            {
                _5469 = 1065353216u;
                _5470 = 0u;
                _5471 = 0u;
                _5472 = 0u;
            }
            else
            {
                float4 _5444 = heap_Texture2D_float4(min(table_lists.Load((((((_107 + 2048u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_62, float2(_5417, _5418), 1.0f);
                float _5461 = (-0.89999997615814208984375f) + ((((_5428 | _5429) & 2147483647u) == 0u) ? asfloat(_5428 & _5429) : max(asfloat(_5428), asfloat(_5429)));
                float _5463 = 10.0f * _5461;
                _5469 = asuint(clamp(_5463, 0.0f, 1.0f));
                _5470 = asuint(_5444.x);
                _5471 = asuint(_5444.y);
                _5472 = asuint(_5444.z);
            }
            float _5475 = (-0.0f) - asfloat(_5470);
            float _5476 = mad(asfloat(_5471), _5419, _5475);
            float _5481 = ((asuint(_5476) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5476);
            uint _5485 = _5472 | asuint(_5481);
            float _5489 = ((_5485 & 2147483647u) == 0u) ? asfloat(_5485) : min(asfloat(_5472), _5481);
            float _5490 = (-1.44269502162933349609375f) * _5489;
            uint _5495 = (_128 + 1088u) >> 2u;
            float3 _5503 = asfloat(uint3(_764, heap_ByteAddressBuffer(_129).Load(((_5495 + 1u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_5495 + 2u) << 2u))));
            uint _5508 = (_128 + 2960u) >> 2u;
            float4 _5516 = asfloat(uint4(_764, _764, heap_ByteAddressBuffer(_129).Load(((_5508 + 2u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_5508 + 3u) << 2u))));
            float _5529 = _5503.y + exp2(_5490);
            float _5532 = clamp(mad(_1668, _5516.z, _5516.w), 0.0f, 1.0f);
            bool _5533 = asuint(asfloat(uint4(_764, _764, _764, heap_ByteAddressBuffer(_5334).Load(((((_5333 + 48u) >> 2u) + 3u) << 2u)))).w) == 0u;
            float _5538 = clamp(((asuint(_5529) & 2147483647u) == 0u) ? _5529 : max(_5529, _5529), 0.0f, 1.0f);
            float _5539 = 1.0f - _5529;
            float _5540 = clamp(_5539, 0.0f, 1.0f);
            float _5541 = _5532 * _4983;
            float _5543 = abs(_4983);
            float _5546 = _5541;
            uint _5547 = asuint(_5546);
            float _5548 = _5503.z - _5538;
            float _5549 = asfloat(_5469);
            float _5550 = _5540 * _5549;
            float _5556 = mad(_5548, _5549, _5538);
            uint _7080;
            uint _7081;
            uint _7082;
            uint _7083;
            uint _7084;
            uint _7085;
            if (_5533)
            {
                _7080 = 1065353216u;
                _7081 = 1065353216u;
                _7082 = 1065353216u;
                _7083 = _5547;
                _7084 = _5547;
                _7085 = _5547;
            }
            else
            {
                uint _11811;
                uint _11816;
                uint _11821;
                uint _11826;
                uint _11831;
                uint _11836;
                if (_1258 > _1691)
                {
                    float _5558 = (-16.0f) + _1668;
                    float _5560 = 0.071428574621677398681640625f * _5558;
                    uint _5572 = table_lists.Load(((min(((_106 >> 5u) << 2u), 2147483584u)) & 0xFFFFFFFCu));
                    bool _5573 = int(_5572) < int(0u);
                    uint _5576 = min((_5573 ? 606783u : _5572), 999999u);
                    uint _5586;
                    if (_5573)
                    {
                        _5586 = _5572 << 4u;
                    }
                    else
                    {
                        uint _5579 = min(_5572, 2097151u);
                        _5586 = view_shifts.Load(((_5579) << 2u));
                    }
                    uint _5587 = 272u + _5586;
                    uint _5591 = ((_5587 < _5586) ? 272u : _5587) >> 2u;
                    float3 _5601 = asfloat(heap_ByteAddressBuffer(_5576).Load3(((_5591) << 2u)));
                    uint _5614 = asuint(asfloat(uint2(_764, heap_ByteAddressBuffer(_5334).Load(((((_5333 + 448u) >> 2u) + 1u) << 2u)))).y);
                    float3 _5622 = asfloat(uint3(_764, _764, heap_ByteAddressBuffer(_5334).Load(((((_5333 + 368u) >> 2u) + 2u) << 2u))));
                    float _5623 = _5622.z;
                    float _5624 = (-0.0f) - _5601.y;
                    float _5625 = _1176 * _5624;
                    bool _5630 = _5614 != 0u;
                    float _5631 = _5623 + _5623;
                    float _5632 = (-0.0f) - _5601.x;
                    float _5635 = 0.5f - _5631;
                    float _5636 = (-0.0f) - _5601.z;
                    float _5637 = mad(_1186, _5636, mad(_1181, _5632, _5625));
                    uint _5638 = _5333 >> 2u;
                    float3 _5648 = asfloat(heap_ByteAddressBuffer(_5334).Load3(((_5638) << 2u)));
                    float _5649 = _5648.x;
                    float _5650 = _5648.y;
                    float _5651 = _5648.z;
                    uint _5653 = (_5333 + 16u) >> 2u;
                    float3 _5663 = asfloat(heap_ByteAddressBuffer(_5334).Load3(((_5653) << 2u)));
                    float _5664 = _5663.x;
                    float _5665 = _5663.y;
                    float _5666 = _5663.z;
                    uint _5668 = (_5333 + 32u) >> 2u;
                    float3 _5678 = asfloat(heap_ByteAddressBuffer(_5334).Load3(((_5668) << 2u)));
                    float _5679 = _5678.x;
                    float _5680 = _5678.y;
                    float _5681 = _5678.z;
                    float _5682 = _5637 * _5637;
                    float _5688 = _1285 + (-2.0f);
                    float _5689 = (-0.0f) - mad(mad(_5682, -0.698131024837493896484375f, -0.872663974761962890625f), _5637, 1.57079637050628662109375f);
                    float _5690 = 0.3183098733425140380859375f * _5689;
                    float _5694 = (_5690) + 1.0f;
                    float _5695 = clamp(_5694, 0.0f, 1.0f);
                    float _5696 = _5649 * _3848;
                    float _5697 = abs(_5649);
                    float _5701 = _5650 * _3848;
                    float _5702 = abs(_5650);
                    float _5706 = _5651 * _3848;
                    float _5707 = abs(_5651);
                    uint _5717 = (_5333 + 144u) >> 2u;
                    float3 _5727 = asfloat(heap_ByteAddressBuffer(_5334).Load3(((_5717) << 2u)));
                    float _5728 = _5727.x;
                    float _5729 = _5727.y;
                    float _5730 = _5727.z;
                    uint _5732 = (_5333 + 160u) >> 2u;
                    float3 _5742 = asfloat(heap_ByteAddressBuffer(_5334).Load3(((_5732) << 2u)));
                    float _5743 = _5742.x;
                    float _5744 = _5742.y;
                    float _5745 = _5742.z;
                    uint _5747 = (_5333 + 176u) >> 2u;
                    float3 _5757 = asfloat(heap_ByteAddressBuffer(_5334).Load3(((_5747) << 2u)));
                    float _5758 = _5757.x;
                    float _5759 = _5757.y;
                    float _5760 = _5757.z;
                    uint _5762 = (_5333 + 192u) >> 2u;
                    float3 _5772 = asfloat(heap_ByteAddressBuffer(_5334).Load3(((_5762) << 2u)));
                    float _5773 = _5772.x;
                    float _5774 = _5772.y;
                    float _5775 = _5772.z;
                    uint _5778 = (_5333 + 208u) >> 2u;
                    float3 _5788 = asfloat(heap_ByteAddressBuffer(_5334).Load3(((_5778) << 2u)));
                    float _5789 = _5788.x;
                    uint _5790 = asuint(_5789);
                    float _5791 = _5788.y;
                    uint _5792 = asuint(_5791);
                    float _5793 = _5788.z;
                    uint _5794 = asuint(_5793);
                    uint _5796 = (_5333 + 224u) >> 2u;
                    float3 _5806 = asfloat(heap_ByteAddressBuffer(_5334).Load3(((_5796) << 2u)));
                    float _5807 = _5806.x;
                    float _5808 = _5806.y;
                    float _5809 = _5806.z;
                    uint _5812 = (_5333 + 240u) >> 2u;
                    float3 _5822 = asfloat(heap_ByteAddressBuffer(_5334).Load3(((_5812) << 2u)));
                    float _5823 = _5822.x;
                    float _5824 = _5822.y;
                    float _5825 = _5822.z;
                    uint _5827 = (_5333 + 256u) >> 2u;
                    float3 _5837 = asfloat(heap_ByteAddressBuffer(_5334).Load3(((_5827) << 2u)));
                    float _5838 = _5837.x;
                    float _5839 = _5837.y;
                    float _5840 = _5837.z;
                    float _5841 = (-0.0f) - _5695;
                    float _5843 = mad(_5679, _3856, mad(_5664, _3847, _5696));
                    float _5844 = mad(_5680, _3856, mad(_5665, _3847, _5701));
                    float _5845 = mad(_5681, _3856, mad(_5666, _3847, _5706));
                    float _5847 = round(mad(mad(_5841, _5688, -1.0f), clamp(_5560, 0.0f, 1.0f), mad(_5695, _5688, 2.0f)));
                    uint _5848 = asuint(_5847);
                    float _5855 = (((1065353216u | _5848) & 2147483647u) == 0u) ? asfloat(1065353216u & _5848) : max(1.0f, _5847);
                    float _5857 = mad(_5728, _5843, _5789);
                    float _5859 = mad(_5729, _5844, _5791);
                    float _5861 = mad(_5730, _5845, _5793);
                    float _5863 = abs(_5857);
                    float _5864 = abs(_5859);
                    uint _5866 = asuint(_5863);
                    uint _5867 = asuint(_5864);
                    float _5873 = (((_5866 | _5867) & 2147483647u) == 0u) ? asfloat(_5866 & _5867) : max(_5863, _5864);
                    uint _5874 = asuint(_5873);
                    uint _5897;
                    if (_5614 == 0u)
                    {
                        _5897 = _5874;
                    }
                    else
                    {
                        float _5875 = (-0.5f) + _5861;
                        float _5877 = (-0.4000000059604644775390625f) + abs(_5875);
                        float _5883 = ((asuint(_5877) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5877);
                        float _5884 = 5.000000476837158203125f * _5883;
                        float _5887 = _5884;
                        uint _5888 = asuint(_5887);
                        _5897 = asuint((((_5888 | _5874) & 2147483647u) == 0u) ? asfloat(_5888 & _5874) : max(_5887, _5873));
                    }
                    uint _5911;
                    if (_5635 > asfloat(_5897))
                    {
                        uint _5900 = 1324u + _269;
                        _5911 = (heap_ByteAddressBuffer(_259).Load(((((_5900 < _269) ? 1324u : _5900)) & 0xFFFFFFFCu)) == 1065353216u) ? 9u : 8u;
                    }
                    else
                    {
                        _5911 = 8u;
                    }
                    float _5912 = mad(_5743, _5843, _5807);
                    float _5914 = mad(_5744, _5844, _5808);
                    float _5916 = mad(_5745, _5845, _5809);
                    float _5918 = abs(_5912);
                    float _5919 = abs(_5914);
                    uint _5921 = asuint(_5918);
                    uint _5922 = asuint(_5919);
                    float _5928 = (((_5921 | _5922) & 2147483647u) == 0u) ? asfloat(_5921 & _5922) : max(_5918, _5919);
                    uint _5929 = asuint(_5928);
                    uint _5950;
                    if (_5630)
                    {
                        float _5930 = (-0.5f) + _5916;
                        float _5932 = (-0.4000000059604644775390625f) + abs(_5930);
                        float _5937 = ((asuint(_5932) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5932);
                        float _5938 = 5.000000476837158203125f * _5937;
                        float _5940 = _5938;
                        uint _5941 = asuint(_5940);
                        _5950 = asuint((((_5941 | _5929) & 2147483647u) == 0u) ? asfloat(_5941 & _5929) : max(_5940, _5928));
                    }
                    else
                    {
                        _5950 = _5929;
                    }
                    uint _5954 = (_5635 > asfloat(_5950)) ? (2u | _5911) : _5911;
                    float _5955 = mad(_5758, _5843, _5823);
                    float _5957 = mad(_5759, _5844, _5824);
                    float _5959 = mad(_5760, _5845, _5825);
                    float _5961 = abs(_5955);
                    float _5962 = abs(_5957);
                    uint _5964 = asuint(_5961);
                    uint _5965 = asuint(_5962);
                    float _5971 = (((_5964 | _5965) & 2147483647u) == 0u) ? asfloat(_5964 & _5965) : max(_5961, _5962);
                    uint _5972 = asuint(_5971);
                    uint _5993;
                    if (_5630)
                    {
                        float _5973 = (-0.5f) + _5959;
                        float _5975 = (-0.4000000059604644775390625f) + abs(_5973);
                        float _5980 = ((asuint(_5975) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5975);
                        float _5981 = 5.000000476837158203125f * _5980;
                        float _5983 = _5981;
                        uint _5984 = asuint(_5983);
                        _5993 = asuint((((_5984 | _5972) & 2147483647u) == 0u) ? asfloat(_5984 & _5972) : max(_5983, _5971));
                    }
                    else
                    {
                        _5993 = _5972;
                    }
                    float _5998 = mad(_5774, _5844, _5839);
                    float _6000 = mad(_5773, _5843, _5838);
                    float _6002 = mad(_5775, _5845, _5840);
                    float _6004 = abs(_6000);
                    float _6005 = abs(_5998);
                    uint _6007 = asuint(_6004);
                    uint _6008 = asuint(_6005);
                    float _6014 = (((_6007 | _6008) & 2147483647u) == 0u) ? asfloat(_6007 & _6008) : max(_6004, _6005);
                    uint _6015 = asuint(_6014);
                    uint _6036;
                    if (_5630)
                    {
                        float _6016 = (-0.5f) + _6002;
                        float _6018 = (-0.4000000059604644775390625f) + abs(_6016);
                        float _6023 = ((asuint(_6018) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6018);
                        float _6024 = 5.000000476837158203125f * _6023;
                        float _6026 = _6024;
                        uint _6027 = asuint(_6026);
                        _6036 = asuint((((_6027 | _6015) & 2147483647u) == 0u) ? asfloat(_6027 & _6015) : max(_6026, _6014));
                    }
                    else
                    {
                        _6036 = _6015;
                    }
                    uint _6037 = firstbitlow((_5635 > asfloat(_5993)) ? (4u | _5954) : _5954);
                    bool _6038 = 1u == _6037;
                    bool _6039 = 2u == _6037;
                    bool _6040 = 3u == _6037;
                    float _6045 = 0.5f + float(int(_6037));
                    uint _6048 = _6039 ? asuint(_5959) : (_6038 ? asuint(_5916) : asuint(_5861));
                    uint _6050 = _6040 ? asuint(_6000) : (_6039 ? asuint(_5955) : (_6038 ? asuint(_5912) : asuint(_5857)));
                    uint _6051 = _6040 ? asuint(_6002) : _6048;
                    float _6053 = _6045 + asfloat(_6040 ? asuint(_5998) : (_6039 ? asuint(_5957) : (_6038 ? asuint(_5914) : asuint(_5859))));
                    float _6055 = 0.5f + asfloat(_6050);
                    uint _6056 = asuint(_6055);
                    float _6057 = 0.25f * _6053;
                    float _6059 = _6057;
                    uint _6060 = asuint(_6059);
                    bool _6061 = 1.0f < _5855;
                    uint _6946;
                    uint _6947;
                    uint _6948;
                    uint _6949;
                    uint _6950;
                    uint _6951;
                    uint _6952;
                    uint _6953;
                    uint _6954;
                    uint _6955;
                    uint _6956;
                    uint _6957;
                    if (_6061)
                    {
                        float _6062 = _1689 + _1668;
                        float _6066 = 1.0f / _5855;
                        float _6069 = _704 + mad(_1668, _560, _850);
                        float _6071 = _705 + mad(_1668, _561, _801);
                        float _6072 = _704 + mad(_6062, _560, _850);
                        float _6073 = _705 + mad(_6062, _561, _801);
                        float _6074 = _706 + mad(_6062, _562, _803);
                        float _6075 = _706 + mad(_1668, _562, _803);
                        float _6076 = _1131 * _6066;
                        float _6078 = abs(_6066);
                        float _6081 = _6076;
                        float _6082 = _5649 * _6069;
                        float _6083 = abs(_6069);
                        float _6087 = _5650 * _6069;
                        float _6091 = _5651 * _6069;
                        float _6095 = _5649 * _6072;
                        float _6096 = abs(_6072);
                        float _6100 = _5650 * _6072;
                        float _6104 = _5651 * _6072;
                        float _6114 = mad(_5679, _6075, mad(_5664, _6071, _6082));
                        float _6116 = mad(_5680, _6075, mad(_5665, _6071, _6087));
                        float _6118 = (-1.0f) + _1131;
                        float _6120 = mad(_5681, _6075, mad(_5666, _6071, _6091));
                        float _6121 = mad(_5679, _6074, mad(_5664, _6073, _6095)) - _6114;
                        uint _6122 = asuint(_6121);
                        float _6123 = mad(_5680, _6074, mad(_5665, _6073, _6100)) - _6116;
                        float _6124 = _6118 + _5855;
                        uint _6125 = asuint(_6124);
                        float _6126 = mad(_5681, _6074, mad(_5666, _6073, _6104)) - _6120;
                        float _6127 = mad(_6081, _6121, _6114);
                        uint _6128 = asuint(_6127);
                        float _6129 = mad(_6081, _6123, _6116);
                        float _6130 = _6124 * _6066;
                        float _6134 = _6130;
                        float _6135 = mad(_6081, _6126, _6120);
                        uint _6136 = asuint(_6135);
                        float _6137 = mad(_5728, _6127, _5789);
                        float _6139 = mad(_5729, _6129, _5791);
                        float _6141 = mad(_6134, _6121, _6114);
                        float _6142 = mad(_6134, _6123, _6116);
                        float _6143 = mad(_6134, _6126, _6120);
                        float _6144 = mad(_5730, _6135, _5793);
                        float _6146 = abs(_6137);
                        float _6147 = abs(_6139);
                        uint _6149 = asuint(_6146);
                        uint _6150 = asuint(_6147);
                        float _6156 = (((_6149 | _6150) & 2147483647u) == 0u) ? asfloat(_6149 & _6150) : max(_6146, _6147);
                        uint _6157 = asuint(_6156);
                        uint _6178;
                        if (_5630)
                        {
                            float _6158 = (-0.5f) + _6144;
                            float _6160 = (-0.4000000059604644775390625f) + abs(_6158);
                            float _6165 = ((asuint(_6160) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6160);
                            float _6166 = 5.000000476837158203125f * _6165;
                            float _6168 = _6166;
                            uint _6169 = asuint(_6168);
                            _6178 = asuint((((_6169 | _6157) & 2147483647u) == 0u) ? asfloat(_6169 & _6157) : max(_6168, _6156));
                        }
                        else
                        {
                            _6178 = _6157;
                        }
                        uint _6199;
                        if (_5635 > asfloat(_6178))
                        {
                            uint _6188;
                            if (_256)
                            {
                                _6188 = _258;
                            }
                            else
                            {
                                uint _6181 = min(_255, 2097151u);
                                _6188 = view_shifts.Load(((_6181) << 2u));
                            }
                            uint _6189 = 1324u + _6188;
                            _6199 = (heap_ByteAddressBuffer(_259).Load(((((_6189 < _6188) ? 1324u : _6189)) & 0xFFFFFFFCu)) == 1065353216u) ? 9u : 8u;
                        }
                        else
                        {
                            _6199 = 8u;
                        }
                        float _6200 = mad(_5743, _6127, _5807);
                        float _6202 = mad(_5744, _6129, _5808);
                        float _6204 = mad(_5745, _6135, _5809);
                        float _6206 = abs(_6200);
                        float _6207 = abs(_6202);
                        uint _6209 = asuint(_6206);
                        uint _6210 = asuint(_6207);
                        float _6216 = (((_6209 | _6210) & 2147483647u) == 0u) ? asfloat(_6209 & _6210) : max(_6206, _6207);
                        uint _6217 = asuint(_6216);
                        uint _6238;
                        if (_5630)
                        {
                            float _6218 = (-0.5f) + _6204;
                            float _6220 = (-0.4000000059604644775390625f) + abs(_6218);
                            float _6225 = ((asuint(_6220) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6220);
                            float _6226 = 5.000000476837158203125f * _6225;
                            float _6228 = _6226;
                            uint _6229 = asuint(_6228);
                            _6238 = asuint((((_6229 | _6217) & 2147483647u) == 0u) ? asfloat(_6229 & _6217) : max(_6228, _6216));
                        }
                        else
                        {
                            _6238 = _6217;
                        }
                        uint _6242 = (_5635 > asfloat(_6238)) ? (2u | _6199) : _6199;
                        float _6243 = mad(_5758, _6127, _5823);
                        float _6245 = mad(_5759, _6129, _5824);
                        float _6247 = mad(_5760, _6135, _5825);
                        float _6249 = abs(_6243);
                        float _6250 = abs(_6245);
                        uint _6252 = asuint(_6249);
                        uint _6253 = asuint(_6250);
                        float _6259 = (((_6252 | _6253) & 2147483647u) == 0u) ? asfloat(_6252 & _6253) : max(_6249, _6250);
                        uint _6260 = asuint(_6259);
                        uint _6281;
                        if (_5630)
                        {
                            float _6261 = (-0.5f) + _6247;
                            float _6263 = (-0.4000000059604644775390625f) + abs(_6261);
                            float _6268 = ((asuint(_6263) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6263);
                            float _6269 = 5.000000476837158203125f * _6268;
                            float _6271 = _6269;
                            uint _6272 = asuint(_6271);
                            _6281 = asuint((((_6272 | _6260) & 2147483647u) == 0u) ? asfloat(_6272 & _6260) : max(_6271, _6259));
                        }
                        else
                        {
                            _6281 = _6260;
                        }
                        float _6286 = mad(_5773, _6127, _5838);
                        float _6288 = mad(_5774, _6129, _5839);
                        float _6290 = mad(_5775, _6135, _5840);
                        float _6292 = abs(_6286);
                        float _6293 = abs(_6288);
                        uint _6295 = asuint(_6292);
                        uint _6296 = asuint(_6293);
                        float _6302 = (((_6295 | _6296) & 2147483647u) == 0u) ? asfloat(_6295 & _6296) : max(_6292, _6293);
                        uint _6303 = asuint(_6302);
                        uint _6324;
                        if (_5630)
                        {
                            float _6304 = (-0.5f) + _6290;
                            float _6306 = (-0.4000000059604644775390625f) + abs(_6304);
                            float _6311 = ((asuint(_6306) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6306);
                            float _6312 = 5.000000476837158203125f * _6311;
                            float _6314 = _6312;
                            uint _6315 = asuint(_6314);
                            _6324 = asuint((((_6315 | _6303) & 2147483647u) == 0u) ? asfloat(_6315 & _6303) : max(_6314, _6302));
                        }
                        else
                        {
                            _6324 = _6303;
                        }
                        uint _6325 = firstbitlow((_5635 > asfloat(_6281)) ? (4u | _6242) : _6242);
                        bool _6326 = 1u == _6325;
                        bool _6327 = 2u == _6325;
                        bool _6328 = 3u == _6325;
                        float _6335 = 0.5f + float(int(_6325));
                        float _6339 = mad(_5728, _6141, _5789);
                        float _6341 = mad(_5729, _6142, _5791);
                        float _6344 = _6335 + asfloat(_6328 ? asuint(_6288) : (_6327 ? asuint(_6245) : (_6326 ? asuint(_6202) : asuint(_6139))));
                        float _6346 = mad(_5730, _6143, _5793);
                        float _6349 = 0.5f + asfloat(_6328 ? asuint(_6286) : (_6327 ? asuint(_6243) : (_6326 ? asuint(_6200) : asuint(_6137))));
                        float _6350 = abs(_6339);
                        float _6351 = abs(_6341);
                        uint _6353 = asuint(_6350);
                        uint _6354 = asuint(_6351);
                        float _6360 = (((_6353 | _6354) & 2147483647u) == 0u) ? asfloat(_6353 & _6354) : max(_6350, _6351);
                        uint _6361 = asuint(_6360);
                        float _6362 = 0.25f * _6344;
                        float _6364 = _6362;
                        uint _6385;
                        if (_5630)
                        {
                            float _6365 = (-0.5f) + _6346;
                            float _6367 = (-0.4000000059604644775390625f) + abs(_6365);
                            float _6372 = ((asuint(_6367) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6367);
                            float _6373 = 5.000000476837158203125f * _6372;
                            float _6375 = _6373;
                            uint _6376 = asuint(_6375);
                            _6385 = asuint((((_6376 | _6361) & 2147483647u) == 0u) ? asfloat(_6376 & _6361) : max(_6375, _6360));
                        }
                        else
                        {
                            _6385 = _6361;
                        }
                        uint _6406;
                        if (_5635 > asfloat(_6385))
                        {
                            uint _6395;
                            if (_256)
                            {
                                _6395 = _258;
                            }
                            else
                            {
                                uint _6388 = min(_255, 2097151u);
                                _6395 = view_shifts.Load(((_6388) << 2u));
                            }
                            uint _6396 = 1324u + _6395;
                            _6406 = (heap_ByteAddressBuffer(_259).Load(((((_6396 < _6395) ? 1324u : _6396)) & 0xFFFFFFFCu)) == 1065353216u) ? 9u : 8u;
                        }
                        else
                        {
                            _6406 = 8u;
                        }
                        float _6407 = mad(_5743, _6141, _5807);
                        float _6409 = mad(_5744, _6142, _5808);
                        float _6411 = mad(_5745, _6143, _5809);
                        float _6413 = abs(_6407);
                        float _6414 = abs(_6409);
                        uint _6416 = asuint(_6413);
                        uint _6417 = asuint(_6414);
                        float _6423 = (((_6416 | _6417) & 2147483647u) == 0u) ? asfloat(_6416 & _6417) : max(_6413, _6414);
                        uint _6424 = asuint(_6423);
                        uint _6445;
                        if (_5630)
                        {
                            float _6425 = (-0.5f) + _6411;
                            float _6427 = (-0.4000000059604644775390625f) + abs(_6425);
                            float _6432 = ((asuint(_6427) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6427);
                            float _6433 = 5.000000476837158203125f * _6432;
                            float _6435 = _6433;
                            uint _6436 = asuint(_6435);
                            _6445 = asuint((((_6436 | _6424) & 2147483647u) == 0u) ? asfloat(_6436 & _6424) : max(_6435, _6423));
                        }
                        else
                        {
                            _6445 = _6424;
                        }
                        uint _6449 = (_5635 > asfloat(_6445)) ? (2u | _6406) : _6406;
                        float _6450 = mad(_5758, _6141, _5823);
                        float _6452 = mad(_5759, _6142, _5824);
                        float _6454 = mad(_5760, _6143, _5825);
                        float _6456 = abs(_6450);
                        float _6457 = abs(_6452);
                        uint _6459 = asuint(_6456);
                        uint _6460 = asuint(_6457);
                        float _6466 = (((_6459 | _6460) & 2147483647u) == 0u) ? asfloat(_6459 & _6460) : max(_6456, _6457);
                        uint _6467 = asuint(_6466);
                        uint _6488;
                        if (_5630)
                        {
                            float _6468 = (-0.5f) + _6454;
                            float _6470 = (-0.4000000059604644775390625f) + abs(_6468);
                            float _6475 = ((asuint(_6470) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6470);
                            float _6476 = 5.000000476837158203125f * _6475;
                            float _6478 = _6476;
                            uint _6479 = asuint(_6478);
                            _6488 = asuint((((_6479 | _6467) & 2147483647u) == 0u) ? asfloat(_6479 & _6467) : max(_6478, _6466));
                        }
                        else
                        {
                            _6488 = _6467;
                        }
                        float _6492 = asfloat(_6328 ? asuint(_6290) : (_6327 ? asuint(_6247) : (_6326 ? asuint(_6204) : asuint(_6144))));
                        uint _6496 = firstbitlow((_5635 > asfloat(_6488)) ? (4u | _6449) : _6449);
                        bool _6497 = 1u == _6496;
                        bool _6498 = 2u == _6496;
                        bool _6499 = 3u == _6496;
                        float _6510 = 0.5f + float(int(_6496));
                        uint _6515 = _6499 ? asuint(mad(_5773, _6141, _5838)) : (_6498 ? asuint(_6450) : (_6497 ? asuint(_6407) : asuint(_6339)));
                        float _6518 = _6510 + asfloat(_6499 ? asuint(mad(_5774, _6142, _5839)) : (_6498 ? asuint(_6452) : (_6497 ? asuint(_6409) : asuint(_6341))));
                        uint _6519 = _6499 ? asuint(mad(_5775, _6143, _5840)) : (_6498 ? asuint(_6454) : (_6497 ? asuint(_6411) : asuint(_6346)));
                        float _6521 = 0.5f + asfloat(_6515);
                        bool _6522 = !((0.0f > _6492) || (1.0f < _6492));
                        float _6523 = 0.25f * _6518;
                        float _6525 = _6523;
                        uint _11837;
                        uint _11838;
                        uint _11839;
                        uint _11840;
                        uint _11841;
                        uint _11842;
                        uint _11843;
                        uint _11844;
                        uint _11845;
                        uint _11846;
                        uint _11847;
                        uint _11848;
                        if (4294967295u == (_6522 ? ((_6522 && (abs(asfloat(_6522 ? (_6328 ? _6324 : (_6522 ? (_6327 ? _6281 : (_6522 ? (_6326 ? _6238 : _6178) : _6515)) : _6515)) : _6515)) <= 0.5f)) ? 4294967295u : 0u) : 0u))
                        {
                            uint _6581;
                            uint _6582;
                            uint _6583;
                            if (heap_Texture2D_float4(min(table_lists.Load((((((_107 + 1600u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_68, float2(_6055, _6059), 0.0f).x < asfloat(_6051))
                            {
                                float4 _6573 = heap_Texture2D_float4(min(table_lists.Load((((((_107 + 1344u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_62, float2(_6055, _6059), 0.0f);
                                _6581 = asuint(_6573.x);
                                _6582 = asuint(_6573.y);
                                _6583 = asuint(_6573.z);
                            }
                            else
                            {
                                _6581 = 1065353216u;
                                _6582 = 1065353216u;
                                _6583 = 1065353216u;
                            }
                            float _6584 = (-1.0f) + _5855;
                            bool _6586 = 1.0f < _6584;
                            uint _6596 = min(table_lists.Load((((((_107 + 640u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                            uint _6607 = asuint(heap_Texture2D_float4(_6596).SampleCmpLevelZero(_69, float2(_6349, _6364), _6492).xxxx.x);
                            bool _6608 = _6325 == _6496;
                            uint _6664;
                            uint _6665;
                            uint _6666;
                            uint _6667;
                            uint _6668;
                            uint _6669;
                            if (_6608)
                            {
                                uint _6650;
                                uint _6651;
                                uint _6652;
                                uint _6653;
                                uint _6654;
                                if (_6586)
                                {
                                    uint _6609 = 0u;
                                    bool _6611 = _6586;
                                    uint _6613 = 1065353216u;
                                    uint _6615 = _6607;
                                    uint _6610;
                                    bool _6612;
                                    uint _6614;
                                    uint _6616;
                                    uint _6622;
                                    uint _6635;
                                    uint _6637;
                                    bool _6649;
                                    for (;;)
                                    {
                                        float _6617 = 1.0f / _6584;
                                        float _6618 = _6518 - _6344;
                                        float _6619 = _6521 - _6349;
                                        float _6621 = asfloat(_6519) - _6492;
                                        _6622 = asuint(_6621);
                                        float _6623 = 0.25f * _6618;
                                        float _6626 = asfloat(_6613);
                                        float _6627 = _6626 * _6617;
                                        float _6632 = _6627;
                                        float _6633 = 1.0f + _6626;
                                        _6614 = asuint(_6633);
                                        float _6634 = mad(_6632, _6619, _6349);
                                        _6635 = asuint(_6634);
                                        float _6636 = mad(_6623, _6632, _6364);
                                        _6637 = asuint(_6636);
                                        float _6645 = heap_Texture2D_float4(_6596).SampleCmpLevelZero(_69, float2(_6634, _6636), mad(_6632, _6621, _6492)).xxxx.x + asfloat(_6615);
                                        _6616 = asuint(_6645);
                                        _6612 = _6611 && (!(_6633 >= _6584));
                                        _6610 = _6609 + 1u;
                                        _6649 = _6612 && (_6610 < 4096u);
                                        if (_6649)
                                        {
                                            _6609 = _6610;
                                            _6611 = _6612;
                                            _6613 = _6614;
                                            _6615 = _6616;
                                            continue;
                                        }
                                        else
                                        {
                                            break;
                                        }
                                    }
                                    _6650 = _6637;
                                    _6651 = _6635;
                                    _6652 = _6622;
                                    _6653 = _6614;
                                    _6654 = _6616;
                                }
                                else
                                {
                                    _6650 = _5792;
                                    _6651 = _5794;
                                    _6652 = _6128;
                                    _6653 = _6125;
                                    _6654 = _6607;
                                }
                                float _6662 = heap_Texture2D_float4(_6596).SampleCmpLevelZero(_69, float2(_6521, _6525), asfloat(_6519)).xxxx.x + asfloat(_6654);
                                _6664 = asuint(_6662);
                                _6665 = _6650;
                                _6666 = _6651;
                                _6667 = _6652;
                                _6668 = _6653;
                                _6669 = _6654;
                            }
                            else
                            {
                                _6664 = _5790;
                                _6665 = _5792;
                                _6666 = _5794;
                                _6667 = _6128;
                                _6668 = _6125;
                                _6669 = _6607;
                            }
                            uint _6915;
                            uint _6916;
                            uint _6917;
                            if (_6608)
                            {
                                _6915 = _6664;
                                _6916 = _6669;
                                _6917 = _6051;
                            }
                            else
                            {
                                uint _6904;
                                uint _6905;
                                if (_6586)
                                {
                                    uint _6675;
                                    uint _6777;
                                    uint _6779;
                                    uint _6781;
                                    uint _6818;
                                    uint _6820;
                                    uint _6822;
                                    uint _6824;
                                    uint _6897;
                                    uint _6857;
                                    uint _6670 = 0u;
                                    bool _6672 = _6586;
                                    uint _6674 = _6669;
                                    uint _6676 = 1065353216u;
                                    float _6686;
                                    float _6710;
                                    float _6711;
                                    float _6712;
                                    uint _6715;
                                    uint _6718;
                                    float _6720;
                                    uint _6721;
                                    float _6732;
                                    uint _6733;
                                    for (;;)
                                    {
                                        float _6679 = asfloat(_6668) - _1131;
                                        float _6680 = 1.0f / _6584;
                                        float _6681 = _6679 * _6066;
                                        float _6685 = _6681;
                                        _6686 = asfloat(_6676);
                                        float _6687 = _6686 * _6680;
                                        float _6692 = _6687;
                                        float _6693 = _6121 * _6685;
                                        float _6695 = abs(_6685);
                                        float _6699 = _6123 * _6685;
                                        float _6704 = _6126 * _6685;
                                        _6710 = mad(_6692, _6693, asfloat(_6667));
                                        _6711 = mad(_6692, _6699, _6129);
                                        _6712 = mad(_6692, _6704, _6135);
                                        float _6714 = mad(_5728, _6710, asfloat(_6664));
                                        _6715 = asuint(_6714);
                                        float _6717 = mad(_5729, _6711, asfloat(_6665));
                                        _6718 = asuint(_6717);
                                        _6720 = mad(_5730, _6712, asfloat(_6666));
                                        _6721 = asuint(_6720);
                                        float _6722 = abs(_6714);
                                        float _6723 = abs(_6717);
                                        uint _6725 = asuint(_6722);
                                        uint _6726 = asuint(_6723);
                                        _6732 = (((_6725 | _6726) & 2147483647u) == 0u) ? asfloat(_6725 & _6726) : max(_6722, _6723);
                                        _6733 = asuint(_6732);
                                        uint _6754;
                                        if (_5630)
                                        {
                                            float _6734 = (-0.5f) + _6720;
                                            float _6736 = (-0.4000000059604644775390625f) + abs(_6734);
                                            float _6741 = ((asuint(_6736) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6736);
                                            float _6742 = 5.000000476837158203125f * _6741;
                                            float _6744 = _6742;
                                            uint _6745 = asuint(_6744);
                                            _6754 = asuint((((_6745 | _6733) & 2147483647u) == 0u) ? asfloat(_6745 & _6733) : max(_6744, _6732));
                                        }
                                        else
                                        {
                                            _6754 = _6733;
                                        }
                                        uint _6775;
                                        if (_5635 > asfloat(_6754))
                                        {
                                            uint _6764;
                                            if (_256)
                                            {
                                                _6764 = _258;
                                            }
                                            else
                                            {
                                                uint _6757 = min(_255, 2097151u);
                                                _6764 = view_shifts.Load(((_6757) << 2u));
                                            }
                                            uint _6765 = 1324u + _6764;
                                            _6775 = (heap_ByteAddressBuffer(_259).Load(((((_6765 < _6764) ? 1324u : _6765)) & 0xFFFFFFFCu)) == 1065353216u) ? 9u : 8u;
                                        }
                                        else
                                        {
                                            _6775 = 8u;
                                        }
                                        float _6776 = mad(_5743, _6710, _5807);
                                        _6777 = asuint(_6776);
                                        float _6778 = mad(_5744, _6711, _5808);
                                        _6779 = asuint(_6778);
                                        float _6780 = mad(_5745, _6712, _5809);
                                        _6781 = asuint(_6780);
                                        float _6782 = abs(_6776);
                                        float _6783 = abs(_6778);
                                        uint _6785 = asuint(_6782);
                                        uint _6786 = asuint(_6783);
                                        float _6792 = (((_6785 | _6786) & 2147483647u) == 0u) ? asfloat(_6785 & _6786) : max(_6782, _6783);
                                        uint _6793 = asuint(_6792);
                                        uint _6814;
                                        if (_5630)
                                        {
                                            float _6794 = (-0.5f) + _6780;
                                            float _6796 = (-0.4000000059604644775390625f) + abs(_6794);
                                            float _6801 = ((asuint(_6796) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6796);
                                            float _6802 = 5.000000476837158203125f * _6801;
                                            float _6804 = _6802;
                                            uint _6805 = asuint(_6804);
                                            _6814 = asuint((((_6805 | _6793) & 2147483647u) == 0u) ? asfloat(_6805 & _6793) : max(_6804, _6792));
                                        }
                                        else
                                        {
                                            _6814 = _6793;
                                        }
                                        _6818 = (_5635 > asfloat(_6814)) ? (2u | _6775) : _6775;
                                        float _6819 = mad(_5758, _6710, _5823);
                                        _6820 = asuint(_6819);
                                        float _6821 = mad(_5759, _6711, _5824);
                                        _6822 = asuint(_6821);
                                        float _6823 = mad(_5760, _6712, _5825);
                                        _6824 = asuint(_6823);
                                        float _6825 = abs(_6819);
                                        float _6826 = abs(_6821);
                                        uint _6828 = asuint(_6825);
                                        uint _6829 = asuint(_6826);
                                        float _6835 = (((_6828 | _6829) & 2147483647u) == 0u) ? asfloat(_6828 & _6829) : max(_6825, _6826);
                                        uint _6836 = asuint(_6835);
                                        if (_5630)
                                        {
                                            float _6837 = (-0.5f) + _6823;
                                            float _6839 = (-0.4000000059604644775390625f) + abs(_6837);
                                            float _6844 = ((asuint(_6839) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6839);
                                            float _6845 = 5.000000476837158203125f * _6844;
                                            float _6847 = _6845;
                                            uint _6848 = asuint(_6847);
                                            _6857 = asuint((((_6848 | _6836) & 2147483647u) == 0u) ? asfloat(_6848 & _6836) : max(_6847, _6835));
                                        }
                                        else
                                        {
                                            _6857 = _6836;
                                        }
                                        float _6862 = 1.0f + _6686;
                                        uint _6863 = firstbitlow((_5635 > asfloat(_6857)) ? (4u | _6818) : _6818);
                                        bool _6864 = 1u == _6863;
                                        bool _6865 = 2u == _6863;
                                        bool _6866 = 3u == _6863;
                                        float _6877 = 0.5f + float(int(_6863));
                                        float _6884 = _6877 + asfloat(_6866 ? asuint(mad(_5774, _6711, _5839)) : (_6865 ? _6822 : (_6864 ? _6779 : _6718)));
                                        float _6887 = 0.5f + asfloat(_6866 ? asuint(mad(_5773, _6710, _5838)) : (_6865 ? _6820 : (_6864 ? _6777 : _6715)));
                                        float _6888 = 0.25f * _6884;
                                        float4 _6895 = heap_Texture2D_float4(_6596).SampleCmpLevelZero(_69, float2(_6887, _6888), asfloat(_6866 ? asuint(mad(_5775, _6712, _5840)) : (_6865 ? _6824 : (_6864 ? _6781 : _6721)))).xxxx;
                                        float _6896 = _6895.x;
                                        _6897 = asuint(_6896);
                                        float _6899 = _6896 + asfloat(_6674);
                                        _6675 = asuint(_6899);
                                        bool _6673 = _6672 && (!(_6862 >= _6584));
                                        uint _6671 = _6670 + 1u;
                                        if (_6673 && (_6671 < 4096u))
                                        {
                                            _6670 = _6671;
                                            _6672 = _6673;
                                            _6674 = _6675;
                                            _6676 = asuint(_6862);
                                            continue;
                                        }
                                        else
                                        {
                                            break;
                                        }
                                    }
                                    _6904 = _6675;
                                    _6905 = _6897;
                                }
                                else
                                {
                                    _6904 = _6669;
                                    _6905 = _6051;
                                }
                                float _6913 = heap_Texture2D_float4(_6596).SampleCmpLevelZero(_69, float2(_6521, _6525), asfloat(_6519)).xxxx.x + asfloat(_6904);
                                _6915 = asuint(_6913);
                                _6916 = _6904;
                                _6917 = _6905;
                            }
                            float _6918 = asfloat(_6915);
                            float _6919 = _6918 * _6066;
                            float _6923 = _6919;
                            float _6924 = asfloat(_6581);
                            float _6925 = _6923 * _6924;
                            float _6926 = abs(_6923);
                            uint _6931 = asuint(_6925);
                            float _6932 = asfloat(_6582);
                            float _6933 = _6923 * _6932;
                            uint _6938 = asuint(_6933);
                            float _6939 = asfloat(_6583);
                            float _6940 = _6923 * _6939;
                            uint _6945 = asuint(_6940);
                            _11837 = _6931;
                            _11838 = _6938;
                            _11839 = _6945;
                            _11840 = _6938;
                            _11841 = _6931;
                            _11842 = _6945;
                            _11843 = _6668;
                            _11844 = _6122;
                            _11845 = _6136;
                            _11846 = _6916;
                            _11847 = asuint(_6584);
                            _11848 = _6917;
                        }
                        else
                        {
                            _11837 = _4984;
                            _11838 = _4984;
                            _11839 = _4984;
                            _11840 = _4984;
                            _11841 = _4984;
                            _11842 = _4984;
                            _11843 = _6125;
                            _11844 = _6122;
                            _11845 = _6136;
                            _11846 = _6056;
                            _11847 = _6060;
                            _11848 = _6051;
                        }
                        _6946 = _11837;
                        _6947 = _11838;
                        _6948 = _11839;
                        _6949 = _11840;
                        _6950 = _11841;
                        _6951 = _11842;
                        _6952 = _11843;
                        _6953 = _11844;
                        _6954 = _11845;
                        _6955 = _11846;
                        _6956 = _11847;
                        _6957 = _11848;
                    }
                    else
                    {
                        _6946 = _5897;
                        _6947 = _6048;
                        _6948 = _6050;
                        _6949 = asuint(_5855);
                        _6950 = _5790;
                        _6951 = _5792;
                        _6952 = _5950;
                        _6953 = _6036;
                        _6954 = _5993;
                        _6955 = _6056;
                        _6956 = _6060;
                        _6957 = _6051;
                    }
                    uint _11810;
                    uint _11815;
                    uint _11820;
                    uint _11825;
                    uint _11830;
                    uint _11835;
                    if (_6061)
                    {
                        _11810 = _6946;
                        _11815 = _6947;
                        _11820 = _6948;
                        _11825 = _6949;
                        _11830 = _6950;
                        _11835 = _6951;
                    }
                    else
                    {
                        float _6958 = asfloat(_6957);
                        bool _6962 = !((0.0f > _6958) || (1.0f < _6958));
                        uint _11809;
                        uint _11814;
                        uint _11819;
                        uint _11824;
                        uint _11829;
                        uint _11834;
                        if (4294967295u == (_6962 ? ((_6962 && (abs(asfloat(_6962 ? (_6040 ? _6953 : (_6962 ? (_6039 ? _6954 : (_6962 ? (_6038 ? _6952 : _6946) : _6946)) : _6946)) : _6946)) <= 0.5f)) ? 4294967295u : 0u) : 0u))
                        {
                            float _6990 = asfloat(_6955);
                            float _6991 = asfloat(_6956);
                            float4 _6993 = heap_Texture2D_float4(min(table_lists.Load((((((_107 + 2144u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_68, float2(_6990, _6991), 0.0f);
                            uint _11808;
                            uint _11813;
                            uint _11818;
                            uint _11823;
                            uint _11828;
                            uint _11833;
                            if (_6958 <= _6993.y)
                            {
                                uint _7036;
                                uint _7037;
                                uint _7038;
                                if (heap_Texture2D_float4(min(table_lists.Load((((((_107 + 1600u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_68, float2(_6990, _6991), 0.0f).x < _6958)
                                {
                                    float4 _7028 = heap_Texture2D_float4(min(table_lists.Load((((((_107 + 1344u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_62, float2(_6990, _6991), 0.0f);
                                    _7036 = asuint(_7028.x);
                                    _7037 = asuint(_7028.y);
                                    _7038 = asuint(_7028.z);
                                }
                                else
                                {
                                    _7036 = 1065353216u;
                                    _7037 = 1065353216u;
                                    _7038 = 1065353216u;
                                }
                                uint _11807;
                                uint _11812;
                                uint _11817;
                                uint _11822;
                                uint _11827;
                                uint _11832;
                                if (_6958 >= _6993.x)
                                {
                                    float4 _7056 = heap_Texture2D_float4(min(table_lists.Load((((((_107 + 640u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleCmpLevelZero(_69, float2(_6990, _6991), _6958).xxxx;
                                    float _7057 = _7056.x;
                                    float _7058 = asfloat(_7036);
                                    float _7059 = _7057 * _7058;
                                    float _7060 = abs(_7057);
                                    uint _7065 = asuint(_7059);
                                    float _7066 = asfloat(_7037);
                                    float _7067 = _7057 * _7066;
                                    uint _7072 = asuint(_7067);
                                    float _7073 = asfloat(_7038);
                                    float _7074 = _7057 * _7073;
                                    uint _7079 = asuint(_7074);
                                    _11807 = _7065;
                                    _11812 = _7072;
                                    _11817 = _7079;
                                    _11822 = _7072;
                                    _11827 = _7065;
                                    _11832 = _7079;
                                }
                                else
                                {
                                    _11807 = _7036;
                                    _11812 = _7037;
                                    _11817 = _7038;
                                    _11822 = _7037;
                                    _11827 = _7036;
                                    _11832 = _7038;
                                }
                                _11808 = _11807;
                                _11813 = _11812;
                                _11818 = _11817;
                                _11823 = _11822;
                                _11828 = _11827;
                                _11833 = _11832;
                            }
                            else
                            {
                                _11808 = 0u;
                                _11813 = 0u;
                                _11818 = 0u;
                                _11823 = 0u;
                                _11828 = 0u;
                                _11833 = 0u;
                            }
                            _11809 = _11808;
                            _11814 = _11813;
                            _11819 = _11818;
                            _11824 = _11823;
                            _11829 = _11828;
                            _11834 = _11833;
                        }
                        else
                        {
                            _11809 = _4984;
                            _11814 = _4984;
                            _11819 = _4984;
                            _11824 = _4984;
                            _11829 = _4984;
                            _11834 = _4984;
                        }
                        _11810 = _11809;
                        _11815 = _11814;
                        _11820 = _11819;
                        _11825 = _11824;
                        _11830 = _11829;
                        _11835 = _11834;
                    }
                    _11811 = _11810;
                    _11816 = _11815;
                    _11821 = _11820;
                    _11826 = _11825;
                    _11831 = _11830;
                    _11836 = _11835;
                }
                else
                {
                    _11811 = 1065353216u;
                    _11816 = 1065353216u;
                    _11821 = 1065353216u;
                    _11826 = _4984;
                    _11831 = _4984;
                    _11836 = _4984;
                }
                _7080 = _11811;
                _7081 = _11816;
                _7082 = _11821;
                _7083 = _11826;
                _7084 = _11831;
                _7085 = _11836;
            }
            float _7086 = 0.00012500000593718141317367553710938f * _1701;
            float _7091 = asfloat(_7083) - _5546;
            float _7093 = asfloat(_7084) - _5546;
            float _7095 = asfloat(_7085) - _5546;
            float _7096 = log2(_7086);
            float _7097 = mad(_1259, _7091, _5546);
            uint _7098 = 1024u + _730;
            uint _7102 = ((_7098 < _730) ? 1024u : _7098) >> 2u;
            float2 _7109 = asfloat(heap_ByteAddressBuffer(_720).Load2(((_7102) << 2u)));
            float _7110 = _7109.x;
            uint _7120 = table_lists.Load((((((_107 + 192u) >> 5u) << 2u)) & 0xFFFFFFFCu));
            bool _7121 = int(_7120) < int(0u);
            uint _7124 = min((_7121 ? 606783u : _7120), 999999u);
            uint _7134;
            if (_7121)
            {
                _7134 = _7120 << 4u;
            }
            else
            {
                uint _7127 = min(_7120, 2097151u);
                _7134 = view_shifts.Load(((_7127) << 2u));
            }
            uint _7135 = 8u + _7134;
            float _7141 = asfloat(heap_ByteAddressBuffer(_7124).Load(((((_7135 < _7134) ? 8u : _7135)) & 0xFFFFFFFCu)));
            uint _7142 = 1996u + _730;
            uint _7146 = ((_7142 < _730) ? 1996u : _7142) >> 2u;
            float3 _7156 = asfloat(heap_ByteAddressBuffer(_720).Load3(((_7146) << 2u)));
            float _7159 = _7156.z;
            float _7160 = 0.25f * _7096;
            float _7164 = mad(_7159, _3848, _7156.x);
            float _7165 = mad(_7159, _3847, _7156.y);
            float4 _7180 = heap_Texture2DArray_float4(min(table_lists.Load((((((_107 + 992u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_62, float3(_7164, _7165, 0.0f), 0.0f);
            float4 _7198 = heap_Texture2DArray_float4(min(table_lists.Load((((((_107 + 1152u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_62, float3(_7164, _7165, 0.0f), 0.0f);
            float _7200 = _7198.x;
            float _7201 = _7198.y;
            float _7202 = _7198.z;
            uint _7212 = table_lists.Load((((((_107 + 352u) >> 5u) << 2u)) & 0xFFFFFFFCu));
            bool _7213 = int(_7212) < int(0u);
            uint _7216 = min((_7213 ? 606783u : _7212), 999999u);
            uint _7226;
            if (_7213)
            {
                _7226 = _7212 << 4u;
            }
            else
            {
                uint _7219 = min(_7212, 2097151u);
                _7226 = view_shifts.Load(((_7219) << 2u));
            }
            uint _7227 = 144u + _7226;
            uint _7230 = ((_7227 < _7226) ? 144u : _7227) >> 2u;
            float4 _7243 = asfloat(heap_ByteAddressBuffer(_7216).Load4(((_7230) << 2u)));
            float _7244 = _7243.x;
            float _7245 = _7243.y;
            float _7246 = _7243.z;
            float _7247 = _7243.w;
            float4 _7263 = heap_Texture1D_float4(min(table_lists.Load((((((_107 + 2848u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_62, exp2(_7160), 0.0f);
            float _7264 = _7263.x;
            float _7265 = _7263.y;
            float _7266 = _7263.z;
            uint _7269 = (_128 + 1104u) >> 2u;
            float4 _7282 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_7269) << 2u)));
            float _7283 = _7282.x;
            float _7284 = _7282.y;
            float _7285 = _7282.z;
            float4 _7293 = asfloat(uint4(_764, _764, _764, heap_ByteAddressBuffer(_129).Load(((((_128 + 2144u) >> 2u) + 3u) << 2u))));
            float _7294 = _7293.w;
            uint _7302 = table_lists.Load(((min(((_106 >> 5u) << 2u), 2147483584u)) & 0xFFFFFFFCu));
            bool _7303 = int(_7302) < int(0u);
            uint _7306 = min((_7303 ? 606783u : _7302), 999999u);
            uint _7316;
            if (_7303)
            {
                _7316 = _7302 << 4u;
            }
            else
            {
                uint _7309 = min(_7302, 2097151u);
                _7316 = view_shifts.Load(((_7309) << 2u));
            }
            uint _7317 = 328u + _7316;
            uint _7321 = ((_7317 < _7316) ? 328u : _7317) >> 2u;
            float3 _7331 = asfloat(heap_ByteAddressBuffer(_7306).Load3(((_7321) << 2u)));
            float _7335 = _7331.y + (-1.0f);
            float _7336 = _7331.z + (-1.0f);
            float _7337 = asfloat(_4962);
            float _7338 = mad(_7335, _7337, 1.0f);
            float _7339 = mad(_7336, _7337, 1.0f);
            float _7340 = _7180.y - _7201;
            float _7341 = _7180.x - _7200;
            float _7342 = 0.886227548122406005859375f * _7201;
            float _7345 = _7342;
            float _7346 = _7180.z - _7202;
            float _7347 = _7294 * _1701;
            float _7349 = abs(_1701);
            float _7353 = clamp(_7347, 0.0f, 1.0f);
            float _7354 = 0.886227548122406005859375f * _7340;
            float _7356 = _7354;
            float _7357 = 0.886227548122406005859375f * _7200;
            float _7359 = _7357;
            float _7360 = _7141 * _7345;
            float _7361 = abs(_7141);
            float _7366 = 0.886227548122406005859375f * _7341;
            float _7368 = _7366;
            float _7369 = 0.886227548122406005859375f * _7346;
            float _7371 = _7369;
            float _7372 = _7141 * _7356;
            float _7377 = _7141 * _7359;
            float _7382 = 0.886227548122406005859375f * _7202;
            float _7384 = _7382;
            float _7385 = _7141 * _7368;
            float _7390 = _7331.x + (-1.0f);
            float _7391 = mad(_7372, _7353, _7360);
            float _7392 = _7141 * _7371;
            float _7397 = _7141 * _7384;
            float _7402 = mad(_7385, _7353, _7377);
            float _7403 = mad(_7390, _7337, 1.0f);
            float _7404 = _7391 * _4983;
            float _7408 = _7404;
            float _7411 = mad(_7392, _7353, _7397);
            float _7412 = _7402 * _4983;
            float _7416 = _7412;
            uint _7418 = 240u + _7226;
            float _7424 = asfloat(heap_ByteAddressBuffer(_7216).Load(((((_7418 < _7226) ? 240u : _7418)) & 0xFFFFFFFCu)));
            float _7425 = _7408 * _7408;
            float _7426 = log2(mad(_7109.y, _1691, 1.0f));
            float _7427 = _7411 * _4983;
            float _7431 = _7427;
            float _7433 = _7283 * _7403;
            float _7435 = abs(_7403);
            float _7438 = _7433;
            float _7439 = _7285 * _7339;
            float _7441 = abs(_7339);
            float _7444 = _7439;
            float _7446 = _7284 * _7338;
            float _7448 = abs(_7338);
            float _7451 = _7446;
            float _7452 = _7438 * _7264;
            float _7457 = _7452;
            float _7458 = _7444 * _7266;
            float _7463 = _7458;
            float _7465 = _7451 * _7265;
            float _7470 = _7465;
            float _7471 = _7110 * _7426;
            float _7476 = _7471;
            float _7477 = mad(_1259, _7095, _5546);
            float _7478 = mad(_1259, _7093, _5546);
            float _7479 = sqrt(mad(_7431, _7431, mad(_7416, _7416, _7425)));
            float _7480 = _7247 * _7463;
            float _7481 = abs(_7247);
            float _7482 = abs(_7463);
            float _7485 = _7480;
            float _7486 = _7247 * _7470;
            float _7487 = abs(_7470);
            float _7490 = _7486;
            float _7491 = _7247 * _7457;
            float _7492 = abs(_7457);
            float _7495 = _7491;
            uint _7609;
            uint _7610;
            uint _7611;
            if (1.0f > _7476)
            {
                float _7500 = asfloat(heap_ByteAddressBuffer(_7124).Load(((_7134) & 0xFFFFFFFCu)));
                uint _7501 = 1012u + _730;
                float _7511 = 1.0f / float(heap_ByteAddressBuffer(_720).Load(((((_7501 < _730) ? 1012u : _7501)) & 0xFFFFFFFCu)));
                float _7512 = _7476 - _7511;
                float _7514 = (-0.949999988079071044921875f) + _7476;
                float _7520 = 19.999996185302734375f * _7514;
                float _7524 = clamp(_7520, 0.0f, 1.0f);
                float4 _7539 = heap_Texture3D_float4(min(table_lists.Load((((((_107 + 2528u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_62, float3(_491, _474, ((asuint(_7512) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7512)), 0.0f);
                float _7541 = _7539.x;
                float _7542 = _7539.y;
                float _7543 = _7539.z;
                float _7544 = 0.886227548122406005859375f * _7543;
                float _7546 = _7544;
                float _7548 = 0.886227548122406005859375f * _7542;
                float _7550 = _7548;
                float _7552 = 0.886227548122406005859375f * _7541;
                float _7554 = _7552;
                float _7559 = ((asuint(_7546) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7546);
                float _7563 = ((asuint(_7550) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7550);
                float _7567 = ((asuint(_7554) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7554);
                float _7568 = (-0.0f) - _7500;
                float _7570 = _7500 * _7559;
                float _7571 = abs(_7500);
                float _7577 = _7500 * _7563;
                float _7583 = _7500 * _7567;
                float _7588 = mad(mad(_7568, _7559, _7411), _7524, _7570);
                float _7589 = mad(mad(_7568, _7563, _7391), _7524, _7577);
                float _7590 = mad(mad(_7568, _7567, _7402), _7524, _7583);
                float _7591 = _7588 * _4983;
                float _7597 = _7589 * _4983;
                float _7603 = _7590 * _4983;
                _7609 = asuint(_7597);
                _7610 = asuint(_7603);
                _7611 = asuint(_7591);
            }
            else
            {
                _7609 = asuint(_7408);
                _7610 = asuint(_7416);
                _7611 = asuint(_7431);
            }
            bool _7613 = 0.0f < asfloat(_3500);
            float3 _7621 = asfloat(uint3(_764, _764, heap_ByteAddressBuffer(_129).Load(((((_128 + 2576u) >> 2u) + 2u) << 2u))));
            float _7622 = _7621.z;
            float _7623 = asfloat(_3833);
            float _7624 = _7622 * _7623;
            float _7626 = abs(_7623);
            float _7629 = _7624;
            float _7630 = asfloat(_7609);
            float _7631 = _7629 * _7630;
            float _7632 = abs(_7629);
            float _7636 = _7631;
            float _7637 = asfloat(_7610);
            float _7638 = _7629 * _7637;
            float _7642 = _7638;
            float _7643 = asfloat(_7611);
            float _7644 = _7629 * _7643;
            float _7648 = _7644;
            float _7649 = _2101 * _7636;
            float _7650 = abs(_2101);
            float _7655 = _2101 * _7642;
            float _7660 = _2101 * _7648;
            uint _7709;
            uint _7710;
            uint _7711;
            if (_7613)
            {
                float _7669 = asfloat(heap_ByteAddressBuffer(_129).Load((((_128 + 1008u)) & 0xFFFFFFFCu)));
                float4 _7686 = heap_Texture3D_float4(min(table_lists.Load((((((_107 + 3104u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_64, float3(mad(_7669, _1700, 0.5f), mad(_7669, _1699, 0.5f), _1731), 0.0f);
                float _7688 = _7686.x;
                float _7689 = _7686.y;
                float _7690 = _7686.z;
                float _7691 = _7141 * _7688;
                float _7697 = _7141 * _7689;
                float _7703 = _7141 * _7690;
                _7709 = asuint(_7703);
                _7710 = asuint(_7697);
                _7711 = asuint(_7691);
            }
            else
            {
                _7709 = 0u;
                _7710 = 0u;
                _7711 = 0u;
            }
            float _7712 = asfloat(_1667);
            float _7713 = asfloat(_5319);
            float _7714 = asfloat(_5318);
            float _7721 = (((_1667 | _5319) & 2147483647u) == 0u) ? asfloat(_1667 & _5319) : max(_7712, _7713);
            uint _7723 = asuint(_7721);
            uint _7732 = (_128 + 2368u) >> 2u;
            float4 _7740 = asfloat(uint4(_764, _764, heap_ByteAddressBuffer(_129).Load(((_7732 + 2u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_7732 + 3u) << 2u))));
            float _7743 = mad(_7740.z, (((_7723 | _5318) & 2147483647u) == 0u) ? asfloat(_7723 & _5318) : max(_7721, _7714), -1.0f);
            float _7744 = _7743 * (-2.0f);
            float _7750 = clamp(_7744, 0.0f, 1.0f);
            float _7751 = _7750 * _4976;
            float _7756 = _7751;
            float _7759 = (-0.0f) - _7756;
            float _7760 = mad(_7759, _7756, 1.0f);
            float _7761 = log2(mad(_1383, _7756, mad(_7756, _7756, 1.0f)));
            float _7762 = 1.5f * _7761;
            float _7766 = 1.0f / exp2(_7762);
            float _7767 = _7760 * _7766;
            float _7772 = _7767;
            float _7773 = 0.079577468335628509521484375f * _7772;
            float _7775 = _7773;
            uint _7806;
            uint _7807;
            uint _7808;
            if (0.0f < _5012)
            {
                float _7777 = 0.3125f * _5019;
                float4 _7782 = heap_Texture2D_float4(_1431).SampleLevel(_62, float2(_7777, _1563), 0.0f);
                float _7784 = _7782.x;
                float _7785 = _7782.y;
                float _7786 = _7782.z;
                float _7787 = _7784 * _5012;
                float _7789 = abs(_5012);
                float _7794 = _7785 * _5012;
                float _7800 = _7786 * _5012;
                _7806 = asuint(_7800);
                _7807 = asuint(_7794);
                _7808 = asuint(_7787);
            }
            else
            {
                _7806 = 0u;
                _7807 = 0u;
                _7808 = 0u;
            }
            bool _7809 = 0.0f < _5026;
            float _7810 = 1.25f * _1731;
            float _7815 = _7809 ? clamp(_7810, 0.0f, 1.0f) : _1731;
            float _7816 = _1594 * _5026;
            float _7818 = abs(_5026);
            float _7823 = _1599 * _5026;
            float _7829 = _1604 * _5026;
            float _7835 = asfloat(_7808);
            float _7837 = _7809 ? mad(_7809 ? (_7816) : _5012, _7815, _7835) : _7835;
            float _7838 = asfloat(_7807);
            float _7840 = _7809 ? mad(_7809 ? (_7823) : _5019, _7815, _7838) : _7838;
            float _7841 = asfloat(_7806);
            float _7843 = _7809 ? mad(_7809 ? (_7829) : _5026, _7815, _7841) : _7841;
            float _7844 = _7478 * _5556;
            float _7845 = abs(_7478);
            float _7846 = abs(_5556);
            float _7849 = _7844;
            float _7850 = _5556 + (-0.5f);
            float _7851 = _7850 * 2.0f;
            float _7852 = clamp(_7851, 0.0f, 1.0f);
            float _7853 = _7097 * _5556;
            float _7854 = abs(_7097);
            float _7857 = _7853;
            float _7858 = _7623 * _1558;
            float _7862 = _7858;
            float _7863 = _7849 * _7457;
            float _7867 = _7863;
            float _7868 = _7852 * _7837;
            float _7869 = abs(_7852);
            float _7874 = _7857 * _7470;
            float _7878 = _7874;
            float _7879 = mad(_7852, _7837, _7775);
            float _7880 = mad(_7852, _7840, _7775);
            float _7881 = _7424 * _7867;
            float _7882 = abs(_7424);
            float _7886 = _7881;
            float _7887 = _7852 * _7840;
            float _7892 = _7852 * _7843;
            float _7897 = mad(_7852, _7843, _7775);
            float _7898 = _7862 * _7478;
            float _7899 = abs(_7862);
            float _7902 = _7898;
            float _7903 = _7886 * _7879;
            float _7909 = _7862 * _7097;
            float _7912 = _7909;
            float _7913 = _7424 * _7878;
            float _7917 = _7913;
            float _7918 = _7862 * _7477;
            float _7919 = abs(_7477);
            float _7922 = _7918;
            float _7923 = _7902 * _7403;
            float _7927 = _7923;
            float _7928 = _7477 * _5556;
            float _7931 = _7928;
            float _7932 = _7912 * _7338;
            float _7936 = _7932;
            float _7937 = _7917 * _7880;
            float _7943 = _7922 * _7339;
            float _7947 = _7943;
            float _7948 = _7927 * _7479;
            float _7950 = abs(_7479);
            float _7953 = _7948;
            float _7954 = _7931 * _7463;
            float _7958 = _7954;
            float _7959 = 1.0f - _5556;
            float _7960 = _7936 * _7479;
            float _7964 = _7960;
            float _7965 = _7947 * _7479;
            float _7969 = _7965;
            float _7970 = _7244 * _7953;
            float _7975 = _7970;
            float _7976 = mad(0.5f, _7959, _5556);
            float _7977 = _7424 * _7958;
            float _7981 = _7977;
            float _7982 = _7245 * _7964;
            float _7987 = _7982;
            float _7988 = _7246 * _7969;
            float _7993 = _7988;
            float _7994 = _7975 * _7976;
            float _7995 = abs(_7975);
            float _7996 = abs(_7976);
            float _8000 = _7981 * _7897;
            float _8006 = _7987 * _7976;
            float _8007 = abs(_7987);
            float _8011 = _7993 * _7976;
            float _8012 = abs(_7993);
            uint _9379;
            uint _9380;
            uint _9381;
            if (_7613)
            {
                float _8025 = (((_1645 | _1648) & 2147483647u) == 0u) ? asfloat(_1645 & _1648) : max(asfloat(_1645), asfloat(_1648));
                uint _8027 = asuint(_8025);
                float _8034 = (-0.0f) - _1691;
                float _8035 = 0.00019999999494757503271102905273438f * _8034;
                float _8039 = (_8035) + 1.0f;
                float _8040 = clamp(_8039, 0.0f, 1.0f);
                float _8041 = sqrt((((_8027 | _1650) & 2147483647u) == 0u) ? asfloat(_8027 & _1650) : max(_8025, asfloat(_1650)));
                float _8042 = 8.0f * _8040;
                float _8045 = _8042;
                float _8046 = _8045 * _8041;
                float _8051 = _8046;
                uint _8052 = asuint(_8051);
                uint _8061 = uint(int((((1082130432u | _8052) & 2147483647u) == 0u) ? asfloat(1082130432u & _8052) : max(4.0f, _8051)));
                bool _8062 = int(0u) < int(_8061);
                uint _9131;
                uint _9132;
                uint _9133;
                if (_8062)
                {
                    uint _8065 = (_128 + 1184u) >> 2u;
                    float3 _8075 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_8065) << 2u)));
                    float _8076 = _8075.x;
                    float _8077 = _8075.y;
                    float _8078 = _8075.z;
                    float _8084 = asfloat(heap_ByteAddressBuffer(_129).Load((((_128 + 3072u)) & 0xFFFFFFFCu)));
                    float _8090 = asfloat(heap_ByteAddressBuffer(_129).Load((((_128 + 3184u)) & 0xFFFFFFFCu)));
                    float _8096 = asfloat(heap_ByteAddressBuffer(_129).Load((((_128 + 3296u)) & 0xFFFFFFFCu)));
                    float _8102 = asfloat(heap_ByteAddressBuffer(_129).Load((((_128 + 3408u)) & 0xFFFFFFFCu)));
                    uint _8110;
                    uint _8112;
                    uint _8114;
                    uint _11803;
                    uint _11804;
                    uint _11805;
                    uint _8103 = 0u;
                    bool _8105 = _8062;
                    uint _8107 = 0u;
                    uint _8109 = 1065353216u;
                    uint _8111 = 1065353216u;
                    uint _8113 = 1065353216u;
                    uint _8115 = 0u;
                    uint _8116;
                    float _8131;
                    float _8132;
                    float _8133;
                    float _8137;
                    float _8149;
                    bool _8152;
                    for (;;)
                    {
                        float _8118 = 0.5f + float(int(_8107));
                        float _8120 = 1.0f / float(int(_8061));
                        float _8121 = _8118 * _8120;
                        float _8126 = _8121;
                        float _8127 = _8126 * _8126;
                        float _8128 = 500.0f * _8127;
                        _8131 = _8128;
                        _8116 = asuint(_8131);
                        _8132 = mad(_8077, _8131, _1699);
                        _8133 = mad(_8076, _8131, _1700);
                        float _8134 = _8132 - _744;
                        float _8135 = _8133 - _743;
                        float _8136 = _8134 * _8134;
                        _8137 = mad(_8078, _8131, _1701);
                        float _8139 = _778 + _8137;
                        float _8142 = sqrt(mad(_8139, _8139, mad(_8135, _8135, _8136))) - _778;
                        float _8143 = _8142 - _758;
                        float _8144 = _8143 * _760;
                        _8149 = clamp(_8144, 0.0f, 1.0f);
                        _8152 = (0.0f < _8149) && (1.0f > _8149);
                        uint _9069;
                        uint _9070;
                        uint _9071;
                        if (_8152)
                        {
                            float _8157 = asfloat(heap_ByteAddressBuffer(_129).Load((((_128 + 1008u)) & 0xFFFFFFFCu)));
                            float4 _8174 = heap_Texture3D_float4(min(table_lists.Load((((((_107 + 832u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_64, float3(mad(_8157, _8133, 0.5f), mad(_8157, _8132, 0.5f), _8149), 0.0f);
                            float _8176 = _8174.x;
                            float _8177 = _8174.y;
                            float _8178 = _8174.z;
                            float _8179 = _8174.w;
                            uint _9028;
                            if ((0.0f < _8179) || ((0.0f < _8178) || ((0.0f < _8176) || (0.0f < _8177))))
                            {
                                uint _8188 = (_128 + 1968u) >> 2u;
                                float3 _8198 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_8188) << 2u)));
                                float _8202 = _162.x;
                                float _8203 = _162.y;
                                uint _8205 = (_128 + 1984u) >> 2u;
                                float3 _8215 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_8205) << 2u)));
                                uint _8234 = min(table_lists.Load((((((_107 + 768u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                                float4 _8239 = heap_Texture3D_float4(_8234).SampleLevel(_66, float3(mad(_8202, _8133, _8198.x), mad(_8202, _8132, _8198.y), mad(_8202, _8137, _8198.z)), 2.0f);
                                float4 _8243 = heap_Texture3D_float4(_8234).SampleLevel(_66, float3(mad(_8203, _8133, _8215.x), mad(_8203, _8132, _8215.y), mad(_8203, _8137, _8215.z)), 2.0f);
                                float _8247 = 32.0f * _8149;
                                float _8250 = clamp(_8247, 0.0f, 1.0f);
                                float _8251 = _8250 * _8176;
                                float _8252 = abs(_8250);
                                float _8256 = _8251;
                                float _8257 = _8250 * _8177;
                                float _8261 = _8257;
                                float _8262 = _8250 * _8178;
                                float _8266 = _8262;
                                float _8267 = _8250 * _8179;
                                float _8271 = _8267;
                                float _8272 = mad(_8239.x, 2.0f, -1.0f);
                                float _8273 = mad(_8239.y, 2.0f, -1.0f);
                                float _8274 = mad(_8243.y, 2.0f, -1.0f);
                                float _8275 = mad(_8243.x, 2.0f, -1.0f);
                                uint _8461;
                                if (0.0f < _8256)
                                {
                                    uint _8278 = (_128 + 2384u) >> 2u;
                                    float4 _8291 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_8278) << 2u)));
                                    float _8294 = _8291.z;
                                    uint _8297 = (_128 + 2976u) >> 2u;
                                    float4 _8307 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8297) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8297 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8297 + 3u) << 2u))));
                                    float _8308 = _8307.x;
                                    float _8309 = _8307.y;
                                    float _8310 = _8307.w;
                                    uint _8312 = (_128 + 2992u) >> 2u;
                                    float4 _8322 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8312) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8312 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8312 + 3u) << 2u))));
                                    uint _8327 = (_128 + 3008u) >> 2u;
                                    float4 _8337 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8327) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8327 + 2u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8327 + 3u) << 2u))));
                                    float _8338 = _8337.x;
                                    uint _8342 = (_128 + 3024u) >> 2u;
                                    float4 _8352 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8342) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8342 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8342 + 3u) << 2u))));
                                    float _8353 = _8352.x;
                                    float _8354 = _8352.y;
                                    float _8355 = _8352.w;
                                    uint _8357 = (_128 + 3040u) >> 2u;
                                    float4 _8367 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8357) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8357 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8357 + 3u) << 2u))));
                                    float _8371 = _8322.y - _8309;
                                    float _8373 = _8367.w - _8355;
                                    float _8375 = _8322.x - _8308;
                                    float _8377 = _8322.w - _8310;
                                    float _8379 = _8354 * _8275;
                                    float _8386 = clamp(mad(_8149, _8337.w, _8337.z), 0.0f, 1.0f);
                                    float _8391 = _8353 * _8272;
                                    float _8403 = mad(asfloat(WaveReadLaneFirst(asuint(_8377))), _8386, _8310);
                                    float _8404 = _8338 * _8256;
                                    float _8410 = clamp(_8404, 0.0f, 1.0f);
                                    float _8415 = _8403 * _8410;
                                    float _8420 = _8415;
                                    float _8421 = mad(mad(_8367.x, _8273, _8391), mad(asfloat(WaveReadLaneFirst(asuint(_8375))), _8386, _8308), mad(mad(_8367.y, _8274, _8379), mad(asfloat(WaveReadLaneFirst(asuint(_8371))), _8386, _8309), mad(asfloat(WaveReadLaneFirst(asuint(_8373))), _8256, _8355)));
                                    float _8422 = _8291.w - _8294;
                                    float _8424 = _8420 * _8421;
                                    float _8429 = _8424;
                                    float _8435 = ((asuint(_8429) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _8429);
                                    float _8436 = (-0.0f) - _8435;
                                    float _8438 = _8084 * _8435;
                                    float _8443 = _8438;
                                    float _8448 = mad(asfloat(WaveReadLaneFirst(asuint(_8422))), clamp(mad(abs(mad(_8436, _8084, _8256)), _8291.y, _8291.x), 0.0f, 1.0f), _8294);
                                    float _8449 = _8448 * _8443;
                                    float _8454 = _8449;
                                    _8461 = asuint(((asuint(_8454) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _8454));
                                }
                                else
                                {
                                    _8461 = 0u;
                                }
                                uint _8651;
                                if (0.0f < _8261)
                                {
                                    uint _8464 = (_128 + 2384u) >> 2u;
                                    float4 _8477 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_8464) << 2u)));
                                    float _8480 = _8477.z;
                                    uint _8483 = (_128 + 3088u) >> 2u;
                                    float4 _8493 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8483) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8483 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8483 + 3u) << 2u))));
                                    float _8494 = _8493.x;
                                    float _8495 = _8493.y;
                                    float _8496 = _8493.w;
                                    uint _8498 = (_128 + 3104u) >> 2u;
                                    float4 _8508 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8498) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8498 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8498 + 3u) << 2u))));
                                    uint _8513 = (_128 + 3120u) >> 2u;
                                    float4 _8523 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8513) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8513 + 2u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8513 + 3u) << 2u))));
                                    float _8524 = _8523.x;
                                    uint _8528 = (_128 + 3136u) >> 2u;
                                    float4 _8538 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8528) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8528 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8528 + 3u) << 2u))));
                                    float _8539 = _8538.x;
                                    float _8540 = _8538.y;
                                    float _8541 = _8538.w;
                                    uint _8543 = (_128 + 3152u) >> 2u;
                                    float4 _8553 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8543) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8543 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8543 + 3u) << 2u))));
                                    float _8557 = _8508.y - _8495;
                                    float _8559 = _8553.w - _8541;
                                    float _8561 = _8508.x - _8494;
                                    float _8563 = _8508.w - _8496;
                                    float _8565 = _8540 * _8275;
                                    float _8572 = clamp(mad(_8149, _8523.w, _8523.z), 0.0f, 1.0f);
                                    float _8577 = _8539 * _8272;
                                    float _8589 = mad(asfloat(WaveReadLaneFirst(asuint(_8563))), _8572, _8496);
                                    float _8590 = _8524 * _8261;
                                    float _8596 = clamp(_8590, 0.0f, 1.0f);
                                    float _8601 = _8589 * _8596;
                                    float _8606 = _8601;
                                    float _8607 = mad(mad(_8553.x, _8273, _8577), mad(asfloat(WaveReadLaneFirst(asuint(_8561))), _8572, _8494), mad(mad(_8553.y, _8274, _8565), mad(asfloat(WaveReadLaneFirst(asuint(_8557))), _8572, _8495), mad(asfloat(WaveReadLaneFirst(asuint(_8559))), _8261, _8541)));
                                    float _8608 = _8477.w - _8480;
                                    float _8610 = _8606 * _8607;
                                    float _8615 = _8610;
                                    float _8621 = ((asuint(_8615) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _8615);
                                    float _8622 = (-0.0f) - _8621;
                                    float _8624 = _8090 * _8621;
                                    float _8629 = _8624;
                                    float _8634 = mad(asfloat(WaveReadLaneFirst(asuint(_8608))), clamp(mad(abs(mad(_8622, _8090, _8261)), _8477.y, _8477.x), 0.0f, 1.0f), _8480);
                                    float _8635 = _8634 * _8629;
                                    float _8640 = _8635;
                                    uint _8641 = asuint(_8640);
                                    _8651 = asuint((((_8461 | _8641) & 2147483647u) == 0u) ? asfloat(_8461 & _8641) : max(asfloat(_8461), _8640));
                                }
                                else
                                {
                                    _8651 = _8461;
                                }
                                uint _8841;
                                if (0.0f < _8266)
                                {
                                    uint _8654 = (_128 + 2384u) >> 2u;
                                    float4 _8667 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_8654) << 2u)));
                                    float _8670 = _8667.z;
                                    uint _8673 = (_128 + 3200u) >> 2u;
                                    float4 _8683 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8673) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8673 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8673 + 3u) << 2u))));
                                    float _8684 = _8683.x;
                                    float _8685 = _8683.y;
                                    float _8686 = _8683.w;
                                    uint _8688 = (_128 + 3216u) >> 2u;
                                    float4 _8698 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8688) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8688 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8688 + 3u) << 2u))));
                                    uint _8703 = (_128 + 3232u) >> 2u;
                                    float4 _8713 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8703) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8703 + 2u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8703 + 3u) << 2u))));
                                    float _8714 = _8713.x;
                                    uint _8718 = (_128 + 3248u) >> 2u;
                                    float4 _8728 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8718) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8718 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8718 + 3u) << 2u))));
                                    float _8729 = _8728.x;
                                    float _8730 = _8728.y;
                                    float _8731 = _8728.w;
                                    uint _8733 = (_128 + 3264u) >> 2u;
                                    float4 _8743 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8733) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8733 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8733 + 3u) << 2u))));
                                    float _8747 = _8698.y - _8685;
                                    float _8749 = _8743.w - _8731;
                                    float _8751 = _8698.x - _8684;
                                    float _8753 = _8698.w - _8686;
                                    float _8755 = _8730 * _8275;
                                    float _8762 = clamp(mad(_8149, _8713.w, _8713.z), 0.0f, 1.0f);
                                    float _8767 = _8729 * _8272;
                                    float _8779 = mad(asfloat(WaveReadLaneFirst(asuint(_8753))), _8762, _8686);
                                    float _8780 = _8714 * _8266;
                                    float _8786 = clamp(_8780, 0.0f, 1.0f);
                                    float _8791 = _8779 * _8786;
                                    float _8796 = _8791;
                                    float _8797 = mad(mad(_8743.x, _8273, _8767), mad(asfloat(WaveReadLaneFirst(asuint(_8751))), _8762, _8684), mad(mad(_8743.y, _8274, _8755), mad(asfloat(WaveReadLaneFirst(asuint(_8747))), _8762, _8685), mad(asfloat(WaveReadLaneFirst(asuint(_8749))), _8266, _8731)));
                                    float _8798 = _8667.w - _8670;
                                    float _8800 = _8796 * _8797;
                                    float _8805 = _8800;
                                    float _8811 = ((asuint(_8805) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _8805);
                                    float _8812 = (-0.0f) - _8811;
                                    float _8814 = _8096 * _8811;
                                    float _8819 = _8814;
                                    float _8824 = mad(asfloat(WaveReadLaneFirst(asuint(_8798))), clamp(mad(abs(mad(_8812, _8096, _8266)), _8667.y, _8667.x), 0.0f, 1.0f), _8670);
                                    float _8825 = _8824 * _8819;
                                    float _8830 = _8825;
                                    uint _8831 = asuint(_8830);
                                    _8841 = asuint((((_8651 | _8831) & 2147483647u) == 0u) ? asfloat(_8651 & _8831) : max(asfloat(_8651), _8830));
                                }
                                else
                                {
                                    _8841 = _8651;
                                }
                                uint _11806;
                                if (0.0f < _8271)
                                {
                                    uint _8844 = (_128 + 2384u) >> 2u;
                                    float4 _8857 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_8844) << 2u)));
                                    float _8860 = _8857.z;
                                    uint _8863 = (_128 + 3312u) >> 2u;
                                    float4 _8873 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8863) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8863 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8863 + 3u) << 2u))));
                                    float _8874 = _8873.x;
                                    float _8875 = _8873.y;
                                    float _8876 = _8873.w;
                                    uint _8878 = (_128 + 3328u) >> 2u;
                                    float4 _8888 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8878) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8878 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8878 + 3u) << 2u))));
                                    uint _8893 = (_128 + 3344u) >> 2u;
                                    float4 _8903 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8893) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8893 + 2u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8893 + 3u) << 2u))));
                                    float _8904 = _8903.x;
                                    uint _8908 = (_128 + 3360u) >> 2u;
                                    float4 _8918 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8908) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8908 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8908 + 3u) << 2u))));
                                    float _8919 = _8918.x;
                                    float _8920 = _8918.y;
                                    float _8921 = _8918.w;
                                    uint _8923 = (_128 + 3376u) >> 2u;
                                    float4 _8933 = asfloat(uint4(heap_ByteAddressBuffer(_129).Load(((_8923) << 2u)), heap_ByteAddressBuffer(_129).Load(((_8923 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_129).Load(((_8923 + 3u) << 2u))));
                                    float _8937 = _8857.w - _8860;
                                    float _8938 = _8888.y - _8875;
                                    float _8940 = _8933.w - _8921;
                                    float _8942 = _8888.x - _8874;
                                    float _8944 = _8888.w - _8876;
                                    float _8946 = _8920 * _8275;
                                    float _8953 = clamp(mad(_8149, _8903.w, _8903.z), 0.0f, 1.0f);
                                    float _8958 = _8919 * _8272;
                                    float _8971 = mad(asfloat(WaveReadLaneFirst(asuint(_8944))), _8953, _8876);
                                    float _8972 = _8904 * _8271;
                                    float _8978 = clamp(_8972, 0.0f, 1.0f);
                                    float _8982 = _8971 * _8978;
                                    float _8987 = _8982;
                                    float _8988 = mad(mad(_8933.x, _8273, _8958), mad(asfloat(WaveReadLaneFirst(asuint(_8942))), _8953, _8874), mad(mad(_8933.y, _8274, _8946), mad(asfloat(WaveReadLaneFirst(asuint(_8938))), _8953, _8875), mad(asfloat(WaveReadLaneFirst(asuint(_8940))), _8271, _8921)));
                                    float _8989 = _8987 * _8988;
                                    float _8994 = _8989;
                                    float _8999 = ((asuint(_8994) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _8994);
                                    float _9000 = (-0.0f) - _8999;
                                    float _9002 = _8102 * _8999;
                                    float _9007 = _9002;
                                    float _9011 = mad(_8937, clamp(mad(abs(mad(_9000, _8102, _8271)), _8857.y, _8857.x), 0.0f, 1.0f), _8860);
                                    float _9012 = _9011 * _9007;
                                    float _9017 = _9012;
                                    uint _9018 = asuint(_9017);
                                    _11806 = asuint((((_8841 | _9018) & 2147483647u) == 0u) ? asfloat(_8841 & _9018) : max(asfloat(_8841), _9017));
                                }
                                else
                                {
                                    _11806 = _8841;
                                }
                                _9028 = _11806;
                            }
                            else
                            {
                                _9028 = 0u;
                            }
                            float _9029 = asfloat(_9028);
                            float _9034 = clamp(((_9028 & 2147483647u) == 0u) ? _9029 : max(_9029, _9029), 0.0f, 1.0f);
                            uint _9036 = (_128 + 944u) >> 2u;
                            float3 _9046 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_9036) << 2u)));
                            float _9047 = _9046.x;
                            float _9048 = _9046.y;
                            float _9049 = _9046.z;
                            float _9050 = _9047 * _9034;
                            float _9052 = abs(_9034);
                            float _9057 = _9048 * _9034;
                            float _9063 = _9049 * _9034;
                            _9069 = asuint(_9063);
                            _9070 = asuint(_9057);
                            _9071 = asuint(_9050);
                        }
                        else
                        {
                            _9069 = 0u;
                            _9070 = 0u;
                            _9071 = 0u;
                        }
                        float _9073 = _8131 - asfloat(_8115);
                        float _9074 = (-1.44269502162933349609375f) * _9073;
                        float _9076 = _9074;
                        float _9077 = asfloat(_9071);
                        float _9078 = _9076 * _9077;
                        float _9079 = abs(_9076);
                        float _9084 = asfloat(_9070);
                        float _9085 = _9076 * _9084;
                        float _9090 = asfloat(_9069);
                        float _9091 = _9076 * _9090;
                        float _9096 = exp2(_9078);
                        float _9097 = exp2(_9085);
                        float _9098 = exp2(_9091);
                        float _9099 = asfloat(_8113);
                        float _9100 = _9096 * _9099;
                        float _9105 = _9100;
                        _8114 = asuint(_9105);
                        float _9106 = asfloat(_8111);
                        float _9107 = _9097 * _9106;
                        float _9112 = _9107;
                        _8112 = asuint(_9112);
                        float _9114 = asfloat(_8109);
                        float _9115 = _9098 * _9114;
                        float _9120 = _9115;
                        _8110 = asuint(_9120);
                        if (_8105 && (!(((0.0f == _9105) || (0.0f == _9112)) || (0.0f == _9120))))
                        {
                            uint _8108 = _8107 + 1u;
                            bool _9127 = int(_8108) >= int(_8061);
                            uint _8104 = _8103 + 1u;
                            if ((!_9127) && (_8104 < 4096u))
                            {
                                _8103 = _8104;
                                _8105 = !_9127;
                                _8107 = _8108;
                                _8109 = _8110;
                                _8111 = _8112;
                                _8113 = _8114;
                                _8115 = _8116;
                                continue;
                            }
                            else
                            {
                                _11803 = _8110;
                                _11804 = _8112;
                                _11805 = _8114;
                                break;
                            }
                        }
                        _11803 = _8110;
                        _11804 = _8112;
                        _11805 = _8114;
                        break;
                    }
                    _9131 = _11803;
                    _9132 = _11804;
                    _9133 = _11805;
                }
                else
                {
                    _9131 = 1065353216u;
                    _9132 = 1065353216u;
                    _9133 = 1065353216u;
                }
                float _9134 = (-0.100000001490116119384765625f) + _5538;
                float _9137 = (-0.00999999977648258209228515625f) + asfloat(_9133);
                float _9140 = (-0.00999999977648258209228515625f) + asfloat(_9132);
                float _9142 = (-0.00999999977648258209228515625f) + asfloat(_9131);
                float _9143 = _9134 + (_5550);
                float _9144 = 1.01010096073150634765625f * _9137;
                float _9148 = clamp(_9144, 0.0f, 1.0f);
                float _9149 = (-0.0f) - _9137;
                float _9150 = _9149 * 1.01010096073150634765625f;
                float _9153 = (_9150) + 1.0f;
                float _9155 = 1.01010096073150634765625f * _9142;
                float _9158 = clamp(_9155, 0.0f, 1.0f);
                float _9159 = (-0.0f) - _9142;
                float _9160 = _9159 * 1.01010096073150634765625f;
                float _9163 = (_9160) + 1.0f;
                float _9165 = 1.01010096073150634765625f * _9140;
                float _9168 = clamp(_9165, 0.0f, 1.0f);
                float _9169 = (-0.0f) - _9140;
                float _9170 = _9169 * 1.01010096073150634765625f;
                float _9173 = (_9170) + 1.0f;
                float _9175 = 1.111111164093017578125f * _9143;
                float _9179 = clamp(_9175, 0.0f, 1.0f);
                float _9189 = (((_4951 | _4950) & 2147483647u) == 0u) ? asfloat(_4951 & _4950) : max(asfloat(_4951), asfloat(_4950));
                uint _9191 = asuint(_9189);
                float _9197 = (((_9191 | _4949) & 2147483647u) == 0u) ? asfloat(_9191 & _4949) : max(_9189, asfloat(_4949));
                float _9198 = mad(0.5f, clamp(_9163, 0.0f, 1.0f), _9158);
                float _9199 = mad(0.5f, clamp(_9153, 0.0f, 1.0f), _9148);
                float _9200 = mad(0.5f, clamp(_9173, 0.0f, 1.0f), _9168);
                float _9201 = asfloat(_7080);
                float _9202 = _9179 * _9201;
                float _9203 = abs(_9179);
                uint _9211 = (_128 + 2080u) >> 2u;
                float3 _9221 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_9211) << 2u)));
                uint _9227 = (_128 + 2096u) >> 2u;
                float3 _9237 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_9227) << 2u)));
                float _9241 = _9199 * _7975;
                float _9246 = _9200 * _7987;
                float _9251 = _9198 * _7993;
                float _9256 = asfloat(_7081);
                float _9258 = _9179 * _9256;
                float _9263 = asfloat(_7082);
                float _9264 = _9179 * _9263;
                float _9270 = abs(_7282.w);
                float _9271 = mad(_9270, mad(_9179, _9201, -1.0f), 1.0f);
                float _9272 = mad(_9270, mad(_9179, _9256, -1.0f), 1.0f);
                float _9273 = _7495 * _9148;
                float _9275 = abs(_9148);
                float _9278 = _9273;
                float _9279 = _7490 * _9168;
                float _9281 = abs(_9168);
                float _9284 = _9279;
                float _9285 = mad(_9270, mad(_9179, _9263, -1.0f), 1.0f);
                float _9286 = _9271 * _9148;
                float _9291 = (-0.0f) - _9271;
                float _9293 = _9272 * _9168;
                float _9298 = (-0.0f) - _9272;
                float _9300 = _7485 * _9158;
                float _9302 = abs(_9158);
                float _9305 = _9300;
                float _9306 = _9285 * _9158;
                float _9314 = clamp(mad(_9197, _9221.x, _9237.x), 0.0f, 1.0f);
                float _9317 = (-0.0f) - _9285;
                float _9321 = clamp(mad(_9197, _9221.z, _9237.z), 0.0f, 1.0f);
                float _9322 = _9314 * _1564;
                float _9329 = asfloat(_7711);
                float _9330 = _9321 * _9329;
                float _9331 = abs(_9321);
                float _9336 = mad(0.3183098733425140380859375f, clamp(mad(_9197, _9221.y, _9237.y), 0.0f, 1.0f), _9322);
                float _9337 = _9336 + (_7868);
                float _9338 = _9336 + (_7887);
                float _9339 = _9336 + (_7892);
                float _9340 = _9278 * _9337;
                float _9346 = _9284 * _9338;
                float _9352 = _9305 * _9339;
                float _9358 = asfloat(_7710);
                float _9359 = _9321 * _9358;
                float _9364 = asfloat(_7709);
                float _9365 = _9321 * _9364;
                _9379 = asuint(mad(_9365, mad(0.75f, mad(_9317, _9158, 1.0f), _9306), mad(_9352, _9264, _9251)));
                _9380 = asuint(mad(_9359, mad(0.75f, mad(_9298, _9168, 1.0f), _9293), mad(_9346, _9258, _9246)));
                _9381 = asuint(mad(_9330, mad(0.75f, mad(_9291, _9148, 1.0f), _9286), mad(_9340, _9202, _9241)));
            }
            else
            {
                _9379 = 0u;
                _9380 = 0u;
                _9381 = 0u;
            }
            uint _9384 = (_128 + 2176u) >> 2u;
            float3 _9394 = asfloat(heap_ByteAddressBuffer(_129).Load3(((_9384) << 2u)));
            uint _9409 = (_128 + 2224u) >> 2u;
            float4 _9422 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_9409) << 2u)));
            uint _9429 = (_128 + 2240u) >> 2u;
            float4 _9442 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_9429) << 2u)));
            float _9445 = _9442.z;
            float _9447 = 1.0f / asfloat(uint3(_764, _764, heap_ByteAddressBuffer(_129).Load(((((_128 + 2208u) >> 2u) + 2u) << 2u)))).z;
            uint _9452 = (_128 + 2256u) >> 2u;
            float4 _9465 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_9452) << 2u)));
            float _9468 = _9465.z;
            float _9469 = _9465.w;
            float _9470 = _1701 * _9447;
            float _9477 = 1.0f + log2(_9470);
            float _9478 = _7740.w + _9477;
            float4 _9499 = heap_Texture2D_float4(min(table_lists.Load((((((_107 + 2112u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_67, float2(mad(_9422.z, _1700, _9422.x), mad(_9422.w, _1699, _9422.y)), ((asuint(_9478) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _9478));
            uint _9506 = (_128 + 2192u) >> 2u;
            float4 _9517 = asfloat(uint4(_764, heap_ByteAddressBuffer(_129).Load(((_9506 + 1u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_9506 + 2u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_9506 + 3u) << 2u))));
            float _9520 = _9517.w;
            float _9521 = _3847 * _3847;
            uint _9524 = (_128 + 2880u) >> 2u;
            float4 _9535 = asfloat(uint4(_764, heap_ByteAddressBuffer(_129).Load(((_9524 + 1u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_9524 + 2u) << 2u)), heap_ByteAddressBuffer(_129).Load(((_9524 + 3u) << 2u))));
            float _9541 = _9442.w - _9445;
            float _9544 = 1.0f - mad(_9517.z, _1701, _9517.y);
            float _9548 = log2(clamp(_9544, 0.0f, 1.0f));
            float _9549 = mad(_9541, clamp(mad(sqrt(mad(_3856, _3856, mad(_3848, _3848, _9521))), _9442.x, _9442.y), 0.0f, 1.0f), _9445);
            float _9550 = _9520 * _9548;
            float _9556 = exp2(_9550);
            float _9557 = mad(_9394.x, _9499.x, _9535.y);
            float _9558 = mad(_9394.y, _9499.y, _9535.z);
            float _9559 = mad(_9394.z, _9499.z, _9535.w);
            float _9560 = _9556 * _9557;
            float _9561 = abs(_9556);
            float _9565 = _9560;
            float _9566 = _9556 * _9558;
            float _9570 = _9566;
            float _9571 = _9556 * _9559;
            float _9575 = _9571;
            float _9576 = _9565 * _9549;
            float _9578 = abs(_9549);
            float _9581 = _9576;
            float _9582 = _9570 * _9549;
            float _9586 = _9582;
            float _9587 = _9575 * _9549;
            float _9591 = _9587;
            uint _9613;
            if (_9468 == (-1.0f))
            {
                _9613 = 1065353216u;
            }
            else
            {
                float _9592 = _1699 - _9465.y;
                float _9593 = _1700 - _9465.x;
                float _9594 = 1.0f - _9469;
                float _9595 = _9592 * _9592;
                float _9598 = 1.0f / _9594;
                float _9599 = (-0.0f) - _9469;
                float _9600 = mad(_9468, sqrt(mad(_9593, _9593, _9595)), _9599);
                float _9601 = _9600 * _9598;
                float _9607 = clamp(_9601, 0.0f, 1.0f);
                float _9608 = (-2.0f) * _9607;
                float _9609 = _9608 + 3.0f;
                float _9610 = _9607 * _9607;
                _9613 = asuint(mad(_9610, _9609, 9.9999997473787516355514526367188e-05f));
            }
            float _9614 = asfloat(_9613);
            float _9615 = _9586 * _9614;
            float _9617 = abs(_9614);
            float _9620 = _9615;
            float _9622 = _7648 + (_8011);
            float _9623 = (-0.25f) + _5556;
            float _9625 = _9581 * _9614;
            float _9629 = _9625;
            float _9630 = _9591 * _9614;
            float _9634 = _9630;
            float _9635 = _7642 + (_7994);
            float _9636 = _2208 * _7097;
            float _9640 = _9636;
            float _9641 = asfloat(_5533 ? _4984 : 1065353216u);
            float _9643 = _9620 * _7623;
            float _9648 = 1.33333337306976318359375f * _9623;
            float _9652 = clamp(_9648, 0.0f, 1.0f);
            float _9653 = _7636 + (_8006);
            float _9656 = _2203 * _7478;
            float _9660 = _9656;
            float _9661 = _2182 * _7477;
            float _9665 = _9661;
            float _9666 = _9629 * _7623;
            float _9671 = _9634 * _7623;
            uint _9684;
            if (_256)
            {
                _9684 = _258;
            }
            else
            {
                uint _9677 = min(_255, 2097151u);
                _9684 = view_shifts.Load(((_9677) << 2u));
            }
            uint _9685 = 1224u + _9684;
            float _9692 = asfloat(heap_ByteAddressBuffer(_259).Load(((((_9685 < _9684) ? 1224u : _9685)) & 0xFFFFFFFCu)));
            float _9694 = _9640 * _9652;
            float _9696 = abs(_9652);
            float _9699 = _9694;
            float _9701 = asfloat(_9380);
            float _9702 = asfloat(_4950);
            float _9703 = _9701 * _9702;
            float _9709 = asfloat(_9381);
            float _9710 = asfloat(_4951);
            float _9711 = _9709 * _9710;
            float _9718 = _9660 * _9652;
            float _9722 = _9718;
            float _9724 = asfloat(_9379);
            float _9725 = asfloat(_4949);
            float _9726 = _9724 * _9725;
            float _9733 = _9665 * _9652;
            float _9737 = _9733;
            float _9739 = asfloat(_4948);
            float _9740 = _9710 + _9739;
            float _9741 = asfloat(_4947);
            float _9742 = _9702 + _9741;
            float _9743 = asfloat(_4946);
            float _9744 = _9725 + _9743;
            float _9751 = _9740 + _7712;
            uint _9752 = asuint(_9751);
            float _9753 = _9742 + _7713;
            uint _9754 = asuint(_9753);
            float _9755 = min(_9699, 0.0f);
            bool _9763 = (asuint(_9692) & 2147483647u) > 2139095040u;
            float _9765 = (((asuint(_9699) & 2147483647u) > 2139095040u) || _9763) ? min(_9755, _9692) : max(_9755, min(max(_9699, 0.0f), _9692));
            float _9766 = min(_9722, 0.0f);
            float _9774 = (((asuint(_9722) & 2147483647u) > 2139095040u) || _9763) ? min(_9766, _9692) : max(_9766, min(max(_9722, 0.0f), _9692));
            float _9775 = min(_9737, 0.0f);
            float _9783 = (((asuint(_9737) & 2147483647u) > 2139095040u) || _9763) ? min(_9775, _9692) : max(_9775, min(max(_9737, 0.0f), _9692));
            float _9786 = _9765 * _7623;
            _9791 = _1689 + _1668;
            _1622 = asuint(_9791);
            float _9792 = _9774 * _7623;
            float _9798 = _9783 * _7623;
            float _9803 = _9744 + _7714;
            uint _9804 = asuint(_9803);
            float _9805 = asfloat(_1152);
            float _9808 = mad(_9792, _9641, mad(mad(mad(_9641, _9629, _7903), _7623, _9635), _7712, mad(mad(_9666, _9641, _7655), _9739, _9711)));
            float _9809 = mad(_9786, _9641, mad(mad(mad(_9641, _9620, _7937), _7623, _9653), _7713, mad(mad(_9643, _9641, _7649), _9741, _9703)));
            float _9810 = mad(_9798, _9641, mad(mad(mad(_9641, _9634, _8000), _7623, _9622), _7714, mad(mad(_9671, _9641, _7660), _9743, _9726)));
            float _9817 = (((_9752 | _9754) & 2147483647u) == 0u) ? asfloat(_9752 & _9754) : max(_9751, _9753);
            uint _9819 = asuint(_9817);
            _9825 = (((_9819 | _9804) & 2147483647u) == 0u) ? asfloat(_9819 & _9804) : max(_9817, _9803);
            _9826 = asuint(_9825);
            float _9827 = asfloat(_5316);
            float _9836 = (((897988541u | _5316) & 2147483647u) == 0u) ? asfloat(897988541u & _5316) : max(9.9999999747524270787835121154785e-07f, _9827);
            float _9837 = asfloat(_5315);
            float _9844 = (((897988541u | _5315) & 2147483647u) == 0u) ? asfloat(897988541u & _5315) : max(9.9999999747524270787835121154785e-07f, _9837);
            float _9845 = asfloat(_5317);
            float _9852 = (((897988541u | _5317) & 2147483647u) == 0u) ? asfloat(897988541u & _5317) : max(9.9999999747524270787835121154785e-07f, _9845);
            if ((_1668 < _9805) && (_9805 < _9791))
            {
                float _9854 = _9805 - _1668;
                float _9855 = 1.0f / _9836;
                float _9856 = (-1.44269502162933349609375f) * _9854;
                float _9858 = _9856;
                float _9859 = 1.0f / _9852;
                float _9860 = _9858 * _9827;
                float _9861 = abs(_9858);
                float _9866 = _9858 * _9837;
                float _9871 = _9858 * _9845;
                float _9876 = 1.0f / _9844;
                float _9877 = exp2(_9860);
                float _9878 = exp2(_9866);
                float _9879 = exp2(_9871);
                float _9880 = 1.0f - _9877;
                float _9881 = 1.0f - _9878;
                float _9882 = _9880 * _9808;
                float _9887 = _9882;
                float _9888 = asfloat(_1645);
                float _9889 = _9877 * _9888;
                float _9896 = 1.0f - _9879;
                float _9897 = _9881 * _9809;
                float _9902 = _9897;
                float _9903 = _9887 * _9855;
                float _9909 = _9896 * _9810;
                float _9914 = _9909;
                float _9915 = _9902 * _9876;
                float _9921 = asfloat(_1650);
                float _9922 = _9879 * _9921;
                float _9932 = _9914 * _9859;
                float _9938 = asfloat(_1648);
                float _9939 = _9878 * _9938;
                _1638 = 1u;
                _1640 = asuint(mad(_9932, _9921, asfloat(_1619)));
                _1642 = asuint(mad(_9915, _9938, asfloat(_1617)));
                _1644 = asuint(mad(_9903, _9888, asfloat(_1615)));
                _1656 = asuint(_9922);
                _1658 = asuint(_9889);
                _1660 = asuint(_9939);
            }
            else
            {
                _1638 = _1637;
                _1640 = _1639;
                _1642 = _1641;
                _1644 = _1643;
                _1656 = _1655;
                _1658 = _1657;
                _1660 = _1659;
            }
            float _9952 = (-1.44269502162933349609375f) * _1689;
            float _9954 = _9952;
            float _9955 = asfloat(_3490);
            float _9956 = 1.0f / _9955;
            bool _9957 = 0.0f < _9955;
            float _9958 = asfloat(_1635);
            float _9959 = _1668 - _9958;
            float _9960 = _9954 * _9827;
            float _9961 = abs(_9954);
            float _9966 = _9954 * _9845;
            float _9971 = _9954 * _9837;
            float _9976 = 1.0f / _9836;
            float _9977 = asfloat(_3492);
            float _9978 = _9977 * _9956;
            float _9980 = abs(_9956);
            float _9985 = asfloat(_3489);
            float _9986 = _9985 * _9956;
            float _9992 = exp2(_9960);
            float _9993 = exp2(_9971);
            float _9995 = asfloat(_1609) + 1.0f;
            float _9997 = exp2(_9966);
            float _9998 = 1.0f - _9992;
            _1610 = WaveReadLaneFirst(asuint(_9995));
            float _9999 = 1.0f / _9852;
            float _10000 = _9998 * _9808;
            float _10005 = _10000;
            float _10006 = 1.0f - _9993;
            float _10007 = asfloat(_3491);
            float _10008 = _10007 * _9956;
            float _10014 = 1.0f - _9997;
            float _10015 = 1.0f / _9844;
            float _10016 = _10006 * _9809;
            float _10021 = _10016;
            float _10022 = _10005 * _9976;
            float _10027 = _10022;
            uint _10028 = asuint(_10027);
            float _10029 = _10014 * _9810;
            float _10034 = _10029;
            float _10035 = 1.0f / _1168;
            float _10036 = asfloat(_1645);
            float _10038 = mad(_10027, _10036, asfloat(_1615));
            _1616 = asuint(_10038);
            float _10039 = _9992 * _10036;
            _10044 = _10039;
            _1647 = asuint(_10044);
            float _10045 = _10034 * _9999;
            float _10050 = _10045;
            uint _10051 = asuint(_10050);
            float _10052 = _10021 * _10015;
            float _10057 = _10052;
            uint _10058 = asuint(_10057);
            float _10061 = asfloat(_1650);
            float _10063 = mad(_10050, _10061, asfloat(_1619));
            _1620 = asuint(_10063);
            float _10070 = (((_10028 | _10058) & 2147483647u) == 0u) ? asfloat(_10028 & _10058) : max(_10027, _10057);
            uint _10072 = asuint(_10070);
            float _10078 = (((_10072 | _10051) & 2147483647u) == 0u) ? asfloat(_10072 & _10051) : max(_10070, _10050);
            uint _10079 = asuint(_10078);
            float _10080 = asfloat(_1648);
            float _10082 = mad(_10057, _10080, asfloat(_1617));
            _1618 = asuint(_10082);
            float _10083 = _10044 * _10044;
            float _10084 = _9997 * _10061;
            _10089 = _10084;
            _1651 = asuint(_10089);
            float _10099 = (((730643660u | _10079) & 2147483647u) == 0u) ? asfloat(730643660u & _10079) : max(9.9999999600419720025001879548654e-13f, _10078);
            float _10100 = _9791 * _10035;
            float _10101 = abs(_9791);
            float _10106 = clamp(_10100, 0.0f, 1.0f);
            float _10107 = _10083 * _10083;
            float _10108 = _9993 * _10080;
            _10113 = _10108;
            _1649 = asuint(_10113);
            _1630 = asuint(mad(_10099, _1668, asfloat(_1629)));
            float _10117 = _10099 + asfloat(_1623);
            _1624 = asuint(_10117);
            _1632 = asuint(mad(asfloat(_9957 ? asuint(_9978) : 0u), _10099, asfloat(_1631)));
            _1628 = asuint(mad(asfloat(_9957 ? asuint(_10008) : 0u), _10099, asfloat(_1627)));
            _1626 = asuint(mad(asfloat(_9957 ? asuint(_9986) : 0u), _10099, asfloat(_1625)));
            _1636 = asuint(mad(_10107, _9959, _9958));
            float _10129 = _10099 + asfloat(_1633);
            _1634 = asuint(_10129);
            uint _10377;
            if (1.0f > _10106)
            {
                float _10131 = _1301 + (-1.0f);
                uint _10134 = (_128 + 2464u) >> 2u;
                float4 _10147 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_10134) << 2u)));
                float _10148 = _10147.x;
                float _10149 = _10147.y;
                float _10151 = _10147.w;
                uint _10154 = (_128 + 2480u) >> 2u;
                float4 _10167 = asfloat(heap_ByteAddressBuffer(_129).Load4(((_10154) << 2u)));
                float _10174 = _10167.w;
                float3 _10182 = asfloat(uint3(_764, _764, heap_ByteAddressBuffer(_129).Load(((((_128 + 2496u) >> 2u) + 2u) << 2u))));
                float _10183 = _10182.z;
                float _10191 = float(asuint(_10167.y));
                float _10192 = float(asuint(_10167.x));
                float _10193 = float(asuint(_10167.z));
                float _10194 = log2(mad(_10147.z, _9791, 1.0f));
                float _10195 = (-1.0f) + _10191;
                float _10197 = _10191 * _474;
                float _10202 = (-1.0f) + _10192;
                float _10204 = _10192 * _491;
                float _10209 = (-1.0f) + _10193;
                float _10211 = floor(_10197);
                float _10213 = floor(_10204);
                float _10215 = _10151 * _10194;
                float _10220 = _10215;
                uint _10222 = asuint(_10195) | asuint(_10211);
                float _10227 = _1300 + (-1.0f);
                uint _10229 = asuint(_10202) | asuint(_10213);
                float _10234 = _10193 * _10220;
                float _10260 = floor(_10234);
                float _10262 = asfloat(_1661);
                float _10263 = 1.0f - _10262;
                uint _10267 = asuint(_10209) | asuint(_10260);
                float _10278 = (((_1647 | _1649) & 2147483647u) == 0u) ? asfloat(_1647 & _1649) : max(_10044, _10113);
                uint _10280 = asuint(_10278);
                uint _10287 = uint(int(((_10267 & 2147483647u) == 0u) ? asfloat(_10267) : min(_10209, _10260)));
                float _10288 = 1.0f - ((((_10280 | _1651) & 2147483647u) == 0u) ? asfloat(_10280 & _1651) : max(_10278, _10089));
                float _10305 = float(int(_10287));
                float _10306 = _10148 * _9791;
                float _10311 = _10183 * _10305;
                float _10316 = _10311;
                float _10318 = _10174 * _10316;
                float _10325 = (-1.0f) + exp2(_10306);
                float _10326 = _10149 * _10325;
                float _10333 = (-1.0f) + exp2(_10318);
                float _10334 = mad(clamp(_10326, 0.0f, 1.0f), mad(mad(_10106, _10227, 1.0f), _1299, -0.100000001490116119384765625f), 0.100000001490116119384765625f);
                float _10336 = (-0.0f) - asfloat(heap_ByteAddressBuffer(_129).Load((((_128 + 2512u)) & 0xFFFFFFFCu)));
                float _10337 = mad(_10333, _10336, _9791);
                float _10343 = (-0.0f) - clamp(_10263, 0.0f, 1.0f);
                float _10345 = clamp(mad(_10343, _10106, heap_Texture3D_float4(min(table_lists.Load((((((_107 + 1120u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_62, float3(_491, _474, _10220), 0.0f).x), 0.0f, 1.0f);
                float _10346 = mad(0.100000001490116119384765625f, _10288, 1.0f);
                float _10347 = mad(_10131, _10345, 1.0f);
                float _10348 = _10262 - _10345;
                float _10355 = heap_Texture3D_float4(min(table_lists.Load((((((_107 + 1696u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int4(uint3(uint(int(((_10229 & 2147483647u) == 0u) ? asfloat(_10229) : min(_10202, _10213))), uint(int(((_10222 & 2147483647u) == 0u) ? asfloat(_10222) : min(_10195, _10211))), _10287), 0u)).x - (((asuint(_10337) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _10337));
                float _10356 = _10347 * _10334;
                float _10361 = _10356;
                float _10363 = _10346 * _10355;
                float _10368 = _10363;
                uint _10371 = asuint(_10361) | asuint(_10368);
                _1662 = asuint(((asuint(_10348) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _10348));
                _10377 = asuint(((_10371 & 2147483647u) == 0u) ? asfloat(_10371) : min(_10361, _10368));
            }
            else
            {
                _1662 = _1661;
                _10377 = _1690;
            }
            _1665 = asuint((((1036831949u | _10377) & 2147483647u) == 0u) ? asfloat(1036831949u & _10377) : max(0.100000001490116119384765625f, asfloat(_10377)));
            if (_559)
            {
                uint _10393;
                if (_717)
                {
                    _10393 = _719;
                }
                else
                {
                    uint _10386 = min(_716, 2097151u);
                    _10393 = view_shifts.Load(((_10386) << 2u));
                }
                uint _10394 = 576u + _10393;
                uint _10402 = 592u + _10393;
                uint _10406 = ((_10402 < _10393) ? 592u : _10402) >> 2u;
                float2 _10413 = asfloat(heap_ByteAddressBuffer(_720).Load2(((_10406) << 2u)));
                float _10414 = _10413.x;
                float _10415 = _10413.y;
                float _10416 = 1.0f / asfloat(heap_ByteAddressBuffer(_720).Load(((((_10394 < _10393) ? 576u : _10394)) & 0xFFFFFFFCu)));
                float _10417 = 68.0f * _10414;
                float _10420 = _10417;
                float _10421 = asfloat(_1652);
                float _10422 = _10421 * _10416;
                float _10424 = abs(_10416);
                float _10429 = _9791 * _10416;
                float _10436 = log2(mad(clamp(_10422, 0.0f, 1.0f), _10415, 1.0f));
                float _10437 = log2(mad(clamp(_10429, 0.0f, 1.0f), _10415, 1.0f));
                float _10438 = _10420 * _10436;
                float _10439 = abs(_10420);
                float _10444 = _10420 * _10437;
                uint _10449 = uint(int(_10438));
                uint _10450 = uint(int(_10444));
                bool _10451 = int(_10449) < int(_10450);
                if (_10451)
                {
                    uint _10452 = 0u;
                    bool _10454 = _10451;
                    uint _10456 = _10449;
                    uint _10453;
                    bool _10455;
                    uint _10457;
                    bool _10491;
                    for (;;)
                    {
                        heap_RWTexture3D_float4(min(table_lists.Load((((((_106 + 384u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint3(_390, _391, _10456)] = float4(_10038, _10082, _10063, 0.0f);
                        heap_RWTexture3D_float4(min(table_lists.Load((((((_106 + 352u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint3(_390, _391, _10456)] = float4(_10044, _10113, _10089, 1.0f);
                        _10457 = 1u + _10456;
                        _10455 = _10454 && (!(_10457 == _10450));
                        _10453 = _10452 + 1u;
                        _10491 = _10455 && (_10453 < 4096u);
                        if (_10491)
                        {
                            _10452 = _10453;
                            _10454 = _10455;
                            _10456 = _10457;
                            continue;
                        }
                        else
                        {
                            break;
                        }
                    }
                }
            }
            uint _1612 = _1611 + 1u;
            float _10506 = asfloat(_1654);
            _1614 = (_9791 > _1096) ? _1613 : asuint((((_1613 | _9826) & 2147483647u) == 0u) ? asfloat(_1613 & _9826) : max(asfloat(_1613), _9825));
            bool _1608 = _1607 && (!((int(_1612) > int(9999u)) || (((0.0f < _10506) || (0.0f > _10506)) || ((_9791 > _1089) || ((_1167 >= _10089) && ((_1167 >= _10044) && (_1167 >= _10113)))))));
            uint _1606 = _1605 + 1u;
            if (_1608 && (_1606 < 4096u))
            {
                _1605 = _1606;
                _1607 = _1608;
                _1609 = _1610;
                _1611 = _1612;
                _1613 = _1614;
                _1615 = _1616;
                _1617 = _1618;
                _1619 = _1620;
                _1621 = _1622;
                _1623 = _1624;
                _1625 = _1626;
                _1627 = _1628;
                _1629 = _1630;
                _1631 = _1632;
                _1633 = _1634;
                _1635 = _1636;
                _1637 = _1638;
                _1639 = _1640;
                _1641 = _1642;
                _1643 = _1644;
                _1645 = _1647;
                _1648 = _1649;
                _1650 = _1651;
                _1652 = _1622;
                _1653 = _1654;
                _1655 = _1656;
                _1657 = _1658;
                _1659 = _1660;
                _1661 = _1662;
                _1663 = _1665;
                _1666 = _1667;
                continue;
            }
            else
            {
                break;
            }
        }
        _10520 = _1614;
        _10521 = _1616;
        _10522 = _1618;
        _10523 = _1620;
        _10524 = _1624;
        _10525 = _1626;
        _10526 = _1628;
        _10527 = _1630;
        _10528 = _1632;
        _10529 = _1634;
        _10530 = _1636;
        _10531 = _1638;
        _10532 = _1640;
        _10533 = _1642;
        _10534 = _1644;
        _10535 = _1647;
        _10536 = _1649;
        _10537 = _1651;
        _10538 = _1654;
        _10539 = _1656;
        _10540 = _1658;
        _10541 = _1660;
        _10542 = _1622;
        _10543 = _1610;
        _10544 = _1622;
    }
    else
    {
        _10520 = 0u;
        _10521 = 0u;
        _10522 = 0u;
        _10523 = 0u;
        _10524 = 0u;
        _10525 = 0u;
        _10526 = 0u;
        _10527 = 0u;
        _10528 = 0u;
        _10529 = 0u;
        _10530 = _666;
        _10531 = 0u;
        _10532 = 0u;
        _10533 = 0u;
        _10534 = 0u;
        _10535 = 1065353216u;
        _10536 = 1065353216u;
        _10537 = 1065353216u;
        _10538 = 0u;
        _10539 = 1065353216u;
        _10540 = 1065353216u;
        _10541 = 1065353216u;
        _10542 = _666;
        _10543 = 0u;
        _10544 = 0u;
    }
    if (_559)
    {
        uint _10545 = 576u + _730;
        uint _10552 = 592u + _730;
        uint _10555 = ((_10552 < _730) ? 592u : _10552) >> 2u;
        float2 _10562 = asfloat(heap_ByteAddressBuffer(_720).Load2(((_10555) << 2u)));
        float _10563 = _10562.x;
        float _10564 = _10562.y;
        float _10565 = 1.0f / asfloat(heap_ByteAddressBuffer(_720).Load(((((_10545 < _730) ? 576u : _10545)) & 0xFFFFFFFCu)));
        float _10566 = asfloat(_10544);
        float _10567 = _10566 * _10565;
        float _10569 = abs(_10565);
        float _10575 = 68.0f * _10563;
        float _10577 = _10575;
        float _10578 = log2(mad(clamp(_10567, 0.0f, 1.0f), _10564, 1.0f));
        float _10579 = _10577 * _10578;
        float _10580 = abs(_10577);
        uint _10585 = uint(int(_10579));
        bool _10586 = int(68u) > int(_10585);
        if (_10586)
        {
            float _10587 = _1089 * _10565;
            float _10594 = log2(mad(clamp(_10587, 0.0f, 1.0f), _10564, 1.0f));
            float _10595 = _10577 * _10594;
            uint _10600 = uint(int(_10595));
            uint _10601 = 0u;
            bool _10603 = _10586;
            uint _10605 = _10585;
            uint _10602;
            bool _10604;
            uint _10606;
            bool _10647;
            for (;;)
            {
                heap_RWTexture3D_float4(min(table_lists.Load((((((_106 + 384u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint3(_390, _391, _10605)] = float4(asfloat(_10521), asfloat(_10522), asfloat(_10523), 0.0f);
                heap_RWTexture3D_float4(min(table_lists.Load((((((_106 + 352u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint3(_390, _391, _10605)] = float4(asfloat(_10535), asfloat(_10536), asfloat(_10537), asfloat((int(_10605) > int(_10600)) ? 0u : 1065353216u));
                _10606 = 1u + _10605;
                _10604 = _10603 && (!(68u == _10606));
                _10602 = _10601 + 1u;
                _10647 = _10604 && (_10602 < 4096u);
                if (_10647)
                {
                    _10601 = _10602;
                    _10603 = _10604;
                    _10605 = _10606;
                    continue;
                }
                else
                {
                    break;
                }
            }
        }
    }
    float _10648 = 1.0f - _1167;
    float _10650 = asfloat(_10536) - _1167;
    float _10652 = asfloat(_10537) - _1167;
    float _10654 = asfloat(_10540) - _1167;
    float _10656 = asfloat(_10541) - _1167;
    float _10657 = 1.0f / _10648;
    uint _10659 = WaveReadLaneFirst(asuint(_10657));
    uint _10660 = 56u + _212;
    uint _10669 = (_10659 >> 23u) & 255u;
    bool _10673 = _10669 == 255u;
    bool _10674 = (_10659 & 8388607u) == 0u;
    uint _10679 = _10673 ? 9u : ((_10669 == 0u) ? (_10674 ? 6u : 7u) : 8u);
    float _10692 = asfloat(_10535) - _1167;
    float _10694 = asfloat(_10539) - _1167;
    float _10697 = asfloat((((516u >> (((!_10674) && _10673) ? uint((_10659 & 4194304u) != 0u) : (((_10659 >> 31u) != 0u) ? (11u - _10679) : _10679))) & 1u) != 0u) ? (_10659 & 2147483647u) : _10659);
    float _10698 = _10697 * _10656;
    float _10699 = abs(_10697);
    float _10706 = _10697 * _10692;
    float _10711 = clamp(_10706, 0.0f, 1.0f);
    float _10713 = _10697 * _10652;
    float _10718 = clamp(_10713, 0.0f, 1.0f);
    float _10720 = _10697 * _10650;
    float _10725 = clamp(_10720, 0.0f, 1.0f);
    float _10727 = _10697 * _10654;
    float _10734 = _10697 * _10694;
    float _10741 = asfloat(_10542);
    uint _10914;
    uint _10915;
    uint _10916;
    uint _10917;
    uint _10918;
    uint _10919;
    uint _10920;
    uint _10921;
    uint _10922;
    if ((0.0f < asfloat(_10538)) && (asfloat(heap_ByteAddressBuffer(_192).Load(((((_10660 < _212) ? 56u : _10660)) & 0xFFFFFFFCu))) < _10741))
    {
        uint _10746 = 1772u + _269;
        uint _10750 = ((_10746 < _269) ? 1772u : _10746) >> 2u;
        float2 _10757 = asfloat(heap_ByteAddressBuffer(_259).Load2(((_10750) << 2u)));
        uint _10760 = 1760u + _269;
        uint _10764 = ((_10760 < _269) ? 1760u : _10760) >> 2u;
        float2 _10771 = asfloat(heap_ByteAddressBuffer(_259).Load2(((_10764) << 2u)));
        float4 _10790 = heap_Texture2D_float4(min(table_lists.Load((((((_107 + 608u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_62, float2(mad(_10771.x, mad(_10741, _560, _850), _10757.x), mad(_10771.y, mad(_10741, _561, _801), _10757.y)), 0.0f);
        float _10792 = _10790.x;
        float _10793 = _10790.y;
        float _10794 = _10790.z;
        uint _10796 = (_128 + 2576u) >> 2u;
        float2 _10803 = asfloat(heap_ByteAddressBuffer(_129).Load2(((_10796) << 2u)));
        uint _10814 = table_lists.Load((((((_107 + 192u) >> 5u) << 2u)) & 0xFFFFFFFCu));
        bool _10815 = int(_10814) < int(0u);
        uint _10828;
        if (_10815)
        {
            _10828 = _10814 << 4u;
        }
        else
        {
            uint _10821 = min(_10814, 2097151u);
            _10828 = view_shifts.Load(((_10821) << 2u));
        }
        uint _10829 = 8u + _10828;
        float _10835 = asfloat(heap_ByteAddressBuffer(min((_10815 ? 606783u : _10814), 999999u)).Load(((((_10829 < _10828) ? 8u : _10829)) & 0xFFFFFFFCu)));
        float _10837 = clamp(mad(_10741, _10803.x, _10803.y), 0.0f, 1.0f);
        uint _10838 = asuint(_10837);
        float _10846 = (((1028443341u | _10838) & 2147483647u) == 0u) ? asfloat(1028443341u & _10838) : max(0.0500000007450580596923828125f, _10837);
        float _10847 = _10835 * _10792;
        float _10848 = abs(_10835);
        float _10852 = _10847;
        uint _10853 = asuint(_10852);
        float _10854 = _10835 * _10793;
        float _10858 = _10854;
        uint _10859 = asuint(_10858);
        float _10860 = _10835 * _10794;
        float _10864 = _10860;
        uint _10865 = asuint(_10864);
        float _10866 = _10852 * _10711;
        float _10872 = _10858 * _10725;
        float _10878 = _10864 * _10718;
        float _10890 = (((_10853 | _10859) & 2147483647u) == 0u) ? asfloat(_10853 & _10859) : max(_10852, _10858);
        uint _10892 = asuint(_10890);
        float _10898 = (((_10892 | _10865) & 2147483647u) == 0u) ? asfloat(_10892 & _10865) : max(_10890, _10864);
        float _10912 = _10898 + asfloat(_10524);
        _10914 = 0u;
        _10915 = 0u;
        _10916 = asuint(mad(_10866, _10846, asfloat(_10521)));
        _10917 = asuint(mad(_10872, _10846, asfloat(_10522)));
        _10918 = asuint(mad(_10878, _10846, asfloat(_10523)));
        _10919 = asuint(_10912);
        _10920 = asuint(mad(_10898, _10741, asfloat(_10527)));
        _10921 = _10542;
        _10922 = 0u;
    }
    else
    {
        _10914 = asuint(_10718);
        _10915 = asuint(_10725);
        _10916 = _10521;
        _10917 = _10522;
        _10918 = _10523;
        _10919 = _10524;
        _10920 = _10527;
        _10921 = _10530;
        _10922 = asuint(_10711);
    }
    float _10925 = _779 + _779;
    bool _10926 = (0u == _1153) || (0u != _10531);
    float _10931 = asfloat(_10921);
    uint _10933 = _10921 | _375;
    uint _10987;
    uint _10988;
    uint _10989;
    if (_10925 > _374)
    {
        uint _10945 = (_128 + 2576u) >> 2u;
        float2 _10952 = asfloat(heap_ByteAddressBuffer(_129).Load2(((_10945) << 2u)));
        float _10956 = clamp(mad(_374, _10952.x, _10952.y), 0.0f, 1.0f);
        uint _10957 = asuint(_10956);
        float _10964 = (((1028443341u | _10957) & 2147483647u) == 0u) ? asfloat(1028443341u & _10957) : max(0.0500000007450580596923828125f, _10956);
        float _10965 = asfloat(_10922);
        float _10966 = _10964 * _10965;
        float _10967 = abs(_10964);
        float _10973 = asfloat(_10915);
        float _10974 = _10964 * _10973;
        float _10980 = asfloat(_10914);
        float _10981 = _10964 * _10980;
        _10987 = asuint(_10981);
        _10988 = asuint(_10974);
        _10989 = asuint(_10966);
    }
    else
    {
        _10987 = _10914;
        _10988 = _10915;
        _10989 = _10922;
    }
    float _10990 = asfloat(_10919);
    float _10991 = 1.0f / _10990;
    bool _10992 = 0.0f < _10990;
    float _10993 = asfloat(_10529);
    float _10994 = 1.0f / _10993;
    bool _10995 = 0.0f < _10993;
    float _11004 = asfloat(_10920);
    float _11005 = _11004 * _10991;
    float _11012 = asfloat(_10528);
    float _11013 = _11012 * _10994;
    float _11015 = abs(_10994);
    uint _11020 = _10992 ? asuint(_11005) : _10920;
    float _11023 = asfloat(_10526);
    float _11024 = _11023 * _10994;
    float _11030 = asfloat(_10525);
    float _11031 = _11030 * _10994;
    float _11038 = 0.5f - _491;
    uint _11041 = (_128 + 2576u) >> 2u;
    float2 _11048 = asfloat(heap_ByteAddressBuffer(_129).Load2(((_11041) << 2u)));
    uint _11053 = (_688 + 416u) >> 2u;
    float4 _11063 = asfloat(uint4(heap_ByteAddressBuffer(_689).Load(((_11053) << 2u)), heap_ByteAddressBuffer(_689).Load(((_11053 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_689).Load(((_11053 + 3u) << 2u))));
    float _11064 = _11063.x;
    float _11065 = _11063.y;
    float _11066 = _11063.w;
    uint _11068 = (_688 + 432u) >> 2u;
    float4 _11078 = asfloat(uint4(heap_ByteAddressBuffer(_689).Load(((_11068) << 2u)), heap_ByteAddressBuffer(_689).Load(((_11068 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_689).Load(((_11068 + 3u) << 2u))));
    uint _11083 = (_688 + 448u) >> 2u;
    float4 _11093 = asfloat(uint4(heap_ByteAddressBuffer(_689).Load(((_11083) << 2u)), heap_ByteAddressBuffer(_689).Load(((_11083 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_689).Load(((_11083 + 3u) << 2u))));
    uint _11099 = (_688 + 464u) >> 2u;
    float4 _11109 = asfloat(uint4(heap_ByteAddressBuffer(_689).Load(((_11099) << 2u)), heap_ByteAddressBuffer(_689).Load(((_11099 + 1u) << 2u)), _764, heap_ByteAddressBuffer(_689).Load(((_11099 + 3u) << 2u))));
    float _11115 = asfloat((_10992 || (0.0f > _10990)) ? _11020 : ((_10931 > _1154) ? asuint(((_10933 & 2147483647u) == 0u) ? asfloat(_10933) : min(_10931, _374)) : _375));
    uint _11127 = table_lists.Load((((((_107 + 192u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _11128 = int(_11127) < int(0u);
    uint _11141;
    if (_11128)
    {
        _11141 = _11127 << 4u;
    }
    else
    {
        uint _11134 = min(_11127, 2097151u);
        _11141 = view_shifts.Load(((_11134) << 2u));
    }
    uint _11142 = 4u + _11141;
    float _11148 = asfloat(heap_ByteAddressBuffer(min((_11128 ? 606783u : _11127), 999999u)).Load(((((_11142 < _11141) ? 4u : _11142)) & 0xFFFFFFFCu)));
    float _11149 = 0.5f - _474;
    float _11151 = mad(_11115, _560, _850) + asfloat(_10995 ? asuint(_11013) : 0u);
    float _11153 = mad(_11115, _561, _801) + asfloat(_10995 ? asuint(_11024) : 0u);
    float _11154 = 1.0f / ((((1065353216u | _10543) & 2147483647u) == 0u) ? asfloat(1065353216u & _10543) : max(1.0f, asfloat(_10543)));
    float _11156 = mad(_11115, _562, _803) + asfloat(_10995 ? asuint(_11031) : 0u);
    float _11157 = _704 + _11151;
    float _11158 = _705 + _11153;
    float _11159 = _706 + _11156;
    float _11162 = clamp(mad(asfloat(_1152), _11048.x, _11048.y), 0.0f, 1.0f);
    uint _11163 = asuint(_11162);
    float _11164 = _10990 * _11154;
    float _11170 = _11066 * _11157;
    float _11172 = abs(_11157);
    float _11176 = _11064 * _11157;
    float _11181 = _11065 * _11157;
    float _11192 = (((1028443341u | _11163) & 2147483647u) == 0u) ? asfloat(1028443341u & _11163) : max(0.0500000007450580596923828125f, _11162);
    float _11196 = asfloat(_10916);
    float _11197 = _11148 * _11196;
    float _11198 = abs(_11148);
    float _11202 = _11197;
    float _11203 = asfloat(_10926 ? asuint(clamp(_10727, 0.0f, 1.0f)) : _10922);
    float _11204 = _11192 * _11203;
    float _11205 = abs(_11192);
    float _11213 = asfloat(_10926 ? asuint(clamp(_10734, 0.0f, 1.0f)) : _10914);
    float _11214 = _11192 * _11213;
    float _11219 = asfloat(_10926 ? asuint(clamp(_10698, 0.0f, 1.0f)) : _10915);
    float _11220 = _11192 * _11219;
    float _11225 = _11109.w + mad(_11093.w, _11159, mad(_11078.w, _11158, _11170));
    float _11226 = _11109.x + mad(_11093.x, _11159, mad(_11078.x, _11158, _11176));
    float _11227 = _11109.y + mad(_11093.y, _11159, mad(_11078.y, _11158, _11181));
    float _11228 = asfloat(_10917);
    float _11229 = _11148 * _11228;
    float _11233 = _11229;
    float _11234 = asfloat(_10918);
    float _11235 = _11148 * _11234;
    float _11239 = _11235;
    float _11240 = 1.0f / _11225;
    float _11241 = asfloat(_10926 ? _10534 : _10916);
    float _11242 = _11148 * _11241;
    float _11247 = asfloat(_10926 ? _10533 : _10917);
    float _11248 = _11148 * _11247;
    float _11253 = asfloat(_10926 ? _10532 : _10918);
    float _11254 = _11148 * _11253;
    heap_RWTexture2D_float4(min(table_lists.Load((((((_106 + 512u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_355, _354)] = float4(_11202, _11233, _11239, 0.0f);
    float _11274 = 0.7153999805450439453125f * _11233;
    heap_RWTexture2D_float4(min(table_lists.Load((((((_106 + 448u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_355, _354)] = float4(_11242, _11248, _11254, 0.0f);
    float _11292 = asfloat(_10989);
    float _11293 = asfloat(_10988);
    float _11294 = asfloat(_10987);
    heap_RWTexture2D_float4(min(table_lists.Load((((((_106 + 320u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_355, _354)] = float4(_11292, _11293, _11294, 0.0f);
    float _11310 = _11226 * _11240;
    float _11312 = abs(_11240);
    float _11316 = _11227 * _11240;
    heap_RWTexture2D_float4(min(table_lists.Load((((((_106 + 288u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_355, _354)] = float4(_11204, _11220, _11214, 0.0f);
    float _11355 = (((_10989 | _10988) & 2147483647u) == 0u) ? asfloat(_10989 & _10988) : max(_11292, _11293);
    uint _11357 = asuint(_11355);
    heap_RWTexture2D_float4(min(table_lists.Load((((((_106 + 480u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_355, _354)] = float4(mad(0.5f, _11310, _11038), mad(-0.5f, _11316, _11149), asfloat(_11020), _11164);
    uint _11388 = min(table_lists.Load((((((_106 + 576u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
    heap_RWTexture2D_float4(_11388)[uint2(_355, _354)] = float4((((897988541u | _10520) & 2147483647u) == 0u) ? asfloat(897988541u & _10520) : max(9.9999999747524270787835121154785e-07f, asfloat(_10520)), heap_RWTexture2D_float4(_11388)[uint2(_355, _354)].yzw);
    uint _11408 = min(table_lists.Load((((((_106 + 416u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
    float4 _11411 = heap_RWTexture2D_float4(_11408)[uint2(_355, _354)];
    heap_RWTexture2D_float4(_11408)[uint2(_355, _354)] = float4(mad(_11411.x, (((_11357 | _10987) & 2147483647u) == 0u) ? asfloat(_11357 & _10987) : max(_11355, _11294), mad(0.07209999859333038330078125f, _11239, mad(0.2125000059604644775390625f, _11202, _11274))), _11411.yzw);
    heap_RWTexture2D_float4(min(table_lists.Load((((((_106 + 544u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_355, _354)] = 0.0f.xxxx;
}

[numthreads(32, 1, 1)]
void main(SPIRV_Cross_Input stage_input)
{
    gl_WorkGroupID = stage_input.gl_WorkGroupID;
    gl_LocalInvocationIndex = stage_input.gl_LocalInvocationIndex;
    comp_main();
}
