// 2dc364df5d3278b8.compute.hlsl (Wave 14A native HLSL rebuild, mode=full)
// Restored via dxil-spirv + spirv-cross SM 6.6; bindings: ResourceDescriptorHeap + raw t252/t253.
// Optimizations: coalesced_loads=36, precise_removed=481, legacy_mul_removed=244, simp={'asuint_asfloat': 57, 't252_clamp': 33, 'byte_addr_mask': 17, 'double_clamp': 0, 'unmask_aligned': 0, 't253_clamp': 0}.

static uint _89;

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
    uint _74 = table_lists.Load((((((_60 + 576u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _76 = int(_74) < int(0u);
    uint _81 = _76 ? (_74 << 4u) : 0u;
    uint _82 = min((_76 ? 606783u : _74), 999999u);
    uint _88 = (_81 + 496u) >> 2u;
    float4 _101 = asfloat(uint4(_89, heap_ByteAddressBuffer(_82).Load(((_88 + 1u) << 2u)), heap_ByteAddressBuffer(_82).Load(((_88 + 2u) << 2u)), heap_ByteAddressBuffer(_82).Load(((_88 + 3u) << 2u))));
    uint _103 = asuint(_101.y);
    uint _105 = asuint(_101.z);
    bool _106 = _105 != 0u;
    uint _134 = ((_54 << 3u) & 8u) + gl_LocalInvocationID.x;
    uint _136 = (((_106 ? 2u : 6u) & _54) << 1u) + gl_LocalInvocationID.y;
    uint _137 = WaveReadLaneFirst(asuint(heap_Buffer_float4(min(table_lists.Load((((((_60 + 32u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(_54 >> ((_106 ? 2u : 3u) & 31u)).x));
    uint _138 = _137 >> 16u;
    uint _141 = _52.x;
    uint _149;
    if (_105 == 0u)
    {
        _149 = _138 + _136;
    }
    else
    {
        _149 = ((1u & (_137 + _134)) + _138) + (_136 << 1u);
    }
    uint _151 = (_81 + 16u) >> 2u;
    float4 _164 = asfloat(heap_ByteAddressBuffer(_82).Load4(((_151) << 2u)));
    uint _171 = (_137 & 65535u) + _134;
    float _172 = float(_171);
    float _174 = _164.x + (-1.0f);
    float _176 = _164.y + (-1.0f);
    float _178 = float(_149);
    if (!((_174 < _172) || (_176 < _178)))
    {
        uint _192 = min(table_lists.Load((((((_141 + 2752u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
        bool _200 = 0.0f == heap_Texture2D_float4(_192).Load(int3(uint2(_171, _149), 0u)).x;
        uint _212 = min(table_lists.Load((((((_60 + 448u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
        uint _243;
        uint _244;
        uint _245;
        if (_200)
        {
            if (asuint(asfloat(uint4(_89, _89, _89, heap_ByteAddressBuffer(_82).Load(((((_81 + 32u) >> 2u) + 3u) << 2u)))).w) == 0u)
            {
                heap_RWTexture2D_float4(_212)[uint2(_171, _149)] = 0.0f.xxxx;
            }
            else
            {
                heap_RWTexture2D_float4(min(table_lists.Load((((((_60 + 480u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_171, _149)] = 0.0f.xxxx;
            }
            _243 = 0u;
            _244 = 0u;
            _245 = 0u;
        }
        else
        {
            _243 = asuint(_178);
            _244 = _134;
            _245 = asuint(_172);
        }
        if (!_200)
        {
            float _247 = 0.5f + asfloat(_245);
            float _250 = 0.5f + asfloat(_243);
            float _251 = _247 * _164.z;
            float _254 = _250 * _164.w;
            uint _265 = table_lists.Load((((((_141 + 3936u) >> 5u) << 2u)) & 0xFFFFFFFCu));
            bool _266 = int(_265) < int(0u);
            uint _269 = _266 ? (_265 << 4u) : 0u;
            uint _270 = min((_266 ? 606783u : _265), 999999u);
            uint _275 = (_269 + 2512u) >> 2u;
            float4 _283 = asfloat(uint4(_89, _89, heap_ByteAddressBuffer(_270).Load(((_275 + 2u) << 2u)), heap_ByteAddressBuffer(_270).Load(((_275 + 3u) << 2u))));
            uint _312;
            if ((asuint(_283.w) == 0u) || (asuint(_283.z) == 0u))
            {
                _312 = 0u;
            }
            else
            {
                _312 = uint(0u != heap_Texture2D_uint4(min(table_lists.Load((((((_141 + 1792u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_171 >> 4u, _149 >> 4u), 0u)).x);
            }
            bool _313 = 0u == _312;
            uint _5427;
            uint _5428;
            if (_313)
            {
                bool _326 = (asuint(asfloat(uint2(_89, heap_ByteAddressBuffer(_82).Load(((((_81 + 320u) >> 2u) + 1u) << 2u)))).y) & 1u) == 0u;
                uint _336 = table_lists.Load((((((_60 + 96u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                bool _337 = int(_336) < int(0u);
                uint _340 = min((_337 ? 606783u : _336), 999999u);
                uint _359;
                if (_337)
                {
                    _359 = _336 << 4u;
                }
                else
                {
                    uint _343 = min(_336, 2097151u);
                    _359 = view_shifts.Load(((_343) << 2u));
                }
                uint _360 = 68u + _359;
                uint _364 = ((_360 < _359) ? 68u : _360) >> 2u;
                float4 _377 = asfloat(heap_ByteAddressBuffer(_340).Load4(((_364) << 2u)));
                float _379 = _377.y;
                float _380 = _377.z;
                float _381 = _377.w;
                uint _382 = 8u + _359;
                uint _385 = ((_382 < _359) ? 8u : _382) >> 2u;
                float4 _398 = asfloat(heap_ByteAddressBuffer(_340).Load4(((_385) << 2u)));
                float _399 = _398.x;
                float _401 = _398.z;
                float _402 = _398.w;
                uint _403 = 24u + _359;
                uint _407 = ((_403 < _359) ? 24u : _403) >> 2u;
                float4 _420 = asfloat(heap_ByteAddressBuffer(_340).Load4(((_407) << 2u)));
                float _421 = _420.x;
                float _422 = _420.y;
                float _423 = _420.z;
                float _424 = _420.w;
                uint _425 = 40u + _359;
                uint _429 = ((_425 < _359) ? 40u : _425) >> 2u;
                float3 _440 = asfloat(heap_ByteAddressBuffer(_340).Load3(((_429) << 2u)));
                float _441 = _440.x;
                float _442 = _440.y;
                float _443 = _440.z;
                float _444 = _379 * clamp(_254, 0.0f, 1.0f);
                float _445 = _377.x * clamp(_251, 0.0f, 1.0f);
                float _446 = _381 + _381;
                float _447 = _380 + _380;
                uint _449 = uint(_444);
                uint _450 = uint(_445);
                uint _451 = WaveReadLaneFirst(asuint(_447));
                float _453 = 0.5f + float(_449);
                float _454 = (-0.0f) - _446;
                float _456 = mad(_454, _453, 1.0f);
                float _459 = 0.5f + float(_450);
                float _461 = asfloat(_451);
                float _462 = mad(_461, _459, -1.0f);
                float _464 = mad(_401, _462, mad(_402, _456, _421));
                float _465 = mad(_422, _462, mad(_423, _456, _424));
                float _466 = mad(_441, _462, mad(_456, _442, _443));
                uint _490;
                if (_326)
                {
                    _490 = asuint(heap_Texture2D_float4(_192).Load(int3(uint2(_450, _449), 0u)).x);
                }
                else
                {
                    _490 = 2147483647u & asuint(heap_Texture2D_float4(min(table_lists.Load((((((_141 + 3008u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_450, _449), 0u)).x);
                }
                uint _492 = (_81 + 32u) >> 2u;
                float4 _500 = asfloat(uint4(_89, _89, heap_ByteAddressBuffer(_82).Load(((_492 + 2u) << 2u)), heap_ByteAddressBuffer(_82).Load(((_492 + 3u) << 2u))));
                float _508 = _398.y + 1.0f;
                float _514 = _508 - asfloat(_490);
                float3 _521 = asfloat(uint3(_89, _89, heap_ByteAddressBuffer(_82).Load(((((_81 + 96u) >> 2u) + 2u) << 2u))));
                float _522 = _521.z;
                float4 _536 = heap_Texture2D_float4(min(table_lists.Load((((((_60 + 160u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_171, _149), 0u));
                float _538 = _536.x;
                float _539 = _536.y;
                float _540 = _536.z;
                float _541 = _536.w;
                uint _551 = table_lists.Load((((((_60 + 544u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                bool _552 = int(_551) < int(0u);
                uint _555 = _552 ? (_551 << 4u) : 0u;
                uint _556 = min((_552 ? 606783u : _551), 999999u);
                uint _561 = (_555 + 192u) >> 2u;
                float3 _571 = asfloat(heap_ByteAddressBuffer(_556).Load3(((_561) << 2u)));
                uint _588 = table_lists.Load((((((_141 + 992u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                bool _589 = int(_588) < int(0u);
                uint _592 = min((_589 ? 606783u : _588), 999999u);
                uint _602;
                if (_589)
                {
                    _602 = _588 << 4u;
                }
                else
                {
                    uint _595 = min(_588, 2097151u);
                    _602 = view_shifts.Load(((_595) << 2u));
                }
                uint _603 = 1772u + _602;
                uint _607 = ((_603 < _602) ? 1772u : _603) >> 2u;
                float2 _614 = asfloat(heap_ByteAddressBuffer(_592).Load2(((_607) << 2u)));
                uint _644 = table_lists.Load((((((_141 + 896u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                bool _645 = int(_644) < int(0u);
                uint _647 = _644 << 4u;
                uint _648 = min((_645 ? 606783u : _644), 999999u);
                uint _658;
                if (_645)
                {
                    _658 = _647;
                }
                else
                {
                    uint _651 = min(_644, 2097151u);
                    _658 = view_shifts.Load(((_651) << 2u));
                }
                uint _659 = 1988u + _658;
                uint _667 = 1744u + _602;
                float _674 = asfloat(heap_ByteAddressBuffer(_592).Load(((((_667 < _602) ? 1744u : _667)) & 0xFFFFFFFCu)));
                uint _690 = asuint(heap_Buffer_float4(min(table_lists.Load((((((_141 + 1536u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(((16256u & (_149 << 7u)) | (127u & (_137 + _244))) | ((asuint(_500.z) << 14u) & 114688u)).x);
                float _691 = 1.0f / _514;
                uint _692 = 1756u + _602;
                uint _696 = ((_692 < _602) ? 1756u : _692) >> 2u;
                float3 _706 = asfloat(heap_ByteAddressBuffer(_592).Load3(((_696) << 2u)));
                float _710 = _399 * _691;
                float _711 = abs(_399);
                float _715 = _710;
                uint _716 = asuint(_715);
                float _717 = (-0.0f) - _571.y;
                float _718 = mad(_715, _465, _717);
                float _719 = (-0.0f) - _571.x;
                float _720 = mad(_715, _464, _719);
                float _721 = _715 * _465;
                float _722 = abs(_715);
                float _723 = abs(_465);
                float _726 = _721;
                float _727 = _715 * _464;
                float _728 = abs(_464);
                float _732 = mad(_706.y, _720, _614.x);
                float _733 = mad(_706.z, _718, _614.y);
                float _734 = _706.x - _674;
                float4 _768 = heap_Texture2D_float4(min(table_lists.Load((((((_141 + 3424u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_38, float2(_732, _733), 0.0f);
                float _770 = _768.x;
                uint _771 = 1796u + _658;
                uint _775 = ((_771 < _658) ? 1796u : _771) >> 2u;
                float3 _785 = asfloat(heap_ByteAddressBuffer(_648).Load3(((_775) << 2u)));
                uint _787 = asuint(_785.x);
                uint _789 = asuint(_785.y);
                uint _792 = 1944u + _658;
                uint _796 = ((_792 < _658) ? 1944u : _792) >> 2u;
                float4 _809 = asfloat(heap_ByteAddressBuffer(_648).Load4(((_796) << 2u)));
                float _812 = _809.z;
                float _813 = _809.w;
                uint _814 = 1960u + _658;
                uint _818 = ((_814 < _658) ? 1960u : _814) >> 2u;
                float3 _828 = asfloat(heap_ByteAddressBuffer(_648).Load3(((_818) << 2u)));
                float _829 = _828.x;
                float _830 = _828.y;
                float _831 = _828.z;
                uint _832 = 1972u + _658;
                uint _836 = ((_832 < _658) ? 1972u : _832) >> 2u;
                float3 _846 = asfloat(heap_ByteAddressBuffer(_648).Load3(((_836) << 2u)));
                float _850 = float(asuint(_785.z));
                float _851 = _846.x - _829;
                float _852 = _846.y - _830;
                float _853 = _846.z - _831;
                float _854 = 255.0f * _538;
                float _858 = 255.0f * _539;
                float _861 = 255.0f * _540;
                float _864 = 255.0f * _541;
                uint _872 = (uint(_858) << 8u) | uint(_854);
                float _886 = 0.5f + float((_690 >> 8u) & 255u);
                bool _887 = 1u == (1u & (heap_Texture2D_uint4(min(table_lists.Load((((((_141 + 1856u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_450, _449), 0u)).y >> 3u));
                float _888 = float(127u & uint(_864));
                uint _891 = 12u & 31u;
                float _896 = 0.00390625f * _886;
                float _901 = 0.0078740157186985015869140625f * _888;
                float _904 = _901;
                float _906 = mad(0.0004884005174972116947174072265625f, float(4095u & _872), -1.0f);
                float _908 = 0.5f + float((_690 >> 16u) & 255u);
                float _909 = _904 * _904;
                uint _910 = asuint(_909);
                float _911 = mad(0.0004884005174972116947174072265625f, float(spvBitfieldUExtract((uint(_861) << 16u) | _872, _891, min((12u & 31u), (32u - _891)))), -1.0f);
                float _913 = 1.0f - abs(_906);
                float _914 = 0.5f + float(_690 & 255u);
                float _915 = 1.0f / _812;
                float _919 = _913 - abs(_911);
                float _920 = 0.00390625f * _914;
                float _921 = _896 * 2.0f;
                float _923 = _921 + (-1.0f);
                float _924 = (-0.0f) - _571.z;
                float _925 = mad(_715, _466, _924);
                float _928 = (-0.0f) - _919;
                float _934 = clamp(((asuint(_928) & 2147483647u) == 0u) ? _928 : max(_928, _928), 0.0f, 1.0f);
                float _935 = _920 * 2.0f;
                float _936 = _935 + (-1.0f);
                float _937 = _522 * _923;
                uint _938 = WaveReadLaneFirst(asuint(_915));
                float _939 = _925 - _674;
                float _940 = (-0.0f) - _934;
                float _943 = _522 * _936;
                float _944 = _850 * _937;
                float _945 = _944 + _444;
                float _948 = asfloat(_887 ? 1065353216u : 0u);
                float _949 = 1.0f - _948;
                float _951 = ((0.0f <= _911) ? _940 : _934) + _911;
                float _952 = _465 * _465;
                float _953 = (-0.0f) - _734;
                float _955 = _949 - clamp(mad(_715, _809.x, _809.y), 0.0f, 1.0f);
                float _957 = _850 * _943;
                float _958 = _957 + _445;
                uint _959 = uint(_945);
                float _960 = ((0.0f <= _906) ? _940 : _934) + _906;
                float _961 = _951 * _951;
                float _964 = mad(_953, heap_Texture2D_float4(min(table_lists.Load((((((_141 + 1664u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_38, float2(_732, _733), 0.0f).x, _939) - asfloat(heap_ByteAddressBuffer(_648).Load(((((_659 < _658) ? 1988u : _659)) & 0xFFFFFFFCu)));
                uint _965 = uint(_958);
                float _970 = ((asuint(_955) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _955);
                uint _974 = (_938 >> 23u) & 255u;
                bool _979 = _974 == 255u;
                bool _980 = (_938 & 8388607u) == 0u;
                uint _986 = _979 ? 9u : ((_974 == 0u) ? (_980 ? 6u : 7u) : 8u);
                float _1001 = mad(_851, _970, _829);
                float _1002 = mad(_852, _970, _830);
                float _1003 = mad(_853, _970, _831);
                float _1005 = 0.5f + float(_959);
                float _1006 = (-0.0f) - _812;
                float _1007 = mad(_1006, _770, _964);
                float _1010 = 1.0f - _1002;
                float _1011 = mad(_454, _1005, 1.0f);
                float _1012 = rsqrt(mad(_466, _466, mad(_464, _464, _952)));
                float _1013 = asfloat((((516u >> (((!_980) && _979) ? uint((_938 & 4194304u) != 0u) : (((_938 >> 31u) != 0u) ? (11u - _986) : _986))) & 1u) != 0u) ? (_938 & 2147483647u) : _938);
                float _1014 = _1013 * _1007;
                float _1020 = clamp(_1014, 0.0f, 1.0f);
                float _1021 = (-1.0f) + _1002;
                float _1022 = 1.0f - _1003;
                float _1023 = (-1.0f) + _1003;
                float _1024 = 1.0f - _1001;
                float _1025 = (-1.0f) + _1001;
                float _1026 = 0.5f + float(_965);
                float _1027 = rsqrt(mad(_919, _919, mad(_960, _960, _961)));
                float _1028 = _770 * _813;
                float _1034 = clamp(_1028, 0.0f, 1.0f);
                float _1038 = mad(_461, _1026, -1.0f);
                float _1042 = _1012 * _466;
                float _1043 = abs(_1012);
                float _1044 = abs(_466);
                float _1047 = _1042;
                float _1048 = _1012 * _465;
                float _1051 = _1048;
                float _1052 = _1012 * _464;
                float _1055 = _1052;
                float _1056 = 0.00390625f * _908;
                uint _1057 = asuint(_1056);
                float _1067 = _715 * _466;
                float _1070 = _1067;
                float _1071 = mad(mad(_1022, _1020, _1023), _1034, 1.0f);
                float _1072 = mad(mad(_1010, _1020, _1021), _1034, 1.0f);
                float _1073 = mad(mad(_1024, _1020, _1025), _1034, 1.0f);
                float _1074 = mad(_441, _1038, mad(_1011, _442, _443));
                float _1075 = mad(_422, _1038, mad(_423, _1011, _424));
                float _1076 = mad(_401, _1038, mad(_402, _1011, _421));
                float _1077 = _1027 * _919;
                float _1078 = abs(_1027);
                float _1082 = _1077;
                uint _1083 = asuint(_1082);
                float _1084 = _951 * _1027;
                float _1088 = _1084;
                uint _1089 = asuint(_1088);
                float _1090 = _960 * _1027;
                float _1094 = _1090;
                uint _1095 = asuint(_1094);
                uint _1117;
                if (_326)
                {
                    _1117 = asuint(heap_Texture2D_float4(_192).Load(int3(uint2(_965, _959), 0u)).x);
                }
                else
                {
                    _1117 = 2147483647u & asuint(heap_Texture2D_float4(min(table_lists.Load((((((_141 + 3008u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_965, _959), 0u)).x);
                }
                float _1118 = _726 * _1088;
                float _1120 = abs(_1088);
                float _1126 = _508 - asfloat(_1117);
                float _1127 = (-0.0f) - _1070;
                float _1128 = (-0.0f) - mad(_727, _1094, _1118);
                float _1129 = mad(_1127, _1082, _1128);
                float _1130 = 1.0f / _1126;
                float _1131 = _399 * _1130;
                float _1135 = _1131;
                float _1136 = _1135 * _1074;
                float _1137 = abs(_1135);
                float _1142 = _1135 * _1075;
                float _1147 = _1135 * _1076;
                float _1154 = 1.0f / _850;
                float _1156 = 1.0f / _715;
                float _1157 = _445 * _1154;
                float _1159 = abs(_1154);
                float _1163 = _444 * _1154;
                float _1168 = abs(mad(_1147, _1094, mad(_1142, _1088, mad(_1136, _1082, _1129))));
                float _1169 = _1168 * _1156;
                float _1171 = abs(_1156);
                float _1174 = _1169;
                float _1175 = _1174 * _1174;
                float _1176 = (-10000.0f) * _1175;
                float _1181 = mad(exp2(_1176), 0.75f, 0.25f);
                float _1184 = mad(_1181, _937, _1163);
                float _1185 = mad(_1181, _943, _1157);
                float _1186 = (-0.5f) + _1184;
                float _1188 = (-0.5f) + _1185;
                uint _1198 = table_lists.Load((((((_141 + 1120u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                bool _1199 = int(_1198) < int(0u);
                uint _1201 = _1198 << 4u;
                uint _1202 = min((_1199 ? 606783u : _1198), 999999u);
                uint _1206;
                uint _1245;
                uint _1246;
                uint _1248;
                uint _1208;
                uint _1210;
                uint _1212;
                uint _1214;
                uint _1216;
                uint _1218;
                uint _1220;
                uint _1222;
                uint _1224;
                uint _1226;
                uint _1228;
                uint _1230;
                uint _1231;
                uint _1233;
                uint _1234;
                uint _1235;
                uint _1236;
                uint _1237;
                uint _1238;
                uint _1239;
                uint _1240;
                uint _1241;
                uint _1242;
                uint _1243;
                uint _1244;
                uint _1205 = 0u;
                uint _1207 = 4294967295u;
                uint _1209 = 4294967295u;
                uint _1211 = 4294967295u;
                uint _1213 = 4294967295u;
                uint _1215 = 0u;
                uint _1217 = 0u;
                uint _1219 = 0u;
                uint _1221 = 0u;
                uint _1223 = 4294967295u;
                uint _1225 = 4294967295u;
                uint _1227 = 0u;
                uint _1229 = 0u;
                for (;;)
                {
                    _1231 = 0u;
                    _1233 = _1207;
                    _1234 = _1209;
                    _1235 = _1211;
                    _1236 = _1213;
                    _1237 = _1215;
                    _1238 = _1217;
                    _1239 = _1219;
                    _1240 = _1221;
                    _1241 = _1223;
                    _1242 = _1225;
                    _1243 = _1227;
                    _1244 = _1229;
                    bool _1249;
                    for (;;)
                    {
                        _1245 = _787 + 4294967295u;
                        _1246 = _789 + 4294967295u;
                        _1248 = (int(_103) > int(0u)) ? 4294967295u : 0u;
                        _1249 = int(_103) < int(1u);
                        if (_1249)
                        {
                            _1208 = _1233;
                            _1210 = _1234;
                            _1212 = _1235;
                            _1214 = _1236;
                            _1216 = _1237;
                            _1218 = _1238;
                            _1220 = _1239;
                            _1222 = _1240;
                            _1224 = _1241;
                            _1226 = _1242;
                            _1228 = _1243;
                            _1230 = _1244;
                        }
                        else
                        {
                            uint _1252 = _1231 + uint(int(_1186));
                            uint _1253 = _1205 + uint(int(_1188));
                            uint _1263 = (_787 * uint(max(int(uint(min(int(_1252), int(0u)))), int(uint(min(int(uint(max(int(_1252), int(0u)))), int(_1246))))))) + uint(max(int(uint(min(int(_1253), int(0u)))), int(uint(min(int(uint(max(int(_1253), int(0u)))), int(_1245))))));
                            bool _1269;
                            uint _1287;
                            uint _1293;
                            uint _1271;
                            uint _1273;
                            uint _1275;
                            uint _1277;
                            uint _1279;
                            uint _1281;
                            uint _1283;
                            uint _1285;
                            uint _1289;
                            uint _1291;
                            uint _5709;
                            uint _5710;
                            uint _5711;
                            uint _5712;
                            uint _5713;
                            uint _5714;
                            uint _5715;
                            uint _5716;
                            uint _5717;
                            uint _5718;
                            uint _5719;
                            uint _5720;
                            uint _1264 = 0u;
                            uint _1266 = 0u;
                            bool _1268 = _313;
                            uint _1270 = _1233;
                            uint _1272 = _1234;
                            uint _1274 = _1235;
                            uint _1276 = _1236;
                            uint _1278 = _1237;
                            uint _1280 = _1238;
                            uint _1282 = _1239;
                            uint _1284 = _1240;
                            uint _1286 = _1241;
                            uint _1288 = _1242;
                            uint _1290 = _1243;
                            uint _1292 = _1244;
                            uint _1296;
                            uint _1297;
                            for (;;)
                            {
                                _1296 = ((_787 * _1266) * _789) + _1263;
                                _1297 = _1296 * 12u;
                                uint _1305;
                                if (_1199)
                                {
                                    _1305 = _1201;
                                }
                                else
                                {
                                    uint _1298 = min(_1198, 2097151u);
                                    _1305 = view_shifts.Load(((_1298) << 2u));
                                }
                                uint _1306 = _1297 + _1305;
                                uint _1309 = ((_1306 < _1305) ? _1297 : _1306) >> 2u;
                                float3 _1319 = asfloat(heap_ByteAddressBuffer(_1202).Load3(((_1309) << 2u)));
                                uint _1321 = asuint(_1319.x);
                                float _1322 = _1319.y;
                                uint _1324 = asuint(_1319.z);
                                if (_1268 && (!(0.0f > _1322)))
                                {
                                    uint _1330 = 13u & 31u;
                                    float _1346 = mad(0.007843137718737125396728515625f, float((_1324 >> 8u) & 255u), -1.0f);
                                    float _1348 = mad(0.007843137718737125396728515625f, float(_1324 & 255u), -1.0f);
                                    float _1349 = mad(0.007843137718737125396728515625f, float((_1324 >> 16u) & 255u), -1.0f);
                                    float _1350 = 0.5f + float(spvBitfieldUExtract(_1321, _1330, min((13u & 31u), (32u - _1330))));
                                    float _1351 = 0.5f + float(8191u & _1321);
                                    float _1352 = _1346 * _1346;
                                    float _1354 = _381 * _1350;
                                    float _1359 = _1354;
                                    float _1360 = _380 * _1351;
                                    float _1365 = _1360;
                                    float _1368 = mad(_1359, -2.0f, 1.0f);
                                    float _1370 = mad(_1365, 2.0f, -1.0f);
                                    float _1372 = (-0.0f) - _1184;
                                    float _1376 = rsqrt(mad(_1349, _1349, mad(_1348, _1348, _1352)));
                                    float _1378 = (-0.0f) - _1185;
                                    float _1380 = mad(_441, _1370, mad(_1368, _442, _443));
                                    float _1381 = mad(_422, _1370, mad(_423, _1368, _424));
                                    float _1382 = abs(mad(float(_789), _1359, _1372));
                                    float _1383 = _1382 * _1382;
                                    float _1384 = mad(_401, _1370, mad(_402, _1368, _421));
                                    float _1385 = _1380 * _1322;
                                    float _1387 = abs(_1322);
                                    float _1391 = _1381 * _1322;
                                    float _1396 = _1376 * _1346;
                                    float _1397 = abs(_1376);
                                    float _1401 = _1396;
                                    float _1402 = _1384 * _1322;
                                    float _1407 = _1376 * _1348;
                                    float _1413 = abs(mad(float(_787), _1365, _1378));
                                    float _1414 = mad(_1413, _1413, _1383);
                                    float _1415 = _1401 * _1088;
                                    float _1420 = _1349 * _1376;
                                    float _1425 = _1322 - _715;
                                    float _1427 = (-2.8853900432586669921875f) * _1414;
                                    float _1442 = exp2(_1427);
                                    float _1443 = mad(_1420, _1082, mad(_1407, _1094, _1415));
                                    float _1445 = abs(mad(_1402, _1094, mad(_1391, _1088, mad(_1385, _1082, _1129))));
                                    float _1446 = _1445 * _1156;
                                    float _1450 = _1446;
                                    float _1454 = ((asuint(_1443) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _1443);
                                    uint _1455 = asuint(_1454);
                                    float _1456 = _1450 * _1450;
                                    float _1457 = 1.0f / ((((925353388u | _716) & 2147483647u) == 0u) ? asfloat(925353388u & _716) : max(9.9999997473787516355514526367188e-06f, _715));
                                    float _1458 = abs(_1425);
                                    float _1459 = _1458 + 1.0f;
                                    float _1460 = _1454 * _1454;
                                    float _1461 = (-500000.0f) * _1456;
                                    float _1465 = 1.0f / _1459;
                                    float _1466 = _1460 * _1442;
                                    float _1471 = _1466;
                                    float _1472 = _1458 * _1457;
                                    float _1478 = exp2(_1461);
                                    float _1486 = (((1056964608u | _1455) & 2147483647u) == 0u) ? asfloat(1056964608u & _1455) : max(0.5f, _1454);
                                    float _1487 = (-0.0f) - (_1472);
                                    float _1488 = 1.33333337306976318359375f * _1487;
                                    float _1492 = (_1488) + 1.0f;
                                    float _1493 = clamp(_1492, 0.0f, 1.0f);
                                    float _1494 = _1471 * _1478;
                                    float _1499 = _1494;
                                    float _1500 = _1486 * _1465;
                                    float _1505 = _1500;
                                    uint _1506 = asuint(_1505);
                                    float _1507 = _1499 * _1493;
                                    float _1512 = _1507;
                                    uint _1513 = asuint(_1512);
                                    float _1514 = asfloat(_1292);
                                    _1293 = asuint((((_1506 | _1292) & 2147483647u) == 0u) ? asfloat(_1506 & _1292) : max(_1505, _1514));
                                    _1287 = (_1505 > _1514) ? _1296 : _1286;
                                    if (0.0f < _1512)
                                    {
                                        bool _1527 = asfloat(_1282) < asfloat(_1284);
                                        float _1529 = _1512 + asfloat(_1290);
                                        uint _1535 = (((_1296 + _1057) & 16777215u) * 12616645u) + 1013904223u;
                                        float _1538 = 1.0f / _1529;
                                        uint _1543 = ((((_1535 >> 12u) ^ _1535) & 16777215u) * 12616645u) + 1289706101u;
                                        bool _1550 = asfloat(_1280) < asfloat(_1527 ? _1282 : _1284);
                                        uint _1553 = ((((_1543 >> 12u) ^ _1543) & 16777215u) * 12616645u) + 1640531513u;
                                        uint _1555 = _1550 ? 2u : uint(_1527);
                                        float _1561 = float((16777215u & _1553) ^ (_1553 >> 12u));
                                        bool _1565 = asfloat(_1278) < asfloat(_1550 ? _1280 : ((1u == _1555) ? _1282 : _1284));
                                        float _1566 = 5.9604644775390625e-08f * _1561;
                                        float _1569 = _1566;
                                        uint _1570 = _1565 ? 3u : _1555;
                                        float _1571 = 1.0f / _1512;
                                        bool _1572 = 1u == _1570;
                                        float _1573 = log2(_1569);
                                        bool _1574 = 2u == _1570;
                                        float _1576 = _1573 * _1571;
                                        float _1582 = _1512 * _1538;
                                        bool _1594 = exp2(_1576) > asfloat(_1565 ? _1278 : (_1574 ? _1280 : (_1572 ? _1282 : _1284)));
                                        bool _1596 = _1594 && (0u == _1570);
                                        _1271 = _1594 ? (_1565 ? _1296 : _1270) : _1270;
                                        _1273 = _1594 ? (_1574 ? _1296 : _1272) : _1272;
                                        _1275 = _1594 ? (_1572 ? _1296 : _1274) : _1274;
                                        _1277 = _1594 ? (_1596 ? _1296 : _1276) : _1276;
                                        _1279 = _1594 ? (_1565 ? _1513 : _1278) : _1278;
                                        _1281 = _1594 ? (_1574 ? _1513 : _1280) : _1280;
                                        _1283 = _1594 ? (_1572 ? _1513 : _1282) : _1282;
                                        _1285 = _1594 ? (_1596 ? _1513 : _1284) : _1284;
                                        _1289 = (_1569 < (_1582)) ? _1296 : _1288;
                                        _1291 = asuint(_1529);
                                    }
                                    else
                                    {
                                        _1271 = _1270;
                                        _1273 = _1272;
                                        _1275 = _1274;
                                        _1277 = _1276;
                                        _1279 = _1278;
                                        _1281 = _1280;
                                        _1283 = _1282;
                                        _1285 = _1284;
                                        _1289 = _1288;
                                        _1291 = _1290;
                                    }
                                    bool _1613 = int(4294967295u) < int(_1321);
                                    _1269 = !_1613;
                                    if (!_1613)
                                    {
                                        uint _1267 = _1266 + 1u;
                                        uint _1265 = _1264 + 1u;
                                        if ((int(_1267) >= int(_103)) || (_1265 >= 4096u))
                                        {
                                            _5709 = _1271;
                                            _5710 = _1273;
                                            _5711 = _1275;
                                            _5712 = _1277;
                                            _5713 = _1279;
                                            _5714 = _1281;
                                            _5715 = _1283;
                                            _5716 = _1285;
                                            _5717 = _1287;
                                            _5718 = _1289;
                                            _5719 = _1291;
                                            _5720 = _1293;
                                            break;
                                        }
                                        else
                                        {
                                            _1264 = _1265;
                                            _1266 = _1267;
                                            _1268 = _1269;
                                            _1270 = _1271;
                                            _1272 = _1273;
                                            _1274 = _1275;
                                            _1276 = _1277;
                                            _1278 = _1279;
                                            _1280 = _1281;
                                            _1282 = _1283;
                                            _1284 = _1285;
                                            _1286 = _1287;
                                            _1288 = _1289;
                                            _1290 = _1291;
                                            _1292 = _1293;
                                            continue;
                                        }
                                    }
                                    _5709 = _1271;
                                    _5710 = _1273;
                                    _5711 = _1275;
                                    _5712 = _1277;
                                    _5713 = _1279;
                                    _5714 = _1281;
                                    _5715 = _1283;
                                    _5716 = _1285;
                                    _5717 = _1287;
                                    _5718 = _1289;
                                    _5719 = _1291;
                                    _5720 = _1293;
                                    break;
                                }
                                else
                                {
                                    _5709 = _1270;
                                    _5710 = _1272;
                                    _5711 = _1274;
                                    _5712 = _1276;
                                    _5713 = _1278;
                                    _5714 = _1280;
                                    _5715 = _1282;
                                    _5716 = _1284;
                                    _5717 = _1286;
                                    _5718 = _1288;
                                    _5719 = _1290;
                                    _5720 = _1292;
                                    break;
                                }
                            }
                            _1208 = _5709;
                            _1210 = _5710;
                            _1212 = _5711;
                            _1214 = _5712;
                            _1216 = _5713;
                            _1218 = _5714;
                            _1220 = _5715;
                            _1222 = _5716;
                            _1224 = _5717;
                            _1226 = _5718;
                            _1228 = _5719;
                            _1230 = _5720;
                        }
                        uint _1232 = _1231 + 1u;
                        if (_1232 == 2u)
                        {
                            break;
                        }
                        else
                        {
                            _1231 = _1232;
                            _1233 = _1208;
                            _1234 = _1210;
                            _1235 = _1212;
                            _1236 = _1214;
                            _1237 = _1216;
                            _1238 = _1218;
                            _1239 = _1220;
                            _1240 = _1222;
                            _1241 = _1224;
                            _1242 = _1226;
                            _1243 = _1228;
                            _1244 = _1230;
                            continue;
                        }
                    }
                    _1206 = _1205 + 1u;
                    if (_1206 == 2u)
                    {
                        break;
                    }
                    else
                    {
                        _1205 = _1206;
                        _1207 = _1208;
                        _1209 = _1210;
                        _1211 = _1212;
                        _1213 = _1214;
                        _1215 = _1216;
                        _1217 = _1218;
                        _1219 = _1220;
                        _1221 = _1222;
                        _1223 = _1224;
                        _1225 = _1226;
                        _1227 = _1228;
                        _1229 = _1230;
                        continue;
                    }
                }
                bool _1621 = 0.0f == asfloat(_1228);
                uint _2353;
                uint _2354;
                uint _2355;
                uint _2356;
                uint _2357;
                uint _2358;
                uint _2359;
                uint _2360;
                uint _2361;
                uint _2362;
                uint _2363;
                if (_1621)
                {
                    float _1623 = 0.5f - _1184;
                    uint _1625 = uint(int(_1184));
                    float _1627 = _1623 + floor(_1184);
                    uint _1628 = uint(int(_1185));
                    bool _1629 = uint(_1248 == 4294967295u) != 1u;
                    uint _1986;
                    uint _1987;
                    uint _1988;
                    uint _1989;
                    uint _1990;
                    uint _1991;
                    uint _1992;
                    uint _1993;
                    uint _1994;
                    uint _1995;
                    uint _1996;
                    uint _1997;
                    if (_1629)
                    {
                        _1986 = _1208;
                        _1987 = _1210;
                        _1988 = _1212;
                        _1989 = _1214;
                        _1990 = _1216;
                        _1991 = _1218;
                        _1992 = _1220;
                        _1993 = _1222;
                        _1994 = _1224;
                        _1995 = _1226;
                        _1996 = 0u;
                        _1997 = _1230;
                    }
                    else
                    {
                        float _1631 = 0.5f - _1185;
                        float _1636 = _1631 + floor(_1185);
                        uint _1642 = (((0.0f > _1636) ? 4294967295u : 0u) + _1628) + uint(0.0f < _1636);
                        uint _1648 = (_787 * uint(max(int(uint(min(int(_1625), int(0u)))), int(uint(min(int(uint(max(int(_1625), int(0u)))), int(_1246))))))) + uint(max(int(uint(min(int(_1642), int(0u)))), int(uint(min(int(uint(max(int(_1642), int(0u)))), int(_1245))))));
                        bool _1652;
                        uint _1672;
                        uint _1678;
                        uint _1656;
                        uint _1658;
                        uint _1660;
                        uint _1662;
                        uint _1664;
                        uint _1666;
                        uint _1668;
                        uint _1670;
                        uint _1674;
                        uint _1676;
                        uint _5697;
                        uint _5698;
                        uint _5699;
                        uint _5700;
                        uint _5701;
                        uint _5702;
                        uint _5703;
                        uint _5704;
                        uint _5705;
                        uint _5706;
                        uint _5707;
                        uint _5708;
                        uint _1649 = 0u;
                        bool _1651 = _1621;
                        uint _1653 = 0u;
                        uint _1655 = _1208;
                        uint _1657 = _1210;
                        uint _1659 = _1212;
                        uint _1661 = _1214;
                        uint _1663 = _1216;
                        uint _1665 = _1218;
                        uint _1667 = _1220;
                        uint _1669 = _1222;
                        uint _1671 = _1224;
                        uint _1673 = _1226;
                        uint _1675 = 0u;
                        uint _1677 = _1230;
                        uint _1681;
                        uint _1682;
                        for (;;)
                        {
                            _1681 = ((_787 * _1653) * _789) + _1648;
                            _1682 = _1681 * 12u;
                            uint _1690;
                            if (_1199)
                            {
                                _1690 = _1201;
                            }
                            else
                            {
                                uint _1683 = min(_1198, 2097151u);
                                _1690 = view_shifts.Load(((_1683) << 2u));
                            }
                            uint _1691 = _1682 + _1690;
                            uint _1694 = ((_1691 < _1690) ? _1682 : _1691) >> 2u;
                            float3 _1704 = asfloat(heap_ByteAddressBuffer(_1202).Load3(((_1694) << 2u)));
                            uint _1706 = asuint(_1704.x);
                            float _1707 = _1704.y;
                            uint _1709 = asuint(_1704.z);
                            if (_1651 && (!(0.0f > _1707)))
                            {
                                uint _1714 = 13u & 31u;
                                float _1729 = mad(0.007843137718737125396728515625f, float((_1709 >> 8u) & 255u), -1.0f);
                                float _1730 = mad(0.007843137718737125396728515625f, float(_1709 & 255u), -1.0f);
                                float _1731 = mad(0.007843137718737125396728515625f, float((_1709 >> 16u) & 255u), -1.0f);
                                float _1732 = 0.5f + float(spvBitfieldUExtract(_1706, _1714, min((13u & 31u), (32u - _1714))));
                                float _1733 = 0.5f + float(8191u & _1706);
                                float _1734 = _1729 * _1729;
                                float _1736 = _381 * _1732;
                                float _1741 = _1736;
                                float _1742 = _380 * _1733;
                                float _1747 = _1742;
                                float _1750 = mad(_1741, -2.0f, 1.0f);
                                float _1751 = mad(_1747, 2.0f, -1.0f);
                                float _1753 = (-0.0f) - _1184;
                                float _1757 = rsqrt(mad(_1731, _1731, mad(_1730, _1730, _1734)));
                                float _1759 = (-0.0f) - _1185;
                                float _1761 = mad(_441, _1751, mad(_1750, _442, _443));
                                float _1762 = mad(_422, _1751, mad(_423, _1750, _424));
                                float _1763 = abs(mad(float(_789), _1741, _1753));
                                float _1764 = _1763 * _1763;
                                float _1765 = mad(_401, _1751, mad(_402, _1750, _421));
                                float _1766 = _1761 * _1707;
                                float _1768 = abs(_1707);
                                float _1772 = _1762 * _1707;
                                float _1777 = _1757 * _1729;
                                float _1778 = abs(_1757);
                                float _1782 = _1777;
                                float _1783 = _1765 * _1707;
                                float _1788 = _1757 * _1730;
                                float _1794 = abs(mad(float(_787), _1747, _1759));
                                float _1795 = mad(_1794, _1794, _1764);
                                float _1796 = _1782 * _1088;
                                float _1801 = _1731 * _1757;
                                float _1806 = _1707 - _715;
                                float _1808 = (-2.8853900432586669921875f) * _1795;
                                float _1820 = exp2(_1808);
                                float _1821 = mad(_1801, _1082, mad(_1788, _1094, _1796));
                                float _1823 = abs(mad(_1783, _1094, mad(_1772, _1088, mad(_1766, _1082, _1129))));
                                float _1824 = _1823 * _1156;
                                float _1828 = _1824;
                                float _1832 = ((asuint(_1821) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _1821);
                                uint _1833 = asuint(_1832);
                                float _1834 = _1828 * _1828;
                                float _1835 = 1.0f / ((((925353388u | _716) & 2147483647u) == 0u) ? asfloat(925353388u & _716) : max(9.9999997473787516355514526367188e-06f, _715));
                                float _1836 = abs(_1806);
                                float _1837 = _1836 + 1.0f;
                                float _1838 = _1832 * _1832;
                                float _1839 = (-500000.0f) * _1834;
                                float _1842 = 1.0f / _1837;
                                float _1843 = _1838 * _1820;
                                float _1848 = _1843;
                                float _1849 = _1836 * _1835;
                                float _1855 = exp2(_1839);
                                float _1862 = (((1056964608u | _1833) & 2147483647u) == 0u) ? asfloat(1056964608u & _1833) : max(0.5f, _1832);
                                float _1863 = (-0.0f) - (_1849);
                                float _1864 = 1.33333337306976318359375f * _1863;
                                float _1867 = (_1864) + 1.0f;
                                float _1868 = clamp(_1867, 0.0f, 1.0f);
                                float _1869 = _1848 * _1855;
                                float _1874 = _1869;
                                float _1875 = _1862 * _1842;
                                float _1880 = _1875;
                                uint _1881 = asuint(_1880);
                                float _1882 = _1874 * _1868;
                                float _1887 = _1882;
                                uint _1888 = asuint(_1887);
                                float _1889 = asfloat(_1677);
                                _1678 = asuint((((_1881 | _1677) & 2147483647u) == 0u) ? asfloat(_1881 & _1677) : max(_1880, _1889));
                                _1672 = (_1880 > _1889) ? _1681 : _1671;
                                if (0.0f < _1887)
                                {
                                    bool _1902 = asfloat(_1667) < asfloat(_1669);
                                    float _1904 = _1887 + asfloat(_1675);
                                    uint _1908 = (((_1681 + _1057) & 16777215u) * 12616645u) + 1013904223u;
                                    float _1910 = 1.0f / _1904;
                                    uint _1915 = ((((_1908 >> 12u) ^ _1908) & 16777215u) * 12616645u) + 1289706101u;
                                    bool _1921 = asfloat(_1665) < asfloat(_1902 ? _1667 : _1669);
                                    uint _1924 = ((((_1915 >> 12u) ^ _1915) & 16777215u) * 12616645u) + 1640531513u;
                                    uint _1925 = _1921 ? 2u : uint(_1902);
                                    float _1931 = float((16777215u & _1924) ^ (_1924 >> 12u));
                                    bool _1935 = asfloat(_1663) < asfloat(_1921 ? _1665 : ((1u == _1925) ? _1667 : _1669));
                                    float _1936 = 5.9604644775390625e-08f * _1931;
                                    float _1938 = _1936;
                                    uint _1939 = _1935 ? 3u : _1925;
                                    float _1940 = 1.0f / _1887;
                                    bool _1941 = 1u == _1939;
                                    float _1942 = log2(_1938);
                                    bool _1943 = 2u == _1939;
                                    float _1945 = _1942 * _1940;
                                    float _1951 = _1887 * _1910;
                                    bool _1963 = exp2(_1945) > asfloat(_1935 ? _1663 : (_1943 ? _1665 : (_1941 ? _1667 : _1669)));
                                    bool _1965 = _1963 && (0u == _1939);
                                    _1656 = _1963 ? (_1935 ? _1681 : _1655) : _1655;
                                    _1658 = _1963 ? (_1943 ? _1681 : _1657) : _1657;
                                    _1660 = _1963 ? (_1941 ? _1681 : _1659) : _1659;
                                    _1662 = _1963 ? (_1965 ? _1681 : _1661) : _1661;
                                    _1664 = _1963 ? (_1935 ? _1888 : _1663) : _1663;
                                    _1666 = _1963 ? (_1943 ? _1888 : _1665) : _1665;
                                    _1668 = _1963 ? (_1941 ? _1888 : _1667) : _1667;
                                    _1670 = _1963 ? (_1965 ? _1888 : _1669) : _1669;
                                    _1674 = (_1938 < (_1951)) ? _1681 : _1673;
                                    _1676 = asuint(_1904);
                                }
                                else
                                {
                                    _1656 = _1655;
                                    _1658 = _1657;
                                    _1660 = _1659;
                                    _1662 = _1661;
                                    _1664 = _1663;
                                    _1666 = _1665;
                                    _1668 = _1667;
                                    _1670 = _1669;
                                    _1674 = _1673;
                                    _1676 = _1675;
                                }
                                bool _1982 = int(4294967295u) < int(_1706);
                                _1652 = !_1982;
                                if (!_1982)
                                {
                                    uint _1654 = _1653 + 1u;
                                    uint _1650 = _1649 + 1u;
                                    if ((int(_1654) >= int(_103)) || (_1650 >= 4096u))
                                    {
                                        _5697 = _1656;
                                        _5698 = _1658;
                                        _5699 = _1660;
                                        _5700 = _1662;
                                        _5701 = _1664;
                                        _5702 = _1666;
                                        _5703 = _1668;
                                        _5704 = _1670;
                                        _5705 = _1672;
                                        _5706 = _1674;
                                        _5707 = _1676;
                                        _5708 = _1678;
                                        break;
                                    }
                                    else
                                    {
                                        _1649 = _1650;
                                        _1651 = _1652;
                                        _1653 = _1654;
                                        _1655 = _1656;
                                        _1657 = _1658;
                                        _1659 = _1660;
                                        _1661 = _1662;
                                        _1663 = _1664;
                                        _1665 = _1666;
                                        _1667 = _1668;
                                        _1669 = _1670;
                                        _1671 = _1672;
                                        _1673 = _1674;
                                        _1675 = _1676;
                                        _1677 = _1678;
                                        continue;
                                    }
                                }
                                _5697 = _1656;
                                _5698 = _1658;
                                _5699 = _1660;
                                _5700 = _1662;
                                _5701 = _1664;
                                _5702 = _1666;
                                _5703 = _1668;
                                _5704 = _1670;
                                _5705 = _1672;
                                _5706 = _1674;
                                _5707 = _1676;
                                _5708 = _1678;
                                break;
                            }
                            else
                            {
                                _5697 = _1655;
                                _5698 = _1657;
                                _5699 = _1659;
                                _5700 = _1661;
                                _5701 = _1663;
                                _5702 = _1665;
                                _5703 = _1667;
                                _5704 = _1669;
                                _5705 = _1671;
                                _5706 = _1673;
                                _5707 = _1675;
                                _5708 = _1677;
                                break;
                            }
                        }
                        _1986 = _5697;
                        _1987 = _5698;
                        _1988 = _5699;
                        _1989 = _5700;
                        _1990 = _5701;
                        _1991 = _5702;
                        _1992 = _5703;
                        _1993 = _5704;
                        _1994 = _5705;
                        _1995 = _5706;
                        _1996 = _5707;
                        _1997 = _5708;
                    }
                    bool _1999 = 0.0f == asfloat(_1996);
                    uint _5666;
                    uint _5669;
                    uint _5672;
                    uint _5675;
                    uint _5678;
                    uint _5681;
                    uint _5684;
                    uint _5687;
                    uint _5690;
                    uint _5693;
                    uint _5696;
                    if (_1999)
                    {
                        uint _5665;
                        uint _5668;
                        uint _5671;
                        uint _5674;
                        uint _5677;
                        uint _5680;
                        uint _5683;
                        uint _5686;
                        uint _5689;
                        uint _5692;
                        uint _5695;
                        if (_1629)
                        {
                            _5665 = _1986;
                            _5668 = _1987;
                            _5671 = _1988;
                            _5674 = _1989;
                            _5677 = _1990;
                            _5680 = _1991;
                            _5683 = _1992;
                            _5686 = _1993;
                            _5689 = _1994;
                            _5692 = _1995;
                            _5695 = _1996;
                        }
                        else
                        {
                            uint _2005 = (((0.0f > _1627) ? 4294967295u : 0u) + _1625) + uint(0.0f < _1627);
                            uint _2015 = (_787 * uint(max(int(uint(min(int(_2005), int(0u)))), int(uint(min(int(uint(max(int(_2005), int(0u)))), int(_1246))))))) + uint(max(int(uint(min(int(_1628), int(0u)))), int(uint(min(int(uint(max(int(_1628), int(0u)))), int(_1245))))));
                            bool _2019;
                            uint _2039;
                            uint _2045;
                            uint _2023;
                            uint _2025;
                            uint _2027;
                            uint _2029;
                            uint _2031;
                            uint _2033;
                            uint _2035;
                            uint _2037;
                            uint _2041;
                            uint _2043;
                            uint _5664;
                            uint _5667;
                            uint _5670;
                            uint _5673;
                            uint _5676;
                            uint _5679;
                            uint _5682;
                            uint _5685;
                            uint _5688;
                            uint _5691;
                            uint _5694;
                            uint _2016 = 0u;
                            bool _2018 = _1999;
                            uint _2020 = 0u;
                            uint _2022 = _1986;
                            uint _2024 = _1987;
                            uint _2026 = _1988;
                            uint _2028 = _1989;
                            uint _2030 = _1990;
                            uint _2032 = _1991;
                            uint _2034 = _1992;
                            uint _2036 = _1993;
                            uint _2038 = _1994;
                            uint _2040 = _1995;
                            uint _2042 = 0u;
                            uint _2044 = _1997;
                            uint _2048;
                            uint _2049;
                            for (;;)
                            {
                                _2048 = ((_787 * _2020) * _789) + _2015;
                                _2049 = _2048 * 12u;
                                uint _2057;
                                if (_1199)
                                {
                                    _2057 = _1201;
                                }
                                else
                                {
                                    uint _2050 = min(_1198, 2097151u);
                                    _2057 = view_shifts.Load(((_2050) << 2u));
                                }
                                uint _2058 = _2049 + _2057;
                                uint _2061 = ((_2058 < _2057) ? _2049 : _2058) >> 2u;
                                float3 _2071 = asfloat(heap_ByteAddressBuffer(_1202).Load3(((_2061) << 2u)));
                                uint _2073 = asuint(_2071.x);
                                float _2074 = _2071.y;
                                uint _2076 = asuint(_2071.z);
                                if (_2018 && (!(0.0f > _2074)))
                                {
                                    uint _2081 = 13u & 31u;
                                    float _2096 = mad(0.007843137718737125396728515625f, float((_2076 >> 8u) & 255u), -1.0f);
                                    float _2097 = mad(0.007843137718737125396728515625f, float(_2076 & 255u), -1.0f);
                                    float _2098 = mad(0.007843137718737125396728515625f, float((_2076 >> 16u) & 255u), -1.0f);
                                    float _2099 = 0.5f + float(spvBitfieldUExtract(_2073, _2081, min((13u & 31u), (32u - _2081))));
                                    float _2100 = 0.5f + float(8191u & _2073);
                                    float _2101 = _2096 * _2096;
                                    float _2104 = _381 * _2099;
                                    float _2109 = _2104;
                                    float _2110 = _380 * _2100;
                                    float _2115 = _2110;
                                    float _2117 = mad(_2109, -2.0f, 1.0f);
                                    float _2118 = mad(_2115, 2.0f, -1.0f);
                                    float _2120 = (-0.0f) - _1184;
                                    float _2122 = (-0.0f) - _1185;
                                    float _2126 = rsqrt(mad(_2098, _2098, mad(_2097, _2097, _2101)));
                                    float _2128 = abs(mad(float(_789), _2109, _2120));
                                    float _2129 = _2128 * _2128;
                                    float _2130 = mad(_441, _2118, mad(_2117, _442, _443));
                                    float _2131 = mad(_422, _2118, mad(_423, _2117, _424));
                                    float _2132 = mad(_401, _2118, mad(_402, _2117, _421));
                                    float _2133 = abs(mad(float(_787), _2115, _2122));
                                    float _2134 = mad(_2133, _2133, _2129);
                                    float _2135 = _2130 * _2074;
                                    float _2137 = abs(_2074);
                                    float _2141 = _2131 * _2074;
                                    float _2146 = _2126 * _2096;
                                    float _2147 = abs(_2126);
                                    float _2151 = _2146;
                                    float _2152 = _2132 * _2074;
                                    float _2157 = _2126 * _2097;
                                    float _2163 = _2098 * _2126;
                                    float _2168 = _2151 * _1088;
                                    float _2180 = (-2.8853900432586669921875f) * _2134;
                                    float _2185 = _2074 - _715;
                                    float _2187 = mad(_2163, _1082, mad(_2157, _1094, _2168));
                                    float _2189 = abs(mad(_2152, _1094, mad(_2141, _1088, mad(_2135, _1082, _1129))));
                                    float _2190 = _2189 * _1156;
                                    float _2194 = _2190;
                                    float _2195 = exp2(_2180);
                                    float _2199 = ((asuint(_2187) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2187);
                                    uint _2200 = asuint(_2199);
                                    float _2201 = _2194 * _2194;
                                    float _2202 = 1.0f / ((((925353388u | _716) & 2147483647u) == 0u) ? asfloat(925353388u & _716) : max(9.9999997473787516355514526367188e-06f, _715));
                                    float _2203 = abs(_2185);
                                    float _2204 = _2203 + 1.0f;
                                    float _2205 = _2199 * _2199;
                                    float _2206 = (-500000.0f) * _2201;
                                    float _2209 = 1.0f / _2204;
                                    float _2210 = _2205 * _2195;
                                    float _2215 = _2210;
                                    float _2216 = _2203 * _2202;
                                    float _2222 = exp2(_2206);
                                    float _2229 = (((1056964608u | _2200) & 2147483647u) == 0u) ? asfloat(1056964608u & _2200) : max(0.5f, _2199);
                                    float _2230 = (-0.0f) - (_2216);
                                    float _2231 = 1.33333337306976318359375f * _2230;
                                    float _2234 = (_2231) + 1.0f;
                                    float _2235 = clamp(_2234, 0.0f, 1.0f);
                                    float _2236 = _2215 * _2222;
                                    float _2241 = _2236;
                                    float _2242 = _2229 * _2209;
                                    float _2247 = _2242;
                                    uint _2248 = asuint(_2247);
                                    float _2249 = _2241 * _2235;
                                    float _2254 = _2249;
                                    uint _2255 = asuint(_2254);
                                    float _2256 = asfloat(_2044);
                                    _2045 = asuint((((_2248 | _2044) & 2147483647u) == 0u) ? asfloat(_2248 & _2044) : max(_2247, _2256));
                                    _2039 = (_2247 > _2256) ? _2048 : _2038;
                                    if (0.0f < _2254)
                                    {
                                        bool _2269 = asfloat(_2034) < asfloat(_2036);
                                        float _2271 = _2254 + asfloat(_2042);
                                        uint _2275 = (((_2048 + _1057) & 16777215u) * 12616645u) + 1013904223u;
                                        float _2277 = 1.0f / _2271;
                                        uint _2282 = ((((_2275 >> 12u) ^ _2275) & 16777215u) * 12616645u) + 1289706101u;
                                        bool _2288 = asfloat(_2032) < asfloat(_2269 ? _2034 : _2036);
                                        uint _2291 = ((((_2282 >> 12u) ^ _2282) & 16777215u) * 12616645u) + 1640531513u;
                                        uint _2292 = _2288 ? 2u : uint(_2269);
                                        float _2298 = float((16777215u & _2291) ^ (_2291 >> 12u));
                                        bool _2302 = asfloat(_2030) < asfloat(_2288 ? _2032 : ((1u == _2292) ? _2034 : _2036));
                                        float _2303 = 5.9604644775390625e-08f * _2298;
                                        float _2305 = _2303;
                                        uint _2306 = _2302 ? 3u : _2292;
                                        float _2307 = 1.0f / _2254;
                                        bool _2308 = 1u == _2306;
                                        float _2309 = log2(_2305);
                                        bool _2310 = 2u == _2306;
                                        float _2312 = _2309 * _2307;
                                        float _2318 = _2254 * _2277;
                                        bool _2330 = exp2(_2312) > asfloat(_2302 ? _2030 : (_2310 ? _2032 : (_2308 ? _2034 : _2036)));
                                        bool _2332 = _2330 && (0u == _2306);
                                        _2023 = _2330 ? (_2302 ? _2048 : _2022) : _2022;
                                        _2025 = _2330 ? (_2310 ? _2048 : _2024) : _2024;
                                        _2027 = _2330 ? (_2308 ? _2048 : _2026) : _2026;
                                        _2029 = _2330 ? (_2332 ? _2048 : _2028) : _2028;
                                        _2031 = _2330 ? (_2302 ? _2255 : _2030) : _2030;
                                        _2033 = _2330 ? (_2310 ? _2255 : _2032) : _2032;
                                        _2035 = _2330 ? (_2308 ? _2255 : _2034) : _2034;
                                        _2037 = _2330 ? (_2332 ? _2255 : _2036) : _2036;
                                        _2041 = (_2305 < (_2318)) ? _2048 : _2040;
                                        _2043 = asuint(_2271);
                                    }
                                    else
                                    {
                                        _2023 = _2022;
                                        _2025 = _2024;
                                        _2027 = _2026;
                                        _2029 = _2028;
                                        _2031 = _2030;
                                        _2033 = _2032;
                                        _2035 = _2034;
                                        _2037 = _2036;
                                        _2041 = _2040;
                                        _2043 = _2042;
                                    }
                                    bool _2349 = int(4294967295u) < int(_2073);
                                    _2019 = !_2349;
                                    if (!_2349)
                                    {
                                        uint _2021 = _2020 + 1u;
                                        uint _2017 = _2016 + 1u;
                                        if ((int(_2021) >= int(_103)) || (_2017 >= 4096u))
                                        {
                                            _5664 = _2023;
                                            _5667 = _2025;
                                            _5670 = _2027;
                                            _5673 = _2029;
                                            _5676 = _2031;
                                            _5679 = _2033;
                                            _5682 = _2035;
                                            _5685 = _2037;
                                            _5688 = _2039;
                                            _5691 = _2041;
                                            _5694 = _2043;
                                            break;
                                        }
                                        else
                                        {
                                            _2016 = _2017;
                                            _2018 = _2019;
                                            _2020 = _2021;
                                            _2022 = _2023;
                                            _2024 = _2025;
                                            _2026 = _2027;
                                            _2028 = _2029;
                                            _2030 = _2031;
                                            _2032 = _2033;
                                            _2034 = _2035;
                                            _2036 = _2037;
                                            _2038 = _2039;
                                            _2040 = _2041;
                                            _2042 = _2043;
                                            _2044 = _2045;
                                            continue;
                                        }
                                    }
                                    _5664 = _2023;
                                    _5667 = _2025;
                                    _5670 = _2027;
                                    _5673 = _2029;
                                    _5676 = _2031;
                                    _5679 = _2033;
                                    _5682 = _2035;
                                    _5685 = _2037;
                                    _5688 = _2039;
                                    _5691 = _2041;
                                    _5694 = _2043;
                                    break;
                                }
                                else
                                {
                                    _5664 = _2022;
                                    _5667 = _2024;
                                    _5670 = _2026;
                                    _5673 = _2028;
                                    _5676 = _2030;
                                    _5679 = _2032;
                                    _5682 = _2034;
                                    _5685 = _2036;
                                    _5688 = _2038;
                                    _5691 = _2040;
                                    _5694 = _2042;
                                    break;
                                }
                            }
                            _5665 = _5664;
                            _5668 = _5667;
                            _5671 = _5670;
                            _5674 = _5673;
                            _5677 = _5676;
                            _5680 = _5679;
                            _5683 = _5682;
                            _5686 = _5685;
                            _5689 = _5688;
                            _5692 = _5691;
                            _5695 = _5694;
                        }
                        _5666 = _5665;
                        _5669 = _5668;
                        _5672 = _5671;
                        _5675 = _5674;
                        _5678 = _5677;
                        _5681 = _5680;
                        _5684 = _5683;
                        _5687 = _5686;
                        _5690 = _5689;
                        _5693 = _5692;
                        _5696 = _5695;
                    }
                    else
                    {
                        _5666 = _1986;
                        _5669 = _1987;
                        _5672 = _1988;
                        _5675 = _1989;
                        _5678 = _1990;
                        _5681 = _1991;
                        _5684 = _1992;
                        _5687 = _1993;
                        _5690 = _1994;
                        _5693 = _1995;
                        _5696 = _1996;
                    }
                    _2353 = _5666;
                    _2354 = _5669;
                    _2355 = _5672;
                    _2356 = _5675;
                    _2357 = _5678;
                    _2358 = _5681;
                    _2359 = _5684;
                    _2360 = _5687;
                    _2361 = _5690;
                    _2362 = _5693;
                    _2363 = _5696;
                }
                else
                {
                    _2353 = _1208;
                    _2354 = _1210;
                    _2355 = _1212;
                    _2356 = _1214;
                    _2357 = _1216;
                    _2358 = _1218;
                    _2359 = _1220;
                    _2360 = _1222;
                    _2361 = _1224;
                    _2362 = _1226;
                    _2363 = _1228;
                }
                uint _2364 = 1u + _171;
                uint _2366 = 1u + _149;
                uint _2380 = min(table_lists.Load((((((_141 + 3200u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                float4 _2383 = heap_Texture2D_float4(_2380).Load(int3(uint2(_2364, _149), 0u));
                float4 _2388 = heap_Texture2D_float4(_2380).Load(int3(uint2(4294967295u + _171, _149), 0u));
                float4 _2393 = heap_Texture2D_float4(_2380).Load(int3(uint2(_171, _2366), 0u));
                float4 _2398 = heap_Texture2D_float4(_2380).Load(int3(uint2(_171, 4294967295u + _149), 0u));
                float4 _2403 = heap_Texture2D_float4(_2380).Load(int3(uint2(_171, _149), 0u));
                float _2408 = mad(_2383.y, 2.0f, -1.0f);
                float _2409 = mad(_2388.y, 2.0f, -1.0f);
                float _2410 = mad(_2383.x, 2.0f, -1.0f);
                float _2411 = mad(_2393.y, 2.0f, -1.0f);
                float _2412 = mad(_2383.z, 2.0f, -1.0f);
                float _2413 = _1088 * _2408;
                float _2418 = mad(_2388.x, 2.0f, -1.0f);
                float _2419 = _1088 * _2409;
                float _2424 = mad(_2388.z, 2.0f, -1.0f);
                float _2425 = mad(_2398.y, 2.0f, -1.0f);
                float _2427 = mad(_2393.x, 2.0f, -1.0f);
                float _2429 = _1088 * _2411;
                float _2434 = mad(_2393.z, 2.0f, -1.0f);
                float _2436 = mad(_2398.x, 2.0f, -1.0f);
                float _2439 = mad(_2398.z, 2.0f, -1.0f);
                float _2441 = _1088 * _2425;
                float _2446 = mad(_2403.y, 2.0f, -1.0f);
                float _2448 = mad(_2403.x, 2.0f, -1.0f);
                float _2452 = _2446 * _2446;
                float _2453 = mad(_2403.z, 2.0f, -1.0f);
                float _2454 = asfloat((0.0f < mad(_1082, _2412, mad(_1094, _2410, _2413))) ? 1065353216u : 0u);
                float _2460 = _2408 * _2408;
                float _2461 = 0.800000011920928955078125f * _2454;
                float _2463 = _2461;
                float _2464 = asfloat((0.0f < mad(_1082, _2424, mad(_1094, _2418, _2419))) ? 1065353216u : 0u);
                float _2470 = _2409 * _2409;
                float _2472 = 0.800000011920928955078125f * _2464;
                float _2474 = _2472;
                float _2476 = asfloat((0.0f < mad(_1082, _2434, mad(_1094, _2427, _2429))) ? 1065353216u : 0u);
                float _2480 = _2411 * _2411;
                float _2482 = asfloat((0.0f < mad(_1082, _2439, mad(_1094, _2436, _2441))) ? 1065353216u : 0u);
                float _2486 = 0.800000011920928955078125f * _2476;
                float _2488 = _2486;
                float _2492 = _2425 * _2425;
                float _2496 = 0.800000011920928955078125f * _2482;
                float _2498 = _2496;
                float _2504 = mad(_2498, _2425, mad(_2488, _2411, mad(_2474, _2409, mad(_2463, _2408, _2446))));
                float _2505 = 1.0f / mad(0.800000011920928955078125f, _2482, mad(0.800000011920928955078125f, _2476, mad(0.800000011920928955078125f, _2464, mad(0.800000011920928955078125f, _2454, 1.0f))));
                float _2508 = mad(_2498, _2436, mad(_2488, _2427, mad(_2474, _2418, mad(_2463, _2410, _2448))));
                float _2512 = mad(_2498, _2439, mad(_2488, _2434, mad(_2474, _2424, mad(_2463, _2412, _2453))));
                uint _2513 = (4294967295u != _2362) ? _2362 : _2361;
                float _2515 = _2504 * _2505;
                float _2517 = abs(_2505);
                float _2520 = _2515;
                float _2524 = _2508 * _2505;
                float _2528 = _2524;
                float _2529 = _2520 * _2520;
                float _2531 = _2512 * _2505;
                float _2535 = _2531;
                float _2537 = mad(_2498, sqrt(mad(_2439, _2439, mad(_2436, _2436, _2492))), mad(_2488, sqrt(mad(_2434, _2434, mad(_2427, _2427, _2480))), mad(_2474, sqrt(mad(_2424, _2424, mad(_2418, _2418, _2470))), mad(_2463, sqrt(mad(_2412, _2412, mad(_2410, _2410, _2460))), sqrt(mad(_2453, _2453, mad(_2448, _2448, _2452)))))));
                float _2539 = _2537 * _2505;
                float _2543 = _2539;
                float _2544 = rsqrt(mad(_2535, _2535, mad(_2528, _2528, _2529)));
                float _2545 = _2543 * _2520;
                float _2546 = abs(_2543);
                float _2550 = _2545;
                float _2551 = _2543 * _2528;
                float _2555 = _2551;
                float _2556 = _2543 * _2535;
                float _2560 = _2556;
                float _2561 = _2550 * _2544;
                float _2563 = abs(_2544);
                float _2566 = _2561;
                float _2567 = _2555 * _2544;
                float _2571 = _2567;
                float _2572 = _2560 * _2544;
                float _2576 = _2572;
                float _2577 = _2566 * _2566;
                float _2580 = sqrt(mad(_2576, _2576, mad(_2571, _2571, _2577)));
                uint _2706;
                uint _2707;
                uint _2708;
                uint _2709;
                uint _2710;
                if (1.0f > _2580)
                {
                    float2 _2590 = asfloat(uint2(_89, heap_ByteAddressBuffer(_556).Load(((((_555 + 80u) >> 2u) + 1u) << 2u))));
                    float _2591 = _2590.y;
                    float _2592 = 0.0500000007450580596923828125f * _2591;
                    float _2595 = _2592;
                    float _2596 = _379 * _2595;
                    float _2601 = _2596;
                    float _2602 = _2601 * _1156;
                    uint _2618;
                    if (_887)
                    {
                        _2618 = asuint(asfloat(uint2(_89, heap_ByteAddressBuffer(_82).Load(((((_81 + 224u) >> 2u) + 1u) << 2u)))).y);
                    }
                    else
                    {
                        _2618 = asuint(_2520);
                    }
                    uint _2621;
                    if (_887)
                    {
                        _2621 = _2618;
                    }
                    else
                    {
                        _2621 = asuint(_101.w);
                    }
                    float _2635 = asfloat(heap_ByteAddressBuffer(_82).Load((((_81 + 224u)) & 0xFFFFFFFCu)));
                    float _2636 = log2(_2580);
                    float _2638 = asfloat(_2621) - _2635;
                    float _2639 = mad(_2638, clamp(_2602, 0.0f, 1.0f), _2635);
                    float _2640 = _2639 * _2636;
                    float _2646 = exp2(_2640);
                    float _2648 = (-1.0f) + _2646;
                    float _2649 = mad(asfloat(uint4(_89, _89, _89, heap_ByteAddressBuffer(_82).Load(((((_81 + 208u) >> 2u) + 3u) << 2u)))).w, _2648, 1.0f);
                    uint _2700;
                    uint _2701;
                    uint _2702;
                    if (0.0f < _2649)
                    {
                        float _2651 = 1.0f / _2646;
                        float _2652 = _2566 * _2651;
                        float _2654 = abs(_2651);
                        float _2658 = (-0.0f) - _2566;
                        float _2660 = _2571 * _2651;
                        float _2665 = (-0.0f) - _2571;
                        float _2667 = _2576 * _2651;
                        float _2672 = (-0.0f) - _2576;
                        float _2674 = mad(mad(_2651, _2658, _1088), _2649, _2652);
                        float _2675 = mad(mad(_2651, _2665, _1094), _2649, _2660);
                        float _2676 = mad(mad(_2651, _2672, _1082), _2649, _2667);
                        float _2677 = _2674 * _2674;
                        float _2680 = rsqrt(mad(_2676, _2676, mad(_2675, _2675, _2677)));
                        float _2681 = _2680 * _2675;
                        float _2682 = abs(_2680);
                        float _2688 = _2674 * _2680;
                        float _2694 = _2676 * _2680;
                        _2700 = asuint(_2694);
                        _2701 = asuint(_2681);
                        _2702 = asuint(_2688);
                    }
                    else
                    {
                        _2700 = _1083;
                        _2701 = _1095;
                        _2702 = _1089;
                    }
                    float _2703 = 1.0f - _2649;
                    _2706 = _2700;
                    _2707 = asuint(_2646);
                    _2708 = _2701;
                    _2709 = _2702;
                    _2710 = asuint(clamp(_2703, 0.0f, 1.0f));
                }
                else
                {
                    _2706 = _1083;
                    _2707 = asuint(_2580);
                    _2708 = _1095;
                    _2709 = _1089;
                    _2710 = 3212836864u;
                }
                float _2712 = asfloat(_2710);
                float _2713 = _2712 * _2712;
                float _2714 = (-0.0f) - _2712;
                float _2715 = mad(_2714, _2712, 1.0f);
                float _2716 = asfloat(_2708);
                float _2717 = 2.094395160675048828125f * _2716;
                bool _2719 = _2716 == 0.0f;
                float _2720 = _2719 ? 0.0f : _2717;
                float _2721 = asfloat(_2706);
                float _2722 = _2721 * _2721;
                float _2723 = (-0.0f) - _2713;
                float _2724 = mad(_2723, _2712, 1.0f);
                float _2725 = _2715 + _2715;
                float _2727 = 0.48860251903533935546875f * _2724;
                float _2730 = _2727;
                float _2731 = asfloat(_2709);
                float _2732 = 2.094395160675048828125f * _2731;
                bool _2733 = _2731 == 0.0f;
                float _2734 = _2733 ? 0.0f : _2732;
                float _2735 = (-0.0f) - _2725;
                float _2736 = mad(3.0f, mad(_2723, _2713, 1.0f), _2735);
                float _2738 = 0.85808551311492919921875f * _2716;
                float _2740 = _2719 ? 0.0f : _2738;
                float _2741 = mad(_2722, 0.74312388896942138671875f, -0.24770796298980712890625f);
                float _2744 = 0.88622701168060302734375f * _2715;
                float _2747 = _2744;
                float _2748 = _2734 * _2730;
                float _2750 = abs(_2730);
                float _2753 = _2748;
                float _2754 = 2.094395160675048828125f * _2721;
                float _2756 = _2754;
                float _2757 = _2740 * _2721;
                float _2758 = abs(_2740);
                float _2759 = abs(_2721);
                float _2762 = _2757;
                float _2763 = _2740 * _2731;
                float _2764 = abs(_2731);
                float _2767 = _2763;
                float _2768 = _2756 * _2730;
                float _2772 = _2768;
                float _2773 = _2762 * _2736;
                float _2775 = abs(_2736);
                float _2778 = _2773;
                float _2779 = _2731 * _2731;
                float _2780 = _2720 * _2730;
                float _2784 = _2780;
                float _2785 = _2767 * _2736;
                float _2789 = _2785;
                float _2790 = (-0.0f) - _2779;
                float _2791 = mad(_2716, _2716, _2790);
                float _2792 = 0.429042756557464599609375f * _2791;
                float _2795 = _2792;
                float _2796 = _2795 * _2736;
                float _2800 = _2796;
                float _2801 = 0.85808551311492919921875f * _2731;
                float _2802 = _2733 ? 0.0f : _2801;
                float _2803 = _2802 * _2721;
                float _2807 = _2803;
                float _2808 = _2807 * _2736;
                float _2812 = _2808;
                float _2813 = _2741 * _2736;
                float _2817 = _2813;
                uint _2827 = table_lists.Load((((((_141 + 1056u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                bool _2828 = int(_2827) < int(0u);
                uint _2830 = _2827 << 4u;
                uint _2831 = min((_2828 ? 606783u : _2827), 999999u);
                uint _2839;
                uint _2841;
                uint _2843;
                uint _2845;
                uint _2834 = 0u;
                uint _2836 = _2360;
                uint _2838 = 0u;
                uint _2840 = 0u;
                uint _2842 = 0u;
                uint _2844 = 0u;
                float _2846;
                bool _2847;
                for (;;)
                {
                    _2846 = asfloat(_2836);
                    _2847 = 0.0f < _2846;
                    uint _3096;
                    uint _3097;
                    uint _3098;
                    uint _3099;
                    if (_2847)
                    {
                        uint _2851 = (_2834 == 3u) ? _2353 : ((_2834 == 2u) ? _2354 : _2356);
                        uint _5660;
                        uint _5661;
                        uint _5662;
                        uint _5663;
                        if (4294967295u != _2851)
                        {
                            uint _2853 = _2851 * 56u;
                            uint _2862;
                            if (_2828)
                            {
                                _2862 = _2830;
                            }
                            else
                            {
                                uint _2855 = min(_2827, 2097151u);
                                _2862 = view_shifts.Load(((_2855) << 2u));
                            }
                            uint _2863 = _2853 + _2862;
                            uint _2866 = ((_2863 < _2862) ? _2853 : _2863) >> 2u;
                            float4 _2879 = asfloat(heap_ByteAddressBuffer(_2831).Load4(((_2866) << 2u)));
                            uint _2881 = asuint(_2879.x);
                            uint _2883 = asuint(_2879.y);
                            uint _2885 = asuint(_2879.z);
                            uint _2887 = asuint(_2879.w);
                            uint _2888 = _2853 + 16u;
                            uint _2889 = _2888 + _2862;
                            uint _2892 = ((_2889 < _2862) ? _2888 : _2889) >> 2u;
                            float4 _2905 = asfloat(heap_ByteAddressBuffer(_2831).Load4(((_2892) << 2u)));
                            uint _2907 = asuint(_2905.x);
                            uint _2909 = asuint(_2905.y);
                            uint _2911 = asuint(_2905.z);
                            uint _2913 = asuint(_2905.w);
                            uint _2914 = _2853 + 32u;
                            uint _2915 = _2914 + _2862;
                            uint _2918 = ((_2915 < _2862) ? _2914 : _2915) >> 2u;
                            float4 _2931 = asfloat(heap_ByteAddressBuffer(_2831).Load4(((_2918) << 2u)));
                            uint _2933 = asuint(_2931.x);
                            uint _2935 = asuint(_2931.y);
                            uint _2937 = asuint(_2931.z);
                            uint _2939 = asuint(_2931.w);
                            uint _2940 = _2853 + 48u;
                            uint _2942 = _2940 + _2862;
                            uint _2945 = ((_2942 < _2862) ? _2940 : _2942) >> 2u;
                            float2 _2952 = asfloat(heap_ByteAddressBuffer(_2831).Load2(((_2945) << 2u)));
                            uint _2954 = asuint(_2952.x);
                            float _2958 = _2846 + asfloat(_2838);
                            float _3046 = mad(spvUnpackHalf2x16(_2954).x, _2817, mad(spvUnpackHalf2x16(_2937).x, _2789, mad(spvUnpackHalf2x16(_2933).x, _2812, mad(spvUnpackHalf2x16(_2913 >> 16u).x, _2800, mad(spvUnpackHalf2x16(_2911).x, _2778, mad(spvUnpackHalf2x16(_2907).x, _2772, mad(spvUnpackHalf2x16(_2885).x, _2753, mad(spvUnpackHalf2x16(_2883 >> 16u).x, _2784, mad(spvUnpackHalf2x16(_2881).x, _2747, 0.0f)))))))));
                            float _3051 = mad(spvUnpackHalf2x16(_2954 >> 16u).x, _2817, mad(spvUnpackHalf2x16(_2937 >> 16u).x, _2789, mad(spvUnpackHalf2x16(_2935 >> 16u).x, _2800, mad(spvUnpackHalf2x16(_2933 >> 16u).x, _2812, mad(spvUnpackHalf2x16(_2911 >> 16u).x, _2778, mad(spvUnpackHalf2x16(_2907 >> 16u).x, _2772, mad(spvUnpackHalf2x16(_2887 >> 16u).x, _2784, mad(spvUnpackHalf2x16(_2885 >> 16u).x, _2753, mad(spvUnpackHalf2x16(_2881 >> 16u).x, _2747, 0.0f)))))))));
                            float _3055 = mad(spvUnpackHalf2x16(asuint(_2952.y)).x, _2817, mad(spvUnpackHalf2x16(_2939 >> 16u).x, _2800, mad(spvUnpackHalf2x16(_2939).x, _2789, mad(spvUnpackHalf2x16(_2935).x, _2812, mad(spvUnpackHalf2x16(_2913).x, _2778, mad(spvUnpackHalf2x16(_2909 >> 16u).x, _2784, mad(spvUnpackHalf2x16(_2909).x, _2772, mad(spvUnpackHalf2x16(_2887).x, _2753, mad(spvUnpackHalf2x16(_2883).x, _2747, 0.0f)))))))));
                            float _3060 = ((asuint(_3046) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3046);
                            float _3065 = ((asuint(_3051) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3051);
                            float _3070 = ((asuint(_3055) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3055);
                            _5660 = asuint(_2958);
                            _5661 = asuint(mad(asfloat((1.0f < _3070) ? asuint(sqrt(_3070)) : asuint(_3070)), _2846, asfloat(_2840)));
                            _5662 = asuint(mad(asfloat((1.0f < _3065) ? asuint(sqrt(_3065)) : asuint(_3065)), _2846, asfloat(_2842)));
                            _5663 = asuint(mad(asfloat((1.0f < _3060) ? asuint(sqrt(_3060)) : asuint(_3060)), _2846, asfloat(_2844)));
                        }
                        else
                        {
                            _5660 = _2838;
                            _5661 = _2840;
                            _5662 = _2842;
                            _5663 = _2844;
                        }
                        _3096 = _5660;
                        _3097 = _5661;
                        _3098 = _5662;
                        _3099 = _5663;
                    }
                    else
                    {
                        _3096 = _2838;
                        _3097 = _2840;
                        _3098 = _2842;
                        _3099 = _2844;
                    }
                    uint _3100 = _2834 + 1u;
                    bool _3101 = _3100 == 2u;
                    bool _3102 = _3100 == 3u;
                    float _3105 = asfloat(_3102 ? _2357 : (_3101 ? _2358 : _2359));
                    if (0.0f < _3105)
                    {
                        uint _3108 = _3102 ? _2353 : (_3101 ? _2354 : _2355);
                        uint _5656;
                        uint _5657;
                        uint _5658;
                        uint _5659;
                        if (4294967295u != _3108)
                        {
                            uint _3110 = _3108 * 56u;
                            uint _3118;
                            if (_2828)
                            {
                                _3118 = _2830;
                            }
                            else
                            {
                                uint _3111 = min(_2827, 2097151u);
                                _3118 = view_shifts.Load(((_3111) << 2u));
                            }
                            uint _3119 = _3110 + _3118;
                            uint _3122 = ((_3119 < _3118) ? _3110 : _3119) >> 2u;
                            float4 _3135 = asfloat(heap_ByteAddressBuffer(_2831).Load4(((_3122) << 2u)));
                            uint _3137 = asuint(_3135.x);
                            uint _3139 = asuint(_3135.y);
                            uint _3141 = asuint(_3135.z);
                            uint _3143 = asuint(_3135.w);
                            uint _3144 = _3110 + 16u;
                            uint _3145 = _3144 + _3118;
                            uint _3148 = ((_3145 < _3118) ? _3144 : _3145) >> 2u;
                            float4 _3161 = asfloat(heap_ByteAddressBuffer(_2831).Load4(((_3148) << 2u)));
                            uint _3163 = asuint(_3161.x);
                            uint _3165 = asuint(_3161.y);
                            uint _3167 = asuint(_3161.z);
                            uint _3169 = asuint(_3161.w);
                            uint _3170 = _3110 + 32u;
                            uint _3171 = _3170 + _3118;
                            uint _3174 = ((_3171 < _3118) ? _3170 : _3171) >> 2u;
                            float4 _3187 = asfloat(heap_ByteAddressBuffer(_2831).Load4(((_3174) << 2u)));
                            uint _3189 = asuint(_3187.x);
                            uint _3191 = asuint(_3187.y);
                            uint _3193 = asuint(_3187.z);
                            uint _3195 = asuint(_3187.w);
                            uint _3196 = _3110 + 48u;
                            uint _3197 = _3196 + _3118;
                            uint _3200 = ((_3197 < _3118) ? _3196 : _3197) >> 2u;
                            float2 _3207 = asfloat(heap_ByteAddressBuffer(_2831).Load2(((_3200) << 2u)));
                            uint _3209 = asuint(_3207.x);
                            float _3213 = _3105 + asfloat(_3096);
                            float _3301 = mad(spvUnpackHalf2x16(_3209).x, _2817, mad(spvUnpackHalf2x16(_3193).x, _2789, mad(spvUnpackHalf2x16(_3189).x, _2812, mad(spvUnpackHalf2x16(_3169 >> 16u).x, _2800, mad(spvUnpackHalf2x16(_3167).x, _2778, mad(spvUnpackHalf2x16(_3163).x, _2772, mad(spvUnpackHalf2x16(_3141).x, _2753, mad(spvUnpackHalf2x16(_3139 >> 16u).x, _2784, mad(spvUnpackHalf2x16(_3137).x, _2747, 0.0f)))))))));
                            float _3306 = mad(spvUnpackHalf2x16(_3209 >> 16u).x, _2817, mad(spvUnpackHalf2x16(_3193 >> 16u).x, _2789, mad(spvUnpackHalf2x16(_3191 >> 16u).x, _2800, mad(spvUnpackHalf2x16(_3189 >> 16u).x, _2812, mad(spvUnpackHalf2x16(_3167 >> 16u).x, _2778, mad(spvUnpackHalf2x16(_3163 >> 16u).x, _2772, mad(spvUnpackHalf2x16(_3143 >> 16u).x, _2784, mad(spvUnpackHalf2x16(_3141 >> 16u).x, _2753, mad(spvUnpackHalf2x16(_3137 >> 16u).x, _2747, 0.0f)))))))));
                            float _3310 = mad(spvUnpackHalf2x16(asuint(_3207.y)).x, _2817, mad(spvUnpackHalf2x16(_3195 >> 16u).x, _2800, mad(spvUnpackHalf2x16(_3195).x, _2789, mad(spvUnpackHalf2x16(_3191).x, _2812, mad(spvUnpackHalf2x16(_3169).x, _2778, mad(spvUnpackHalf2x16(_3165 >> 16u).x, _2784, mad(spvUnpackHalf2x16(_3165).x, _2772, mad(spvUnpackHalf2x16(_3143).x, _2753, mad(spvUnpackHalf2x16(_3139).x, _2747, 0.0f)))))))));
                            float _3315 = ((asuint(_3301) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3301);
                            float _3320 = ((asuint(_3306) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3306);
                            float _3325 = ((asuint(_3310) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3310);
                            _5656 = asuint(_3213);
                            _5657 = asuint(mad(asfloat((1.0f < _3325) ? asuint(sqrt(_3325)) : asuint(_3325)), _3105, asfloat(_3097)));
                            _5658 = asuint(mad(asfloat((1.0f < _3320) ? asuint(sqrt(_3320)) : asuint(_3320)), _3105, asfloat(_3098)));
                            _5659 = asuint(mad(asfloat((1.0f < _3315) ? asuint(sqrt(_3315)) : asuint(_3315)), _3105, asfloat(_3099)));
                        }
                        else
                        {
                            _5656 = _3096;
                            _5657 = _3097;
                            _5658 = _3098;
                            _5659 = _3099;
                        }
                        _2839 = _5656;
                        _2841 = _5657;
                        _2843 = _5658;
                        _2845 = _5659;
                    }
                    else
                    {
                        _2839 = _3096;
                        _2841 = _3097;
                        _2843 = _3098;
                        _2845 = _3099;
                    }
                    uint _2835 = _2834 + 2u;
                    if (_2835 == 4u)
                    {
                        break;
                    }
                    else
                    {
                        _2834 = _2835;
                        _2836 = (_2835 == 3u) ? _2357 : _2358;
                        _2838 = _2839;
                        _2840 = _2841;
                        _2842 = _2843;
                        _2844 = _2845;
                        continue;
                    }
                }
                float _3353 = asfloat(_2839);
                bool _3354 = 0.0f < _3353;
                uint _3364 = table_lists.Load((((((_141 + 736u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                bool _3365 = int(_3364) < int(0u);
                uint _3367 = _3364 << 4u;
                uint _3368 = min((_3365 ? 606783u : _3364), 999999u);
                uint _3450;
                uint _3451;
                uint _3452;
                if (_3354)
                {
                    float _3371 = 1.0f / _3353;
                    uint _3379;
                    if (_3365)
                    {
                        _3379 = _3367;
                    }
                    else
                    {
                        uint _3372 = min(_3364, 2097151u);
                        _3379 = view_shifts.Load(((_3372) << 2u));
                    }
                    float _3383 = asfloat(heap_ByteAddressBuffer(_3368).Load(((_3379) & 0xFFFFFFFCu)));
                    float _3384 = asfloat(_2845);
                    float _3385 = _3384 * _3371;
                    float _3387 = abs(_3371);
                    float _3390 = _3385;
                    float _3392 = asfloat(_2843);
                    float _3393 = _3392 * _3371;
                    float _3397 = _3393;
                    float _3399 = asfloat(_2841);
                    float _3400 = _3399 * _3371;
                    float _3404 = _3400;
                    float _3406 = _3390 * _3390;
                    float _3409 = _3397 * _3397;
                    float _3411 = _3404 * _3404;
                    float _3415 = asfloat((1.0f < _3390) ? asuint(_3406) : asuint(_3390));
                    float _3416 = 0.3183098733425140380859375f * _3415;
                    float _3419 = _3416;
                    float _3422 = asfloat((1.0f < _3397) ? asuint(_3409) : asuint(_3397));
                    float _3423 = 0.3183098733425140380859375f * _3422;
                    float _3425 = _3423;
                    float _3427 = asfloat((1.0f < _3404) ? asuint(_3411) : asuint(_3404));
                    float _3428 = 0.3183098733425140380859375f * _3427;
                    float _3430 = _3428;
                    float _3431 = _3383 * _3419;
                    float _3432 = abs(_3383);
                    float _3438 = _3383 * _3425;
                    float _3444 = _3383 * _3430;
                    _3450 = asuint(_3431);
                    _3451 = asuint(_3438);
                    _3452 = asuint(_3444);
                }
                else
                {
                    _3450 = _2353;
                    _3451 = _2354;
                    _3452 = _2355;
                }
                uint _3704;
                uint _3705;
                uint _3706;
                if (_3354)
                {
                    _3704 = _3450;
                    _3705 = _3451;
                    _3706 = _3452;
                }
                else
                {
                    uint _3453 = _2513 * 56u;
                    uint _3461;
                    if (_2828)
                    {
                        _3461 = _2830;
                    }
                    else
                    {
                        uint _3454 = min(_2827, 2097151u);
                        _3461 = view_shifts.Load(((_3454) << 2u));
                    }
                    uint _3462 = _3453 + _3461;
                    uint _3465 = ((_3462 < _3461) ? _3453 : _3462) >> 2u;
                    float4 _3478 = asfloat(heap_ByteAddressBuffer(_2831).Load4(((_3465) << 2u)));
                    uint _3480 = asuint(_3478.x);
                    uint _3482 = asuint(_3478.y);
                    uint _3484 = asuint(_3478.z);
                    uint _3486 = asuint(_3478.w);
                    uint _3487 = _3453 + 16u;
                    uint _3488 = _3487 + _3461;
                    uint _3491 = ((_3488 < _3461) ? _3487 : _3488) >> 2u;
                    float4 _3504 = asfloat(heap_ByteAddressBuffer(_2831).Load4(((_3491) << 2u)));
                    uint _3506 = asuint(_3504.x);
                    uint _3508 = asuint(_3504.y);
                    uint _3510 = asuint(_3504.z);
                    uint _3512 = asuint(_3504.w);
                    uint _3513 = _3453 + 32u;
                    uint _3514 = _3513 + _3461;
                    uint _3517 = ((_3514 < _3461) ? _3513 : _3514) >> 2u;
                    float4 _3530 = asfloat(heap_ByteAddressBuffer(_2831).Load4(((_3517) << 2u)));
                    uint _3532 = asuint(_3530.x);
                    uint _3534 = asuint(_3530.y);
                    uint _3536 = asuint(_3530.z);
                    uint _3538 = asuint(_3530.w);
                    uint _3539 = _3453 + 48u;
                    uint _3540 = _3539 + _3461;
                    uint _3543 = ((_3540 < _3461) ? _3539 : _3540) >> 2u;
                    float2 _3550 = asfloat(heap_ByteAddressBuffer(_2831).Load2(((_3543) << 2u)));
                    uint _3552 = asuint(_3550.x);
                    uint _3562;
                    if (_3365)
                    {
                        _3562 = _3367;
                    }
                    else
                    {
                        uint _3555 = min(_3364, 2097151u);
                        _3562 = view_shifts.Load(((_3555) << 2u));
                    }
                    float _3566 = asfloat(heap_ByteAddressBuffer(_3368).Load(((_3562) & 0xFFFFFFFCu)));
                    float _3653 = mad(spvUnpackHalf2x16(_3552).x, _2817, mad(spvUnpackHalf2x16(_3536).x, _2789, mad(spvUnpackHalf2x16(_3532).x, _2812, mad(spvUnpackHalf2x16(_3512 >> 16u).x, _2800, mad(spvUnpackHalf2x16(_3510).x, _2778, mad(spvUnpackHalf2x16(_3506).x, _2772, mad(spvUnpackHalf2x16(_3484).x, _2753, mad(spvUnpackHalf2x16(_3482 >> 16u).x, _2784, mad(spvUnpackHalf2x16(_3480).x, _2747, 0.0f)))))))));
                    float _3658 = mad(spvUnpackHalf2x16(_3552 >> 16u).x, _2817, mad(spvUnpackHalf2x16(_3536 >> 16u).x, _2789, mad(spvUnpackHalf2x16(_3534 >> 16u).x, _2800, mad(spvUnpackHalf2x16(_3532 >> 16u).x, _2812, mad(spvUnpackHalf2x16(_3510 >> 16u).x, _2778, mad(spvUnpackHalf2x16(_3506 >> 16u).x, _2772, mad(spvUnpackHalf2x16(_3486 >> 16u).x, _2784, mad(spvUnpackHalf2x16(_3484 >> 16u).x, _2753, mad(spvUnpackHalf2x16(_3480 >> 16u).x, _2747, 0.0f)))))))));
                    float _3662 = mad(spvUnpackHalf2x16(asuint(_3550.y)).x, _2817, mad(spvUnpackHalf2x16(_3538 >> 16u).x, _2800, mad(spvUnpackHalf2x16(_3538).x, _2789, mad(spvUnpackHalf2x16(_3534).x, _2812, mad(spvUnpackHalf2x16(_3512).x, _2778, mad(spvUnpackHalf2x16(_3508 >> 16u).x, _2784, mad(spvUnpackHalf2x16(_3508).x, _2772, mad(spvUnpackHalf2x16(_3486).x, _2753, mad(spvUnpackHalf2x16(_3482).x, _2747, 0.0f)))))))));
                    float _3667 = ((asuint(_3653) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3653);
                    float _3671 = ((asuint(_3658) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3658);
                    float _3675 = ((asuint(_3662) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3662);
                    float _3676 = 0.3183098733425140380859375f * _3667;
                    float _3678 = _3676;
                    float _3679 = 0.3183098733425140380859375f * _3671;
                    float _3681 = _3679;
                    float _3682 = 0.3183098733425140380859375f * _3675;
                    float _3684 = _3682;
                    float _3685 = _3566 * _3678;
                    float _3686 = abs(_3566);
                    float _3692 = _3566 * _3681;
                    float _3698 = _3566 * _3684;
                    _3704 = asuint(_3685);
                    _3705 = asuint(_3692);
                    _3706 = asuint(_3698);
                }
                uint _3707 = 1860u + _658;
                float _3714 = asfloat(heap_ByteAddressBuffer(_648).Load(((((_3707 < _658) ? 1860u : _3707)) & 0xFFFFFFFCu)));
                uint _3717 = (_81 + 416u) >> 2u;
                float4 _3730 = asfloat(heap_ByteAddressBuffer(_82).Load4(((_3717) << 2u)));
                float _3747 = clamp(mad(_715, _3730.x, _3730.y), 0.0f, 1.0f);
                uint _3748 = 2016u + _658;
                uint _3752 = ((_3748 < _658) ? 2016u : _3748) >> 2u;
                float3 _3762 = asfloat(heap_ByteAddressBuffer(_648).Load3(((_3752) << 2u)));
                float _3766 = clamp(mad(_715, _3730.z, _3730.w), 0.0f, 1.0f) - _3747;
                float _3767 = mad(asfloat(uint3(_89, _89, heap_ByteAddressBuffer(_82).Load(((((_81 + 464u) >> 2u) + 2u) << 2u)))).z, _3766, _3747);
                float _3769 = _3767 * _948;
                float _3770 = abs(_3767);
                float _3774 = _3769;
                float _3776 = mad(_3762.x, _3774, asfloat(_3704));
                float _3779 = mad(_3762.y, _3774, asfloat(_3705));
                float _3782 = mad(_3762.z, _3774, asfloat(_3706));
                uint _4019;
                uint _4020;
                uint _4021;
                if (_3714 <= 0.0f)
                {
                    _4019 = asuint(_3776);
                    _4020 = asuint(_3779);
                    _4021 = asuint(_3782);
                }
                else
                {
                    uint _3786 = (_81 + 432u) >> 2u;
                    float2 _3793 = asfloat(heap_ByteAddressBuffer(_82).Load2(((_3786) << 2u)));
                    uint _3796 = 1868u + _658;
                    float _3803 = asfloat(heap_ByteAddressBuffer(_648).Load(((((_3796 < _658) ? 1868u : _3796)) & 0xFFFFFFFCu)));
                    float4 _3811 = asfloat(uint4(_89, _89, _89, heap_ByteAddressBuffer(_270).Load(((((_269 + 2208u) >> 2u) + 3u) << 2u))));
                    float _3812 = _3811.w;
                    uint _3815 = (_269 + 2224u) >> 2u;
                    float4 _3828 = asfloat(heap_ByteAddressBuffer(_270).Load4(((_3815) << 2u)));
                    uint _3833 = 1276u + _602;
                    uint _3837 = ((_3833 < _602) ? 1276u : _3833) >> 2u;
                    float3 _3847 = asfloat(heap_ByteAddressBuffer(_592).Load3(((_3837) << 2u)));
                    float _3848 = _3847.x;
                    float _3849 = _3847.y;
                    float _3850 = _3847.z;
                    float _3855 = log2(clamp(mad(_925, _3793.x, _3793.y), 0.0f, 1.0f));
                    float _3856 = _3803 * _3855;
                    float _3862 = exp2(_3856);
                    float _3863 = 1.0f - _3862;
                    float _3864 = clamp(_3863, 0.0f, 1.0f);
                    float _3865 = _3812 * _3864;
                    float _3871 = asfloat(_2707);
                    float _3872 = _3767 * _3871;
                    float _3876 = _3872;
                    float _3877 = 0.100000001490116119384765625f - _1082;
                    float4 _3895 = heap_Texture2D_float4(min(table_lists.Load((((((_141 + 2944u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_39, float2(mad(_3828.z, _720, _3828.x), mad(_3828.w, _718, _3828.y)), _3865);
                    uint _3902 = (_269 + 2256u) >> 2u;
                    float4 _3915 = asfloat(heap_ByteAddressBuffer(_270).Load4(((_3902) << 2u)));
                    float _3918 = _3915.z;
                    float _3919 = _3915.w;
                    uint _3922 = (_269 + 2880u) >> 2u;
                    float4 _3933 = asfloat(uint4(_89, heap_ByteAddressBuffer(_270).Load(((_3922 + 1u) << 2u)), heap_ByteAddressBuffer(_270).Load(((_3922 + 2u) << 2u)), heap_ByteAddressBuffer(_270).Load(((_3922 + 3u) << 2u))));
                    float _3937 = _3714 * _3876;
                    float _3942 = _3937;
                    float _3948 = 1.0f - _3877;
                    float _3950 = mad(clamp(_3948, 0.0f, 1.0f), _3862, clamp(((asuint(_3877) & 2147483647u) == 0u) ? _3877 : max(_3877, _3877), 0.0f, 1.0f));
                    float _3952 = mad(_3895.z, _3942, _3933.w);
                    float _3953 = mad(_3895.y, _3942, _3933.z);
                    float _3954 = mad(_3895.x, _3942, _3933.y);
                    float _3955 = _3850 * _3952;
                    float _3960 = _3955;
                    float _3961 = _3849 * _3953;
                    float _3966 = _3961;
                    float _3967 = _3848 * _3954;
                    float _3972 = _3967;
                    float _3973 = _3960 * _3950;
                    float _3975 = abs(_3950);
                    float _3979 = _3966 * _3950;
                    float _3984 = _3972 * _3950;
                    uint _4011;
                    if (_3918 == (-1.0f))
                    {
                        _4011 = 1065353216u;
                    }
                    else
                    {
                        float _3989 = _718 - _3915.y;
                        float _3990 = _720 - _3915.x;
                        float _3991 = 1.0f - _3919;
                        float _3992 = _3989 * _3989;
                        float _3995 = 1.0f / _3991;
                        float _3996 = (-0.0f) - _3919;
                        float _3997 = mad(_3918, sqrt(mad(_3990, _3990, _3992)), _3996);
                        float _3998 = _3997 * _3995;
                        float _4004 = clamp(_3998, 0.0f, 1.0f);
                        float _4005 = (-2.0f) * _4004;
                        float _4006 = _4005 + 3.0f;
                        float _4007 = _4004 * _4004;
                        _4011 = asuint(mad(_4007, _4006, 9.9999997473787516355514526367188e-05f));
                    }
                    float _4012 = asfloat(_4011);
                    _4019 = asuint(mad(_3984, _4012, _3776));
                    _4020 = asuint(mad(_3979, _4012, _3779));
                    _4021 = asuint(mad(_3973, _4012, _3782));
                }
                uint _4029;
                if (_3365)
                {
                    _4029 = _3367;
                }
                else
                {
                    uint _4022 = min(_3364, 2097151u);
                    _4029 = view_shifts.Load(((_4022) << 2u));
                }
                uint _4030 = 4u + _4029;
                float _4036 = asfloat(heap_ByteAddressBuffer(_3368).Load(((((_4030 < _4029) ? 4u : _4030)) & 0xFFFFFFFCu)));
                float _4037 = asfloat(_4019);
                float _4038 = _4037 * _1073;
                float _4043 = _4038;
                float _4044 = asfloat(_4020);
                float _4045 = _4044 * _1072;
                float _4050 = _4045;
                float _4051 = asfloat(_4021);
                float _4052 = _4051 * _1071;
                float _4057 = _4052;
                float _4059 = _4036 * _4043;
                float _4060 = abs(_4036);
                float _4064 = _4059;
                float _4066 = _4036 * _4050;
                float _4070 = _4066;
                float _4072 = _4036 * _4057;
                float _4076 = _4072;
                if (asuint(_500.w) == 0u)
                {
                    heap_RWTexture2D_float4(_212)[uint2(_171, _149)] = float4(_4064, _4070, _4076, 0.0f);
                }
                else
                {
                    float _4078 = min(_4064, 0.0f);
                    float _4087 = ((asuint(_4064) & 2147483647u) > 2139095040u) ? min(_4078, 65408.0f) : max(_4078, min(max(_4064, 0.0f), 65408.0f));
                    uint _4088 = asuint(_4087);
                    float _4089 = min(_4070, 0.0f);
                    float _4096 = ((asuint(_4070) & 2147483647u) > 2139095040u) ? min(_4089, 65408.0f) : max(_4089, min(max(_4070, 0.0f), 65408.0f));
                    uint _4097 = asuint(_4096);
                    float _4098 = min(_4076, 0.0f);
                    float _4105 = ((asuint(_4076) & 2147483647u) > 2139095040u) ? min(_4098, 65408.0f) : max(_4098, min(max(_4076, 0.0f), 65408.0f));
                    uint _4106 = asuint(_4105);
                    float _4115 = (((931135488u | _4088) & 2147483647u) == 0u) ? asfloat(931135488u & _4088) : max(1.52587890625e-05f, _4087);
                    uint _4117 = asuint(_4115);
                    float _4123 = (((_4117 | _4097) & 2147483647u) == 0u) ? asfloat(_4117 & _4097) : max(_4115, _4096);
                    uint _4124 = asuint(_4123);
                    uint _4135 = 2139095040u & (125845504u + asuint((((_4124 | _4106) & 2147483647u) == 0u) ? asfloat(_4124 & _4106) : max(_4123, _4105)));
                    float _4136 = asfloat(_4135);
                    float _4137 = _4136 + _4096;
                    float _4139 = _4136 + _4087;
                    float _4141 = _4136 + _4105;
                    heap_RWTexture2D_float4(min(table_lists.Load((((((_60 + 480u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_171, _149)] = asfloat((((asuint(_4141) << 18u) | ((_4135 << 4u) + 268435456u)) | (asuint(_4137) << 9u)) | (511u & asuint(_4139))).xxxx;
                }
                float _4176 = asfloat(heap_ByteAddressBuffer(_82).Load((((_81 + 128u)) & 0xFFFFFFFCu)));
                float _4177 = _2716 * _2580;
                float _4179 = abs(_2580);
                float _4183 = _2721 * _2580;
                uint4 _4217 = heap_Texture2D_uint4(min(table_lists.Load((((((_60 + 256u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_171, _149), 0u));
                uint _4219 = _4217.y;
                float _4221 = _2731 * _2580;
                float _4224 = _4221;
                float _4227 = _4224 * _1088;
                float _4232 = log2(mad(-0.0039215688593685626983642578125f, float(asuint(heap_Buffer_float4(min(table_lists.Load((((((_141 + 1472u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(_2513).y)), 1.0f));
                float _4234 = mad(_4183, _1082, mad(_4177, _1094, _4227));
                float _4237 = _4176 * _4232;
                float _4243 = 1.1764705181121826171875f * _4234;
                float _4247 = clamp(_4243, 0.0f, 1.0f);
                float _4250 = exp2(_4237);
                float _4251 = 7.0f * _4247;
                float _4257 = 15.0f * _4250;
                heap_RWTexture2D_float4(min(table_lists.Load((((((_60 + 352u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_171, _149)] = float4(asfloat((uint(_4257) | ((0.0f == asfloat(_2363)) ? 128u : 0u)) | (uint(_4251) << 4u)), 0.0f, 0.0f, 0.0f);
                bool _4281 = 0u == (4u & _4219);
                uint _4292 = min(table_lists.Load((((((_60 + 384u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                uint _4305 = min(table_lists.Load((((((_141 + 2528u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                uint _4310;
                if (_4281)
                {
                    heap_RWTexture2D_float4(_4292)[uint2(_171, _149)] = 0.0f.xxxx;
                    _4310 = 0u;
                }
                else
                {
                    _4310 = asuint(_4247);
                }
                if (!_4281)
                {
                    float _4311 = 0.0199999995529651641845703125f * _715;
                    float _4314 = _4311;
                    float _4316 = asfloat(_4310);
                    uint _4324 = 1092616192u | asuint(_4314);
                    float _4329 = ((_4324 & 2147483647u) == 0u) ? asfloat(_4324) : min(10.0f, _4314);
                    float _4330 = log2(clamp(((_4310 & 2147483647u) == 0u) ? _4316 : max(_4316, _4316), 0.0f, 1.0f));
                    float4 _4343 = heap_Texture2D_float4(min(table_lists.Load((((((_60 + 320u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_171, _149), 0u));
                    float _4345 = _4343.x;
                    float _4346 = _4343.y;
                    float _4347 = _4343.z;
                    float _4348 = _4343.w;
                    uint _4350 = (_2513 * 12u) + 8u;
                    uint _4358;
                    if (_1199)
                    {
                        _4358 = _1201;
                    }
                    else
                    {
                        uint _4351 = min(_1198, 2097151u);
                        _4358 = view_shifts.Load(((_4351) << 2u));
                    }
                    uint _4359 = _4350 + _4358;
                    uint _4366 = heap_ByteAddressBuffer(_1202).Load(((((_4359 < _4358) ? _4350 : _4359)) & 0xFFFFFFFCu));
                    float _4367 = 255.0f * _4345;
                    float _4370 = 255.0f * _4346;
                    float _4373 = 255.0f * _4347;
                    float _4386 = mad(0.007843137718737125396728515625f, float((_4366 >> 8u) & 255u), -1.0f);
                    float _4387 = mad(0.007843137718737125396728515625f, float(_4366 & 255u), -1.0f);
                    float _4388 = _4348 * _4348;
                    uint _4389 = asuint(_4388);
                    uint _4391 = (uint(_4370) << 8u) | uint(_4367);
                    float _4393 = _4386 * _4386;
                    float _4394 = mad(0.007843137718737125396728515625f, float((_4366 >> 16u) & 255u), -1.0f);
                    uint _4407 = 12u & 31u;
                    float _4414 = mad(0.0004884005174972116947174072265625f, float(4095u & _4391), -1.0f);
                    float _4415 = rsqrt(mad(_4394, _4394, mad(_4387, _4387, _4393)));
                    float _4416 = mad(0.0004884005174972116947174072265625f, float(spvBitfieldUExtract((uint(_4373) << 16u) | _4391, _4407, min((12u & 31u), (32u - _4407)))), -1.0f);
                    float _4418 = 1.0f - abs(_4414);
                    float _4421 = _4418 - abs(_4416);
                    float _4422 = _4394 * _4415;
                    float _4424 = abs(_4415);
                    float _4427 = _4422;
                    float _4428 = _4415 * _4386;
                    float _4432 = _4428;
                    float _4433 = _4415 * _4387;
                    float _4437 = _4433;
                    float _4438 = (-0.0f) - _4421;
                    float _4444 = clamp(((asuint(_4438) & 2147483647u) == 0u) ? _4438 : max(_4438, _4438), 0.0f, 1.0f);
                    float _4445 = (-0.0f) - _4444;
                    float _4448 = ((0.0f <= _4416) ? _4445 : _4444) + _4416;
                    float _4451 = ((0.0f <= _4414) ? _4445 : _4444) + _4414;
                    float _4452 = _4448 * _4448;
                    uint _4455 = (_81 + 224u) >> 2u;
                    float4 _4463 = asfloat(uint4(_89, _89, heap_ByteAddressBuffer(_82).Load(((_4455 + 2u) << 2u)), heap_ByteAddressBuffer(_82).Load(((_4455 + 3u) << 2u))));
                    float _4464 = _4463.z;
                    uint _4465 = asuint(_4464);
                    float _4466 = _4463.w;
                    float _4476 = asfloat((0.0f <= _4427) ? 1065353216u : 3212836864u);
                    float _4479 = 1.0f / mad(_4394, _4415, _4476);
                    float _4480 = rsqrt(mad(_4421, _4421, mad(_4451, _4451, _4452)));
                    float _4481 = _4432 * _4479;
                    float _4483 = abs(_4479);
                    float _4486 = _4481;
                    float _4487 = _4479 * _4437;
                    float _4488 = abs(_4437);
                    float _4492 = mad(asfloat(uint2(_89, heap_ByteAddressBuffer(_82).Load(((((_81 + 256u) >> 2u) + 1u) << 2u)))).y, (((981668463u | _4389) & 2147483647u) == 0u) ? asfloat(981668463u & _4389) : max(0.001000000047497451305389404296875f, _4388), -0.125f);
                    float _4495 = _4448 * _4480;
                    float _4497 = abs(_4480);
                    float _4500 = _4495;
                    float _4501 = _4451 * _4480;
                    float _4505 = _4501;
                    float _4506 = _4480 * _4421;
                    float _4510 = _4506;
                    float _4511 = _4476 * _4437;
                    float _4512 = abs(_4476);
                    float _4515 = _4511;
                    float _4516 = _4486 * _4437;
                    float _4520 = _4516;
                    float _4521 = _1051 * _4500;
                    float _4527 = (-0.0f) - _4476;
                    float _4533 = mad(_4487, _4515, -1.0f);
                    float _4534 = _4476 * _4520;
                    float _4535 = abs(_4520);
                    float _4543 = mad(_1047, _4510, mad(_1055, _4505, _4521)) * 2.0f;
                    float _4544 = log2(mad(8.0f, ((asuint(_4492) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4492), 1.0f));
                    float _4546 = (-0.0f) - _4543;
                    float _4547 = mad(_4505, _4546, _1055);
                    float _4548 = mad(_4500, _4546, _1051);
                    float _4549 = mad(_4510, _4546, _1047);
                    float _4550 = _4520 * _4547;
                    float _4551 = abs(_4547);
                    float _4555 = _4533 * _4547;
                    float _4560 = _4437 * _4547;
                    float _4567 = mad(_4432, _4549, mad(mad(_4486, _4432, _4527), _4548, _4550));
                    float _4569 = mad(_4515, _4549, mad(_4534, _4548, _4555));
                    float _4571 = mad(_4427, _4549, mad(_4432, _4548, _4560));
                    float _4572 = abs(_4569);
                    float _4573 = abs(_4567);
                    uint _4575 = asuint(_4572);
                    uint _4576 = asuint(_4573);
                    uint _4577 = _4575 | _4576;
                    bool _4579 = (_4577 & 2147483647u) == 0u;
                    float _4585 = _4579 ? asfloat(_4577) : min(_4572, _4573);
                    float _4587 = 1.0f - abs(_4571);
                    float _4591 = 5.4210108624275221700372640043497e-20f + (_4579 ? asfloat(_4575 & _4576) : max(_4572, _4573));
                    float _4593 = sqrt(_4587);
                    float _4594 = 1.0f / _4591;
                    float _4595 = _4585 * _4594;
                    float _4600 = _4595;
                    uint _4610 = 1073741824u | asuint(_4544);
                    float _4615 = ((_4610 & 2147483647u) == 0u) ? asfloat(_4610) : min(2.0f, _4544);
                    float _4618 = floor(_4615);
                    float _4620 = mad(mad(mad(mad(mad(_4600, -0.0251390971243381500244140625f, 0.0419038832187652587890625f), _4600, 0.08817707002162933349609375f), _4600, -0.2473337352275848388671875f), _4600, 0.006157201714813709259033203125f), _4600, 0.63622653484344482421875f);
                    uint _4623 = 1077936128u | asuint(_4618);
                    float _4628 = ((_4623 & 2147483647u) == 0u) ? asfloat(_4623) : min(3.0f, _4618);
                    float _4629 = (-0.0f) - _4620;
                    float _4636 = 1.0f + _4628;
                    bool _4639 = 0.0f > _4571;
                    uint _4641 = 1077936128u | asuint(_4636);
                    float _4645 = ((_4641 & 2147483647u) == 0u) ? asfloat(_4641) : min(3.0f, _4636);
                    float _4646 = asfloat((_4572 < _4573) ? asuint(mad(_4629, _4600, 0.9999959468841552734375f)) : asuint(mad(_4620, _4600, 4.0675854506844189018011093139648e-06f)));
                    float _4647 = (-0.0f) - _4646;
                    float _4648 = mad(_4593, _4647, _4593);
                    float _4650 = _4646 * _4593;
                    float _4660 = 1.0f - _4648;
                    uint _4675;
                    if (_645)
                    {
                        _4675 = _647;
                    }
                    else
                    {
                        uint _4668 = min(_644, 2097151u);
                        _4675 = view_shifts.Load(((_4668) << 2u));
                    }
                    uint _4676 = 1812u + _4675;
                    uint _4680 = ((_4676 < _4675) ? 1812u : _4676) >> 2u;
                    float2 _4687 = asfloat(heap_ByteAddressBuffer(_648).Load2(((_4680) << 2u)));
                    float _4688 = _4687.x;
                    float _4689 = _4687.y;
                    float _4694 = asfloat((_4639 ? asuint(mad(_4647, _4593, 1.0f)) : asuint(_4648)) ^ (2147483648u & asuint(_4569)));
                    float _4695 = asfloat((_4639 ? asuint(_4660) : asuint(_4650)) ^ (2147483648u & asuint(_4567)));
                    float _4696 = _4694 - _4695;
                    float _4697 = _4695 + _4694;
                    float _4698 = float(8u >> (uint(_4628) & 31u));
                    float _4699 = float(8u >> (uint(_4645) & 31u));
                    float _4702 = mad(_4696, 0.5f, 0.5f);
                    float _4703 = mad(_4697, 0.5f, 0.5f);
                    float _4705 = (-0.5f) + _4698;
                    float _4707 = (-0.5f) + _4699;
                    float _4709 = _4702 * _4699;
                    float _4710 = abs(_4702);
                    float _4711 = abs(_4699);
                    float _4714 = _4709;
                    float _4716 = _4703 * _4699;
                    float _4717 = abs(_4703);
                    float _4720 = _4716;
                    float _4722 = _4703 * _4698;
                    float _4723 = abs(_4698);
                    float _4726 = _4722;
                    float _4728 = _4702 * _4698;
                    float _4731 = _4728;
                    float _4735 = 1.0f / _4698;
                    float _4736 = 1.0f / _4699;
                    float _4737 = min(_4726, 0.5f);
                    bool _4745 = (asuint(_4705) & 2147483647u) > 2139095040u;
                    float _4747 = (((asuint(_4726) & 2147483647u) > 2139095040u) || _4745) ? min(_4737, _4705) : max(_4737, min(max(_4726, 0.5f), _4705));
                    float _4748 = min(_4731, 0.5f);
                    float _4756 = (((asuint(_4731) & 2147483647u) > 2139095040u) || _4745) ? min(_4748, _4705) : max(_4748, min(max(_4731, 0.5f), _4705));
                    float _4757 = min(_4720, 0.5f);
                    bool _4765 = (asuint(_4707) & 2147483647u) > 2139095040u;
                    float _4767 = (((asuint(_4720) & 2147483647u) > 2139095040u) || _4765) ? min(_4757, _4707) : max(_4757, min(max(_4720, 0.5f), _4707));
                    float _4768 = min(_4714, 0.5f);
                    float _4776 = (((asuint(_4714) & 2147483647u) > 2139095040u) || _4765) ? min(_4768, _4707) : max(_4768, min(max(_4714, 0.5f), _4707));
                    float _4777 = float(2040u & (_2513 << 3u));
                    float _4778 = 8.0f * _4747;
                    float _4781 = float(134217720u & (_2513 >> 5u));
                    float _4782 = 8.0f * _4756;
                    float _4785 = 8.0f * _4776;
                    float _4788 = 8.0f * _4767;
                    float _4791 = mad(_4778, _4735, _4777);
                    float _4792 = mad(_4782, _4735, _4781);
                    float _4793 = mad(_4785, _4736, _4781);
                    float _4794 = mad(_4788, _4736, _4777);
                    float _4795 = _4688 * _4791;
                    float _4796 = abs(_4688);
                    float _4801 = 1.44269502162933349609375f * _4329;
                    float _4803 = _4689 * _4792;
                    float _4804 = abs(_4689);
                    float _4809 = _4689 * _4793;
                    float _4814 = _4688 * _4794;
                    float _4821 = exp2(_4801);
                    float4 _4823 = heap_Texture2D_float4(_4305).SampleLevel(_38, float2(_4814, _4809), _4645);
                    float4 _4828 = heap_Texture2D_float4(_4305).SampleLevel(_38, float2(_4795, _4803), _4628);
                    float _4830 = _4828.x;
                    float _4831 = _4828.y;
                    float _4832 = _4828.z;
                    float _4833 = exp2(mad(-1.44269502162933349609375f, _4329, 0.0f));
                    float _4834 = _4821 + _4833;
                    float _4835 = _4821 - _4833;
                    float _4836 = 1.0f / _4834;
                    float _4837 = _4835 * _4836;
                    float _4838 = clamp(_4837, 0.0f, 1.0f);
                    float _4839 = _4838 * _4838;
                    float _4840 = _4466 * _4839;
                    float _4845 = _4840;
                    uint _4846 = asuint(_4845);
                    float _4853 = (((_4465 | _4846) & 2147483647u) == 0u) ? asfloat(_4465 & _4846) : max(_4464, _4845);
                    float _4854 = _4330 * _4853;
                    float _4860 = frac(_4615);
                    float _4862 = (_4860 >= 1.0f) ? 0.999999940395355224609375f : _4860;
                    float _4864 = exp2(_4854);
                    float _4865 = _4823.y - _4831;
                    float _4866 = _4823.x - _4830;
                    float _4867 = _4823.z - _4832;
                    float _4868 = mad(_4865, _4862, _4831);
                    float _4869 = mad(_4866, _4862, _4830);
                    float _4870 = mad(_4867, _4862, _4832);
                    float _4871 = _4868 * _4864;
                    float _4873 = abs(_4864);
                    float _4877 = _4869 * _4864;
                    float _4882 = _4870 * _4864;
                    heap_RWTexture2D_float4(_4292)[uint2(_171, _149)] = float4(_4877, _4871, _4882, 0.0f);
                }
                if (1u == (1u & (_4219 >> 3u)))
                {
                    float _4890 = _1051 * _1088;
                    uint _4903;
                    if (_645)
                    {
                        _4903 = _647;
                    }
                    else
                    {
                        uint _4896 = min(_644, 2097151u);
                        _4903 = view_shifts.Load(((_4896) << 2u));
                    }
                    uint _4904 = 1812u + _4903;
                    uint _4907 = ((_4904 < _4903) ? 1812u : _4904) >> 2u;
                    float2 _4914 = asfloat(heap_ByteAddressBuffer(_648).Load2(((_4907) << 2u)));
                    float _4915 = _4914.x;
                    float _4916 = _4914.y;
                    float _4920 = float(134217720u & (_2513 >> 5u));
                    uint _4922 = (_2513 * 12u) + 8u;
                    uint _4930;
                    if (_1199)
                    {
                        _4930 = _1201;
                    }
                    else
                    {
                        uint _4923 = min(_1198, 2097151u);
                        _4930 = view_shifts.Load(((_4923) << 2u));
                    }
                    uint _4931 = _4922 + _4930;
                    uint _4938 = heap_ByteAddressBuffer(_1202).Load(((((_4931 < _4930) ? _4922 : _4931)) & 0xFFFFFFFCu));
                    float _4940 = mad(_1047, _1082, mad(_1055, _1094, _4890)) * 2.0f;
                    float _4941 = float(2040u & (_2513 << 3u));
                    float _4942 = (-0.0f) - _4940;
                    float _4943 = mad(_4942, _1094, _1055);
                    float _4944 = mad(_4942, _1088, _1051);
                    float _4945 = mad(_4942, _1082, _1047);
                    float _4954 = mad(0.007843137718737125396728515625f, float((_4938 >> 8u) & 255u), -1.0f);
                    float _4955 = mad(0.007843137718737125396728515625f, float(_4938 & 255u), -1.0f);
                    float _4956 = mad(0.007843137718737125396728515625f, float((_4938 >> 16u) & 255u), -1.0f);
                    float _4957 = _4954 * _4954;
                    float _4960 = rsqrt(mad(_4956, _4956, mad(_4955, _4955, _4957)));
                    float _4961 = _4956 * _4960;
                    float _4963 = abs(_4960);
                    float _4966 = _4961;
                    float _4967 = _4960 * _4955;
                    float _4971 = _4967;
                    float _4972 = _4960 * _4954;
                    float _4976 = _4972;
                    float _4979 = asfloat((0.0f <= _4966) ? 1065353216u : 3212836864u);
                    float _4981 = _4979 * _4971;
                    float _4982 = abs(_4979);
                    float _4983 = abs(_4971);
                    float _4986 = _4981;
                    float _4987 = 1.0f / mad(_4956, _4960, _4979);
                    float _4988 = _4976 * _4987;
                    float _4990 = abs(_4987);
                    float _4993 = _4988;
                    float _4994 = _4987 * _4971;
                    float _4998 = _4993 * _4971;
                    float _5002 = _4998;
                    float _5003 = mad(_4994, _4986, -1.0f);
                    float _5004 = (-0.0f) - _4979;
                    float _5006 = _5002 * _4943;
                    float _5007 = abs(_5002);
                    float _5008 = abs(_4943);
                    float _5012 = _5003 * _4943;
                    float _5017 = _4979 * _5002;
                    float _5021 = _4971 * _4943;
                    float _5028 = mad(_4976, _4945, mad(mad(_4993, _4976, _5004), _4944, _5006));
                    float _5030 = mad(_4986, _4945, mad(_5017, _4944, _5012));
                    float _5032 = mad(_4966, _4945, mad(_4976, _4944, _5021));
                    float _5033 = abs(_5030);
                    float _5034 = abs(_5028);
                    uint _5036 = asuint(_5033);
                    uint _5037 = asuint(_5034);
                    uint _5038 = _5036 | _5037;
                    bool _5040 = (_5038 & 2147483647u) == 0u;
                    float _5046 = _5040 ? asfloat(_5038) : min(_5033, _5034);
                    float _5048 = 1.0f - abs(_5032);
                    bool _5049 = 0.0f > _5032;
                    float _5050 = 5.4210108624275221700372640043497e-20f + (_5040 ? asfloat(_5036 & _5037) : max(_5033, _5034));
                    float _5051 = sqrt(_5048);
                    float _5052 = 1.0f / _5050;
                    float _5053 = _5046 * _5052;
                    float _5058 = _5053;
                    float _5065 = mad(mad(mad(mad(mad(_5058, -0.0251390971243381500244140625f, 0.0419038832187652587890625f), _5058, 0.08817707002162933349609375f), _5058, -0.2473337352275848388671875f), _5058, 0.006157201714813709259033203125f), _5058, 0.63622653484344482421875f);
                    float _5068 = (-0.0f) - _5065;
                    float _5081 = asfloat((_5033 < _5034) ? asuint(mad(_5068, _5058, 0.9999959468841552734375f)) : asuint(mad(_5065, _5058, 4.0675854506844189018011093139648e-06f)));
                    float _5082 = (-0.0f) - _5081;
                    float _5083 = mad(_5051, _5082, _5051);
                    float _5085 = _5081 * _5051;
                    float _5094 = 1.0f - _5083;
                    float _5099 = mad(asfloat(uint2(_89, heap_ByteAddressBuffer(_82).Load(((((_81 + 256u) >> 2u) + 1u) << 2u)))).y, (((981668463u | _910) & 2147483647u) == 0u) ? asfloat(981668463u & _910) : max(0.001000000047497451305389404296875f, _909), -0.125f);
                    float _5106 = asfloat((_5049 ? asuint(_5094) : asuint(_5085)) ^ (2147483648u & asuint(_5028)));
                    float _5107 = asfloat((_5049 ? asuint(mad(_5082, _5051, 1.0f)) : asuint(_5083)) ^ (2147483648u & asuint(_5030)));
                    float _5108 = _5106 + _5107;
                    float _5109 = _5107 - _5106;
                    float _5110 = mad(_5108, 0.5f, 0.5f);
                    float _5111 = mad(_5109, 0.5f, 0.5f);
                    float _5113 = log2(mad(8.0f, ((asuint(_5099) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5099), 1.0f));
                    uint _5116 = 1073741824u | asuint(_5113);
                    float _5120 = ((_5116 & 2147483647u) == 0u) ? asfloat(_5116) : min(2.0f, _5113);
                    float _5121 = floor(_5120);
                    float _5123 = frac(_5120);
                    float _5125 = (_5123 >= 1.0f) ? 0.999999940395355224609375f : _5123;
                    uint _5127 = 1077936128u | asuint(_5121);
                    float _5131 = ((_5127 & 2147483647u) == 0u) ? asfloat(_5127) : min(3.0f, _5121);
                    float _5133 = 1.0f + _5131;
                    uint _5138 = 1077936128u | asuint(_5133);
                    float _5142 = ((_5138 & 2147483647u) == 0u) ? asfloat(_5138) : min(3.0f, _5133);
                    float _5143 = float(8u >> (uint(_5131) & 31u));
                    float _5144 = _5110 * _5143;
                    float _5145 = abs(_5110);
                    float _5146 = abs(_5143);
                    float _5149 = _5144;
                    float _5151 = (-0.5f) + _5143;
                    float _5153 = 1.0f / _5143;
                    float _5154 = _5111 * _5143;
                    float _5155 = abs(_5111);
                    float _5158 = _5154;
                    float _5160 = min(_5149, 0.5f);
                    bool _5168 = (asuint(_5151) & 2147483647u) > 2139095040u;
                    float _5170 = (((asuint(_5149) & 2147483647u) > 2139095040u) || _5168) ? min(_5160, _5151) : max(_5160, min(max(_5149, 0.5f), _5151));
                    float _5171 = min(_5158, 0.5f);
                    float _5179 = (((asuint(_5158) & 2147483647u) > 2139095040u) || _5168) ? min(_5171, _5151) : max(_5171, min(max(_5158, 0.5f), _5151));
                    float _5180 = 8.0f * _5170;
                    float _5183 = 8.0f * _5179;
                    float _5186 = mad(_5180, _5153, _4941);
                    float _5187 = mad(_5183, _5153, _4920);
                    float _5188 = _4915 * _5186;
                    float _5189 = abs(_4915);
                    float _5195 = _4916 * _5187;
                    float _5196 = abs(_4916);
                    float4 _5204 = heap_Texture2D_float4(_4305).SampleLevel(_38, float2(_5188, _5195), _5131);
                    float _5206 = _5204.x;
                    float _5207 = _5204.y;
                    float _5208 = _5204.z;
                    float _5209 = float(8u >> (uint(_5142) & 31u));
                    float _5210 = _5111 * _5209;
                    float _5211 = abs(_5209);
                    float _5214 = _5210;
                    float _5216 = (-0.5f) + _5209;
                    float _5218 = _5110 * _5209;
                    float _5221 = _5218;
                    float _5223 = 1.0f / _5209;
                    float _5224 = min(_5214, 0.5f);
                    bool _5232 = (asuint(_5216) & 2147483647u) > 2139095040u;
                    float _5234 = (((asuint(_5214) & 2147483647u) > 2139095040u) || _5232) ? min(_5224, _5216) : max(_5224, min(max(_5214, 0.5f), _5216));
                    float _5235 = min(_5221, 0.5f);
                    float _5243 = (((asuint(_5221) & 2147483647u) > 2139095040u) || _5232) ? min(_5235, _5216) : max(_5235, min(max(_5221, 0.5f), _5216));
                    float _5244 = 8.0f * _5234;
                    float _5247 = 8.0f * _5243;
                    float _5250 = mad(_5244, _5223, _4920);
                    float _5251 = mad(_5247, _5223, _4941);
                    float _5252 = _4916 * _5250;
                    float _5257 = _4915 * _5251;
                    float4 _5262 = heap_Texture2D_float4(_4305).SampleLevel(_38, float2(_5257, _5252), _5142);
                    float _5267 = _5262.y - _5207;
                    float _5268 = _5262.x - _5206;
                    float _5270 = _5262.z - _5208;
                    heap_RWTexture2D_float4(min(table_lists.Load((((((_60 + 416u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_171, _149)] = float4(mad(_5268, _5125, _5206), mad(_5267, _5125, _5207), mad(_5270, _5125, _5208), 0.0f);
                }
                uint _5288 = 1u & (_171 | _149);
                uint _5654;
                uint _5655;
                if (0u == _5288)
                {
                    uint _5290 = _2513 * 12u;
                    uint _5298;
                    if (_1199)
                    {
                        _5298 = _1201;
                    }
                    else
                    {
                        uint _5291 = min(_1198, 2097151u);
                        _5298 = view_shifts.Load(((_5291) << 2u));
                    }
                    uint _5299 = _5290 + _5298;
                    uint _5302 = ((_5299 < _5298) ? _5290 : _5299) >> 2u;
                    float2 _5309 = asfloat(heap_ByteAddressBuffer(_1202).Load2(((_5302) << 2u)));
                    uint _5311 = asuint(_5309.x);
                    float4 _5319 = asfloat(uint4(_89, _89, _89, heap_ByteAddressBuffer(_270).Load(((((_269 + 2752u) >> 2u) + 3u) << 2u))));
                    float _5320 = _5319.w;
                    uint _5335 = asuint(heap_Buffer_float4(min(table_lists.Load(((min(((_60 >> 5u) << 2u), 2147483584u)) & 0xFFFFFFFCu)), 999999u)).Load(_2513).x);
                    float _5336 = 1.0f / _5320;
                    uint _5339 = 13u & 31u;
                    float _5345 = 0.5f + float(8191u & _5311);
                    float _5346 = 0.5f + float(spvBitfieldUExtract(_5311, _5339, min((13u & 31u), (32u - _5339))));
                    uint _5352 = 6u & 31u;
                    uint _5357 = 11u & 31u;
                    float _5362 = float(63u & _5335);
                    float _5364 = float(spvBitfieldUExtract(_5335, _5357, min((5u & 31u), (32u - _5357))) & 255u);
                    float _5367 = float(spvBitfieldUExtract(_5335, _5352, min((5u & 31u), (32u - _5352))) & 255u);
                    float _5368 = 0.01587301678955554962158203125f * _5362;
                    float _5374 = (-0.0f) - mad(_441, mad(_461, _5345, -1.0f), mad(mad(_454, _5346, 1.0f), _442, _443));
                    float _5376 = 0.0322580635547637939453125f * _5367;
                    float _5380 = clamp(_5376, 0.0f, 1.0f);
                    float _5381 = 0.0322580635547637939453125f * _5364;
                    float _5384 = clamp(_5381, 0.0f, 1.0f);
                    float _5385 = mad(_5320, clamp(_5368, 0.0f, 1.0f), mad(_5374, _5309.y, _1070));
                    float _5386 = 31.0f * _5380;
                    float _5390 = 31.0f * _5384;
                    float _5393 = _5385 * _5336;
                    float _5399 = clamp(_5393, 0.0f, 1.0f);
                    float _5402 = 63.0f * _5399;
                    uint _5410 = ((uint(_5386) << 6u) | uint(_5402)) | (uint(_5390) << 11u);
                    heap_RWTexture2D_float4(min(table_lists.Load((((((_60 + 512u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_2364 >> 1u, _2366 >> 1u)] = asfloat(_5410).xxxx;
                    _5654 = _5410;
                    _5655 = _5410;
                }
                else
                {
                    _5654 = _5288;
                    _5655 = _149;
                }
                _5427 = _5654;
                _5428 = _5655;
            }
            else
            {
                _5427 = _171;
                _5428 = _149;
            }
            if (!_313)
            {
                if (asuint(asfloat(uint4(_89, _89, _89, heap_ByteAddressBuffer(_82).Load(((((_81 + 32u) >> 2u) + 3u) << 2u)))).w) == 0u)
                {
                    heap_RWTexture2D_float4(_212)[uint2(_5427, _5428)] = 0.0f.xxxx;
                }
                else
                {
                    heap_RWTexture2D_float4(min(table_lists.Load((((((_60 + 480u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_5427, _5428)] = 0.0f.xxxx;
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
