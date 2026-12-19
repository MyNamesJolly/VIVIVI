// 982f3cccd5c04294.compute.hlsl (Wave 14A native HLSL rebuild, mode=full)
// Restored via dxil-spirv + spirv-cross SM 6.6; bindings: ResourceDescriptorHeap + raw t252/t253.
// Optimizations: coalesced_loads=41, precise_removed=812, legacy_mul_removed=388, simp={'asuint_asfloat': 58, 't252_clamp': 42, 'byte_addr_mask': 13, 'double_clamp': 0, 'unmask_aligned': 0, 't253_clamp': 0}.

static uint _451;

static const uint _55[154] = { 3212902400u, 108u, 0u, 0u, 1u, 0u, 1u, 1u, 0u, 1u, 4294967295u, 4294967294u, 1u, 4294967294u, 4294967294u, 4294967295u, 4294967295u, 4294967295u, 0u, 4294967295u, 1u, 4294967295u, 2u, 4294967295u, 4294967295u, 0u, 0u, 0u, 1u, 0u, 4294967294u, 1u, 4294967295u, 1u, 0u, 1u, 1u, 1u, 2u, 1u, 4294967295u, 2u, 1u, 2u, 4294967294u, 4294967294u, 0u, 4294967294u, 2u, 4294967294u, 4294967295u, 4294967295u, 0u, 4294967295u, 1u, 4294967295u, 4294967294u, 0u, 4294967295u, 0u, 0u, 0u, 1u, 0u, 2u, 0u, 4294967295u, 1u, 0u, 1u, 1u, 1u, 4294967294u, 2u, 0u, 2u, 2u, 2u, 4294967294u, 4294967294u, 0u, 4294967294u, 2u, 4294967294u, 4294967294u, 0u, 2u, 0u, 4294967294u, 2u, 0u, 2u, 2u, 2u, 4294967295u, 4294967294u, 1u, 4294967294u, 4294967294u, 4294967295u, 2u, 4294967295u, 4294967294u, 1u, 2u, 1u, 4294967295u, 2u, 1u, 2u, 3212902400u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u };

cbuffer _37_39 : register(b0, space0)
{
    float4 _39_m0[2] : packoffset(c0);
};







ByteAddressBuffer table_lists : register(t252, space1);
ByteAddressBuffer view_shifts : register(t253, space1);

Buffer<float4> heap_Buffer_float4(uint i) { Buffer<float4> r = ResourceDescriptorHeap[i]; return r; }
ByteAddressBuffer heap_ByteAddressBuffer(uint i) { ByteAddressBuffer r = ResourceDescriptorHeap[i]; return r; }
RWTexture2D<float4> heap_RWTexture2D_float4(uint i) { RWTexture2D<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture1D<float4> heap_Texture1D_float4(uint i) { Texture1D<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture2DArray<float4> heap_Texture2DArray_float4(uint i) { Texture2DArray<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture2D<float4> heap_Texture2D_float4(uint i) { Texture2D<float4> r = ResourceDescriptorHeap[i]; return r; }

SamplerState _42 : register(s0, space0);
SamplerState _43 : register(s1, space0);
SamplerState _44 : register(s2, space0);
SamplerState _45 : register(s3, space0);

static uint3 gl_WorkGroupID;
static uint3 gl_LocalInvocationID;
struct SPIRV_Cross_Input
{
    uint3 gl_WorkGroupID : SV_GroupID;
    uint3 gl_LocalInvocationID : SV_GroupThreadID;
};

groupshared uint _61[512];

uint ByteAddressMask(uint index, uint stride)
{
    return index & (4294967295u / stride);
}

void comp_main()
{
    uint4 _72 = asuint(_39_m0[1u]);
    uint _80 = _72.y;
    uint _81 = _72.x;
    uint _95 = table_lists.Load((((((_81 + 3232u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _97 = int(_95) < int(0u);
    uint _102 = _97 ? (_95 << 4u) : 0u;
    uint _103 = min((_97 ? 606783u : _95), 999999u);
    uint _109 = (_102 + 432u) >> 2u;
    float4 _123 = asfloat(heap_ByteAddressBuffer(_103).Load4(((_109) << 2u)));
    float _124 = _123.x;
    float _125 = _123.y;
    float _126 = _123.z;
    float _127 = _123.w;
    uint _130 = (_102 + 2960u) >> 2u;
    float2 _139 = asfloat(heap_ByteAddressBuffer(_103).Load2(((_130) << 2u)));
    uint _163 = WaveReadLaneFirst(asuint(heap_Buffer_float4(min(table_lists.Load((((((_80 + 32u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load((asuint(_139.y) * asuint(_139.x)) + (gl_WorkGroupID.x + _72.w)).x));
    uint _164 = _163 & 65535u;
    uint _166 = _163 >> 16u;
    uint _169 = (_164 << 3u) + gl_LocalInvocationID.y;
    uint _171 = (_166 << 3u) + gl_LocalInvocationID.x;
    uint _174 = _169 >> 1u;
    uint _175 = _171 >> 1u;
    uint _177 = ((_169 << 1u) & 2u) | (1u & _171);
    uint _188 = min(table_lists.Load((((((_80 + 320u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
    uint _195 = _177 << 3u;
    uint _200 = ((_195 + 16032u) - 16024u) >> 2u;
    uint _206 = _55[(_200 > 153u) ? 153u : _200];
    uint _210 = ((_195 + 16036u) - 16024u) >> 2u;
    uint _214 = _55[(_210 > 153u) ? 153u : _210];
    uint _215 = uint(heap_Texture2D_float4(_188).Load(int3(uint2(_175, _174), 0u)).x);
    uint _217 = (_169 & 4294967294u) + _214;
    uint _219 = (_171 & 4294967294u) + _206;
    float _220 = float(int(_217));
    float4 _234 = heap_Texture2D_float4(min(table_lists.Load((((((_80 + 480u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_219, _217), 0u));
    float _236 = _234.x;
    uint _247 = table_lists.Load((((((_80 + 64u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _248 = int(_247) < int(0u);
    uint _251 = min((_248 ? 606783u : _247), 999999u);
    uint _270;
    if (_248)
    {
        _270 = _247 << 4u;
    }
    else
    {
        uint _255 = min(_247, 2097151u);
        _270 = view_shifts.Load(((_255) << 2u));
    }
    uint _271 = 16u + _270;
    uint _274 = ((_271 < _270) ? 16u : _271) >> 2u;
    float3 _285 = asfloat(heap_ByteAddressBuffer(_251).Load3(((_274) << 2u)));
    uint _289 = 28u + _270;
    uint _293 = ((_289 < _270) ? 28u : _289) >> 2u;
    float3 _303 = asfloat(heap_ByteAddressBuffer(_251).Load3(((_293) << 2u)));
    float _307 = float(int(_219));
    float _308 = 0.5f + _220;
    uint _310 = 40u + _270;
    uint _314 = ((_310 < _270) ? 40u : _310) >> 2u;
    float3 _324 = asfloat(heap_ByteAddressBuffer(_251).Load3(((_314) << 2u)));
    float _328 = _125 * _308;
    float _334 = _328;
    float _335 = 0.5f + _307;
    float _336 = _124 * _335;
    float _341 = _336;
    float _342 = mad(_334, -2.0f, 1.0f);
    float _345 = mad(_341, 2.0f, -1.0f);
    uint _350 = 56u + _270;
    bool _352 = _350 < _270;
    float _357 = asfloat(heap_ByteAddressBuffer(_251).Load((((_352 ? 56u : _350)) & 0xFFFFFFFCu)));
    float _359 = mad(_285.x, _345, mad(_342, _285.y, _285.z));
    float _361 = mad(_303.x, _345, mad(_342, _303.y, _303.z));
    uint _364 = (gl_LocalInvocationID.y << 3u) + gl_LocalInvocationID.x;
    float _365 = mad(_324.x, _345, mad(_342, _324.y, _324.z));
    float _367 = _361 * _361;
    float _369 = mad(_365, _365, mad(_359, _359, _367));
    uint _370 = asuint(_369);
    float _371 = rsqrt(_369);
    float _372 = _371 * _365;
    float _373 = abs(_371);
    float _377 = _372;
    float _379 = _371 * _361;
    float _383 = _379;
    float _385 = _371 * _359;
    float _389 = _385;
    bool _391 = 64u > _364;
    uint _401 = table_lists.Load((((((_81 + 192u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _402 = int(_401) < int(0u);
    uint _404 = _401 << 4u;
    uint _405 = min((_402 ? 606783u : _401), 999999u);
    uint _418 = min(table_lists.Load((((((_80 + 288u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
    if (_391)
    {
        uint _450 = (_102 + 448u) >> 2u;
        float4 _459 = asfloat(uint4(_451, _451, heap_ByteAddressBuffer(_103).Load(((_450 + 2u) << 2u)), heap_ByteAddressBuffer(_103).Load(((_450 + 3u) << 2u))));
        float _460 = _459.z;
        float _461 = _459.w;
        uint _464 = (_164 << 2u) + 4294967294u;
        uint _465 = (_166 << 2u) + 4294967294u;
        uint _476 = min(table_lists.Load((((((_80 + 384u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
        uint _489 = min(table_lists.Load((((((_80 + 96u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
        uint _499;
        uint _492 = 0u;
        bool _494 = _391;
        uint _496 = _364;
        uint _498 = _370;
        uint _500;
        uint _502;
        uint _503;
        uint _504;
        bool _506;
        for (;;)
        {
            _500 = 7u & _496;
            _502 = _496 >> 3u;
            _503 = _465 + _500;
            _504 = _464 + _502;
            _506 = int(4294967295u) < int(_503 | _504);
            uint _610;
            uint _611;
            uint _612;
            if (_506)
            {
                bool _511 = (_460 > float(int(_503))) && (_461 > float(int(_504)));
                uint _584;
                if (_511)
                {
                    float4 _512 = heap_Texture2D_float4(_188).Load(int3(uint2(_503, _504), 0u));
                    float4 _518 = heap_Texture2D_float4(_476).Load(int3(uint2(_503, _504), 0u));
                    float _520 = _518.x;
                    float _521 = _518.y;
                    float _522 = _518.z;
                    float4 _523 = heap_Texture2D_float4(_489).Load(int3(uint2(_503, _504), 0u));
                    uint _538;
                    if (_402)
                    {
                        _538 = _404;
                    }
                    else
                    {
                        uint _531 = min(_401, 2097151u);
                        _538 = view_shifts.Load(((_531) << 2u));
                    }
                    float _542 = asfloat(heap_ByteAddressBuffer(_405).Load(((_538) & 0xFFFFFFFCu)));
                    uint _543 = _500 << 3u;
                    float _544 = _542 * _521;
                    float _545 = abs(_542);
                    float _551 = _542 * _522;
                    uint _558 = (_502 + _543) << 4u;
                    float _559 = _542 * _520;
                    uint _567 = (1024u + _558) >> 2u;
                    _61[_567 + 2u] = asuint(_551);
                    _61[_567 + 3u] = asuint(_512.x);
                    _61[_567] = asuint(_559);
                    _61[_567 + 1u] = asuint(_544);
                    uint _576 = _558 >> 2u;
                    _61[_576 + 2u] = asuint(_523.z);
                    _61[_576 + 3u] = asuint(_512.y);
                    _61[_576] = asuint(_523.x);
                    _61[_576 + 1u] = asuint(_523.y);
                    _584 = _543;
                }
                else
                {
                    _584 = _498;
                }
                bool _585 = !_511;
                uint _590 = _585 ? ((_502 + (_585 ? (_500 << 3u) : _500)) << 4u) : _502;
                uint _591 = _585 ? 0u : _500;
                uint _593 = _585 ? (1024u + _590) : _584;
                uint _594 = _590 >> 2u;
                if (!_511)
                {
                    _61[_594 + 2u] = _591;
                    _61[_594 + 3u] = _591;
                }
                uint _599 = _593 >> 2u;
                if (!_511)
                {
                    _61[_599 + 2u] = _591;
                    _61[_599 + 3u] = _591;
                }
                if (!_511)
                {
                    _61[_599] = _591;
                    _61[_599 + 1u] = _591;
                }
                uint _7948;
                uint _7949;
                uint _7950;
                if (_511)
                {
                    _7948 = _590;
                    _7949 = _591;
                    _7950 = _593;
                }
                else
                {
                    _61[_594] = _591;
                    _61[_594 + 1u] = _591;
                    _7948 = _590;
                    _7949 = _591;
                    _7950 = _593;
                }
                _610 = _7948;
                _611 = _7949;
                _612 = _7950;
            }
            else
            {
                _610 = _502;
                _611 = _500;
                _612 = _498;
            }
            bool _613 = !_506;
            uint _618 = _613 ? ((_610 + (_613 ? (_611 << 3u) : _611)) << 4u) : _610;
            uint _619 = _613 ? 0u : _611;
            _499 = _613 ? (1024u + _618) : _612;
            uint _621 = _618 >> 2u;
            if (!_506)
            {
                _61[_621 + 2u] = _619;
                _61[_621 + 3u] = _619;
            }
            uint _626 = _499 >> 2u;
            if (!_506)
            {
                _61[_626 + 2u] = _619;
                _61[_626 + 3u] = _619;
            }
            if (!_506)
            {
                _61[_626] = _619;
                _61[_626 + 1u] = _619;
            }
            if (!_506)
            {
                _61[_621] = _619;
                _61[_621 + 1u] = _619;
            }
            bool _495 = _494 && (!(4294967232u > _496));
            uint _493 = _492 + 1u;
            if (_495 && (_493 < 4096u))
            {
                _492 = _493;
                _494 = _495;
                _496 = 64u + _496;
                _498 = _499;
                continue;
            }
            else
            {
                break;
            }
        }
    }
    AllMemoryBarrierWithGroupSync();
    uint _652 = (_102 + 448u) >> 2u;
    float4 _660 = asfloat(uint4(_451, _451, heap_ByteAddressBuffer(_103).Load(((_652 + 2u) << 2u)), heap_ByteAddressBuffer(_103).Load(((_652 + 3u) << 2u))));
    float _661 = _660.z;
    float _662 = _660.w;
    uint _665 = (_102 + 1264u) >> 2u;
    float4 _673 = asfloat(uint4(_451, _451, heap_ByteAddressBuffer(_103).Load(((_665 + 2u) << 2u)), heap_ByteAddressBuffer(_103).Load(((_665 + 3u) << 2u))));
    float _674 = _673.z;
    float _675 = _673.w;
    bool _676 = !(_357 < _236);
    uint _678 = uint(int(gl_LocalInvocationID.x + (gl_LocalInvocationID.x >> 31u)) >> int(1u));
    uint _682 = uint(int(gl_LocalInvocationID.y + (gl_LocalInvocationID.y >> 31u)) >> int(1u));
    uint _683 = WaveReadLaneFirst(uint(asfloat(heap_ByteAddressBuffer(_103).Load((((_102 + 384u)) & 0xFFFFFFFCu)))));
    uint _684 = _683 & 1u;
    bool _685 = _177 == _215;
    uint _686 = _684 << 3u;
    uint _687 = _684 * 17u;
    uint _690;
    uint _695;
    bool _693;
    uint _697;
    uint _699;
    uint _701;
    uint _703;
    uint _705;
    uint _707;
    uint _709;
    uint _711;
    uint _713;
    uint _715;
    uint _717;
    uint _719;
    uint _721;
    uint _723;
    uint _725;
    uint _727;
    uint _729;
    uint _731;
    uint _733;
    uint _735;
    uint _737;
    uint _739;
    uint _741;
    uint _743;
    uint _745;
    uint _747;
    uint _749;
    uint _751;
    uint _753;
    uint _755;
    uint _1523;
    uint _1524;
    uint _1525;
    uint _1526;
    uint _1527;
    uint _1528;
    uint _1529;
    uint _1530;
    uint _1531;
    uint _1532;
    uint _1533;
    uint _1534;
    uint _1535;
    uint _1536;
    uint _1537;
    uint _1538;
    uint _1539;
    uint _1540;
    uint _1541;
    uint _1542;
    uint _1543;
    uint _1544;
    uint _1545;
    uint _1546;
    uint _1547;
    uint _1548;
    uint _1549;
    uint _1550;
    bool _7827;
    uint _689 = 0u;
    bool _691 = true;
    uint _694 = 0u;
    uint _696 = 0u;
    uint _698 = 0u;
    uint _700 = 0u;
    uint _702 = 0u;
    uint _704 = 0u;
    uint _706 = 0u;
    uint _708 = 0u;
    uint _710 = 0u;
    uint _712 = 0u;
    uint _714 = 0u;
    uint _716 = 0u;
    uint _718 = 0u;
    uint _720 = 0u;
    uint _722 = 0u;
    uint _724 = 0u;
    uint _726 = 0u;
    uint _728 = 0u;
    uint _730 = 0u;
    uint _732 = 0u;
    uint _734 = 0u;
    uint _736 = 0u;
    uint _738 = 0u;
    uint _740 = 0u;
    uint _742 = 0u;
    uint _744 = 0u;
    uint _746 = 0u;
    uint _748 = 0u;
    uint _750 = 0u;
    uint _752 = 0u;
    uint _754 = 0u;
    bool _756;
    for (;;)
    {
        _756 = _694 > 16u;
        uint _785;
        if (_756)
        {
            uint _774 = ((_694 + _686) << 1u) - 34u;
            _785 = uint((uint64_t(_774) | (uint64_t(uint(int(_774) >> int(31u))) << 32ull)) << 2ull) + 16336u;
        }
        else
        {
            uint _758 = (_694 + _687) << 1u;
            _785 = WaveReadLaneFirst(uint((uint64_t(_758) | (uint64_t(uint(int(_758) >> int(31u))) << 32ull)) << 2ull) + 16064u);
        }
        uint _787 = (_785 - 16024u) >> 2u;
        uint _789 = (_787 > 153u) ? 153u : _787;
        uint _794 = ((_785 + 4u) - 16024u) >> 2u;
        uint _796 = (_794 > 153u) ? 153u : _794;
        uint _799 = _55[_789] + _175;
        uint _800 = _55[_796] + _174;
        uint _1121;
        uint _1122;
        uint _1123;
        uint _1124;
        uint _1125;
        uint _1126;
        uint _1127;
        uint _1128;
        uint _1129;
        uint _1130;
        uint _1131;
        uint _1132;
        uint _1133;
        uint _1134;
        uint _1135;
        uint _1136;
        uint _1137;
        uint _1138;
        uint _1139;
        uint _1140;
        uint _1141;
        uint _1142;
        uint _1143;
        uint _1144;
        uint _1145;
        uint _1146;
        uint _1147;
        uint _1148;
        uint _1149;
        uint _1150;
        if (int(4294967295u) < int(_800 | _799))
        {
            uint _7905;
            uint _7906;
            uint _7907;
            uint _7908;
            uint _7909;
            uint _7910;
            uint _7911;
            uint _7912;
            uint _7913;
            uint _7914;
            uint _7915;
            uint _7916;
            uint _7917;
            uint _7918;
            uint _7919;
            uint _7920;
            uint _7921;
            uint _7922;
            uint _7923;
            uint _7924;
            uint _7925;
            uint _7926;
            uint _7927;
            uint _7928;
            uint _7929;
            uint _7930;
            uint _7931;
            uint _7932;
            uint _7933;
            uint _7934;
            if ((_661 <= float(int(_799))) || (_662 <= float(int(_800))))
            {
                _7905 = _696;
                _7906 = _698;
                _7907 = _700;
                _7908 = _702;
                _7909 = _704;
                _7910 = _706;
                _7911 = _708;
                _7912 = _710;
                _7913 = _712;
                _7914 = _714;
                _7915 = _716;
                _7916 = _718;
                _7917 = _720;
                _7918 = _722;
                _7919 = _724;
                _7920 = _726;
                _7921 = _728;
                _7922 = _730;
                _7923 = _732;
                _7924 = _734;
                _7925 = _736;
                _7926 = _738;
                _7927 = _740;
                _7928 = _742;
                _7929 = _744;
                _7930 = _746;
                _7931 = _748;
                _7932 = _750;
                _7933 = _752;
                _7934 = _754;
            }
            else
            {
                float4 _811 = heap_Texture2D_float4(_418).Load(int3(uint2(_799, _800), 0u));
                float _817 = _811.w;
                uint _820 = ((_55[_796] + _682) + ((_55[_789] + _678) << 3u)) << 4u;
                uint _823 = (1312u + _820) >> 2u;
                uint _824 = _823 + 2u;
                uint _832 = uint(asfloat(_61[_823 + 3u])) << 1u;
                uint _841 = uint((uint64_t(_832) | (uint64_t(uint(int(_832) >> int(31u))) << 32ull)) << 2ull);
                uint _844 = ((_841 + 16032u) - 16024u) >> 2u;
                uint _851 = ((_841 + 16036u) - 16024u) >> 2u;
                uint _856 = _820 >> 2u;
                uint _857 = _856 + 72u;
                uint _861 = _856 + 73u;
                uint _865 = _856 + 74u;
                uint _869 = _856 + 75u;
                float _874 = asfloat(_61[_869]);
                float _875 = _874 - _236;
                float _877 = asfloat(_738);
                bool _878 = _817 > _877;
                float _885 = float(int((_219 - (_799 << 1u)) - _55[(_844 > 153u) ? 153u : _844]));
                float _886 = float(int((_217 - (_800 << 1u)) - _55[(_851 > 153u) ? 153u : _851]));
                float _887 = _885 * _885;
                uint _890 = _823 + 1u;
                float _893 = 1.0f / _874;
                float _894 = mad(_886, _886, _887);
                float _897 = abs(_875);
                float _898 = _897 * _893;
                float _903 = _898;
                float _906 = 1.0f / mad(_894, _894, 1.0f);
                uint _950;
                uint _951;
                uint _952;
                uint _953;
                uint _954;
                uint _955;
                uint _956;
                if (_685)
                {
                    _950 = _740;
                    _951 = _742;
                    _952 = _744;
                    _953 = _746;
                    _954 = _748;
                    _955 = _750;
                    _956 = _752;
                }
                else
                {
                    float _907 = (-0.0f) - _674;
                    float _909 = _907 * _903;
                    float _915 = (_909) + 1.0f;
                    float _916 = clamp(_915, 0.0f, 1.0f);
                    float _917 = _916 * _906;
                    float _922 = _917;
                    _950 = asuint(mad(_922, asfloat(_61[_865]), asfloat(_740)));
                    _951 = asuint(mad(_922, asfloat(_61[_861]), asfloat(_742)));
                    _952 = asuint(mad(_922, asfloat(_61[_857]), asfloat(_744)));
                    _953 = asuint(mad(_922, asfloat(_61[_824]), asfloat(_746)));
                    _954 = asuint(mad(_922, asfloat(_61[_890]), asfloat(_748)));
                    _955 = asuint(mad(_922, asfloat(_61[_823]), asfloat(_750)));
                    _956 = asuint(mad(_916, _906, asfloat(_752)));
                }
                float _957 = _903 * (-2.0f);
                float _958 = _957 + 1.0f;
                bool _960 = 0.0f < clamp(_958, 0.0f, 1.0f);
                uint _1016;
                uint _1017;
                uint _1018;
                uint _1019;
                uint _1020;
                uint _1021;
                uint _1022;
                uint _1023;
                uint _1024;
                uint _1025;
                uint _1026;
                uint _1027;
                uint _1028;
                uint _1029;
                uint _1030;
                if (_960)
                {
                    float _962 = asfloat(_61[_823]);
                    float _963 = _962 * _962;
                    float _965 = asfloat(_61[_890]);
                    float _966 = _965 * _965;
                    float _967 = asfloat(_61[_824]);
                    float _968 = _967 * _967;
                    float _969 = asfloat(_61[_857]);
                    float _970 = _969 * _969;
                    float _971 = 1.0f / mad(_894, 2.0f, 1.0f);
                    float _973 = asfloat(_61[_861]);
                    float _974 = _973 * _973;
                    float _975 = asfloat(_61[_865]);
                    float _976 = _975 * _975;
                    float _978 = _971 + asfloat(_732);
                    _1016 = asuint(mad(_971, _969, asfloat(_708)));
                    _1017 = asuint(mad(_971, _973, asfloat(_710)));
                    _1018 = asuint(mad(_971, _975, asfloat(_712)));
                    _1019 = asuint(mad(_974, _971, asfloat(_714)));
                    _1020 = asuint(mad(_976, _971, asfloat(_716)));
                    _1021 = asuint(mad(_970, _971, asfloat(_718)));
                    _1022 = asuint(mad(_971, _962, asfloat(_720)));
                    _1023 = asuint(mad(_971, _967, asfloat(_722)));
                    _1024 = asuint(mad(_971, _965, asfloat(_724)));
                    _1025 = asuint(mad(_968, _971, asfloat(_726)));
                    _1026 = asuint(mad(_966, _971, asfloat(_728)));
                    _1027 = asuint(mad(_963, _971, asfloat(_730)));
                    _1028 = asuint(_978);
                    _1029 = asuint(_971);
                    _1030 = asuint(_963);
                }
                else
                {
                    _1016 = _708;
                    _1017 = _710;
                    _1018 = _712;
                    _1019 = _714;
                    _1020 = _716;
                    _1021 = _718;
                    _1022 = _720;
                    _1023 = _722;
                    _1024 = _724;
                    _1025 = _726;
                    _1026 = _728;
                    _1027 = _730;
                    _1028 = _732;
                    _1029 = _61[_869];
                    _1030 = asuint(_894);
                }
                uint _1089;
                uint _1090;
                uint _1091;
                uint _1092;
                uint _1093;
                uint _1094;
                uint _1095;
                uint _1096;
                uint _1097;
                uint _1098;
                uint _1099;
                uint _1100;
                uint _1101;
                if (_960)
                {
                    _1089 = _1016;
                    _1090 = _1017;
                    _1091 = _1018;
                    _1092 = _1019;
                    _1093 = _1020;
                    _1094 = _1021;
                    _1095 = _1022;
                    _1096 = _1023;
                    _1097 = _1024;
                    _1098 = _1025;
                    _1099 = _1026;
                    _1100 = _1027;
                    _1101 = _1028;
                }
                else
                {
                    uint _7935;
                    uint _7936;
                    uint _7937;
                    uint _7938;
                    uint _7939;
                    uint _7940;
                    uint _7941;
                    uint _7942;
                    uint _7943;
                    uint _7944;
                    uint _7945;
                    uint _7946;
                    uint _7947;
                    if ((_357 < asfloat(_1029)) && (_357 < _236))
                    {
                        float _1037 = asfloat(_61[_823]);
                        float _1038 = _1037 * _1037;
                        float _1039 = asfloat(_61[_890]);
                        float _1040 = _1039 * _1039;
                        float _1041 = asfloat(_61[_824]);
                        float _1042 = _1041 * _1041;
                        float _1043 = asfloat(_61[_857]);
                        float _1044 = _1043 * _1043;
                        float _1045 = 1.0f / mad(asfloat(_1030), 2.0f, 1.0f);
                        float _1046 = asfloat(_61[_861]);
                        float _1047 = _1046 * _1046;
                        float _1048 = asfloat(_61[_865]);
                        float _1049 = _1048 * _1048;
                        float _1051 = _1045 + asfloat(_1028);
                        _7935 = asuint(mad(_1045, _1043, asfloat(_1016)));
                        _7936 = asuint(mad(_1045, _1046, asfloat(_1017)));
                        _7937 = asuint(mad(_1045, _1048, asfloat(_1018)));
                        _7938 = asuint(mad(_1047, _1045, asfloat(_1019)));
                        _7939 = asuint(mad(_1049, _1045, asfloat(_1020)));
                        _7940 = asuint(mad(_1044, _1045, asfloat(_1021)));
                        _7941 = asuint(mad(_1045, _1037, asfloat(_1022)));
                        _7942 = asuint(mad(_1045, _1041, asfloat(_1023)));
                        _7943 = asuint(mad(_1045, _1039, asfloat(_1024)));
                        _7944 = asuint(mad(_1042, _1045, asfloat(_1025)));
                        _7945 = asuint(mad(_1040, _1045, asfloat(_1026)));
                        _7946 = asuint(mad(_1038, _1045, asfloat(_1027)));
                        _7947 = asuint(_1051);
                    }
                    else
                    {
                        _7935 = _1016;
                        _7936 = _1017;
                        _7937 = _1018;
                        _7938 = _1019;
                        _7939 = _1020;
                        _7940 = _1021;
                        _7941 = _1022;
                        _7942 = _1023;
                        _7943 = _1024;
                        _7944 = _1025;
                        _7945 = _1026;
                        _7946 = _1027;
                        _7947 = _1028;
                    }
                    _1089 = _7935;
                    _1090 = _7936;
                    _1091 = _7937;
                    _1092 = _7938;
                    _1093 = _7939;
                    _1094 = _7940;
                    _1095 = _7941;
                    _1096 = _7942;
                    _1097 = _7943;
                    _1098 = _7944;
                    _1099 = _7945;
                    _1100 = _7946;
                    _1101 = _7947;
                }
                float _1103 = 1.0f + asfloat(2147483647u & asuint(_875));
                float _1104 = 1.0f / _1103;
                float _1105 = _906 * _1104;
                float _1110 = _1105;
                float _1111 = asfloat(_754);
                bool _1112 = _1110 > _1111;
                _7905 = _1112 ? _61[_865] : _696;
                _7906 = _1112 ? _61[_861] : _698;
                _7907 = _1112 ? _61[_857] : _700;
                _7908 = _1112 ? _61[_824] : _702;
                _7909 = _1112 ? _61[_890] : _704;
                _7910 = _1112 ? _61[_823] : _706;
                _7911 = _1089;
                _7912 = _1090;
                _7913 = _1091;
                _7914 = _1092;
                _7915 = _1093;
                _7916 = _1094;
                _7917 = _1095;
                _7918 = _1096;
                _7919 = _1097;
                _7920 = _1098;
                _7921 = _1099;
                _7922 = _1100;
                _7923 = _1101;
                _7924 = _878 ? asuint(_811.y) : _734;
                _7925 = _878 ? asuint(_811.x) : _736;
                _7926 = asuint(max(_817, _877));
                _7927 = _950;
                _7928 = _951;
                _7929 = _952;
                _7930 = _953;
                _7931 = _954;
                _7932 = _955;
                _7933 = _956;
                _7934 = asuint(max(_1110, _1111));
            }
            _1121 = _7905;
            _1122 = _7906;
            _1123 = _7907;
            _1124 = _7908;
            _1125 = _7909;
            _1126 = _7910;
            _1127 = _7911;
            _1128 = _7912;
            _1129 = _7913;
            _1130 = _7914;
            _1131 = _7915;
            _1132 = _7916;
            _1133 = _7917;
            _1134 = _7918;
            _1135 = _7919;
            _1136 = _7920;
            _1137 = _7921;
            _1138 = _7922;
            _1139 = _7923;
            _1140 = _7924;
            _1141 = _7925;
            _1142 = _7926;
            _1143 = _7927;
            _1144 = _7928;
            _1145 = _7929;
            _1146 = _7930;
            _1147 = _7931;
            _1148 = _7932;
            _1149 = _7933;
            _1150 = _7934;
        }
        else
        {
            _1121 = _696;
            _1122 = _698;
            _1123 = _700;
            _1124 = _702;
            _1125 = _704;
            _1126 = _706;
            _1127 = _708;
            _1128 = _710;
            _1129 = _712;
            _1130 = _714;
            _1131 = _716;
            _1132 = _718;
            _1133 = _720;
            _1134 = _722;
            _1135 = _724;
            _1136 = _726;
            _1137 = _728;
            _1138 = _730;
            _1139 = _732;
            _1140 = _734;
            _1141 = _736;
            _1142 = _738;
            _1143 = _740;
            _1144 = _742;
            _1145 = _744;
            _1146 = _746;
            _1147 = _748;
            _1148 = _750;
            _1149 = _752;
            _1150 = _754;
        }
        uint _1151 = _694 + 1u;
        if (_1151 > 24u)
        {
            _1523 = _1121;
            _1524 = _1122;
            _1525 = _1123;
            _1526 = _1124;
            _1527 = _1125;
            _1528 = _1126;
            _1529 = _1127;
            _1530 = _1128;
            _1531 = _1129;
            _1532 = _1130;
            _1533 = _1131;
            _1534 = _1132;
            _1535 = _1133;
            _1536 = _1134;
            _1537 = _1135;
            _1538 = _1136;
            _1539 = _1137;
            _1540 = _1138;
            _1541 = _1139;
            _1542 = _1140;
            _1543 = _1141;
            _1544 = _1143;
            _1545 = _1144;
            _1546 = _1145;
            _1547 = _1146;
            _1548 = _1147;
            _1549 = _1148;
            _1550 = _1149;
            _7827 = false;
            break;
        }
        else
        {
            bool _1161;
            if (_1151 != 17u)
            {
                _1161 = _691;
            }
            else
            {
                bool _1160 = _691 && (!(_685 || (_676 || (0.0f < asfloat(_1149)))));
                if (!_1160)
                {
                    _1523 = _1121;
                    _1524 = _1122;
                    _1525 = _1123;
                    _1526 = _1124;
                    _1527 = _1125;
                    _1528 = _1126;
                    _1529 = _1127;
                    _1530 = _1128;
                    _1531 = _1129;
                    _1532 = _1130;
                    _1533 = _1131;
                    _1534 = _1132;
                    _1535 = _1133;
                    _1536 = _1134;
                    _1537 = _1135;
                    _1538 = _1136;
                    _1539 = _1137;
                    _1540 = _1138;
                    _1541 = _1139;
                    _1542 = _1140;
                    _1543 = _1141;
                    _1544 = _1143;
                    _1545 = _1144;
                    _1546 = _1145;
                    _1547 = _1146;
                    _1548 = _1147;
                    _1549 = _1148;
                    _1550 = _1149;
                    _7827 = false;
                    break;
                }
                _1161 = _1160;
            }
            uint _1185;
            if (_1151 < 17u)
            {
                uint _1175 = (_1151 + _687) << 1u;
                _1185 = WaveReadLaneFirst(uint((uint64_t(_1175) | (uint64_t(uint(int(_1175) >> int(31u))) << 32ull)) << 2ull) + 16064u);
            }
            else
            {
                uint _1165 = ((_1151 + _686) << 1u) - 34u;
                _1185 = uint((uint64_t(_1165) | (uint64_t(uint(int(_1165) >> int(31u))) << 32ull)) << 2ull) + 16336u;
            }
            uint _1187 = (_1185 - 16024u) >> 2u;
            uint _1189 = (_1187 > 153u) ? 153u : _1187;
            uint _1194 = ((_1185 + 4u) - 16024u) >> 2u;
            uint _1196 = (_1194 > 153u) ? 153u : _1194;
            uint _1199 = _55[_1189] + _175;
            uint _1200 = _55[_1196] + _174;
            if (int(4294967295u) < int(_1200 | _1199))
            {
                uint _7862;
                uint _7863;
                uint _7864;
                uint _7865;
                uint _7866;
                uint _7867;
                uint _7868;
                uint _7869;
                uint _7870;
                uint _7871;
                uint _7872;
                uint _7873;
                uint _7874;
                uint _7875;
                uint _7876;
                uint _7877;
                uint _7878;
                uint _7879;
                uint _7880;
                uint _7881;
                uint _7882;
                uint _7883;
                uint _7884;
                uint _7885;
                uint _7886;
                uint _7887;
                uint _7888;
                uint _7889;
                uint _7890;
                uint _7891;
                if ((_661 <= float(int(_1199))) || (_662 <= float(int(_1200))))
                {
                    _7862 = _1121;
                    _7863 = _1122;
                    _7864 = _1123;
                    _7865 = _1124;
                    _7866 = _1125;
                    _7867 = _1126;
                    _7868 = _1127;
                    _7869 = _1128;
                    _7870 = _1129;
                    _7871 = _1130;
                    _7872 = _1131;
                    _7873 = _1132;
                    _7874 = _1133;
                    _7875 = _1134;
                    _7876 = _1135;
                    _7877 = _1136;
                    _7878 = _1137;
                    _7879 = _1138;
                    _7880 = _1139;
                    _7881 = _1140;
                    _7882 = _1141;
                    _7883 = _1142;
                    _7884 = _1143;
                    _7885 = _1144;
                    _7886 = _1145;
                    _7887 = _1146;
                    _7888 = _1147;
                    _7889 = _1148;
                    _7890 = _1149;
                    _7891 = _1150;
                }
                else
                {
                    float4 _1211 = heap_Texture2D_float4(_418).Load(int3(uint2(_1199, _1200), 0u));
                    float _1217 = _1211.w;
                    uint _1220 = ((_55[_1196] + _682) + ((_55[_1189] + _678) << 3u)) << 4u;
                    uint _1222 = (1312u + _1220) >> 2u;
                    uint _1223 = _1222 + 2u;
                    uint _1231 = uint(asfloat(_61[_1222 + 3u])) << 1u;
                    uint _1240 = uint((uint64_t(_1231) | (uint64_t(uint(int(_1231) >> int(31u))) << 32ull)) << 2ull);
                    uint _1243 = ((_1240 + 16032u) - 16024u) >> 2u;
                    uint _1250 = ((_1240 + 16036u) - 16024u) >> 2u;
                    uint _1255 = _1220 >> 2u;
                    uint _1256 = _1255 + 72u;
                    uint _1259 = _1255 + 73u;
                    uint _1262 = _1255 + 74u;
                    uint _1265 = _1255 + 75u;
                    float _1269 = asfloat(_61[_1265]);
                    float _1270 = _1269 - _236;
                    float _1272 = asfloat(_1142);
                    bool _1273 = _1217 > _1272;
                    float _1280 = float(int((_219 - (_1199 << 1u)) - _55[(_1243 > 153u) ? 153u : _1243]));
                    float _1281 = float(int((_217 - (_1200 << 1u)) - _55[(_1250 > 153u) ? 153u : _1250]));
                    float _1282 = _1280 * _1280;
                    uint _1285 = _1222 + 1u;
                    float _1288 = 1.0f / _1269;
                    float _1289 = mad(_1281, _1281, _1282);
                    float _1292 = abs(_1270);
                    float _1293 = _1292 * _1288;
                    float _1298 = _1293;
                    float _1300 = 1.0f / mad(_1289, _1289, 1.0f);
                    uint _1343;
                    uint _1344;
                    uint _1345;
                    uint _1346;
                    uint _1347;
                    uint _1348;
                    uint _1349;
                    if (_685)
                    {
                        _1343 = _1143;
                        _1344 = _1144;
                        _1345 = _1145;
                        _1346 = _1146;
                        _1347 = _1147;
                        _1348 = _1148;
                        _1349 = _1149;
                    }
                    else
                    {
                        float _1301 = (-0.0f) - _674;
                        float _1302 = _1301 * _1298;
                        float _1308 = (_1302) + 1.0f;
                        float _1309 = clamp(_1308, 0.0f, 1.0f);
                        float _1310 = _1309 * _1300;
                        float _1315 = _1310;
                        _1343 = asuint(mad(_1315, asfloat(_61[_1262]), asfloat(_1143)));
                        _1344 = asuint(mad(_1315, asfloat(_61[_1259]), asfloat(_1144)));
                        _1345 = asuint(mad(_1315, asfloat(_61[_1256]), asfloat(_1145)));
                        _1346 = asuint(mad(_1315, asfloat(_61[_1223]), asfloat(_1146)));
                        _1347 = asuint(mad(_1315, asfloat(_61[_1285]), asfloat(_1147)));
                        _1348 = asuint(mad(_1315, asfloat(_61[_1222]), asfloat(_1148)));
                        _1349 = asuint(mad(_1309, _1300, asfloat(_1149)));
                    }
                    float _1350 = _1298 * (-2.0f);
                    float _1351 = _1350 + 1.0f;
                    bool _1353 = 0.0f < clamp(_1351, 0.0f, 1.0f);
                    uint _1409;
                    uint _1410;
                    uint _1411;
                    uint _1412;
                    uint _1413;
                    uint _1414;
                    uint _1415;
                    uint _1416;
                    uint _1417;
                    uint _1418;
                    uint _1419;
                    uint _1420;
                    uint _1421;
                    uint _1422;
                    uint _1423;
                    if (_1353)
                    {
                        float _1355 = asfloat(_61[_1222]);
                        float _1356 = _1355 * _1355;
                        float _1358 = asfloat(_61[_1285]);
                        float _1359 = _1358 * _1358;
                        float _1360 = asfloat(_61[_1223]);
                        float _1361 = _1360 * _1360;
                        float _1362 = asfloat(_61[_1256]);
                        float _1363 = _1362 * _1362;
                        float _1364 = 1.0f / mad(_1289, 2.0f, 1.0f);
                        float _1366 = asfloat(_61[_1259]);
                        float _1367 = _1366 * _1366;
                        float _1368 = asfloat(_61[_1262]);
                        float _1369 = _1368 * _1368;
                        float _1371 = _1364 + asfloat(_1139);
                        _1409 = asuint(mad(_1364, _1362, asfloat(_1127)));
                        _1410 = asuint(mad(_1364, _1366, asfloat(_1128)));
                        _1411 = asuint(mad(_1364, _1368, asfloat(_1129)));
                        _1412 = asuint(mad(_1367, _1364, asfloat(_1130)));
                        _1413 = asuint(mad(_1369, _1364, asfloat(_1131)));
                        _1414 = asuint(mad(_1363, _1364, asfloat(_1132)));
                        _1415 = asuint(mad(_1364, _1355, asfloat(_1133)));
                        _1416 = asuint(mad(_1364, _1360, asfloat(_1134)));
                        _1417 = asuint(mad(_1364, _1358, asfloat(_1135)));
                        _1418 = asuint(mad(_1361, _1364, asfloat(_1136)));
                        _1419 = asuint(mad(_1359, _1364, asfloat(_1137)));
                        _1420 = asuint(mad(_1356, _1364, asfloat(_1138)));
                        _1421 = asuint(_1371);
                        _1422 = asuint(_1364);
                        _1423 = asuint(_1356);
                    }
                    else
                    {
                        _1409 = _1127;
                        _1410 = _1128;
                        _1411 = _1129;
                        _1412 = _1130;
                        _1413 = _1131;
                        _1414 = _1132;
                        _1415 = _1133;
                        _1416 = _1134;
                        _1417 = _1135;
                        _1418 = _1136;
                        _1419 = _1137;
                        _1420 = _1138;
                        _1421 = _1139;
                        _1422 = _61[_1265];
                        _1423 = asuint(_1289);
                    }
                    uint _1482;
                    uint _1483;
                    uint _1484;
                    uint _1485;
                    uint _1486;
                    uint _1487;
                    uint _1488;
                    uint _1489;
                    uint _1490;
                    uint _1491;
                    uint _1492;
                    uint _1493;
                    uint _1494;
                    if (_1353)
                    {
                        _1482 = _1409;
                        _1483 = _1410;
                        _1484 = _1411;
                        _1485 = _1412;
                        _1486 = _1413;
                        _1487 = _1414;
                        _1488 = _1415;
                        _1489 = _1416;
                        _1490 = _1417;
                        _1491 = _1418;
                        _1492 = _1419;
                        _1493 = _1420;
                        _1494 = _1421;
                    }
                    else
                    {
                        uint _7892;
                        uint _7893;
                        uint _7894;
                        uint _7895;
                        uint _7896;
                        uint _7897;
                        uint _7898;
                        uint _7899;
                        uint _7900;
                        uint _7901;
                        uint _7902;
                        uint _7903;
                        uint _7904;
                        if ((_357 < asfloat(_1422)) && (_357 < _236))
                        {
                            float _1430 = asfloat(_61[_1222]);
                            float _1431 = _1430 * _1430;
                            float _1432 = asfloat(_61[_1285]);
                            float _1433 = _1432 * _1432;
                            float _1434 = asfloat(_61[_1223]);
                            float _1435 = _1434 * _1434;
                            float _1436 = asfloat(_61[_1256]);
                            float _1437 = _1436 * _1436;
                            float _1438 = 1.0f / mad(asfloat(_1423), 2.0f, 1.0f);
                            float _1439 = asfloat(_61[_1259]);
                            float _1440 = _1439 * _1439;
                            float _1441 = asfloat(_61[_1262]);
                            float _1442 = _1441 * _1441;
                            float _1444 = _1438 + asfloat(_1421);
                            _7892 = asuint(mad(_1438, _1436, asfloat(_1409)));
                            _7893 = asuint(mad(_1438, _1439, asfloat(_1410)));
                            _7894 = asuint(mad(_1438, _1441, asfloat(_1411)));
                            _7895 = asuint(mad(_1440, _1438, asfloat(_1412)));
                            _7896 = asuint(mad(_1442, _1438, asfloat(_1413)));
                            _7897 = asuint(mad(_1437, _1438, asfloat(_1414)));
                            _7898 = asuint(mad(_1438, _1430, asfloat(_1415)));
                            _7899 = asuint(mad(_1438, _1434, asfloat(_1416)));
                            _7900 = asuint(mad(_1438, _1432, asfloat(_1417)));
                            _7901 = asuint(mad(_1435, _1438, asfloat(_1418)));
                            _7902 = asuint(mad(_1433, _1438, asfloat(_1419)));
                            _7903 = asuint(mad(_1431, _1438, asfloat(_1420)));
                            _7904 = asuint(_1444);
                        }
                        else
                        {
                            _7892 = _1409;
                            _7893 = _1410;
                            _7894 = _1411;
                            _7895 = _1412;
                            _7896 = _1413;
                            _7897 = _1414;
                            _7898 = _1415;
                            _7899 = _1416;
                            _7900 = _1417;
                            _7901 = _1418;
                            _7902 = _1419;
                            _7903 = _1420;
                            _7904 = _1421;
                        }
                        _1482 = _7892;
                        _1483 = _7893;
                        _1484 = _7894;
                        _1485 = _7895;
                        _1486 = _7896;
                        _1487 = _7897;
                        _1488 = _7898;
                        _1489 = _7899;
                        _1490 = _7900;
                        _1491 = _7901;
                        _1492 = _7902;
                        _1493 = _7903;
                        _1494 = _7904;
                    }
                    float _1496 = 1.0f + asfloat(2147483647u & asuint(_1270));
                    float _1497 = 1.0f / _1496;
                    float _1498 = _1300 * _1497;
                    float _1503 = _1498;
                    float _1504 = asfloat(_1150);
                    bool _1505 = _1503 > _1504;
                    _7862 = _1505 ? _61[_1262] : _1121;
                    _7863 = _1505 ? _61[_1259] : _1122;
                    _7864 = _1505 ? _61[_1256] : _1123;
                    _7865 = _1505 ? _61[_1223] : _1124;
                    _7866 = _1505 ? _61[_1285] : _1125;
                    _7867 = _1505 ? _61[_1222] : _1126;
                    _7868 = _1482;
                    _7869 = _1483;
                    _7870 = _1484;
                    _7871 = _1485;
                    _7872 = _1486;
                    _7873 = _1487;
                    _7874 = _1488;
                    _7875 = _1489;
                    _7876 = _1490;
                    _7877 = _1491;
                    _7878 = _1492;
                    _7879 = _1493;
                    _7880 = _1494;
                    _7881 = _1273 ? asuint(_1211.y) : _1140;
                    _7882 = _1273 ? asuint(_1211.x) : _1141;
                    _7883 = asuint(max(_1217, _1272));
                    _7884 = _1343;
                    _7885 = _1344;
                    _7886 = _1345;
                    _7887 = _1346;
                    _7888 = _1347;
                    _7889 = _1348;
                    _7890 = _1349;
                    _7891 = asuint(max(_1503, _1504));
                }
                _697 = _7862;
                _699 = _7863;
                _701 = _7864;
                _703 = _7865;
                _705 = _7866;
                _707 = _7867;
                _709 = _7868;
                _711 = _7869;
                _713 = _7870;
                _715 = _7871;
                _717 = _7872;
                _719 = _7873;
                _721 = _7874;
                _723 = _7875;
                _725 = _7876;
                _727 = _7877;
                _729 = _7878;
                _731 = _7879;
                _733 = _7880;
                _735 = _7881;
                _737 = _7882;
                _739 = _7883;
                _741 = _7884;
                _743 = _7885;
                _745 = _7886;
                _747 = _7887;
                _749 = _7888;
                _751 = _7889;
                _753 = _7890;
                _755 = _7891;
            }
            else
            {
                _697 = _1121;
                _699 = _1122;
                _701 = _1123;
                _703 = _1124;
                _705 = _1125;
                _707 = _1126;
                _709 = _1127;
                _711 = _1128;
                _713 = _1129;
                _715 = _1130;
                _717 = _1131;
                _719 = _1132;
                _721 = _1133;
                _723 = _1134;
                _725 = _1135;
                _727 = _1136;
                _729 = _1137;
                _731 = _1138;
                _733 = _1139;
                _735 = _1140;
                _737 = _1141;
                _739 = _1142;
                _741 = _1143;
                _743 = _1144;
                _745 = _1145;
                _747 = _1146;
                _749 = _1147;
                _751 = _1148;
                _753 = _1149;
                _755 = _1150;
            }
            _695 = _694 + 2u;
            _690 = _689 + 1u;
            bool _1515 = _690 < 4096u;
            if ((_695 != 17u) && _1515)
            {
                _693 = _1161;
            }
            else
            {
                bool _1522 = _1161 && (!(_685 || (_676 || (0.0f < asfloat(_753)))));
                if (_1522)
                {
                    if (!_1515)
                    {
                        _1523 = _451;
                        _1524 = _451;
                        _1525 = _451;
                        _1526 = _451;
                        _1527 = _451;
                        _1528 = _451;
                        _1529 = _451;
                        _1530 = _451;
                        _1531 = _451;
                        _1532 = _451;
                        _1533 = _451;
                        _1534 = _451;
                        _1535 = _451;
                        _1536 = _451;
                        _1537 = _451;
                        _1538 = _451;
                        _1539 = _451;
                        _1540 = _451;
                        _1541 = _451;
                        _1542 = _451;
                        _1543 = _451;
                        _1544 = _451;
                        _1545 = _451;
                        _1546 = _451;
                        _1547 = _451;
                        _1548 = _451;
                        _1549 = _451;
                        _1550 = _451;
                        _7827 = true;
                        break;
                    }
                }
                else
                {
                    _1523 = _697;
                    _1524 = _699;
                    _1525 = _701;
                    _1526 = _703;
                    _1527 = _705;
                    _1528 = _707;
                    _1529 = _709;
                    _1530 = _711;
                    _1531 = _713;
                    _1532 = _715;
                    _1533 = _717;
                    _1534 = _719;
                    _1535 = _721;
                    _1536 = _723;
                    _1537 = _725;
                    _1538 = _727;
                    _1539 = _729;
                    _1540 = _731;
                    _1541 = _733;
                    _1542 = _735;
                    _1543 = _737;
                    _1544 = _741;
                    _1545 = _743;
                    _1546 = _745;
                    _1547 = _747;
                    _1548 = _749;
                    _1549 = _751;
                    _1550 = _753;
                    _7827 = false;
                    break;
                }
                _693 = _1522;
            }
            _689 = _690;
            _691 = _693;
            _694 = _695;
            _696 = _697;
            _698 = _699;
            _700 = _701;
            _702 = _703;
            _704 = _705;
            _706 = _707;
            _708 = _709;
            _710 = _711;
            _712 = _713;
            _714 = _715;
            _716 = _717;
            _718 = _719;
            _720 = _721;
            _722 = _723;
            _724 = _725;
            _726 = _727;
            _728 = _729;
            _730 = _731;
            _732 = _733;
            _734 = _735;
            _736 = _737;
            _738 = _739;
            _740 = _741;
            _742 = _743;
            _744 = _745;
            _746 = _747;
            _748 = _749;
            _750 = _751;
            _752 = _753;
            _754 = _755;
            continue;
        }
    }
    if (_7827)
    {
        return;
    }
    else
    {
        float _1551 = asfloat(_1550);
        bool _1554 = (_177 != _215) && (0.0f < _1551);
        float _1555 = 1.0f / _1551;
        float _1556 = asfloat(_1523);
        float _1557 = _1554 ? _1555 : _1556;
        float _1558 = asfloat(_1549);
        float _1559 = _1558 * _1557;
        float _1561 = abs(_1557);
        float _1566 = _1554 ? (_1559) : asfloat(_1528);
        uint _1567 = asuint(_1566);
        float _1568 = asfloat(_1548);
        float _1569 = _1568 * _1557;
        float _1575 = _1554 ? (_1569) : asfloat(_1527);
        uint _1576 = asuint(_1575);
        float _1577 = asfloat(_1547);
        float _1578 = _1577 * _1557;
        float _1584 = _1554 ? (_1578) : asfloat(_1526);
        uint _1585 = asuint(_1584);
        float _1586 = asfloat(_1546);
        float _1587 = _1586 * _1557;
        float _1593 = _1554 ? (_1587) : asfloat(_1525);
        uint _1594 = asuint(_1593);
        float _1595 = asfloat(_1545);
        float _1596 = _1595 * _1557;
        float _1602 = _1554 ? (_1596) : asfloat(_1524);
        uint _1603 = asuint(_1602);
        float _1604 = asfloat(_1544);
        float _1605 = _1604 * _1557;
        float _1610 = _1554 ? (_1605) : _1556;
        uint _1611 = asuint(_1610);
        float _1613 = asfloat(_1543) + _341;
        float _1615 = asfloat(_1542) + _334;
        uint _4070;
        uint _4071;
        uint _4072;
        uint _4073;
        uint _4074;
        uint _4075;
        uint _4076;
        if ((1.0f > _1613) && (1.0f > _1615))
        {
            float _1621 = asfloat(_1541);
            uint _7843;
            uint _7846;
            uint _7849;
            uint _7852;
            uint _7855;
            uint _7858;
            uint _7861;
            if ((0.0f < _1621) && ((0.0f < _1613) && (0.0f < _1615)))
            {
                uint _7842;
                uint _7845;
                uint _7848;
                uint _7851;
                uint _7854;
                uint _7857;
                uint _7860;
                if (asfloat(uint4(_451, _451, _451, heap_ByteAddressBuffer(_103).Load(((((_102 + 464u) >> 2u) + 3u) << 2u)))).w <= 0.0f)
                {
                    _7842 = _1611;
                    _7845 = _1603;
                    _7848 = _1594;
                    _7851 = _1585;
                    _7854 = _1576;
                    _7857 = _1567;
                    _7860 = 0u;
                }
                else
                {
                    float _1635 = mad(_126, _1613, -0.5f);
                    float _1637 = 1.0f / _126;
                    float _1638 = floor(_1635);
                    float _1639 = 1.0f / _127;
                    float _1640 = 0.5f + _1638;
                    float _1641 = 2.5f + _1638;
                    float _1643 = (-0.0f) - _1640;
                    float _1644 = mad(_126, _1613, _1643);
                    float _1645 = _1644 * _1644;
                    float _1646 = (-0.0f) - _1644;
                    float _1647 = mad(_1644, _1644, _1646);
                    float _1648 = 0.5f * _1644;
                    float _1650 = mad(_1644, _1645, _1644) * 0.5f;
                    float _1651 = _1645 * _1644;
                    float _1657 = 2.5f * _1645;
                    float _1658 = (-0.0f) - _1648;
                    float _1660 = _1648 * _1647;
                    float _1665 = _1660;
                    float _1666 = (-0.0f) - _1650;
                    float _1667 = mad(_1644, _1644, _1666);
                    float _1668 = mad(_127, _1615, -0.5f);
                    float _1669 = (-0.0f) - _1657;
                    bool _1672 = _357 < _236;
                    float _1673 = mad(_1658, _1647, 1.0f) - _1667;
                    float _1674 = 1.0f + mad(1.5f, _1651, _1669);
                    float _1675 = floor(_1668);
                    float _1676 = 1.0f / _1673;
                    float _1677 = _1673 - _1674;
                    float _1678 = (-0.5f) + _1675;
                    float _1679 = 0.5f + _1675;
                    float _1680 = 2.5f + _1675;
                    float _1681 = (-0.0f) - _1679;
                    float _1682 = mad(_127, _1615, _1681);
                    float _1683 = mad(_1677, _1676, _1640);
                    float _1684 = _1678 * _1639;
                    float _1686 = abs(_1639);
                    float _1690 = (-0.0f) - _1682;
                    float _1691 = mad(_1682, _1682, _1690);
                    float _1692 = _1683 * _1637;
                    float _1694 = abs(_1637);
                    float _1698 = mad(_1684, _127, -0.5f);
                    float _1699 = 0.5f * _1682;
                    float _1700 = mad(_1692, _126, -0.5f);
                    float _1702 = (-0.0f) - _1699;
                    float _1705 = 1.0f + floor(_1698);
                    float _1706 = 1.0f + floor(_1700);
                    float _1707 = _1705 * _1639;
                    float _1711 = _1707;
                    float _1712 = _1706 * _1637;
                    float _1716 = _1712;
                    float _1717 = _1682 * _1682;
                    uint _1728 = min(table_lists.Load((((((_80 + 416u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                    float4 _1735 = heap_Texture2D_float4(_1728).GatherRed(_42, float2(_1716, _1711));
                    float _1736 = _1735.x;
                    float _1737 = _1735.y;
                    float _1738 = _1735.z;
                    float _1739 = _1735.w;
                    float _1741 = mad(_1682, _1717, _1682) * 0.5f;
                    float _1742 = _1717 * _1682;
                    float _1748 = 2.5f * _1717;
                    float _1749 = (-0.0f) - _1741;
                    float _1750 = mad(_1682, _1682, _1749);
                    float _1751 = (-0.5f) + _1638;
                    float _1752 = (-0.0f) - _1748;
                    float _1754 = _1641 * _1637;
                    float _1759 = mad(_1702, _1691, 1.0f) - _1750;
                    float _1760 = _1751 * _1637;
                    float _1765 = 1.0f + mad(1.5f, _1742, _1752);
                    float _1766 = _1680 * _1639;
                    float _1771 = frac(_1698);
                    float _1772 = 1.0f / _1759;
                    float _1773 = _1699 * _1691;
                    float _1778 = _1773;
                    float _1779 = _1759 - _1765;
                    float _1780 = frac(_1700);
                    float _1781 = _1673 * _1750;
                    float _1782 = abs(_1673);
                    float _1786 = _1781;
                    float _1787 = 1.0f - _1771;
                    float _1788 = _1673 * _1778;
                    float _1792 = _1788;
                    float _1793 = _1759 * _1673;
                    float _1794 = abs(_1759);
                    float _1797 = _1793;
                    float _1798 = _1759 * _1665;
                    float _1802 = _1798;
                    float _1803 = _1771 * _1780;
                    float _1804 = abs(_1771);
                    float _1805 = abs(_1780);
                    float _1808 = _1803;
                    float _1809 = mad(_1779, _1772, _1679);
                    float _1810 = 1.0f - _1780;
                    float _1811 = _1759 * _1667;
                    float _1815 = _1811;
                    float _1816 = _1787 * _1780;
                    float _1817 = abs(_1787);
                    float _1820 = _1816;
                    float _1821 = _1809 * _1639;
                    float _1826 = _1810 * _1771;
                    float _1827 = abs(_1810);
                    float _1830 = _1826;
                    float _1831 = _1787 * _1810;
                    float _1834 = _1831;
                    float _1835 = _1736 - _236;
                    float _1836 = _675 * _1736;
                    float _1837 = abs(_675);
                    float _1842 = _1737 - _236;
                    float _1843 = _675 * _1737;
                    float _1848 = _1738 - _236;
                    float _1849 = _675 * _1738;
                    float _1856 = _1739 - _236;
                    float _1857 = _675 * _1739;
                    uint _1862 = (abs(_1835) < (_1836)) ? 1065353216u : 0u;
                    uint _1866 = (abs(_1842) < (_1843)) ? 1065353216u : 0u;
                    uint _1869 = (abs(_1848) < (_1849)) ? 1065353216u : 0u;
                    uint _1872 = (abs(_1856) < (_1857)) ? 1065353216u : 0u;
                    uint _1876 = _1672 ? ((_1672 && (_357 >= _1736)) ? _1862 : 1065353216u) : _1862;
                    uint _1880 = _1672 ? ((_1672 && (_357 >= _1737)) ? _1866 : 1065353216u) : _1866;
                    uint _1884 = _1672 ? ((_1672 && (_357 >= _1738)) ? _1869 : 1065353216u) : _1869;
                    uint _1888 = _1672 ? ((_1672 && (_357 >= _1739)) ? _1872 : 1065353216u) : _1872;
                    uint _1903 = min(table_lists.Load((((((_80 + 352u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                    float4 _1908 = heap_Texture2D_float4(_1903).GatherRed(_42, float2(_1716, _1711));
                    float _1909 = _1908.x;
                    float _1910 = _1908.y;
                    float _1911 = _1908.z;
                    float _1912 = _1908.w;
                    float4 _1914 = heap_Texture2D_float4(_1903).GatherGreen(_42, float2(_1716, _1711));
                    float _1915 = _1914.x;
                    float _1916 = _1914.y;
                    float _1917 = _1914.z;
                    float _1918 = _1914.w;
                    float4 _1920 = heap_Texture2D_float4(_1903).GatherBlue(_42, float2(_1716, _1711));
                    float _1921 = _1920.x;
                    float _1922 = _1920.y;
                    float _1923 = _1920.z;
                    float _1924 = _1920.w;
                    float _1975 = asfloat((0u == (uint(0.0500000007450580596923828125f > _1922) & (-(uint(0.0500000007450580596923828125f > _1916) & ((0.0f == asfloat(_1880)) ? ((0.0500000007450580596923828125f > _1910) ? 4294967295u : 0u) : 0u))))) ? _1880 : 1065353216u);
                    float _1976 = _1808 * _1975;
                    float _1981 = _1976;
                    float _1982 = asfloat((0u == (uint(0.0500000007450580596923828125f > _1921) & (-(uint(0.0500000007450580596923828125f > _1915) & ((0.0f == asfloat(_1876)) ? ((0.0500000007450580596923828125f > _1909) ? 4294967295u : 0u) : 0u))))) ? _1876 : 1065353216u);
                    float _1983 = _1830 * _1982;
                    float _1988 = _1983;
                    float _1993 = asfloat((0u == (uint(0.0500000007450580596923828125f > _1923) & (-(uint(0.0500000007450580596923828125f > _1917) & ((0.0f == asfloat(_1884)) ? ((0.0500000007450580596923828125f > _1911) ? 4294967295u : 0u) : 0u))))) ? _1884 : 1065353216u);
                    float _1994 = _1820 * _1993;
                    float _1999 = _1994;
                    float _2003 = asfloat((0u == (uint(0.0500000007450580596923828125f > _1924) & (-(uint(0.0500000007450580596923828125f > _1918) & ((0.0f == asfloat(_1888)) ? ((0.0500000007450580596923828125f > _1912) ? 4294967295u : 0u) : 0u))))) ? _1888 : 1065353216u);
                    float _2004 = _1834 * _2003;
                    float _2009 = _2004;
                    uint _2023 = min(table_lists.Load((((((_80 + 224u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                    uint _2125;
                    uint _2126;
                    uint _2127;
                    uint _2128;
                    uint _2129;
                    uint _2130;
                    uint _2131;
                    if ((0.0f < _2009) || ((0.0f < _1999) || ((0.0f < _1988) || (0.0f < _1981))))
                    {
                        float4 _2028 = heap_Texture2D_float4(_2023).GatherRed(_42, float2(_1716, _1711));
                        float _2030 = _2028.y;
                        float4 _2034 = heap_Texture2D_float4(_2023).GatherGreen(_42, float2(_1716, _1711));
                        float _2036 = _2034.y;
                        float4 _2040 = heap_Texture2D_float4(_2023).GatherBlue(_42, float2(_1716, _1711));
                        float _2042 = _2040.y;
                        float _2045 = _1988 + _1981;
                        float _2046 = _1999 + _2009;
                        float _2047 = _2045 + _2046;
                        float _2048 = 1.0f / _2047;
                        float _2049 = _1981 * _2048;
                        float _2051 = abs(_2048);
                        float _2054 = _2049;
                        float _2055 = _1988 * _2048;
                        float _2059 = _2055;
                        float _2060 = _1916 * _2054;
                        float _2062 = abs(_2054);
                        float _2066 = _1910 * _2054;
                        float _2071 = _1922 * _2054;
                        float _2076 = _1999 * _2048;
                        float _2080 = _2076;
                        float _2081 = _2009 * _2048;
                        float _2085 = _2081;
                        float _2098 = _2030 * _2054;
                        float _2103 = _2036 * _2054;
                        float _2108 = _2042 * _2054;
                        _2125 = asuint(mad(_1917, _2080, mad(_1918, _2085, mad(_1915, _2059, _2060))));
                        _2126 = asuint(mad(_1911, _2080, mad(_1912, _2085, mad(_1909, _2059, _2066))));
                        _2127 = asuint(mad(_1923, _2080, mad(_1924, _2085, mad(_1921, _2059, _2071))));
                        _2128 = asuint(mad(_2040.z, _2080, mad(_2040.w, _2085, mad(_2040.x, _2059, _2108))));
                        _2129 = asuint(mad(_2034.z, _2080, mad(_2034.w, _2085, mad(_2034.x, _2059, _2103))));
                        _2130 = asuint(mad(_2028.z, _2080, mad(_2028.w, _2085, mad(_2028.x, _2059, _2098))));
                        _2131 = 1065353216u;
                    }
                    else
                    {
                        _2125 = 0u;
                        _2126 = 0u;
                        _2127 = 0u;
                        _2128 = 0u;
                        _2129 = 0u;
                        _2130 = 0u;
                        _2131 = 0u;
                    }
                    float _2132 = mad(_1760, _126, -0.5f);
                    float _2133 = mad(_1821, _127, -0.5f);
                    float _2136 = 1.0f + floor(_2132);
                    float _2137 = 1.0f + floor(_2133);
                    float _2138 = frac(_2132);
                    float _2139 = _2136 * _1637;
                    float _2143 = _2139;
                    float _2144 = _2137 * _1639;
                    float _2148 = _2144;
                    float _2149 = frac(_2133);
                    float _2150 = asfloat(_2131);
                    float _2151 = _1786 * _2150;
                    float _2156 = _2151;
                    float _2157 = 1.0f - _2138;
                    float4 _2160 = heap_Texture2D_float4(_1728).GatherRed(_42, float2(_2143, _2148));
                    float _2161 = _2160.x;
                    float _2162 = _2160.y;
                    float _2163 = _2160.z;
                    float _2164 = _2160.w;
                    float _2165 = 1.0f - _2149;
                    float _2166 = _2149 * _2138;
                    float _2167 = abs(_2149);
                    float _2168 = abs(_2138);
                    float _2171 = _2166;
                    float _2172 = asfloat(_2128);
                    float _2173 = _2172 * _2156;
                    float _2175 = abs(_2156);
                    float _2179 = _2157 * _2149;
                    float _2180 = abs(_2157);
                    float _2183 = _2179;
                    float _2184 = asfloat(_2129);
                    float _2185 = _2184 * _2156;
                    float _2190 = _2165 * _2138;
                    float _2191 = abs(_2165);
                    float _2194 = _2190;
                    float _2195 = _2165 * _2157;
                    float _2198 = _2195;
                    float _2199 = asfloat(_2130);
                    float _2200 = _2199 * _2156;
                    float _2205 = asfloat(_2126);
                    float _2206 = _2156 * _2205;
                    float _2211 = asfloat(_2127);
                    float _2212 = _2156 * _2211;
                    float _2217 = asfloat(_2125);
                    float _2218 = _2156 * _2217;
                    float _2223 = _2161 - _236;
                    float _2224 = _675 * _2161;
                    float _2229 = _2162 - _236;
                    float _2230 = _675 * _2162;
                    float _2235 = _2163 - _236;
                    float _2236 = _675 * _2163;
                    float _2243 = _2164 - _236;
                    float _2244 = _675 * _2164;
                    uint _2249 = (abs(_2223) < (_2224)) ? 1065353216u : 0u;
                    uint _2252 = (abs(_2229) < (_2230)) ? 1065353216u : 0u;
                    uint _2255 = (abs(_2235) < (_2236)) ? 1065353216u : 0u;
                    uint _2258 = (abs(_2243) < (_2244)) ? 1065353216u : 0u;
                    uint _2262 = _1672 ? ((_1672 && (_357 >= _2161)) ? _2249 : 1065353216u) : _2249;
                    uint _2266 = _1672 ? ((_1672 && (_357 >= _2162)) ? _2252 : 1065353216u) : _2252;
                    uint _2270 = _1672 ? ((_1672 && (_357 >= _2163)) ? _2255 : 1065353216u) : _2255;
                    uint _2274 = _1672 ? ((_1672 && (_357 >= _2164)) ? _2258 : 1065353216u) : _2258;
                    float4 _2279 = heap_Texture2D_float4(_1903).GatherRed(_42, float2(_2143, _2148));
                    float _2280 = _2279.x;
                    float _2281 = _2279.y;
                    float _2282 = _2279.z;
                    float _2283 = _2279.w;
                    float4 _2285 = heap_Texture2D_float4(_1903).GatherGreen(_42, float2(_2143, _2148));
                    float _2286 = _2285.x;
                    float _2287 = _2285.y;
                    float _2288 = _2285.z;
                    float _2289 = _2285.w;
                    float4 _2291 = heap_Texture2D_float4(_1903).GatherBlue(_42, float2(_2143, _2148));
                    float _2292 = _2291.x;
                    float _2293 = _2291.y;
                    float _2294 = _2291.z;
                    float _2295 = _2291.w;
                    float _2347 = asfloat((0u == (uint(0.0500000007450580596923828125f > _2293) & (-(uint(0.0500000007450580596923828125f > _2287) & ((0.0f == asfloat(_2266)) ? ((0.0500000007450580596923828125f > _2281) ? 4294967295u : 0u) : 0u))))) ? _2266 : 1065353216u);
                    float _2348 = _2171 * _2347;
                    float _2353 = _2348;
                    float _2354 = asfloat((0u == (uint(0.0500000007450580596923828125f > _2292) & (-(uint(0.0500000007450580596923828125f > _2286) & ((0.0f == asfloat(_2262)) ? ((0.0500000007450580596923828125f > _2280) ? 4294967295u : 0u) : 0u))))) ? _2262 : 1065353216u);
                    float _2355 = _2183 * _2354;
                    float _2360 = _2355;
                    float _2365 = asfloat((0u == (uint(0.0500000007450580596923828125f > _2294) & (-(uint(0.0500000007450580596923828125f > _2288) & ((0.0f == asfloat(_2270)) ? ((0.0500000007450580596923828125f > _2282) ? 4294967295u : 0u) : 0u))))) ? _2270 : 1065353216u);
                    float _2366 = _2194 * _2365;
                    float _2371 = _2366;
                    float _2375 = asfloat((0u == (uint(0.0500000007450580596923828125f > _2295) & (-(uint(0.0500000007450580596923828125f > _2289) & ((0.0f == asfloat(_2274)) ? ((0.0500000007450580596923828125f > _2283) ? 4294967295u : 0u) : 0u))))) ? _2274 : 1065353216u);
                    float _2376 = _2198 * _2375;
                    float _2381 = _2376;
                    uint _2484;
                    uint _2485;
                    uint _2486;
                    uint _2487;
                    uint _2488;
                    uint _2489;
                    uint _2490;
                    if ((0.0f < _2381) || ((0.0f < _2371) || ((0.0f < _2360) || (0.0f < _2353))))
                    {
                        float4 _2387 = heap_Texture2D_float4(_2023).GatherRed(_42, float2(_2143, _2148));
                        float _2389 = _2387.y;
                        float4 _2393 = heap_Texture2D_float4(_2023).GatherGreen(_42, float2(_2143, _2148));
                        float _2395 = _2393.y;
                        float4 _2399 = heap_Texture2D_float4(_2023).GatherBlue(_42, float2(_2143, _2148));
                        float _2401 = _2399.y;
                        float _2404 = _2360 + _2353;
                        float _2405 = _2371 + _2381;
                        float _2406 = _2404 + _2405;
                        float _2407 = 1.0f / _2406;
                        float _2408 = _2353 * _2407;
                        float _2410 = abs(_2407);
                        float _2413 = _2408;
                        float _2414 = _2360 * _2407;
                        float _2418 = _2414;
                        float _2419 = _2287 * _2413;
                        float _2421 = abs(_2413);
                        float _2425 = _2281 * _2413;
                        float _2430 = _2293 * _2413;
                        float _2435 = _2371 * _2407;
                        float _2439 = _2435;
                        float _2440 = _2381 * _2407;
                        float _2444 = _2440;
                        float _2457 = _2389 * _2413;
                        float _2462 = _2395 * _2413;
                        float _2467 = _2401 * _2413;
                        _2484 = 1065353216u;
                        _2485 = asuint(mad(_2282, _2439, mad(_2283, _2444, mad(_2280, _2418, _2425))));
                        _2486 = asuint(mad(_2288, _2439, mad(_2289, _2444, mad(_2286, _2418, _2419))));
                        _2487 = asuint(mad(_2294, _2439, mad(_2295, _2444, mad(_2292, _2418, _2430))));
                        _2488 = asuint(mad(_2399.z, _2439, mad(_2399.w, _2444, mad(_2399.x, _2418, _2467))));
                        _2489 = asuint(mad(_2387.z, _2439, mad(_2387.w, _2444, mad(_2387.x, _2418, _2457))));
                        _2490 = asuint(mad(_2393.z, _2439, mad(_2393.w, _2444, mad(_2393.x, _2418, _2462))));
                    }
                    else
                    {
                        _2484 = 0u;
                        _2485 = 0u;
                        _2486 = 0u;
                        _2487 = 0u;
                        _2488 = 0u;
                        _2489 = 0u;
                        _2490 = 0u;
                    }
                    float _2491 = asfloat(_2484);
                    float _2492 = _1815 * _2491;
                    float _2497 = _2492;
                    float4 _2500 = heap_Texture2D_float4(_1728).GatherRed(_42, float2(_1716, _2148));
                    float _2501 = _2500.x;
                    float _2502 = _2500.y;
                    float _2503 = _2500.z;
                    float _2504 = _2500.w;
                    float _2505 = _1810 * _2149;
                    float _2508 = _2505;
                    float _2509 = _2149 * _1780;
                    float _2512 = _2509;
                    float _2513 = _2165 * _1780;
                    float _2516 = _2513;
                    float _2523 = _2165 * _1810;
                    float _2526 = _2523;
                    float _2533 = _2501 - _236;
                    float _2534 = _675 * _2501;
                    float _2539 = _2502 - _236;
                    float _2540 = _675 * _2502;
                    float _2545 = _2503 - _236;
                    float _2546 = _675 * _2503;
                    float _2553 = _2504 - _236;
                    float _2554 = _675 * _2504;
                    uint _2559 = (abs(_2533) < (_2534)) ? 1065353216u : 0u;
                    uint _2562 = (abs(_2539) < (_2540)) ? 1065353216u : 0u;
                    uint _2565 = (abs(_2545) < (_2546)) ? 1065353216u : 0u;
                    uint _2568 = (abs(_2553) < (_2554)) ? 1065353216u : 0u;
                    uint _2572 = _1672 ? ((_1672 && (_357 >= _2501)) ? _2559 : 1065353216u) : _2559;
                    uint _2576 = _1672 ? ((_1672 && (_357 >= _2502)) ? _2562 : 1065353216u) : _2562;
                    uint _2580 = _1672 ? ((_1672 && (_357 >= _2503)) ? _2565 : 1065353216u) : _2565;
                    uint _2584 = _1672 ? ((_1672 && (_357 >= _2504)) ? _2568 : 1065353216u) : _2568;
                    float4 _2589 = heap_Texture2D_float4(_1903).GatherRed(_42, float2(_1716, _2148));
                    float _2590 = _2589.x;
                    float _2591 = _2589.y;
                    float _2592 = _2589.z;
                    float _2593 = _2589.w;
                    float4 _2595 = heap_Texture2D_float4(_1903).GatherGreen(_42, float2(_1716, _2148));
                    float _2596 = _2595.x;
                    float _2597 = _2595.y;
                    float _2598 = _2595.z;
                    float _2599 = _2595.w;
                    float4 _2601 = heap_Texture2D_float4(_1903).GatherBlue(_42, float2(_1716, _2148));
                    float _2602 = _2601.x;
                    float _2603 = _2601.y;
                    float _2604 = _2601.z;
                    float _2605 = _2601.w;
                    float _2657 = asfloat((0u == (uint(0.0500000007450580596923828125f > _2603) & (-(uint(0.0500000007450580596923828125f > _2597) & ((0.0f == asfloat(_2576)) ? ((0.0500000007450580596923828125f > _2591) ? 4294967295u : 0u) : 0u))))) ? _2576 : 1065353216u);
                    float _2658 = _2512 * _2657;
                    float _2663 = _2658;
                    float _2664 = asfloat((0u == (uint(0.0500000007450580596923828125f > _2602) & (-(uint(0.0500000007450580596923828125f > _2596) & ((0.0f == asfloat(_2572)) ? ((0.0500000007450580596923828125f > _2590) ? 4294967295u : 0u) : 0u))))) ? _2572 : 1065353216u);
                    float _2665 = _2508 * _2664;
                    float _2670 = _2665;
                    float _2675 = asfloat((0u == (uint(0.0500000007450580596923828125f > _2604) & (-(uint(0.0500000007450580596923828125f > _2598) & ((0.0f == asfloat(_2580)) ? ((0.0500000007450580596923828125f > _2592) ? 4294967295u : 0u) : 0u))))) ? _2580 : 1065353216u);
                    float _2676 = _2516 * _2675;
                    float _2681 = _2676;
                    float _2685 = asfloat((0u == (uint(0.0500000007450580596923828125f > _2605) & (-(uint(0.0500000007450580596923828125f > _2599) & ((0.0f == asfloat(_2584)) ? ((0.0500000007450580596923828125f > _2593) ? 4294967295u : 0u) : 0u))))) ? _2584 : 1065353216u);
                    float _2686 = _2526 * _2685;
                    float _2691 = _2686;
                    uint _2794;
                    uint _2795;
                    uint _2796;
                    uint _2797;
                    uint _2798;
                    uint _2799;
                    uint _2800;
                    if ((0.0f < _2691) || ((0.0f < _2681) || ((0.0f < _2670) || (0.0f < _2663))))
                    {
                        float4 _2697 = heap_Texture2D_float4(_2023).GatherRed(_42, float2(_1716, _2148));
                        float _2699 = _2697.y;
                        float4 _2703 = heap_Texture2D_float4(_2023).GatherGreen(_42, float2(_1716, _2148));
                        float _2705 = _2703.y;
                        float4 _2709 = heap_Texture2D_float4(_2023).GatherBlue(_42, float2(_1716, _2148));
                        float _2711 = _2709.y;
                        float _2714 = _2670 + _2663;
                        float _2715 = _2681 + _2691;
                        float _2716 = _2714 + _2715;
                        float _2717 = 1.0f / _2716;
                        float _2718 = _2663 * _2717;
                        float _2720 = abs(_2717);
                        float _2723 = _2718;
                        float _2724 = _2670 * _2717;
                        float _2728 = _2724;
                        float _2729 = _2597 * _2723;
                        float _2731 = abs(_2723);
                        float _2735 = _2603 * _2723;
                        float _2740 = _2591 * _2723;
                        float _2745 = _2681 * _2717;
                        float _2749 = _2745;
                        float _2750 = _2691 * _2717;
                        float _2754 = _2750;
                        float _2767 = _2699 * _2723;
                        float _2772 = _2705 * _2723;
                        float _2777 = _2711 * _2723;
                        _2794 = asuint(mad(_2592, _2749, mad(_2593, _2754, mad(_2590, _2728, _2740))));
                        _2795 = asuint(mad(_2598, _2749, mad(_2599, _2754, mad(_2596, _2728, _2729))));
                        _2796 = asuint(mad(_2604, _2749, mad(_2605, _2754, mad(_2602, _2728, _2735))));
                        _2797 = asuint(mad(_2709.z, _2749, mad(_2709.w, _2754, mad(_2709.x, _2728, _2777))));
                        _2798 = asuint(mad(_2697.z, _2749, mad(_2697.w, _2754, mad(_2697.x, _2728, _2767))));
                        _2799 = asuint(mad(_2703.z, _2749, mad(_2703.w, _2754, mad(_2703.x, _2728, _2772))));
                        _2800 = 1065353216u;
                    }
                    else
                    {
                        _2794 = 0u;
                        _2795 = 0u;
                        _2796 = 0u;
                        _2797 = 0u;
                        _2798 = 0u;
                        _2799 = 0u;
                        _2800 = 0u;
                    }
                    float _2801 = mad(_1754, _126, -0.5f);
                    float _2803 = frac(_2801);
                    float _2804 = 1.0f + floor(_2801);
                    float _2805 = 1.0f - _2803;
                    float _2806 = _2804 * _1637;
                    float _2810 = _2806;
                    float _2811 = asfloat(_2800);
                    float _2812 = _1797 * _2811;
                    float _2817 = _2812;
                    float _2818 = _2149 * _2803;
                    float _2819 = abs(_2803);
                    float _2822 = _2818;
                    float4 _2825 = heap_Texture2D_float4(_1728).GatherRed(_42, float2(_2810, _2148));
                    float _2826 = _2825.x;
                    float _2827 = _2825.y;
                    float _2828 = _2825.z;
                    float _2829 = _2825.w;
                    float _2834 = _2165 * _2803;
                    float _2837 = _2834;
                    float _2838 = _2805 * _2149;
                    float _2839 = abs(_2805);
                    float _2842 = _2838;
                    float _2843 = _2165 * _2805;
                    float _2846 = _2843;
                    float _2855 = _2826 - _236;
                    float _2856 = _675 * _2826;
                    float _2861 = _2827 - _236;
                    float _2862 = _675 * _2827;
                    float _2867 = _2828 - _236;
                    float _2868 = _675 * _2828;
                    float _2875 = _2829 - _236;
                    float _2876 = _675 * _2829;
                    uint _2881 = (abs(_2855) < (_2856)) ? 1065353216u : 0u;
                    uint _2884 = (abs(_2861) < (_2862)) ? 1065353216u : 0u;
                    uint _2887 = (abs(_2867) < (_2868)) ? 1065353216u : 0u;
                    uint _2890 = (abs(_2875) < (_2876)) ? 1065353216u : 0u;
                    uint _2894 = _1672 ? ((_1672 && (_357 >= _2826)) ? _2881 : 1065353216u) : _2881;
                    uint _2898 = _1672 ? ((_1672 && (_357 >= _2827)) ? _2884 : 1065353216u) : _2884;
                    uint _2902 = _1672 ? ((_1672 && (_357 >= _2828)) ? _2887 : 1065353216u) : _2887;
                    uint _2906 = _1672 ? ((_1672 && (_357 >= _2829)) ? _2890 : 1065353216u) : _2890;
                    float4 _2911 = heap_Texture2D_float4(_1903).GatherRed(_42, float2(_2810, _2148));
                    float _2912 = _2911.x;
                    float _2913 = _2911.y;
                    float _2914 = _2911.z;
                    float _2915 = _2911.w;
                    float4 _2917 = heap_Texture2D_float4(_1903).GatherGreen(_42, float2(_2810, _2148));
                    float _2918 = _2917.x;
                    float _2919 = _2917.y;
                    float _2920 = _2917.z;
                    float _2921 = _2917.w;
                    float4 _2923 = heap_Texture2D_float4(_1903).GatherBlue(_42, float2(_2810, _2148));
                    float _2924 = _2923.x;
                    float _2925 = _2923.y;
                    float _2926 = _2923.z;
                    float _2927 = _2923.w;
                    float _2979 = asfloat((0u == (uint(0.0500000007450580596923828125f > _2925) & (-(uint(0.0500000007450580596923828125f > _2919) & ((0.0f == asfloat(_2898)) ? ((0.0500000007450580596923828125f > _2913) ? 4294967295u : 0u) : 0u))))) ? _2898 : 1065353216u);
                    float _2980 = _2822 * _2979;
                    float _2985 = _2980;
                    float _2986 = asfloat((0u == (uint(0.0500000007450580596923828125f > _2924) & (-(uint(0.0500000007450580596923828125f > _2918) & ((0.0f == asfloat(_2894)) ? ((0.0500000007450580596923828125f > _2912) ? 4294967295u : 0u) : 0u))))) ? _2894 : 1065353216u);
                    float _2987 = _2842 * _2986;
                    float _2992 = _2987;
                    float _2997 = asfloat((0u == (uint(0.0500000007450580596923828125f > _2926) & (-(uint(0.0500000007450580596923828125f > _2920) & ((0.0f == asfloat(_2902)) ? ((0.0500000007450580596923828125f > _2914) ? 4294967295u : 0u) : 0u))))) ? _2902 : 1065353216u);
                    float _2998 = _2837 * _2997;
                    float _3003 = _2998;
                    float _3007 = asfloat((0u == (uint(0.0500000007450580596923828125f > _2927) & (-(uint(0.0500000007450580596923828125f > _2921) & ((0.0f == asfloat(_2906)) ? ((0.0500000007450580596923828125f > _2915) ? 4294967295u : 0u) : 0u))))) ? _2906 : 1065353216u);
                    float _3008 = _2846 * _3007;
                    float _3013 = _3008;
                    uint _3116;
                    uint _3117;
                    uint _3118;
                    uint _3119;
                    uint _3120;
                    uint _3121;
                    uint _3122;
                    if ((0.0f < _3013) || ((0.0f < _3003) || ((0.0f < _2992) || (0.0f < _2985))))
                    {
                        float4 _3019 = heap_Texture2D_float4(_2023).GatherRed(_42, float2(_2810, _2148));
                        float _3021 = _3019.y;
                        float4 _3025 = heap_Texture2D_float4(_2023).GatherGreen(_42, float2(_2810, _2148));
                        float _3027 = _3025.y;
                        float4 _3031 = heap_Texture2D_float4(_2023).GatherBlue(_42, float2(_2810, _2148));
                        float _3033 = _3031.y;
                        float _3036 = _2992 + _2985;
                        float _3037 = _3003 + _3013;
                        float _3038 = _3036 + _3037;
                        float _3039 = 1.0f / _3038;
                        float _3040 = _2985 * _3039;
                        float _3042 = abs(_3039);
                        float _3045 = _3040;
                        float _3046 = _2992 * _3039;
                        float _3050 = _3046;
                        float _3051 = _3003 * _3039;
                        float _3055 = _3051;
                        float _3056 = _3013 * _3039;
                        float _3060 = _3056;
                        float _3061 = _2913 * _3045;
                        float _3063 = abs(_3045);
                        float _3067 = _2919 * _3045;
                        float _3072 = _2925 * _3045;
                        float _3089 = _3021 * _3045;
                        float _3094 = _3027 * _3045;
                        float _3099 = _3033 * _3045;
                        _3116 = asuint(mad(_2914, _3055, mad(_2915, _3060, mad(_2912, _3050, _3061))));
                        _3117 = asuint(mad(_2920, _3055, mad(_2921, _3060, mad(_2918, _3050, _3067))));
                        _3118 = asuint(mad(_2926, _3055, mad(_2927, _3060, mad(_2924, _3050, _3072))));
                        _3119 = asuint(mad(_3031.z, _3055, mad(_3031.w, _3060, mad(_3031.x, _3050, _3099))));
                        _3120 = asuint(mad(_3019.z, _3055, mad(_3019.w, _3060, mad(_3019.x, _3050, _3089))));
                        _3121 = asuint(mad(_3025.z, _3055, mad(_3025.w, _3060, mad(_3025.x, _3050, _3094))));
                        _3122 = 1065353216u;
                    }
                    else
                    {
                        _3116 = 0u;
                        _3117 = 0u;
                        _3118 = 0u;
                        _3119 = 0u;
                        _3120 = 0u;
                        _3121 = 0u;
                        _3122 = 0u;
                    }
                    float _3123 = mad(_1766, _127, -0.5f);
                    float _3125 = frac(_3123);
                    float _3126 = 1.0f + floor(_3123);
                    float _3127 = _3125 * _1780;
                    float _3128 = abs(_3125);
                    float _3131 = _3127;
                    float _3132 = _3126 * _1639;
                    float _3136 = _3132;
                    float _3137 = asfloat(_3122);
                    float _3138 = _1802 * _3137;
                    float _3143 = _3138;
                    float _3144 = _1810 * _3125;
                    float _3147 = _3144;
                    float4 _3150 = heap_Texture2D_float4(_1728).GatherRed(_42, float2(_1716, _3136));
                    float _3151 = _3150.x;
                    float _3152 = _3150.y;
                    float _3153 = _3150.z;
                    float _3154 = _3150.w;
                    float _3157 = 1.0f - _3125;
                    float _3166 = _3157 * _1780;
                    float _3167 = abs(_3157);
                    float _3170 = _3166;
                    float _3171 = _3157 * _1810;
                    float _3174 = _3171;
                    float _3177 = _3151 - _236;
                    float _3178 = _675 * _3151;
                    float _3183 = _3152 - _236;
                    float _3184 = _675 * _3152;
                    float _3189 = _3153 - _236;
                    float _3190 = _675 * _3153;
                    float _3197 = _3154 - _236;
                    float _3198 = _675 * _3154;
                    uint _3203 = (abs(_3177) < (_3178)) ? 1065353216u : 0u;
                    uint _3206 = (abs(_3183) < (_3184)) ? 1065353216u : 0u;
                    uint _3209 = (abs(_3189) < (_3190)) ? 1065353216u : 0u;
                    uint _3212 = (abs(_3197) < (_3198)) ? 1065353216u : 0u;
                    uint _3216 = _1672 ? ((_1672 && (_357 >= _3151)) ? _3203 : 1065353216u) : _3203;
                    uint _3220 = _1672 ? ((_1672 && (_357 >= _3152)) ? _3206 : 1065353216u) : _3206;
                    uint _3224 = _1672 ? ((_1672 && (_357 >= _3153)) ? _3209 : 1065353216u) : _3209;
                    uint _3228 = _1672 ? ((_1672 && (_357 >= _3154)) ? _3212 : 1065353216u) : _3212;
                    float4 _3233 = heap_Texture2D_float4(_1903).GatherRed(_42, float2(_1716, _3136));
                    float _3234 = _3233.x;
                    float _3235 = _3233.y;
                    float _3236 = _3233.z;
                    float _3237 = _3233.w;
                    float4 _3239 = heap_Texture2D_float4(_1903).GatherGreen(_42, float2(_1716, _3136));
                    float _3240 = _3239.x;
                    float _3241 = _3239.y;
                    float _3242 = _3239.z;
                    float _3243 = _3239.w;
                    float4 _3245 = heap_Texture2D_float4(_1903).GatherBlue(_42, float2(_1716, _3136));
                    float _3246 = _3245.x;
                    float _3247 = _3245.y;
                    float _3248 = _3245.z;
                    float _3249 = _3245.w;
                    float _3301 = asfloat((0u == (uint(0.0500000007450580596923828125f > _3247) & (-(uint(0.0500000007450580596923828125f > _3241) & ((0.0f == asfloat(_3220)) ? ((0.0500000007450580596923828125f > _3235) ? 4294967295u : 0u) : 0u))))) ? _3220 : 1065353216u);
                    float _3302 = _3131 * _3301;
                    float _3307 = _3302;
                    float _3308 = asfloat((0u == (uint(0.0500000007450580596923828125f > _3246) & (-(uint(0.0500000007450580596923828125f > _3240) & ((0.0f == asfloat(_3216)) ? ((0.0500000007450580596923828125f > _3234) ? 4294967295u : 0u) : 0u))))) ? _3216 : 1065353216u);
                    float _3309 = _3147 * _3308;
                    float _3314 = _3309;
                    float _3319 = asfloat((0u == (uint(0.0500000007450580596923828125f > _3248) & (-(uint(0.0500000007450580596923828125f > _3242) & ((0.0f == asfloat(_3224)) ? ((0.0500000007450580596923828125f > _3236) ? 4294967295u : 0u) : 0u))))) ? _3224 : 1065353216u);
                    float _3320 = _3170 * _3319;
                    float _3325 = _3320;
                    float _3329 = asfloat((0u == (uint(0.0500000007450580596923828125f > _3249) & (-(uint(0.0500000007450580596923828125f > _3243) & ((0.0f == asfloat(_3228)) ? ((0.0500000007450580596923828125f > _3237) ? 4294967295u : 0u) : 0u))))) ? _3228 : 1065353216u);
                    float _3330 = _3174 * _3329;
                    float _3335 = _3330;
                    uint _3438;
                    uint _3439;
                    uint _3440;
                    uint _3441;
                    uint _3442;
                    uint _3443;
                    uint _3444;
                    if ((0.0f < _3335) || ((0.0f < _3325) || ((0.0f < _3314) || (0.0f < _3307))))
                    {
                        float4 _3341 = heap_Texture2D_float4(_2023).GatherRed(_42, float2(_1716, _3136));
                        float _3343 = _3341.y;
                        float4 _3347 = heap_Texture2D_float4(_2023).GatherGreen(_42, float2(_1716, _3136));
                        float _3349 = _3347.y;
                        float4 _3353 = heap_Texture2D_float4(_2023).GatherBlue(_42, float2(_1716, _3136));
                        float _3355 = _3353.y;
                        float _3358 = _3314 + _3307;
                        float _3359 = _3325 + _3335;
                        float _3360 = _3358 + _3359;
                        float _3361 = 1.0f / _3360;
                        float _3362 = _3307 * _3361;
                        float _3364 = abs(_3361);
                        float _3367 = _3362;
                        float _3368 = _3314 * _3361;
                        float _3372 = _3368;
                        float _3373 = _3241 * _3367;
                        float _3375 = abs(_3367);
                        float _3379 = _3235 * _3367;
                        float _3384 = _3247 * _3367;
                        float _3389 = _3325 * _3361;
                        float _3393 = _3389;
                        float _3394 = _3335 * _3361;
                        float _3398 = _3394;
                        float _3411 = _3343 * _3367;
                        float _3416 = _3349 * _3367;
                        float _3421 = _3355 * _3367;
                        _3438 = asuint(mad(_3236, _3393, mad(_3237, _3398, mad(_3234, _3372, _3379))));
                        _3439 = asuint(mad(_3242, _3393, mad(_3243, _3398, mad(_3240, _3372, _3373))));
                        _3440 = asuint(mad(_3248, _3393, mad(_3249, _3398, mad(_3246, _3372, _3384))));
                        _3441 = asuint(mad(_3353.z, _3393, mad(_3353.w, _3398, mad(_3353.x, _3372, _3421))));
                        _3442 = asuint(mad(_3341.z, _3393, mad(_3341.w, _3398, mad(_3341.x, _3372, _3411))));
                        _3443 = asuint(mad(_3347.z, _3393, mad(_3347.w, _3398, mad(_3347.x, _3372, _3416))));
                        _3444 = 1065353216u;
                    }
                    else
                    {
                        _3438 = 0u;
                        _3439 = 0u;
                        _3440 = 0u;
                        _3441 = 0u;
                        _3442 = 0u;
                        _3443 = 0u;
                        _3444 = 0u;
                    }
                    float _3445 = _2497 + _2156;
                    float _3446 = asfloat(_3444);
                    float _3447 = _1792 * _3446;
                    float _3452 = _3447;
                    float _3453 = _3445 + _2817;
                    float _3455 = mad(asfloat(_3442), _3452, mad(asfloat(_3120), _3143, mad(asfloat(_2798), _2817, mad(asfloat(_2489), _2497, _2200))));
                    float _3457 = mad(asfloat(_3443), _3452, mad(asfloat(_3121), _3143, mad(asfloat(_2799), _2817, mad(asfloat(_2490), _2497, _2185))));
                    float _3459 = mad(asfloat(_3441), _3452, mad(asfloat(_3119), _3143, mad(asfloat(_2797), _2817, mad(asfloat(_2488), _2497, _2173))));
                    float _3461 = mad(_3452, asfloat(_3438), mad(_3143, asfloat(_3116), mad(_2817, asfloat(_2794), mad(_2497, asfloat(_2485), _2206))));
                    float _3462 = _3453 + _3143;
                    float _3464 = mad(_3452, asfloat(_3439), mad(_3143, asfloat(_3117), mad(_2817, asfloat(_2795), mad(_2497, asfloat(_2486), _2218))));
                    float _3466 = mad(_3452, asfloat(_3440), mad(_3143, asfloat(_3118), mad(_2817, asfloat(_2796), mad(_2497, asfloat(_2487), _2212))));
                    float _3467 = mad(_1792, _3446, _3462);
                    bool _3470 = (0.0f < _3467) || (0.0f > _3467);
                    float _3471 = 1.0f / _3467;
                    float _3472 = _3470 ? _3471 : _1792;
                    float _3473 = _3455 * _3472;
                    float _3475 = abs(_3472);
                    float _3480 = _3457 * _3472;
                    float _3486 = _3459 * _3472;
                    float _3492 = _3461 * _3472;
                    float _3498 = _3464 * _3472;
                    float _3504 = _3466 * _3472;
                    float _3510 = 1.0f + _1638;
                    float _3511 = 1.0f + _1675;
                    float _3512 = _1635 - _1638;
                    float _3513 = _1668 - _1675;
                    float _3514 = _3510 * _1637;
                    float _3518 = _3514;
                    float _3519 = max(0.0f, _3470 ? (_3486) : _3459);
                    float _3520 = max(0.0f, _3470 ? (_3492) : _3461);
                    float _3522 = 1.0f - _3512;
                    float _3523 = 1.0f - _3513;
                    float _3524 = _3511 * _1639;
                    float _3528 = _3524;
                    float _3529 = max(0.0f, _3470 ? (_3498) : _3464);
                    float _3531 = _3513 * _3512;
                    float _3532 = abs(_3513);
                    float _3533 = abs(_3512);
                    float _3536 = _3531;
                    float _3537 = _3522 * _3513;
                    float _3538 = abs(_3522);
                    float _3541 = _3537;
                    float _3542 = max(0.0f, _3470 ? (_3504) : _3466);
                    float4 _3546 = heap_Texture2D_float4(_1728).GatherRed(_42, float2(_3518, _3528));
                    float _3547 = _3546.x;
                    float _3548 = _3546.y;
                    float _3549 = _3546.z;
                    float _3550 = _3546.w;
                    float _3551 = max(0.0f, _3470 ? (_3473) : _3455);
                    float _3552 = max(0.0f, _3470 ? (_3480) : _3457);
                    float _3553 = _3523 * _3512;
                    float _3554 = abs(_3523);
                    float _3557 = _3553;
                    float _3558 = _3523 * _3522;
                    float _3561 = _3558;
                    float _3562 = _3547 - _236;
                    float _3563 = _675 * _3547;
                    float _3568 = _3548 - _236;
                    float _3569 = _675 * _3548;
                    float _3574 = _3549 - _236;
                    float _3575 = _675 * _3549;
                    float _3582 = _3550 - _236;
                    float _3583 = _675 * _3550;
                    uint _3588 = (abs(_3562) < (_3563)) ? 1065353216u : 0u;
                    uint _3591 = (abs(_3568) < (_3569)) ? 1065353216u : 0u;
                    uint _3594 = (abs(_3574) < (_3575)) ? 1065353216u : 0u;
                    uint _3597 = (abs(_3582) < (_3583)) ? 1065353216u : 0u;
                    uint _3601 = _1672 ? ((_1672 && (_357 >= _3547)) ? _3588 : 1065353216u) : _3588;
                    uint _3605 = _1672 ? ((_1672 && (_357 >= _3548)) ? _3591 : 1065353216u) : _3591;
                    uint _3609 = _1672 ? ((_1672 && (_357 >= _3549)) ? _3594 : 1065353216u) : _3594;
                    uint _3613 = _1672 ? ((_1672 && (_357 >= _3550)) ? _3597 : 1065353216u) : _3597;
                    float4 _3618 = heap_Texture2D_float4(_1903).GatherRed(_42, float2(_3518, _3528));
                    float4 _3624 = heap_Texture2D_float4(_1903).GatherGreen(_42, float2(_3518, _3528));
                    float4 _3630 = heap_Texture2D_float4(_1903).GatherBlue(_42, float2(_3518, _3528));
                    float _3684 = asfloat((0u == (uint(0.0500000007450580596923828125f > _3630.x) & (-(uint(0.0500000007450580596923828125f > _3624.x) & ((0.0f == asfloat(_3601)) ? ((0.0500000007450580596923828125f > _3618.x) ? 4294967295u : 0u) : 0u))))) ? _3601 : 1065353216u);
                    float _3685 = _3541 * _3684;
                    float _3690 = _3685;
                    float _3696 = asfloat((0u == (uint(0.0500000007450580596923828125f > _3630.y) & (-(uint(0.0500000007450580596923828125f > _3624.y) & ((0.0f == asfloat(_3605)) ? ((0.0500000007450580596923828125f > _3618.y) ? 4294967295u : 0u) : 0u))))) ? _3605 : 1065353216u);
                    float _3697 = _3536 * _3696;
                    float _3702 = _3697;
                    float _3703 = asfloat((0u == (uint(0.0500000007450580596923828125f > _3630.z) & (-(uint(0.0500000007450580596923828125f > _3624.z) & ((0.0f == asfloat(_3609)) ? ((0.0500000007450580596923828125f > _3618.z) ? 4294967295u : 0u) : 0u))))) ? _3609 : 1065353216u);
                    float _3704 = _3557 * _3703;
                    float _3709 = _3704;
                    float _3711 = asfloat((0u == (uint(0.0500000007450580596923828125f > _3630.w) & (-(uint(0.0500000007450580596923828125f > _3624.w) & ((0.0f == asfloat(_3613)) ? ((0.0500000007450580596923828125f > _3618.w) ? 4294967295u : 0u) : 0u))))) ? _3613 : 1065353216u);
                    float _3712 = _3561 * _3711;
                    float _3717 = _3712;
                    uint _3768;
                    if ((0.0f < _3717) || ((0.0f < _3709) || ((0.0f < _3690) || (0.0f < _3702))))
                    {
                        float4 _3726 = heap_Texture2D_float4(_1903).GatherAlpha(_42, float2(_3518, _3528));
                        float _3728 = _3726.y;
                        float _3731 = _3690 + _3702;
                        float _3732 = _3709 + _3717;
                        float _3733 = _3731 + _3732;
                        float _3734 = 1.0f / _3733;
                        float _3735 = _3702 * _3734;
                        float _3737 = abs(_3734);
                        float _3740 = _3735;
                        float _3741 = _3690 * _3734;
                        float _3746 = _3717 * _3734;
                        float _3751 = _3709 * _3734;
                        float _3756 = _3728 * _3740;
                        _3768 = asuint(mad(3.0f, mad(_3726.z, _3751, mad(_3726.w, _3746, mad(_3726.x, _3741, _3756))), 1.0f));
                    }
                    else
                    {
                        _3768 = 0u;
                    }
                    float _3769 = asfloat(_3768);
                    uint _7841;
                    uint _7844;
                    uint _7847;
                    uint _7850;
                    uint _7853;
                    uint _7856;
                    uint _7859;
                    if (0.0f < _3769)
                    {
                        float _3771 = 1.0f / _1621;
                        float _3775 = asfloat(_1537);
                        float _3776 = _3771 * _3775;
                        float _3777 = abs(_3771);
                        float _3781 = _3776;
                        float _3782 = asfloat(_1535);
                        float _3783 = _3771 * _3782;
                        float _3787 = _3783;
                        float _3788 = asfloat(_1536);
                        float _3789 = _3771 * _3788;
                        float _3793 = _3789;
                        float _3795 = asfloat(_1529);
                        float _3796 = _3771 * _3795;
                        float _3800 = _3796;
                        float _3801 = _3781 * _3781;
                        float _3802 = asfloat(_1531);
                        float _3803 = _3771 * _3802;
                        float _3807 = _3803;
                        float _3808 = _3793 * _3793;
                        uint _3809 = uint(min(int(4u), int(uint(int(ceil(_3769))) + uint(_685))));
                        float _3810 = _3800 * _3800;
                        float _3812 = (-0.0f) - _3801;
                        uint _3822 = table_lists.Load((((((_81 + 416u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                        bool _3823 = int(_3822) < int(0u);
                        uint _3836;
                        if (_3823)
                        {
                            _3836 = _3822 << 4u;
                        }
                        else
                        {
                            uint _3829 = min(_3822, 2097151u);
                            _3836 = view_shifts.Load(((_3829) << 2u));
                        }
                        float _3840 = asfloat(heap_ByteAddressBuffer(min((_3823 ? 606783u : _3822), 999999u)).Load(((_3836) & 0xFFFFFFFCu)));
                        float _3841 = _3787 * _3787;
                        float _3843 = (-0.0f) - _3808;
                        float _3846 = (-0.0f) - _3810;
                        float _3849 = sqrt(abs(mad(_3771, asfloat(_1539), _3812)));
                        float _3851 = (-0.0f) - _3841;
                        float _3853 = asfloat(_1530);
                        float _3854 = _3771 * _3853;
                        float _3858 = _3854;
                        float _3860 = sqrt(abs(mad(_3771, asfloat(_1538), _3843)));
                        float _3861 = _3858 * _3858;
                        float _3863 = sqrt(abs(mad(_3771, asfloat(_1540), _3851)));
                        float _3864 = _3849 + _3849;
                        float _3865 = mad(2.0f, _3849, _3781);
                        float _3868 = (-0.0f) - _3861;
                        float _3870 = 1.430799961090087890625f * _3849;
                        float _3872 = mad(2.0f, _3860, _3793);
                        float _3874 = (-0.0f) - _3864;
                        float _3875 = mad(_3771, _3775, _3874);
                        float _3877 = _3840 * _3552;
                        float _3878 = abs(_3840);
                        float _3882 = _3877;
                        float _3884 = _3807 * _3807;
                        float _3885 = _3840 * _3551;
                        float _3889 = _3885;
                        float _3891 = _3863 + _3863;
                        float _3892 = mad(2.0f, _3863, _3787);
                        float _3894 = min(_3882, _3875);
                        float _3908 = ((((asuint(_3882) & 2147483647u) > 2139095040u) || ((asuint(_3875) & 2147483647u) > 2139095040u)) || ((asuint(_3865) & 2147483647u) > 2139095040u)) ? min(_3894, _3865) : max(_3894, min(max(_3882, _3875), _3865));
                        float _3910 = (-0.0f) - _3884;
                        float _3913 = (-0.0f) - _3891;
                        float _3914 = mad(_3771, _3782, _3913);
                        float _3916 = _3860 + _3860;
                        float _3917 = 0.7153999805450439453125f * _3882;
                        float _3919 = _3840 * _3519;
                        float _3923 = _3919;
                        float _3927 = min(_3889, _3914);
                        float _3940 = ((((asuint(_3889) & 2147483647u) > 2139095040u) || ((asuint(_3914) & 2147483647u) > 2139095040u)) || ((asuint(_3892) & 2147483647u) > 2139095040u)) ? min(_3927, _3892) : max(_3927, min(max(_3889, _3914), _3892));
                        float _3941 = 0.7153999805450439453125f * _3908;
                        float _3942 = (-0.0f) - _3916;
                        float _3943 = mad(_3771, _3788, _3942);
                        float _3946 = sqrt(abs(mad(_3771, asfloat(_1533), _3910)));
                        float _3949 = 1.0f / float(int(_3809));
                        float _3951 = min(_3923, _3943);
                        float _3964 = ((((asuint(_3923) & 2147483647u) > 2139095040u) || ((asuint(_3943) & 2147483647u) > 2139095040u)) || ((asuint(_3872) & 2147483647u) > 2139095040u)) ? min(_3951, _3872) : max(_3951, min(max(_3923, _3943), _3872));
                        float _3966 = sqrt(abs(mad(_3771, asfloat(_1532), _3868)));
                        float _3967 = mad(0.1441999971866607666015625f, _3860, mad(0.425000011920928955078125f, _3863, _3870));
                        float _3971 = _3908 - _1575;
                        float _3974 = sqrt(abs(mad(_3771, asfloat(_1534), _3846)));
                        float _3975 = _3946 + _3946;
                        float _3976 = 1.0f - _3949;
                        float _3978 = mad(2.0f, _3946, _3807);
                        float _3980 = mad(0.07209999859333038330078125f, _3923, mad(0.2125000059604644775390625f, _3889, _3917)) - mad(0.07209999859333038330078125f, _3964, mad(0.2125000059604644775390625f, _3940, _3941));
                        float _3981 = _3966 + _3966;
                        float _3982 = 1.0f / _3967;
                        float _3983 = (-0.0f) - _3975;
                        float _3984 = mad(_3771, _3802, _3983);
                        float _3986 = mad(2.0f, _3966, _3858);
                        float _3989 = abs(_3980) - _3967;
                        float _3990 = _3974 + _3974;
                        float _3991 = (-0.0f) - _3981;
                        float _3992 = mad(_3771, _3853, _3991);
                        float _3994 = mad(2.0f, _3974, _3800);
                        float _3997 = min(_3542, _3984);
                        float _4011 = (-0.0f) - _3990;
                        float _4012 = mad(_3771, _3795, _4011);
                        float _4015 = min(_3529, _3992);
                        float _4029 = _3982 * _3989;
                        float _4032 = min(_3520, _4012);
                        float _4046 = asfloat(_685 ? asuint(_3976) : 1065353216u);
                        float _4047 = 0.20000000298023223876953125f - _4046;
                        float _4049 = _3940 - _1566;
                        float _4050 = _3964 - _1584;
                        float _4051 = (((((asuint(_3529) & 2147483647u) > 2139095040u) || ((asuint(_3992) & 2147483647u) > 2139095040u)) || ((asuint(_3986) & 2147483647u) > 2139095040u)) ? min(_4015, _3986) : max(_4015, min(max(_3529, _3992), _3986))) - _1602;
                        float _4052 = (((((asuint(_3520) & 2147483647u) > 2139095040u) || ((asuint(_4012) & 2147483647u) > 2139095040u)) || ((asuint(_3994) & 2147483647u) > 2139095040u)) ? min(_4032, _3994) : max(_4032, min(max(_3520, _4012), _3994))) - _1593;
                        float _4053 = mad(clamp(_4029, 0.0f, 1.0f), _4047, _4046);
                        float _4054 = (((((asuint(_3542) & 2147483647u) > 2139095040u) || ((asuint(_3984) & 2147483647u) > 2139095040u)) || ((asuint(_3978) & 2147483647u) > 2139095040u)) ? min(_3997, _3978) : max(_3997, min(max(_3542, _3984), _3978))) - _1610;
                        float _4055 = 0.3333333432674407958984375f * float(int(4294967295u + _3809));
                        _7841 = asuint(mad(_4054, _4053, _1610));
                        _7844 = asuint(mad(_4051, _4053, _1602));
                        _7847 = asuint(mad(_4052, _4053, _1593));
                        _7850 = asuint(mad(_4053, _4050, _1584));
                        _7853 = asuint(mad(_4053, _3971, _1575));
                        _7856 = asuint(mad(_4053, _4049, _1566));
                        _7859 = asuint(_4055);
                    }
                    else
                    {
                        _7841 = _1611;
                        _7844 = _1603;
                        _7847 = _1594;
                        _7850 = _1585;
                        _7853 = _1576;
                        _7856 = _1567;
                        _7859 = 0u;
                    }
                    _7842 = _7841;
                    _7845 = _7844;
                    _7848 = _7847;
                    _7851 = _7850;
                    _7854 = _7853;
                    _7857 = _7856;
                    _7860 = _7859;
                }
                _7843 = _7842;
                _7846 = _7845;
                _7849 = _7848;
                _7852 = _7851;
                _7855 = _7854;
                _7858 = _7857;
                _7861 = _7860;
            }
            else
            {
                _7843 = _1611;
                _7846 = _1603;
                _7849 = _1594;
                _7852 = _1585;
                _7855 = _1576;
                _7858 = _1567;
                _7861 = 0u;
            }
            _4070 = _7843;
            _4071 = _7846;
            _4072 = _7849;
            _4073 = _7852;
            _4074 = _7855;
            _4075 = _7858;
            _4076 = _7861;
        }
        else
        {
            _4070 = _1611;
            _4071 = _1603;
            _4072 = _1594;
            _4073 = _1585;
            _4074 = _1576;
            _4075 = _1567;
            _4076 = 0u;
        }
        float _4077 = asfloat(_4071);
        float _4079 = asfloat(_4072);
        float _4081 = asfloat(_4070);
        uint _7252;
        uint _7253;
        uint _7254;
        uint _7255;
        uint _7256;
        uint _7257;
        if (((0.0f < _4079) || (0.0f < _4077)) || (0.0f < _4081))
        {
            uint _7830;
            uint _7832;
            uint _7834;
            uint _7836;
            uint _7838;
            uint _7840;
            if (_357 < _236)
            {
                uint _4088 = (_102 + 2320u) >> 2u;
                float4 _4096 = asfloat(uint4(_451, _451, heap_ByteAddressBuffer(_103).Load(((_4088 + 2u) << 2u)), heap_ByteAddressBuffer(_103).Load(((_4088 + 3u) << 2u))));
                float _4098 = _4096.w;
                float _4099 = _4098 + _4098;
                bool _4100 = _236 == _4099;
                uint _4110 = table_lists.Load((((((_81 + 256u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                bool _4111 = int(_4110) < int(0u);
                uint _4113 = _4110 << 4u;
                uint _4114 = min((_4111 ? 606783u : _4110), 999999u);
                uint _4125 = table_lists.Load((((((_81 + 352u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                bool _4126 = int(_4125) < int(0u);
                uint _4128 = _4125 << 4u;
                uint _4129 = min((_4126 ? 606783u : _4125), 999999u);
                uint _4142 = min(table_lists.Load((((((_81 + 2848u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                uint _5552;
                uint _5553;
                uint _5554;
                uint _5555;
                uint _5556;
                uint _5557;
                uint _5558;
                uint _5559;
                uint _5560;
                uint _5561;
                uint _5562;
                uint _5563;
                uint _5564;
                if (_4100)
                {
                    uint _4148 = 63u & uint(int(_307));
                    uint _4150 = 63u & uint(int(_220));
                    float _4151 = max(0.0f, _377);
                    float _4152 = 0.199999988079071044921875f - _4151;
                    float _4154 = 5.000000476837158203125f * _4152;
                    uint _4165 = table_lists.Load((((((_81 + 288u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                    bool _4166 = int(_4165) < int(0u);
                    uint _4169 = min((_4166 ? 606783u : _4165), 999999u);
                    uint _4179;
                    if (_4166)
                    {
                        _4179 = _4165 << 4u;
                    }
                    else
                    {
                        uint _4172 = min(_4165, 2097151u);
                        _4179 = view_shifts.Load(((_4172) << 2u));
                    }
                    uint _4180 = 1520u + _4179;
                    uint _4199 = min(table_lists.Load((((((_81 + 2400u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                    uint _4210 = (_102 + 1312u) >> 2u;
                    float3 _4220 = asfloat(heap_ByteAddressBuffer(_103).Load3(((_4210) << 2u)));
                    float _4221 = _4220.x;
                    float _4222 = _4220.y;
                    uint _4226 = (_102 + 1328u) >> 2u;
                    float3 _4236 = asfloat(heap_ByteAddressBuffer(_103).Load3(((_4226) << 2u)));
                    float _4237 = _4236.x;
                    float _4239 = _4236.z;
                    uint _4247;
                    if (_4111)
                    {
                        _4247 = _4113;
                    }
                    else
                    {
                        uint _4240 = min(_4110, 2097151u);
                        _4247 = view_shifts.Load(((_4240) << 2u));
                    }
                    uint _4248 = 600u + _4247;
                    uint _4252 = ((_4248 < _4247) ? 600u : _4248) >> 2u;
                    float2 _4259 = asfloat(heap_ByteAddressBuffer(_4114).Load2(((_4252) << 2u)));
                    uint _4271 = table_lists.Load((((((_80 + 864u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                    bool _4272 = int(_4271) < int(0u);
                    uint _4276 = min((_4272 ? 606783u : _4271), 999999u);
                    uint _4280 = ((_4272 ? (_4271 << 4u) : 0u) + 192u) >> 2u;
                    float3 _4290 = asfloat(heap_ByteAddressBuffer(_4276).Load3(((_4280) << 2u)));
                    float _4291 = _4290.x;
                    float _4292 = _4290.y;
                    float _4294 = 4.0f * clamp(_4154, 0.0f, 1.0f);
                    float _4298 = float(heap_ByteAddressBuffer(_4169).Load(((((_4180 < _4179) ? 1520u : _4180)) & 0xFFFFFFFCu)) & 15u);
                    float _4299 = (-0.0f) - _4259.x;
                    float _4300 = _4299 - _4291;
                    float _4301 = _4096.z - _4290.z;
                    uint _4304 = (_102 + 1296u) >> 2u;
                    float4 _4312 = asfloat(uint4(_451, _451, heap_ByteAddressBuffer(_103).Load(((_4304 + 2u) << 2u)), heap_ByteAddressBuffer(_103).Load(((_4304 + 3u) << 2u))));
                    float _4313 = _4312.z;
                    float _4314 = _4312.w;
                    float _4318 = (-0.0f) - _4259.y;
                    float _4319 = _4318 - _4292;
                    float _4322 = _4319 * _383;
                    float _4324 = abs(_383);
                    float _4328 = _4319 * _4319;
                    float _4331 = mad(_4301, _377, mad(_4300, _389, _4322));
                    float _4333 = _4220.z - mad(_4301, _4301, mad(_4300, _4300, _4328));
                    float _4336 = sqrt(mad(_4331, _4331, _4333)) - _4331;
                    float _4337 = (-0.0f) - _4291;
                    float _4338 = mad(_4336, _389, _4337);
                    float _4339 = (-0.0f) - _4292;
                    float _4340 = mad(_4336, _383, _4339);
                    float _4343 = mad(0.00150000001303851604461669921875f, frac(mad(0.61803400516510009765625f, _4298, heap_Texture2DArray_float4(_4199).Load(int4(uint3(_4148, _4150, 0u), 0u)).x)), -0.000750000006519258022308349609375f);
                    float _4346 = mad(0.00150000001303851604461669921875f, frac(mad(0.61803400516510009765625f, _4298, heap_Texture2DArray_float4(_4199).Load(int4(uint3(_4150, _4148, 0u), 0u)).x)), -0.000750000006519258022308349609375f);
                    float _4347 = _4221 + _4343;
                    float _4348 = _4222 + _4346;
                    uint _4355 = (_102 + 1136u) >> 2u;
                    float2 _4362 = asfloat(heap_ByteAddressBuffer(_103).Load2(((_4355) << 2u)));
                    uint _4364 = asuint(_4362.x);
                    uint _4366 = asuint(_4362.y);
                    uint _4377 = min(table_lists.Load((((((_81 + 1408u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                    float4 _4382 = heap_Texture2D_float4(_4377).SampleLevel(_43, float2(mad(2.0f, mad(_4314, _4338, _4221), _4343), mad(2.0f, mad(_4314, _4340, _4222), _4346)), _4294);
                    float _4384 = _4382.x;
                    float _4385 = _4382.y;
                    float4 _4386 = heap_Texture2D_float4(_4377).SampleLevel(_43, float2(mad(_4313, _4338, _4347), mad(_4313, _4340, _4348)), _4294);
                    float _4388 = _4386.z;
                    uint _4398 = table_lists.Load((((((_81 + 3168u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                    bool _4399 = int(_4398) < int(0u);
                    uint _4402 = _4399 ? (_4398 << 4u) : 0u;
                    uint _4403 = min((_4399 ? 606783u : _4398), 999999u);
                    uint _4408 = (_4402 + 144u) >> 2u;
                    float3 _4418 = asfloat(heap_ByteAddressBuffer(_4403).Load3(((_4408) << 2u)));
                    float _4420 = _4418.y;
                    uint _4424 = (_4402 + 160u) >> 2u;
                    float3 _4434 = asfloat(heap_ByteAddressBuffer(_4403).Load3(((_4424) << 2u)));
                    float _4436 = _4434.y;
                    float _4438 = _4436 * _383;
                    float _4444 = mad(_4434.z, _377, mad(_4434.x, _389, _4438));
                    float _4445 = _4384 * _4388;
                    float _4450 = _4445;
                    float _4451 = 1.0f - _4388;
                    float _4452 = _4237 * _4450;
                    float _4458 = _4385 * _4451;
                    float _4464 = _4420 * _383;
                    float _4470 = clamp(mad(_4458, _4236.y, _4452), 0.0f, 1.0f);
                    float _4472 = _4470 * _4470;
                    float _4473 = mad(_4418.z, _377, mad(_4418.x, _389, _4464));
                    uint _4476 = (_102 + 672u) >> 2u;
                    float3 _4486 = asfloat(heap_ByteAddressBuffer(_103).Load3(((_4476) << 2u)));
                    float _4487 = _4486.x;
                    float _4488 = _4486.y;
                    float _4489 = _4486.z;
                    uint _4492 = (_102 + 688u) >> 2u;
                    float3 _4502 = asfloat(heap_ByteAddressBuffer(_103).Load3(((_4492) << 2u)));
                    float _4503 = _4502.x;
                    float _4504 = _4502.y;
                    float _4505 = _4502.z;
                    float _4506 = abs(_4473);
                    float _4510 = 1.0f - _4506;
                    bool _4512 = 0.0f < _4473;
                    float _4515 = sqrt(_4510);
                    float _4516 = mad(_4506, mad(_4506, mad(_4506, -0.0187292993068695068359375f, 0.074261002242565155029296875f), -0.212114393711090087890625f), 1.570728778839111328125f);
                    float _4518 = _4515 * _4516;
                    uint _4519 = asuint(_4518);
                    float _4520 = (-0.0f) - _4515;
                    uint _4523 = asuint(mad(_4520, _4516, 3.1415927410125732421875f));
                    float _4529 = (-0.52359879016876220703125f) + asfloat((!((-0.0f) >= _4473)) ? _4523 : _4519);
                    float _4532 = 1.90985929965972900390625f * _4529;
                    float _4534 = clamp(_4532, 0.0f, 1.0f);
                    float _4536 = 2.86478900909423828125f * asfloat((!(_4506 >= 0.0f)) ? _4523 : _4519);
                    uint _4539 = _4512 ? _4364 : _4366;
                    uint _4553 = min(table_lists.Load((((((_81 + 1088u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                    float4 _4559 = heap_Texture2D_float4(_4553).SampleLevel(_44, float2(asfloat(_4512 ? 1054867456u : 1058013184u), clamp(_4536, 0.0f, 1.0f)), 0.0f);
                    float _4561 = _4559.x;
                    float _4562 = _4559.y;
                    float _4563 = _4559.z;
                    uint _4591;
                    uint _4592;
                    uint _4593;
                    if (_4487 <= 0.0f)
                    {
                        _4591 = 0u;
                        _4592 = 0u;
                        _4593 = 0u;
                    }
                    else
                    {
                        float _4564 = 0.3125f * _4488;
                        float4 _4567 = heap_Texture2D_float4(_4553).SampleLevel(_44, float2(_4564, _4534), 0.0f);
                        float _4569 = _4567.x;
                        float _4570 = _4567.y;
                        float _4571 = _4567.z;
                        float _4572 = _4487 * _4569;
                        float _4573 = abs(_4487);
                        float _4579 = _4487 * _4570;
                        float _4585 = _4487 * _4571;
                        _4591 = asuint(_4579);
                        _4592 = asuint(_4572);
                        _4593 = asuint(_4585);
                    }
                    uint _4622;
                    uint _4623;
                    uint _4624;
                    if (_4489 <= 0.0f)
                    {
                        _4622 = _4591;
                        _4623 = _4592;
                        _4624 = _4593;
                    }
                    else
                    {
                        float _4596 = _4489 * _4561;
                        float _4597 = abs(_4489);
                        float _4602 = _4489 * _4562;
                        float _4607 = _4489 * _4563;
                        float _4612 = asfloat(_4539);
                        _4622 = asuint(mad(_4602, _4612, asfloat(_4591)));
                        _4623 = asuint(mad(_4596, _4612, asfloat(_4592)));
                        _4624 = asuint(mad(_4607, _4612, asfloat(_4593)));
                    }
                    float _4625 = abs(_4444);
                    float _4626 = 1.0f - _4625;
                    bool _4629 = 0.0f < _4444;
                    float _4630 = sqrt(_4626);
                    float _4632 = mad(_4625, mad(_4625, mad(_4625, -0.0187292993068695068359375f, 0.074261002242565155029296875f), -0.212114393711090087890625f), 1.570728778839111328125f);
                    float _4633 = _4630 * _4632;
                    uint _4634 = asuint(_4633);
                    float _4635 = (-0.0f) - _4630;
                    uint _4637 = asuint(mad(_4635, _4632, 3.1415927410125732421875f));
                    float _4642 = 2.86478900909423828125f * asfloat((!(_4625 >= 0.0f)) ? _4637 : _4634);
                    uint _4645 = _4629 ? _4364 : _4366;
                    float4 _4648 = heap_Texture2D_float4(_4553).SampleLevel(_44, float2(asfloat(_4629 ? 1054867456u : 1058013184u), clamp(_4642, 0.0f, 1.0f)), 0.0f);
                    float _4650 = _4648.x;
                    float _4651 = _4648.y;
                    float _4652 = _4648.z;
                    float _4654 = (-0.52359879016876220703125f) + asfloat((!((-0.0f) >= _4444)) ? _4637 : _4634);
                    float _4655 = 1.90985929965972900390625f * _4654;
                    float _4656 = clamp(_4655, 0.0f, 1.0f);
                    uint _4683;
                    uint _4684;
                    uint _4685;
                    if (_4487 > 0.0f)
                    {
                        float _4657 = 0.3125f * _4488;
                        float4 _4659 = heap_Texture2D_float4(_4553).SampleLevel(_44, float2(_4657, _4656), 0.0f);
                        float _4661 = _4659.x;
                        float _4662 = _4659.y;
                        float _4663 = _4659.z;
                        float _4664 = _4487 * _4661;
                        float _4665 = abs(_4487);
                        float _4671 = _4487 * _4662;
                        float _4677 = _4487 * _4663;
                        _4683 = asuint(_4677);
                        _4684 = asuint(_4671);
                        _4685 = asuint(_4664);
                    }
                    else
                    {
                        _4683 = 0u;
                        _4684 = 0u;
                        _4685 = 0u;
                    }
                    uint _4712;
                    uint _4713;
                    uint _4714;
                    if (_4489 > 0.0f)
                    {
                        float _4686 = _4489 * _4650;
                        float _4687 = abs(_4489);
                        float _4692 = _4489 * _4651;
                        float _4697 = _4489 * _4652;
                        float _4702 = asfloat(_4645);
                        _4712 = asuint(mad(_4697, _4702, asfloat(_4683)));
                        _4713 = asuint(mad(_4692, _4702, asfloat(_4684)));
                        _4714 = asuint(mad(_4686, _4702, asfloat(_4685)));
                    }
                    else
                    {
                        _4712 = _4683;
                        _4713 = _4684;
                        _4714 = _4685;
                    }
                    float4 _4722 = asfloat(uint4(_451, _451, _451, heap_ByteAddressBuffer(_103).Load(((((_102 + 560u) >> 2u) + 3u) << 2u))));
                    float _4723 = _4722.w;
                    uint _4731;
                    if (_4126)
                    {
                        _4731 = _4128;
                    }
                    else
                    {
                        uint _4724 = min(_4125, 2097151u);
                        _4731 = view_shifts.Load(((_4724) << 2u));
                    }
                    uint _4732 = 72u + _4731;
                    uint _4735 = ((_4732 < _4731) ? 72u : _4732) >> 2u;
                    float3 _4745 = asfloat(heap_ByteAddressBuffer(_4129).Load3(((_4735) << 2u)));
                    float _4746 = _4745.x;
                    float _4747 = _4745.y;
                    float _4748 = _4745.z;
                    float _4749 = 0.666666686534881591796875f * _4239;
                    float _4751 = mad(_4239, _4239, 1.0f);
                    float _4752 = (-2.0f) * _4473;
                    float _4753 = 1.33333337306976318359375f * _4473;
                    float _4755 = (-0.0f) - _4239;
                    float _4756 = mad(_4755, _4239, 1.0f);
                    float _4757 = (-0.0f) - _4749;
                    float _4758 = mad(_4757, _4749, 1.0f);
                    float _4759 = mad(_4749, _4749, 1.0f);
                    float _4762 = (-0.0f) - _4753;
                    float _4765 = _4746 * _4723;
                    float _4767 = abs(_4723);
                    float _4770 = _4765;
                    float _4771 = _4747 * _4723;
                    float _4775 = _4771;
                    float _4776 = _4748 * _4723;
                    float _4780 = _4776;
                    uint _4792 = (_102 + 1104u) >> 2u;
                    float3 _4802 = asfloat(heap_ByteAddressBuffer(_103).Load3(((_4792) << 2u)));
                    float _4803 = _4802.x;
                    float _4804 = _4802.y;
                    float _4805 = _4802.z;
                    float _4807 = 1.5f * log2(mad(_4239, _4752, _4751));
                    float _4809 = 1.5f * log2(mad(_4239, _4762, _4759));
                    float _4811 = 0.00012500000593718141317367553710938f * asfloat(uint4(_451, _451, _451, heap_ByteAddressBuffer(_103).Load(((((_102 + 1344u) >> 2u) + 3u) << 2u)))).w;
                    uint _4813 = 1240u + _4179;
                    uint _4817 = ((_4813 < _4179) ? 1240u : _4813) >> 2u;
                    float3 _4827 = asfloat(heap_ByteAddressBuffer(_4169).Load3(((_4817) << 2u)));
                    float _4828 = _4827.x;
                    float _4829 = _4827.y;
                    float _4830 = _4827.z;
                    float _4831 = 1.0f / exp2(_4807);
                    float _4833 = 1.0f / exp2(_4809);
                    float _4834 = _4756 * _4831;
                    float _4835 = abs(_4756);
                    float _4839 = _4834;
                    float _4840 = 0.25f * log2(_4811);
                    float _4843 = _4758 * _4833;
                    float _4844 = abs(_4758);
                    float4 _4852 = heap_Texture1D_float4(_4142).SampleLevel(_44, exp2(_4840), 0.0f);
                    float _4853 = _4852.x;
                    float _4854 = _4852.y;
                    float _4855 = _4852.z;
                    float _4856 = 0.079577468335628509521484375f * mad(_4843, _4472, _4839);
                    float _4858 = _4803 * _4853;
                    float _4863 = _4858;
                    float _4864 = _4804 * _4854;
                    float _4869 = _4864;
                    float _4870 = _4805 * _4855;
                    float _4875 = _4870;
                    uint _4876 = 1252u + _4179;
                    uint _4880 = ((_4876 < _4179) ? 1252u : _4876) >> 2u;
                    float2 _4887 = asfloat(heap_ByteAddressBuffer(_4169).Load2(((_4880) << 2u)));
                    float _4888 = _4887.x;
                    float _4889 = _4887.y;
                    uint _4890 = 1264u + _4179;
                    uint _4893 = ((_4890 < _4179) ? 1264u : _4890) >> 2u;
                    float3 _4903 = asfloat(heap_ByteAddressBuffer(_4169).Load3(((_4893) << 2u)));
                    float _4904 = _4903.x;
                    float _4905 = _4903.y;
                    float _4906 = _4903.z;
                    float _4907 = _4828 * _4863;
                    float _4909 = abs(_4863);
                    float _4912 = _4907;
                    float _4913 = _4829 * _4869;
                    float _4915 = abs(_4869);
                    float _4918 = _4913;
                    float _4919 = _4830 * _4875;
                    float _4921 = abs(_4875);
                    float _4924 = _4919;
                    uint _4927 = (_102 + 960u) >> 2u;
                    float3 _4937 = asfloat(heap_ByteAddressBuffer(_103).Load3(((_4927) << 2u)));
                    float _4938 = _4937.x;
                    float _4939 = _4937.y;
                    float _4940 = _4937.z;
                    uint _4943 = (_102 + 976u) >> 2u;
                    float3 _4953 = asfloat(heap_ByteAddressBuffer(_103).Load3(((_4943) << 2u)));
                    float _4954 = _4953.x;
                    float _4955 = _4953.y;
                    float _4956 = _4953.z;
                    float _4957 = _4904 * _4863;
                    float _4961 = _4957;
                    float4 _4969 = asfloat(uint4(_451, _451, _451, heap_ByteAddressBuffer(_103).Load(((((_102 + 2160u) >> 2u) + 3u) << 2u))));
                    float _4970 = _4969.w;
                    float _4971 = _4905 * _4869;
                    float _4975 = _4971;
                    float _4976 = _4906 * _4875;
                    float _4980 = _4976;
                    float _4981 = max(_4970, _4856);
                    float _4983 = _4981 + asfloat(_4622);
                    float _4985 = _4981 + asfloat(_4623);
                    float _4987 = _4981 + asfloat(_4624);
                    float _4988 = _4444 + _4444;
                    float _4989 = 1.33333337306976318359375f * _4444;
                    float _4990 = _4918 * _4983;
                    float _4991 = abs(_4918);
                    float _4996 = _4912 * _4985;
                    float _4997 = abs(_4912);
                    float _5002 = _4924 * _4987;
                    float _5003 = abs(_4924);
                    float _5008 = (-0.0f) - _4988;
                    float _5010 = (-0.0f) - _4989;
                    uint _5013 = (_102 + 864u) >> 2u;
                    float3 _5023 = asfloat(heap_ByteAddressBuffer(_103).Load3(((_5013) << 2u)));
                    float _5024 = _5023.x;
                    float _5025 = _5023.y;
                    float _5026 = _5023.z;
                    uint _5029 = (_102 + 880u) >> 2u;
                    float3 _5039 = asfloat(heap_ByteAddressBuffer(_103).Load3(((_5029) << 2u)));
                    float _5040 = _5039.x;
                    float _5041 = _5039.y;
                    float _5042 = _5039.z;
                    float _5047 = _4939 * _4472;
                    float _5049 = abs(_4472);
                    float _5052 = _5047;
                    float _5054 = 1.5f * log2(mad(_5008, _4239, _4751));
                    float _5055 = 1.5f * log2(mad(_5010, _4239, _4759));
                    float _5057 = _5025 * _4472;
                    float _5061 = _5057;
                    float _5063 = 1.0f / exp2(_5054);
                    float _5064 = 1.0f / exp2(_5055);
                    float _5065 = _4756 * _5063;
                    float _5070 = _4758 * _5064;
                    float _5075 = _5024 * _4472;
                    float _5079 = _5075;
                    float _5081 = 0.079577468335628509521484375f * mad(_5070, _4472, _5065);
                    float _5082 = max(_4970, _5081);
                    float _5085 = _5082 + asfloat(_4714);
                    float _5087 = _5082 + asfloat(_4713);
                    float _5089 = _5082 + asfloat(_4712);
                    float _5090 = _4961 * _5085;
                    float _5091 = abs(_4961);
                    float _5096 = _4975 * _5087;
                    float _5097 = abs(_4975);
                    float _5102 = _4980 * _5089;
                    float _5103 = abs(_4980);
                    float _5108 = _4938 * _4472;
                    float _5112 = _5108;
                    float _5113 = mad(_4889, _5090, mad(_4888, _4996, _4770));
                    float _5114 = mad(_4889, _5096, mad(_4888, _4990, _4775));
                    float _5115 = _5026 * _4472;
                    float _5119 = _5115;
                    float _5120 = mad(_4889, _5102, mad(_4888, _5002, _4780));
                    float _5121 = _4940 * _4472;
                    float _5125 = _5121;
                    float _5126 = _5079 * _5113;
                    float _5131 = _5126;
                    float _5132 = (-1.44269502162933349609375f) * _5052;
                    float _5134 = _5061 * _5114;
                    float _5139 = _5134;
                    float _5140 = (-1.44269502162933349609375f) * _5112;
                    float _5141 = _5119 * _5120;
                    float _5146 = _5141;
                    float _5147 = (-1.44269502162933349609375f) * _5125;
                    float _5148 = exp2(_5132);
                    float _5153 = exp2(_5147);
                    float _5154 = exp2(_5140);
                    float _5155 = 1.0f - _5148;
                    float _5156 = _5148 * _4077;
                    float _5161 = _5156;
                    float _5162 = 1.0f - _5153;
                    float _5163 = 1.0f / max(9.9999999747524270787835121154785e-07f, _5112);
                    float _5164 = _5139 * _5155;
                    float _5169 = _5164;
                    float _5170 = 1.0f - _5154;
                    float _5171 = 1.0f / max(9.9999999747524270787835121154785e-07f, _5052);
                    float _5172 = _5146 * _5162;
                    float _5177 = _5172;
                    float _5178 = _5154 * _4079;
                    float _5183 = _5178;
                    float _5184 = _5131 * _5170;
                    float _5189 = _5184;
                    float _5190 = 1.0f / max(9.9999999747524270787835121154785e-07f, _5125);
                    float _5191 = _5189 * _5163;
                    float _5197 = _5169 * _5171;
                    float _5205 = _5177 * _5190;
                    float _5215 = _5153 * _4081;
                    float _5220 = _5215;
                    uint _5247;
                    uint _5248;
                    uint _5249;
                    if (_4503 <= 0.0f)
                    {
                        _5247 = 0u;
                        _5248 = 0u;
                        _5249 = 0u;
                    }
                    else
                    {
                        float _5221 = 0.3125f * _4504;
                        float4 _5223 = heap_Texture2D_float4(_4553).SampleLevel(_44, float2(_5221, _4534), 0.0f);
                        float _5225 = _5223.x;
                        float _5226 = _5223.y;
                        float _5227 = _5223.z;
                        float _5228 = _4503 * _5225;
                        float _5229 = abs(_4503);
                        float _5235 = _4503 * _5226;
                        float _5241 = _4503 * _5227;
                        _5247 = asuint(_5241);
                        _5248 = asuint(_5228);
                        _5249 = asuint(_5235);
                    }
                    uint _5278;
                    uint _5279;
                    uint _5280;
                    if (_4505 <= 0.0f)
                    {
                        _5278 = _5247;
                        _5279 = _5248;
                        _5280 = _5249;
                    }
                    else
                    {
                        float _5252 = _4505 * _4561;
                        float _5253 = abs(_4505);
                        float _5258 = _4505 * _4562;
                        float _5263 = _4505 * _4563;
                        float _5268 = asfloat(_4539);
                        _5278 = asuint(mad(_5263, _5268, asfloat(_5247)));
                        _5279 = asuint(mad(_5252, _5268, asfloat(_5248)));
                        _5280 = asuint(mad(_5258, _5268, asfloat(_5249)));
                    }
                    uint _5307;
                    uint _5308;
                    uint _5309;
                    if (_4503 > 0.0f)
                    {
                        float _5281 = 0.3125f * _4504;
                        float4 _5283 = heap_Texture2D_float4(_4553).SampleLevel(_44, float2(_5281, _4656), 0.0f);
                        float _5285 = _5283.x;
                        float _5286 = _5283.y;
                        float _5287 = _5283.z;
                        float _5288 = _4503 * _5285;
                        float _5289 = abs(_4503);
                        float _5295 = _4503 * _5286;
                        float _5301 = _4503 * _5287;
                        _5307 = asuint(_5301);
                        _5308 = asuint(_5288);
                        _5309 = asuint(_5295);
                    }
                    else
                    {
                        _5307 = 0u;
                        _5308 = 0u;
                        _5309 = 0u;
                    }
                    uint _5336;
                    uint _5337;
                    uint _5338;
                    if (_4505 > 0.0f)
                    {
                        float _5310 = _4505 * _4651;
                        float _5311 = abs(_4505);
                        float _5316 = _4505 * _4650;
                        float _5321 = _4505 * _4652;
                        float _5326 = asfloat(_4645);
                        _5336 = asuint(mad(_5321, _5326, asfloat(_5307)));
                        _5337 = asuint(mad(_5316, _5326, asfloat(_5308)));
                        _5338 = asuint(mad(_5310, _5326, asfloat(_5309)));
                    }
                    else
                    {
                        _5336 = _5307;
                        _5337 = _5308;
                        _5338 = _5309;
                    }
                    uint _5341 = (_102 + 1232u) >> 2u;
                    float4 _5349 = asfloat(uint4(_451, _451, heap_ByteAddressBuffer(_103).Load(((_5341 + 2u) << 2u)), heap_ByteAddressBuffer(_103).Load(((_5341 + 3u) << 2u))));
                    float _5350 = _5349.z;
                    float _5351 = _5349.w;
                    float _5352 = 0.079577468335628509521484375f * _4839;
                    float _5353 = 1.0f - _4151;
                    float _5354 = max(0.100000001490116119384765625f, _5352);
                    float _5356 = log2(_5353);
                    float _5358 = _5354 + asfloat(_5279);
                    float _5360 = _5354 + asfloat(_5280);
                    float _5362 = _5354 + asfloat(_5278);
                    float _5364 = _5354 + asfloat(_5338);
                    float _5366 = _5354 + asfloat(_5337);
                    float _5368 = _5354 + asfloat(_5336);
                    float _5369 = _4912 * _5358;
                    float _5374 = _4918 * _5360;
                    float _5379 = _4924 * _5362;
                    float _5384 = _5351 * _5356;
                    float _5390 = _4961 * _5366;
                    float _5396 = _4975 * _5364;
                    float _5402 = exp2(_5384);
                    float _5404 = _4980 * _5368;
                    float _5409 = mad(_4889, _5390, mad(_4888, _5369, _4770));
                    float _5410 = mad(_4889, _5396, mad(_4888, _5374, _4775));
                    float _5411 = mad(_4889, _5404, mad(_4888, _5379, _4780));
                    float _5412 = _5350 * _5402;
                    float _5417 = _5412;
                    float _5418 = _4954 * _5417;
                    float _5420 = abs(_5417);
                    float _5423 = _5418;
                    float _5424 = _4955 * _5417;
                    float _5428 = _5424;
                    float _5429 = _4956 * _5417;
                    float _5433 = _5429;
                    float _5434 = _5417 * _5409;
                    float _5438 = _5434;
                    float _5439 = _5417 * _5410;
                    float _5443 = _5439;
                    float _5444 = (-1.44269502162933349609375f) * _5423;
                    float _5445 = (-1.44269502162933349609375f) * _5428;
                    float _5446 = _5417 * _5411;
                    float _5450 = _5446;
                    float _5451 = (-1.44269502162933349609375f) * _5433;
                    float _5453 = exp2(_5444);
                    float _5456 = _5040 * _5438;
                    float _5461 = _5456;
                    float _5462 = _5041 * _5443;
                    float _5467 = _5462;
                    float _5468 = exp2(_5445);
                    float _5470 = _5042 * _5450;
                    float _5475 = _5470;
                    float _5476 = exp2(_5451);
                    float _5477 = 1.0f - _5453;
                    float _5478 = _5453 * _5183;
                    float _5485 = 1.0f - _5468;
                    float _5486 = 1.0f / max(9.9999999747524270787835121154785e-07f, _5423);
                    float _5487 = _5461 * _5477;
                    float _5492 = _5487;
                    float _5494 = _5468 * _5161;
                    float _5501 = 1.0f - _5476;
                    float _5502 = 1.0f / max(9.9999999747524270787835121154785e-07f, _5428);
                    float _5503 = _5467 * _5485;
                    float _5508 = _5503;
                    float _5510 = _5476 * _5220;
                    float _5517 = _5475 * _5501;
                    float _5522 = _5517;
                    float _5523 = 1.0f / max(9.9999999747524270787835121154785e-07f, _5433);
                    float _5525 = _5492 * _5486;
                    float _5530 = _5525;
                    float _5532 = _5508 * _5502;
                    float _5537 = _5532;
                    float _5541 = _5522 * _5523;
                    float _5546 = _5541;
                    _5552 = asuint(_5546);
                    _5553 = asuint(_5530);
                    _5554 = asuint(_5537);
                    _5555 = asuint(_5523);
                    _5556 = asuint(_5492);
                    _5557 = asuint(_5508);
                    _5558 = asuint(_5468);
                    _5559 = asuint(mad(_5546, _5220, mad(_5205, _4081, asfloat(_4073))));
                    _5560 = asuint(_5478);
                    _5561 = asuint(_5494);
                    _5562 = asuint(_5510);
                    _5563 = asuint(mad(_5537, _5161, mad(_5197, _4077, asfloat(_4074))));
                    _5564 = asuint(mad(_5530, _5183, mad(_5191, _4079, asfloat(_4075))));
                }
                else
                {
                    _5552 = asuint(_377);
                    _5553 = asuint(_236);
                    _5554 = asuint(_383);
                    _5555 = asuint(_389);
                    _5556 = asuint(_361);
                    _5557 = asuint(_359);
                    _5558 = asuint(_365);
                    _5559 = _4073;
                    _5560 = _4072;
                    _5561 = _4071;
                    _5562 = _4070;
                    _5563 = _4074;
                    _5564 = _4075;
                }
                uint _7829;
                uint _7831;
                uint _7833;
                uint _7835;
                uint _7837;
                uint _7839;
                if (_4100)
                {
                    _7829 = _5559;
                    _7831 = _5560;
                    _7833 = _5561;
                    _7835 = _5562;
                    _7837 = _5563;
                    _7839 = _5564;
                }
                else
                {
                    uint _5573 = table_lists.Load((((((_80 + 864u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                    bool _5574 = int(_5573) < int(0u);
                    uint _5578 = min((_5574 ? 606783u : _5573), 999999u);
                    uint _5582 = ((_5574 ? (_5573 << 4u) : 0u) + 192u) >> 2u;
                    float3 _5592 = asfloat(heap_ByteAddressBuffer(_5578).Load3(((_5582) << 2u)));
                    float _5596 = asfloat(_5557);
                    float _5597 = asfloat(_5553);
                    float _5598 = _5596 * _5597;
                    float _5600 = abs(_5597);
                    float _5603 = _5598;
                    float _5605 = asfloat(_5556);
                    float _5606 = _5605 * _5597;
                    float _5610 = _5606;
                    float _5612 = 1.0f / _357;
                    uint _5613 = asuint(_5612);
                    float _5614 = asfloat(_5558);
                    float _5615 = _5614 * _5597;
                    float _5619 = _5615;
                    uint _5627;
                    if (_4111)
                    {
                        _5627 = _4113;
                    }
                    else
                    {
                        uint _5620 = min(_4110, 2097151u);
                        _5627 = view_shifts.Load(((_5620) << 2u));
                    }
                    uint _5628 = 580u + _5627;
                    uint _5632 = ((_5628 < _5627) ? 580u : _5628) >> 2u;
                    float2 _5639 = asfloat(heap_ByteAddressBuffer(_4114).Load2(((_5632) << 2u)));
                    float _5643 = asfloat(_5552);
                    float _5644 = (-0.0f) - _5643;
                    float _5647 = min(max(_5644, 9.9999997473787516355514526367188e-05f), 1.0f);
                    float _5648 = _5612 + _5612;
                    uint _5649 = asuint(_5648);
                    uint _5653 = (_5613 >> 23u) & 255u;
                    bool _5659 = _5653 == 255u;
                    bool _5660 = (_5613 & 8388607u) == 0u;
                    uint _5668 = _5659 ? 9u : ((_5653 == 0u) ? (_5660 ? 6u : 7u) : 8u);
                    uint _5692 = table_lists.Load((((((_80 + 832u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                    bool _5693 = int(_5692) < int(0u);
                    uint _5696 = _5693 ? (_5692 << 4u) : 0u;
                    uint _5697 = min((_5693 ? 606783u : _5692), 999999u);
                    uint _5702 = (_5696 + 528u) >> 2u;
                    float4 _5715 = asfloat(heap_ByteAddressBuffer(_5697).Load4(((_5702) << 2u)));
                    float _5716 = _5715.x;
                    uint _5721 = (_5696 + 544u) >> 2u;
                    float4 _5734 = asfloat(heap_ByteAddressBuffer(_5697).Load4(((_5721) << 2u)));
                    float _5735 = _5734.x;
                    uint _5740 = (_5696 + 560u) >> 2u;
                    float4 _5753 = asfloat(heap_ByteAddressBuffer(_5697).Load4(((_5740) << 2u)));
                    float _5754 = _5753.x;
                    uint _5760 = (_5649 >> 23u) & 255u;
                    bool _5764 = _5760 == 255u;
                    bool _5765 = (_5649 & 8388607u) == 0u;
                    uint _5770 = _5764 ? 9u : ((_5760 == 0u) ? (_5765 ? 6u : 7u) : 8u);
                    float _5781 = (-0.0f) - _5592.x;
                    float _5782 = mad(_5596, _5597, _5781);
                    float _5784 = asfloat((((516u >> (((!_5660) && _5659) ? uint((_5613 & 4194304u) != 0u) : (((_5613 >> 31u) != 0u) ? (11u - _5668) : _5668))) & 1u) != 0u) ? (2147483647u & _5613) : _5613) * _5597;
                    float _5785 = clamp(_5784, 0.0f, 1.0f);
                    float _5786 = _5716 * _5603;
                    float _5788 = abs(_5603);
                    float _5792 = _5735 * _5603;
                    float _5797 = _5754 * _5603;
                    float _5808 = _5715.w + mad(_5715.z, _5619, mad(_5715.y, _5610, _5786));
                    float _5809 = _5734.w + mad(_5734.z, _5619, mad(_5734.y, _5610, _5792));
                    float _5810 = (-0.0f) - _5592.y;
                    float _5811 = mad(_5605, _5597, _5810);
                    float _5813 = _5753.w + mad(_5753.z, _5619, mad(_5753.y, _5610, _5797));
                    float _5815 = mad(_5808, 2.0f, -1.0f);
                    float _5817 = mad(_5809, 2.0f, -1.0f);
                    float _5820 = asfloat((((516u >> (((!_5765) && _5764) ? uint((_5649 & 4194304u) != 0u) : (((_5649 >> 31u) != 0u) ? (11u - _5770) : _5770))) & 1u) != 0u) ? (2147483647u & _5649) : _5649) * mad(-0.5f, _357, _5597);
                    float _5821 = clamp(_5820, 0.0f, 1.0f);
                    uint _5861;
                    uint _5862;
                    uint _5863;
                    uint _5864;
                    if ((abs(_5815) > 1.0f) || (abs(_5817) > 1.0f))
                    {
                        _5861 = 1065353216u;
                        _5862 = 0u;
                        _5863 = 0u;
                        _5864 = 0u;
                    }
                    else
                    {
                        float _5832 = (-0.89999997615814208984375f) + max(asfloat(2147483647u & asuint(_5815)), asfloat(2147483647u & asuint(_5817)));
                        float _5834 = 10.0f * _5832;
                        float4 _5853 = heap_Texture2D_float4(min(table_lists.Load((((((_81 + 2048u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_44, float2(_5808, _5809), 1.0f);
                        _5861 = asuint(clamp(_5834, 0.0f, 1.0f));
                        _5862 = asuint(_5853.x);
                        _5863 = asuint(_5853.y);
                        _5864 = asuint(_5853.z);
                    }
                    float _5867 = (-0.0f) - asfloat(_5862);
                    float4 _5876 = asfloat(uint4(_451, _451, _451, heap_ByteAddressBuffer(_103).Load(((((_102 + 2336u) >> 2u) + 3u) << 2u))));
                    float _5877 = _5876.w;
                    float _5881 = (-1.44269502162933349609375f) * min(asfloat(_5864), max(0.0f, mad(asfloat(_5863), _5813, _5867)));
                    float _5883 = exp2(_5881) + _5639.y;
                    float _5884 = clamp(_5883, 0.0f, 1.0f);
                    float _5885 = _5639.x - _5884;
                    float _5888 = mad(_5885, asfloat(_5861), _5884);
                    bool _5890 = 0.0f < _5888;
                    uint _6551;
                    uint _6552;
                    uint _6553;
                    uint _6554;
                    uint _6555;
                    uint _6556;
                    if (_5890)
                    {
                        uint _5891 = 264u + _5627;
                        uint _5895 = ((_5891 < _5627) ? 264u : _5891) >> 2u;
                        float4 _5908 = asfloat(heap_ByteAddressBuffer(_4114).Load4(((_5895) << 2u)));
                        float _5910 = _5908.y;
                        float _5911 = _5908.z;
                        float _5912 = _5908.w;
                        uint _5913 = 1996u + _5627;
                        uint _5917 = ((_5913 < _5627) ? 1996u : _5913) >> 2u;
                        float3 _5927 = asfloat(heap_ByteAddressBuffer(_4114).Load3(((_5917) << 2u)));
                        float _5930 = _5927.z;
                        float _5931 = _5619 - _5592.z;
                        float _5932 = _5877 * _5877;
                        float _5933 = 0.00012500000593718141317367553710938f * _5931;
                        uint _5942;
                        if (_402)
                        {
                            _5942 = _404;
                        }
                        else
                        {
                            uint _5935 = min(_401, 2097151u);
                            _5942 = view_shifts.Load(((_5935) << 2u));
                        }
                        uint _5943 = 8u + _5942;
                        float _5949 = asfloat(heap_ByteAddressBuffer(_405).Load(((((_5943 < _5942) ? 8u : _5943)) & 0xFFFFFFFCu)));
                        uint _5950 = 236u + _5627;
                        uint _5954 = ((_5950 < _5627) ? 236u : _5950) >> 2u;
                        float3 _5964 = asfloat(heap_ByteAddressBuffer(_4114).Load3(((_5954) << 2u)));
                        float _5965 = _5964.x;
                        float _5966 = _5964.y;
                        float _5967 = _5964.z;
                        float _5970 = mad(_5930, _5603, _5927.x);
                        float _5971 = mad(_5930, _5610, _5927.y);
                        float _5972 = max(0.001000000047497451305389404296875f, _5932);
                        float _5974 = _5647 * _5647;
                        float _5975 = 1.0f / max(0.001000000047497451305389404296875f, _5888);
                        uint _5986 = min(table_lists.Load((((((_81 + 1152u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                        float4 _5992 = heap_Texture2DArray_float4(_5986).SampleLevel(_44, float3(_5970, _5971, 0.0f), 0.0f);
                        float4 _5998 = heap_Texture2DArray_float4(_5986).SampleLevel(_44, float3(_5970, _5971, 2.0f), 0.0f);
                        float4 _6004 = heap_Texture2DArray_float4(_5986).SampleLevel(_44, float3(_5970, _5971, 1.0f), 0.0f);
                        float4 _6010 = heap_Texture2DArray_float4(_5986).SampleLevel(_44, float3(_5970, _5971, 4.0f), 0.0f);
                        float4 _6016 = heap_Texture2DArray_float4(_5986).SampleLevel(_44, float3(_5970, _5971, 3.0f), 0.0f);
                        float4 _6023 = heap_Texture2DArray_float4(_5986).SampleLevel(_44, float3(_5970, _5971, 5.0f), 0.0f);
                        float4 _6030 = heap_Texture2DArray_float4(_5986).SampleLevel(_44, float3(_5970, _5971, 6.0f), 0.0f);
                        float _6035 = 0.25f * log2(_5933);
                        float _6036 = (-0.0f) - _5972;
                        float _6039 = 1.02332770824432373046875f * _5967;
                        float _6041 = 1.02332770824432373046875f * _5966;
                        float _6042 = 1.02332770824432373046875f * _5965;
                        float _6043 = 0.858085215091705322265625f * _5966;
                        float _6045 = 0.858085215091705322265625f * _5965;
                        float _6046 = _5966 * _5966;
                        float _6047 = _5967 * _5967;
                        float4 _6049 = heap_Texture1D_float4(_4142).SampleLevel(_44, exp2(_6035), 0.0f);
                        float _6050 = _6049.x;
                        float _6051 = _6049.y;
                        float _6052 = _6049.z;
                        uint _6060;
                        if (_4126)
                        {
                            _6060 = _4128;
                        }
                        else
                        {
                            uint _6053 = min(_4125, 2097151u);
                            _6060 = view_shifts.Load(((_6053) << 2u));
                        }
                        uint _6061 = 84u + _6060;
                        float _6068 = asfloat(heap_ByteAddressBuffer(_4129).Load(((((_6061 < _6060) ? 84u : _6061)) & 0xFFFFFFFCu)));
                        uint _6076 = table_lists.Load(((min(((_80 >> 5u) << 2u), 2147483584u)) & 0xFFFFFFFCu));
                        bool _6077 = int(_6076) < int(0u);
                        uint _6080 = min((_6077 ? 606783u : _6076), 999999u);
                        uint _6090;
                        if (_6077)
                        {
                            _6090 = _6076 << 4u;
                        }
                        else
                        {
                            uint _6083 = min(_6076, 2097151u);
                            _6090 = view_shifts.Load(((_6083) << 2u));
                        }
                        uint _6091 = 272u + _6090;
                        uint _6095 = ((_6091 < _6090) ? 272u : _6091) >> 2u;
                        float3 _6105 = asfloat(heap_ByteAddressBuffer(_6080).Load3(((_6095) << 2u)));
                        float _6106 = _6105.x;
                        float _6107 = _6105.y;
                        float _6108 = _6105.z;
                        uint _6109 = 300u + _6090;
                        uint _6113 = ((_6109 < _6090) ? 300u : _6109) >> 2u;
                        float3 _6123 = asfloat(heap_ByteAddressBuffer(_6080).Load3(((_6113) << 2u)));
                        float _6124 = _6123.x;
                        float _6125 = _6123.y;
                        float _6126 = _6123.z;
                        float _6127 = _5972 * _5972;
                        float _6129 = 1.0f - _5888;
                        float _6132 = _5912 * _6129;
                        float _6137 = _6132;
                        float _6138 = 0.886227548122406005859375f * _5992.x;
                        float _6140 = 0.886227548122406005859375f * _5992.y;
                        float _6141 = 0.886227548122406005859375f * _5992.z;
                        float _6145 = _5967 * _6045;
                        float _6146 = abs(_5967);
                        float _6150 = _6145;
                        float _6151 = (-0.0f) - _6046;
                        float _6156 = _5967 * _6043;
                        float _6157 = abs(_6043);
                        float _6160 = _6156;
                        float _6162 = (-0.0f) - asfloat(_5554);
                        float _6163 = _6162 - _6107;
                        float _6167 = _5965 * _6043;
                        float _6171 = _6167;
                        float _6172 = mad(_6047, 0.743124902248382568359375f, -0.2477082908153533935546875f);
                        float _6178 = 0.4290426075458526611328125f * mad(_5965, _5965, _6151);
                        float _6180 = _6163 * _6163;
                        float _6185 = (-0.0f) - asfloat(_5555);
                        float _6186 = _6185 - _6106;
                        float _6187 = _5644 - _6108;
                        float _6192 = _5908.x - _5910;
                        float _6197 = mad(_6192, _5888, _5910);
                        float _6198 = mad(_6178, _6016.w, mad(_6172, _6030.x, mad(_6171, _6023.x, mad(_6150, _6016.x, mad(_6160, _6010.x, mad(_6042, _5992.w, mad(_6041, _6004.x, mad(_6039, _5998.x, _6138))))))));
                        float _6199 = mad(_6178, _6010.w, mad(_6172, _6030.y, mad(_6171, _6023.y, mad(_6150, _6016.y, mad(_6160, _6010.y, mad(_6042, _6004.w, mad(_6041, _6004.y, mad(_6039, _5998.y, _6140))))))));
                        float _6200 = mad(_6178, _6023.w, mad(_6172, _6030.z, mad(_6171, _6023.z, mad(_6150, _6016.z, mad(_6160, _6010.z, mad(_6042, _5998.w, mad(_6041, _6004.z, mad(_6039, _5998.z, _6141))))))));
                        float _6201 = rsqrt(mad(_6187, _6187, mad(_6186, _6186, _6180)));
                        float _6202 = _6068 * _6124;
                        float _6203 = abs(_6068);
                        float _6207 = _6202;
                        float _6208 = _5949 * _6198;
                        float _6209 = abs(_5949);
                        float _6214 = _5949 * _6199;
                        float _6219 = _5949 * _6200;
                        float _6224 = _6068 * _6125;
                        float _6228 = _6224;
                        float _6229 = _6068 * _6126;
                        float _6233 = _6229;
                        float _6234 = max(0.0f, _6208);
                        float _6235 = max(0.0f, _6214);
                        float _6236 = max(0.0f, _6219);
                        float _6237 = _6201 * _6163;
                        float _6238 = abs(_6201);
                        float _6242 = _6237;
                        float _6243 = _6201 * _6186;
                        float _6248 = _5911 * _6234;
                        float _6249 = abs(_5911);
                        float _6253 = _6248;
                        float _6254 = _5911 * _6235;
                        float _6258 = _6254;
                        float _6259 = _5911 * _6236;
                        float _6263 = _6259;
                        float _6264 = _6207 * _6050;
                        float _6270 = _6228 * _6051;
                        float _6276 = _6253 * _5975;
                        float _6278 = abs(_5975);
                        float _6282 = _6258 * _5975;
                        float _6287 = _6263 * _5975;
                        float _6292 = _6233 * _6052;
                        float _6298 = _6201 * _6187;
                        float _6302 = _6298;
                        float _6303 = (-0.0f) - _6207;
                        float _6305 = (-0.0f) - _6228;
                        float _6307 = _6107 * _6242;
                        float _6313 = (-0.0f) - _6233;
                        float _6315 = (-0.0f) - _6108;
                        float _6317 = clamp(max(_6315, _6315), 0.0f, 1.0f);
                        float _6318 = mad(_6137, mad(_6303, _6050, _6276), _6264);
                        float _6319 = mad(_6137, mad(_6305, _6051, _6282), _6270);
                        float _6320 = (-0.0f) - _6106;
                        float _6321 = (-0.0f) - (_6307);
                        float _6323 = mad(_6137, mad(_6313, _6052, _6287), _6292);
                        float _6325 = clamp(max(_6302, _6302), 0.0f, 1.0f);
                        float _6326 = _6318 * _5888;
                        float _6328 = abs(_5888);
                        float _6331 = _6326;
                        float _6332 = _6319 * _5888;
                        float _6336 = _6332;
                        float _6339 = _6323 * _5888;
                        float _6343 = _6339;
                        uint _6399;
                        uint _6400;
                        if (0.0f < _6197)
                        {
                            float _6345 = 1.0f - _5877;
                            float _6346 = 1.0f - _5974;
                            float _6347 = mad(_6197, _6345, _5877);
                            float _6348 = rsqrt(_6346);
                            float _6349 = _6347 * _6347;
                            float _6350 = max(0.00999999977648258209228515625f, _6349);
                            float _6353 = 1.0f / _6350;
                            float _6354 = _6348 * _6353;
                            float _6359 = _6354;
                            float _6360 = _5647 * _6359;
                            float _6365 = _6360;
                            bool _6366 = 1.60000002384185791015625f > _6365;
                            float _6378 = _6366 ? mad(_6366 ? mad(_6365, 0.598172008991241455078125f, 0.812992990016937255859375f) : 0.0f, _6365, 1.46522998809814453125f) : 0.0f;
                            float _6379 = _6378 * _6365;
                            float _6388 = _6366 ? mad(_6366 ? mad(_6365, 0.16063199937343597412109375f, -0.502758026123046875f) : _5974, _6365, 0.413332998752593994140625f) : _6365;
                            float _6389 = 1.0f / (_6366 ? (_6379) : 0.0f);
                            float _6390 = _6366 ? _6389 : 0.0f;
                            float _6391 = _6388 * _6390;
                            _6399 = asuint(_6350);
                            _6400 = asuint(_6366 ? (_6391) : 0.0f);
                        }
                        else
                        {
                            _6399 = asuint(_5972);
                            _6400 = asuint(sqrt(mad(_5974, mad(_6036, _5972, 1.0f), _6127)));
                        }
                        float _6401 = asfloat(_6399);
                        float _6402 = _6401 * _6401;
                        float _6403 = _6325 * _6325;
                        float _6404 = (-0.0f) - _6317;
                        float _6406 = 1.0f / _6401;
                        float _6409 = rsqrt(mad(_6404, _6317, 1.0f));
                        float _6410 = 1.0f / max(9.9999997473787516355514526367188e-05f, _6402);
                        float _6411 = 1.0f / max(9.9999997473787516355514526367188e-05f, _6403);
                        float _6412 = _6409 * _6406;
                        float _6417 = _6412;
                        float _6418 = _6317 * _6417;
                        float _6419 = abs(_6317);
                        float _6423 = _6418;
                        float _6424 = (-0.0f) - _6411;
                        float _6426 = 1.44269502162933349609375f * mad(_6410, _6424, _6410);
                        float _6428 = exp2(_6426);
                        bool _6429 = 1.60000002384185791015625f > _6423;
                        float _6435 = _6429 ? mad(_6429 ? mad(_6423, 0.598172008991241455078125f, 0.812992990016937255859375f) : 0.0f, _6423, 1.46522998809814453125f) : 0.0f;
                        float _6436 = _6435 * _6423;
                        float _6444 = _6429 ? mad(_6429 ? mad(_6423, 0.16063199937343597412109375f, -0.502758026123046875f) : _6302, _6423, 0.413332998752593994140625f) : _6423;
                        float _6445 = 1.0f / (_6429 ? (_6436) : 0.0f);
                        float _6446 = _6429 ? _6445 : 0.0f;
                        float _6447 = _6444 * _6446;
                        float _6455 = 1.0f + asfloat(_6400);
                        float _6456 = 4.0f * _5647;
                        float _6457 = 1.0f - clamp(mad(_6315, _6302, mad(_6320, _6243, _6321)), 0.0f, 1.0f);
                        float _6458 = _6411 * _6411;
                        float _6459 = _6455 + (_6429 ? (_6447) : 0.0f);
                        float _6460 = _6456 * _6317;
                        float _6464 = _6460;
                        float _6465 = 0.3183098733425140380859375f * _6317;
                        float _6467 = _6457 * _6457;
                        float _6468 = _6464 * _6459;
                        float _6474 = _6465 * _6410;
                        float _6479 = _6474;
                        float _6480 = _6467 * _6467;
                        float _6482 = _6458 * _6479;
                        float _6487 = _6482;
                        float _6488 = _6480 * _6457;
                        float _6494 = 1.0f / max(9.9999997473787516355514526367188e-05f, _6468);
                        float _6495 = _6487 * _6428;
                        float _6500 = _6495;
                        float _6501 = mad(_6488, 0.980000019073486328125f, 0.0199999995529651641845703125f);
                        float _6504 = 0.079577468335628509521484375f * _6331;
                        float _6506 = _6501 * _6343;
                        float _6507 = abs(_6501);
                        float _6511 = _6506;
                        float _6512 = _6501 * _6331;
                        float _6516 = _6512;
                        float _6517 = _6501 * _6336;
                        float _6521 = _6517;
                        float _6522 = _6500 * _6494;
                        float _6527 = _6522;
                        float _6528 = 0.079577468335628509521484375f * _6336;
                        float _6530 = 0.079577468335628509521484375f * _6343;
                        float _6532 = _6516 * _6527;
                        float _6534 = abs(_6527);
                        float _6539 = _6521 * _6527;
                        float _6545 = _6511 * _6527;
                        _6551 = asuint(_6545);
                        _6552 = asuint(_6539);
                        _6553 = asuint(_6532);
                        _6554 = asuint(_6504);
                        _6555 = asuint(_6528);
                        _6556 = asuint(_6530);
                    }
                    else
                    {
                        _6551 = asuint(_5603);
                        _6552 = asuint(_5888);
                        _6553 = asuint(_5610);
                        _6554 = asuint(_5813);
                        _6555 = asuint(_5885);
                        _6556 = _5863;
                    }
                    bool _6557 = !_5890;
                    float _6564 = asfloat(_5554);
                    float _6565 = _6564 * _6564;
                    float _6566 = asfloat(_5555);
                    float _6568 = abs(_5643);
                    uint _6572 = (_102 + 1840u) >> 2u;
                    float4 _6585 = asfloat(heap_ByteAddressBuffer(_103).Load4(((_6572) << 2u)));
                    uint _6587 = asuint(_6585.w);
                    uint _6590 = (_102 + 1856u) >> 2u;
                    float3 _6600 = asfloat(heap_ByteAddressBuffer(_103).Load3(((_6590) << 2u)));
                    float _6601 = _6600.x;
                    float _6603 = _6600.y;
                    float _6605 = _6600.z;
                    float _6607 = rsqrt(mad(_6568, _6568, mad(_6566, _6566, _6565)));
                    float4 _6623 = heap_Texture2D_float4(min(table_lists.Load((((((_81 + 1632u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_45, float2(_5647, _5877), 0.0f);
                    float _6628 = 1.0f / mad(_6568, _6607, 1.0f);
                    float _6629 = _6607 * _6628;
                    float _6634 = _6629;
                    float _6635 = _6566 * _6634;
                    float _6637 = abs(_6634);
                    float _6641 = _6564 * _6634;
                    float4 _6663 = heap_Texture2D_float4(min(table_lists.Load((((((_81 + 1248u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_43, float2(mad(_6635, 0.5f, 0.5f), mad(_6641, 0.5f, 0.5f)), 0.0f);
                    float _6668 = _6585.x;
                    float _6670 = _6585.y;
                    float _6672 = _6585.z;
                    uint _6681;
                    if (_402)
                    {
                        _6681 = _404;
                    }
                    else
                    {
                        uint _6674 = min(_401, 2097151u);
                        _6681 = view_shifts.Load(((_6674) << 2u));
                    }
                    uint _6682 = 8u + _6681;
                    float _6688 = asfloat(heap_ByteAddressBuffer(_405).Load(((((_6682 < _6681) ? 8u : _6682)) & 0xFFFFFFFCu)));
                    float _6691 = 0.0199999995529651641845703125f * _6623.y;
                    float _6692 = mad(0.980000019073486328125f, _6623.x, _6691);
                    float _6694 = mad(_6688, _6663.x, asfloat(_6557 ? 0u : _6553));
                    float _6696 = mad(_6688, _6663.y, asfloat(_6557 ? 0u : _6552));
                    float _6698 = mad(_6688, _6663.z, asfloat(_6557 ? 0u : _6551));
                    uint _6938;
                    uint _6939;
                    uint _6940;
                    uint _6941;
                    uint _6942;
                    uint _6943;
                    if ((_6587 & 8u) == 0u)
                    {
                        _6938 = asuint(_6672);
                        _6939 = asuint(_6670);
                        _6940 = asuint(_6668);
                        _6941 = asuint(_6605);
                        _6942 = asuint(_6603);
                        _6943 = asuint(_6601);
                    }
                    else
                    {
                        uint _6708 = table_lists.Load((((((_81 + 3296u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                        bool _6709 = int(_6708) < int(0u);
                        uint _6712 = _6709 ? (_6708 << 4u) : 0u;
                        uint _6713 = min((_6709 ? 606783u : _6708), 999999u);
                        uint _6716 = _6712 >> 2u;
                        float4 _6729 = asfloat(heap_ByteAddressBuffer(_6713).Load4(((_6716) << 2u)));
                        uint _6735 = (_6712 + 16u) >> 2u;
                        float4 _6748 = asfloat(heap_ByteAddressBuffer(_6713).Load4(((_6735) << 2u)));
                        float _6749 = _6748.x;
                        float _6750 = _6748.y;
                        float _6751 = _6748.z;
                        float _6752 = _6748.w;
                        float _6753 = 1.0f / _6751;
                        float _6754 = _5782 - _6749;
                        float _6755 = _5782 - _6729.x;
                        float _6756 = _5811 - _6750;
                        float _6757 = _5811 - _6729.y;
                        float _6758 = 1.0f / _6752;
                        float _6761 = 1.0f / _6729.z;
                        float _6762 = _6754 * _6753;
                        float _6767 = _6762;
                        float _6768 = mad(_6751, -0.5f, _5782) - _6749;
                        float _6769 = mad(_6752, -0.5f, _5811) - _6750;
                        float _6770 = 1.0f / _6729.w;
                        float _6771 = (-0.0f) - _6756;
                        float _6772 = mad(_6771, _6758, 1.0f);
                        float _6773 = _6755 * _6761;
                        float _6778 = _6773;
                        float _6779 = (-0.0f) - _6757;
                        float _6780 = mad(_6779, _6770, 1.0f);
                        float4 _6796 = heap_Texture2D_float4(min(table_lists.Load((((((_81 + 2016u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_44, float2(_6767, _6772), 0.0f);
                        float _6798 = _6796.x;
                        float _6799 = _6796.y;
                        float _6800 = _6796.z;
                        float _6801 = _6796.w;
                        float4 _6815 = heap_Texture2D_float4(min(table_lists.Load((((((_81 + 864u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_44, float2(_6778, _6780), 0.0f);
                        float4 _6835 = heap_Texture2D_float4(min(table_lists.Load((((((_81 + 2976u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_44, float2(_6767, _6772), 0.0f);
                        float _6837 = _6835.x;
                        float _6838 = _6835.y;
                        float _6839 = _6835.z;
                        float _6840 = _6835.w;
                        float4 _6854 = heap_Texture2D_float4(min(table_lists.Load((((((_81 + 672u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_44, float2(_6778, _6780), 0.0f);
                        float _6860 = _6751 * 0.5f;
                        float _6861 = _6752 * 0.5f;
                        float _6862 = 1.0f / _6860;
                        float _6863 = 1.0f / _6861;
                        float _6865 = abs(_6768) * _6862;
                        float _6868 = abs(_6769) * _6863;
                        float _6871 = (-0.800000011920928955078125f) + max(clamp(_6865, 0.0f, 1.0f), clamp(_6868, 0.0f, 1.0f));
                        float _6873 = 5.000000476837158203125f * _6871;
                        float _6874 = clamp(_6873, 0.0f, 1.0f);
                        float _6875 = (-2.0f) * _6874;
                        float _6876 = _6875 + 3.0f;
                        float _6877 = _6874 * _6874;
                        float _6878 = _6877 * _6876;
                        float _6883 = _6878;
                        float _6884 = _6815.x - _6798;
                        float _6885 = _6815.z - _6800;
                        float _6886 = _6854.x - _6837;
                        float _6887 = _6815.y - _6799;
                        float _6888 = _6854.z - _6839;
                        float _6889 = _6815.w - _6801;
                        float _6890 = _6854.y - _6838;
                        float _6891 = _6854.w - _6840;
                        float _6892 = mad(_6883, _6884, _6798);
                        float _6893 = mad(_6883, _6885, _6800);
                        float _6894 = mad(_6883, _6889, _6801);
                        float _6895 = mad(_6883, _6887, _6799);
                        float _6896 = mad(_6883, _6886, _6837);
                        float _6897 = mad(_6883, _6891, _6840);
                        float _6898 = mad(_6883, _6890, _6838);
                        float _6899 = mad(_6883, _6888, _6839);
                        float _6900 = _6892 * _6894;
                        float _6902 = abs(_6894);
                        float _6907 = _6895 * _6894;
                        float _6913 = _6893 * _6894;
                        float _6919 = _6896 * _6897;
                        float _6921 = abs(_6897);
                        float _6926 = _6898 * _6897;
                        float _6932 = _6899 * _6897;
                        _6938 = asuint(_6913);
                        _6939 = asuint(_6907);
                        _6940 = asuint(_6900);
                        _6941 = asuint(_6932);
                        _6942 = asuint(_6926);
                        _6943 = asuint(_6919);
                    }
                    uint _6994;
                    uint _6995;
                    uint _6996;
                    uint _6997;
                    uint _6998;
                    uint _6999;
                    if ((_6587 & 40u) != 40u)
                    {
                        _6994 = _6938;
                        _6995 = _6939;
                        _6996 = _6940;
                        _6997 = _6941;
                        _6998 = _6942;
                        _6999 = _6943;
                    }
                    else
                    {
                        float _6946 = asfloat(_6940);
                        float _6947 = _6668 * _6946;
                        float _6954 = asfloat(_6939);
                        float _6955 = _6670 * _6954;
                        float _6962 = asfloat(_6938);
                        float _6963 = _6672 * _6962;
                        float _6970 = asfloat(_6943);
                        float _6971 = _6601 * _6970;
                        float _6978 = asfloat(_6942);
                        float _6979 = _6603 * _6978;
                        float _6986 = asfloat(_6941);
                        float _6987 = _6605 * _6986;
                        _6994 = asuint(_6963);
                        _6995 = asuint(_6955);
                        _6996 = asuint(_6947);
                        _6997 = asuint(_6987);
                        _6998 = asuint(_6979);
                        _6999 = asuint(_6971);
                    }
                    uint _7062;
                    uint _7063;
                    uint _7064;
                    uint _7065;
                    uint _7066;
                    uint _7067;
                    if ((_6587 & 16u) == 0u)
                    {
                        _7062 = _6994;
                        _7063 = _6995;
                        _7064 = _6996;
                        _7065 = _6997;
                        _7066 = _6998;
                        _7067 = _6999;
                    }
                    else
                    {
                        uint _7004 = (_102 + 1792u) >> 2u;
                        float4 _7017 = asfloat(heap_ByteAddressBuffer(_103).Load4(((_7004) << 2u)));
                        float _7021 = _7017.w;
                        uint _7024 = (_102 + 1808u) >> 2u;
                        float3 _7034 = asfloat(heap_ByteAddressBuffer(_103).Load3(((_7024) << 2u)));
                        float _7038 = asfloat(_6996);
                        float _7039 = _7017.x - _7038;
                        float _7040 = asfloat(_6995);
                        float _7041 = _7017.y - _7040;
                        float _7042 = asfloat(_6994);
                        float _7043 = _7017.z - _7042;
                        float _7044 = asfloat(_6999);
                        float _7045 = _7034.x - _7044;
                        float _7046 = asfloat(_6998);
                        float _7047 = _7034.y - _7046;
                        float _7048 = asfloat(_6997);
                        float _7049 = _7034.z - _7048;
                        _7062 = asuint(mad(_7021, _7043, _7042));
                        _7063 = asuint(mad(_7021, _7041, _7040));
                        _7064 = asuint(mad(_7021, _7039, _7038));
                        _7065 = asuint(mad(_7021, _7049, _7048));
                        _7066 = asuint(mad(_7021, _7047, _7046));
                        _7067 = asuint(mad(_7021, _7045, _7044));
                    }
                    uint _7075;
                    if (_4126)
                    {
                        _7075 = _4128;
                    }
                    else
                    {
                        uint _7068 = min(_4125, 2097151u);
                        _7075 = view_shifts.Load(((_7068) << 2u));
                    }
                    uint _7076 = 72u + _7075;
                    uint _7079 = ((_7076 < _7075) ? 72u : _7076) >> 2u;
                    float3 _7089 = asfloat(heap_ByteAddressBuffer(_4129).Load3(((_7079) << 2u)));
                    float _7094 = asfloat(_7064);
                    float _7095 = max(asfloat(_7067), _7094);
                    float _7097 = asfloat(_7062);
                    float _7098 = max(asfloat(_7065), _7097);
                    float _7100 = asfloat(_7063);
                    float _7101 = max(asfloat(_7066), _7100);
                    uint _7104 = (_102 + 2576u) >> 2u;
                    float2 _7111 = asfloat(heap_ByteAddressBuffer(_103).Load2(((_7104) << 2u)));
                    float _7114 = 1.0f - _6692;
                    float _7115 = (-1442.695068359375f) * _7095;
                    float _7117 = (-1442.695068359375f) * _7098;
                    float _7118 = (-1442.695068359375f) * _7101;
                    float _7123 = _6692 * _5785;
                    float _7128 = _7123;
                    float _7129 = _7114 * _5821;
                    float _7134 = _7129;
                    float _7136 = _7128 * _6696;
                    float _7137 = abs(_7128);
                    float _7143 = mad(0.079577468335628509521484375f, _7089.z, asfloat(_6557 ? 0u : _6556));
                    float _7145 = 1.0f - exp2(_7115);
                    float _7147 = mad(0.079577468335628509521484375f, _7089.y, asfloat(_6557 ? 0u : _6555));
                    float _7149 = mad(0.079577468335628509521484375f, _7089.x, asfloat(_6557 ? 0u : _6554));
                    float _7150 = _7143 * _7097;
                    float _7155 = _7150;
                    float _7156 = 1.0f - exp2(_7117);
                    float _7157 = _7145 * _7094;
                    float _7162 = _7157;
                    float _7163 = 1.0f / max(9.9999999747524270787835121154785e-07f, _7098);
                    float _7164 = _7147 * _7100;
                    float _7169 = _7164;
                    float _7172 = 1.0f - exp2(_7118);
                    float _7173 = _7155 * _7156;
                    float _7178 = _7173;
                    float _7179 = 1.0f / max(9.9999999747524270787835121154785e-07f, _7101);
                    float _7180 = _7162 * _7149;
                    float _7185 = _7180;
                    float _7186 = _7128 * _6694;
                    float _7191 = _7169 * _7172;
                    float _7196 = _7191;
                    float _7197 = _7128 * _6698;
                    float _7202 = 1.0f / max(9.9999999747524270787835121154785e-07f, _7095);
                    float _7203 = _7178 * _7163;
                    float _7209 = max(0.0500000007450580596923828125f, clamp(mad(_5597, _7111.x, _7111.y), 0.0f, 1.0f));
                    float _7210 = mad(_7134, _7203, _7197);
                    float _7211 = _7185 * _7202;
                    float _7217 = _7196 * _7179;
                    float _7223 = _7210 * _4081;
                    float _7229 = mad(_7134, _7211, _7186);
                    float _7230 = mad(_7134, _7217, _7136);
                    float _7234 = _7229 * _4079;
                    float _7240 = _7230 * _4077;
                    _7829 = asuint(mad(_7223, _7209, asfloat(_4073)));
                    _7831 = 0u;
                    _7833 = 0u;
                    _7835 = 0u;
                    _7837 = asuint(mad(_7240, _7209, asfloat(_4074)));
                    _7839 = asuint(mad(_7234, _7209, asfloat(_4075)));
                }
                _7830 = _7829;
                _7832 = _7831;
                _7834 = _7833;
                _7836 = _7835;
                _7838 = _7837;
                _7840 = _7839;
            }
            else
            {
                _7830 = _4073;
                _7832 = _4072;
                _7834 = _4071;
                _7836 = _4070;
                _7838 = _4074;
                _7840 = _4075;
            }
            _7252 = _7830;
            _7253 = _7832;
            _7254 = _7834;
            _7255 = _7836;
            _7256 = _7838;
            _7257 = _7840;
        }
        else
        {
            _7252 = _4073;
            _7253 = _4072;
            _7254 = _4071;
            _7255 = _4070;
            _7256 = _4074;
            _7257 = _4075;
        }
        uint _7265;
        if (_402)
        {
            _7265 = _404;
        }
        else
        {
            uint _7258 = min(_401, 2097151u);
            _7265 = view_shifts.Load(((_7258) << 2u));
        }
        uint _7266 = 4u + _7265;
        float _7272 = asfloat(heap_ByteAddressBuffer(_405).Load(((((_7266 < _7265) ? 4u : _7266)) & 0xFFFFFFFCu)));
        float _7282 = asfloat(_4075);
        float _7283 = _7272 * _7282;
        float _7284 = abs(_7272);
        float _7288 = _7283;
        float _7289 = asfloat(_4074);
        float _7290 = _7272 * _7289;
        float _7294 = _7290;
        float _7295 = asfloat(_4073);
        float _7296 = _7272 * _7295;
        float _7300 = _7296;
        float _7301 = asfloat(_7257);
        float _7302 = _7272 * _7301;
        float _7306 = _7302;
        float _7307 = asfloat(_7256);
        float _7308 = _7272 * _7307;
        float _7312 = _7308;
        float _7313 = asfloat(_7252);
        float _7314 = _7272 * _7313;
        float _7318 = _7314;
        uint _7462;
        if ((asuint(asfloat(uint4(_451, _451, _451, heap_ByteAddressBuffer(_103).Load(((((_102 + 2400u) >> 2u) + 3u) << 2u)))).w) & 32u) == 0u)
        {
            heap_RWTexture2D_float4(min(table_lists.Load((((((_80 + 736u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_219, _217)] = float4(_7288, _7294, _7300, 0.0f);
            heap_RWTexture2D_float4(min(table_lists.Load((((((_80 + 608u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_219, _217)] = float4(_7306, _7312, _7318, 0.0f);
            _7462 = table_lists.Load((((((_80 + 672u) >> 5u) << 2u)) & 0xFFFFFFFCu));
        }
        else
        {
            float _7322 = min(max(_7288, 0.0f), 65408.0f);
            float _7325 = min(max(_7294, 0.0f), 65408.0f);
            float _7327 = min(max(_7306, 0.0f), 65408.0f);
            float _7329 = min(max(_7312, 0.0f), 65408.0f);
            float _7331 = min(max(_7300, 0.0f), 65408.0f);
            float _7333 = min(max(_7318, 0.0f), 65408.0f);
            uint _7346 = 2139095040u & (125845504u + asuint(max(max(max(1.52587890625e-05f, _7322), _7325), _7331)));
            uint _7347 = 2139095040u & (125845504u + asuint(max(max(max(1.52587890625e-05f, _7327), _7329), _7333)));
            float _7348 = asfloat(_7346);
            float _7349 = _7348 + _7322;
            float _7351 = _7348 + _7325;
            float _7353 = asfloat(_7347);
            float _7354 = _7353 + _7329;
            float _7356 = _7348 + _7331;
            float _7361 = _7353 + _7327;
            float _7363 = _7353 + _7333;
            heap_RWTexture2D_float4(min(table_lists.Load((((((_80 + 768u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_219, _217)] = asfloat((((asuint(_7356) << 18u) | ((_7346 << 4u) + 268435456u)) | (asuint(_7351) << 9u)) | (511u & asuint(_7349))).xxxx;
            heap_RWTexture2D_float4(min(table_lists.Load((((((_80 + 704u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_219, _217)] = asfloat((((asuint(_7363) << 18u) | ((_7347 << 4u) + 268435456u)) | (asuint(_7354) << 9u)) | (511u & asuint(_7361))).xxxx;
            _7462 = table_lists.Load((((((_80 + 576u) >> 5u) << 2u)) & 0xFFFFFFFCu));
        }
        heap_RWTexture2D_float4(min(_7462, 999999u))[uint2(_219, _217)] = 0.0f.xxxx;
        float _7468 = asfloat(_4076);
        heap_RWTexture2D_float4(min(table_lists.Load((((((_80 + 544u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_219, _217)] = float4(_4079, _4077, _4081, _7468);
        heap_RWTexture2D_float4(min(table_lists.Load((((((_80 + 800u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_219, _217)] = float4(asfloat(_7253), asfloat(_7254), asfloat(_7255), _7468);
        heap_RWTexture2D_float4(min(table_lists.Load((((((_80 + 640u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_219, _217)] = 1.0f.xxxx;
        return;
    }
}

[numthreads(8, 8, 1)]
void main(SPIRV_Cross_Input stage_input)
{
    gl_WorkGroupID = stage_input.gl_WorkGroupID;
    gl_LocalInvocationID = stage_input.gl_LocalInvocationID;
    comp_main();
}
