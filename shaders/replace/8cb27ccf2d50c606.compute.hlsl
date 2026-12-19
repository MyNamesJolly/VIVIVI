// 8cb27ccf2d50c606.compute.hlsl (Wave 14A native HLSL rebuild, mode=full)
// Restored via dxil-spirv + spirv-cross SM 6.6; bindings: ResourceDescriptorHeap + raw t252/t253.
// Optimizations: coalesced_loads=14, precise_removed=362, legacy_mul_removed=204, simp={'asuint_asfloat': 34, 't252_clamp': 22, 'byte_addr_mask': 9, 'double_clamp': 0, 'unmask_aligned': 0, 't253_clamp': 0}.

static uint _585;

cbuffer _37_39 : register(b0, space0)
{
    float4 _39_m0[2] : packoffset(c0);
};







ByteAddressBuffer table_lists : register(t252, space1);
ByteAddressBuffer view_shifts : register(t253, space1);

Buffer<float4> heap_Buffer_float4(uint i) { Buffer<float4> r = ResourceDescriptorHeap[i]; return r; }
ByteAddressBuffer heap_ByteAddressBuffer(uint i) { ByteAddressBuffer r = ResourceDescriptorHeap[i]; return r; }
RWBuffer<float4> heap_RWBuffer_float4(uint i) { RWBuffer<float4> r = ResourceDescriptorHeap[i]; return r; }
RWTexture2D<float4> heap_RWTexture2D_float4(uint i) { RWTexture2D<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture2D<float4> heap_Texture2D_float4(uint i) { Texture2D<float4> r = ResourceDescriptorHeap[i]; return r; }

SamplerState _42 : register(s0, space0);

static uint3 gl_WorkGroupID;
static uint3 gl_LocalInvocationID;
struct SPIRV_Cross_Input
{
    uint3 gl_WorkGroupID : SV_GroupID;
    uint3 gl_LocalInvocationID : SV_GroupThreadID;
};

groupshared uint _46[128];

uint ByteAddressMask(uint index, uint stride)
{
    return index & (4294967295u / stride);
}

void comp_main()
{
    uint4 _59 = asuint(_39_m0[1u]);
    uint _61 = gl_WorkGroupID.x + _59.z;
    uint _67 = _59.y;
    uint _68 = _61 * 12u;
    uint _70 = _59.x;
    uint _84 = table_lists.Load((((((_70 + 1120u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _86 = int(_84) < int(0u);
    uint _89 = _84 << 4u;
    uint _91 = min((_86 ? 606783u : _84), 999999u);
    uint _112;
    if (_86)
    {
        _112 = _89;
    }
    else
    {
        uint _96 = min(_84, 2097151u);
        _112 = view_shifts.Load(((_96) << 2u));
    }
    uint _113 = _68 + _112;
    bool _114 = _113 < _112;
    uint _116 = (_114 ? _68 : _113) >> 2u;
    float3 _127 = asfloat(heap_ByteAddressBuffer(_91).Load3(((_116) << 2u)));
    uint _129 = asuint(_127.x);
    float _130 = _127.y;
    uint _131 = asuint(_130);
    uint _133 = asuint(_127.z);
    if (!(_130 < 0.0f))
    {
        float _147 = mad(0.007843137718737125396728515625f, float((_133 >> 8u) & 255u), -1.0f);
        float _150 = mad(0.007843137718737125396728515625f, float(_133 & 255u), -1.0f);
        uint _153 = (gl_LocalInvocationID.y << 3u) + gl_LocalInvocationID.x;
        float _154 = mad(0.007843137718737125396728515625f, float((_133 >> 16u) & 255u), -1.0f);
        uint _155 = _129 & 8191u;
        float _157 = _147 * _147;
        uint _160 = (_129 >> 13u) & 8191u;
        uint _161 = _153 >> 3u;
        uint _162 = 7u & _153;
        float _168 = 0.5f + float(_160);
        float _171 = 0.5f + float(_161);
        float _172 = 0.5f + float(_162);
        uint _182 = table_lists.Load((((((_67 + 96u) >> 5u) << 2u)) & 0xFFFFFFFCu));
        bool _183 = int(_182) < int(0u);
        uint _186 = min((_183 ? 606783u : _182), 999999u);
        uint _196;
        if (_183)
        {
            _196 = _182 << 4u;
        }
        else
        {
            uint _189 = min(_182, 2097151u);
            _196 = view_shifts.Load(((_189) << 2u));
        }
        uint _197 = 76u + _196;
        uint _201 = ((_197 < _196) ? 76u : _197) >> 2u;
        float2 _210 = asfloat(heap_ByteAddressBuffer(_186).Load2(((_201) << 2u)));
        float _211 = _210.x;
        float _212 = _210.y;
        float _213 = rsqrt(mad(_154, _154, mad(_150, _150, _157)));
        uint _215 = 16u + _196;
        uint _218 = ((_215 < _196) ? 16u : _215) >> 2u;
        float3 _228 = asfloat(heap_ByteAddressBuffer(_186).Load3(((_218) << 2u)));
        float _229 = _228.x;
        float _230 = _228.y;
        float _231 = _228.z;
        float _232 = mad(0.25f, _172, -1.0f);
        float _234 = mad(0.25f, _171, -1.0f);
        uint _235 = 40u + _196;
        uint _239 = ((_235 < _196) ? 40u : _235) >> 2u;
        float3 _249 = asfloat(heap_ByteAddressBuffer(_186).Load3(((_239) << 2u)));
        float _250 = _249.x;
        float _251 = _249.y;
        float _252 = _249.z;
        float _253 = 0.5f + float(_155);
        uint _254 = 28u + _196;
        uint _258 = ((_254 < _196) ? 28u : _254) >> 2u;
        float3 _268 = asfloat(heap_ByteAddressBuffer(_186).Load3(((_258) << 2u)));
        float _269 = _268.x;
        float _270 = _268.y;
        float _271 = _268.z;
        float _272 = _232 + _234;
        float _273 = _272 * 0.5f;
        float _275 = _154 * _213;
        float _277 = abs(_213);
        float _282 = _232 - _234;
        float _283 = _282 * 0.5f;
        float _285 = _213 * _147;
        float _291 = _213 * _150;
        float _298 = 1.0f - abs(_273);
        uint _300 = WaveReadLaneFirst(asuint(_275));
        uint _303 = WaveReadLaneFirst(asuint(_285));
        uint _304 = WaveReadLaneFirst(asuint(_291));
        float _305 = _212 * _168;
        float _306 = abs(_212);
        float _312 = asfloat(_300);
        float _314 = _211 * _253;
        float _315 = abs(_211);
        float _322 = _298 - abs(_283);
        uint _324 = WaveReadLaneFirst(asuint(_305));
        uint _328 = WaveReadLaneFirst(asuint(_314));
        float _330 = 1.0f - abs(_322);
        float _331 = asfloat(_324);
        float _332 = mad(_331, -2.0f, 1.0f);
        float _334 = asfloat((_312 >= 0.0f) ? 1065353216u : 3212836864u);
        float _336 = asfloat(_304);
        float _337 = _336 * _334;
        float _338 = abs(_336);
        float _339 = abs(_334);
        float _342 = _337;
        float _344 = 1.0f / mad(_154, _213, _334);
        float _345 = asfloat(_328);
        float _346 = mad(_345, 2.0f, -1.0f);
        float _350 = mad(_229, _346, mad(_230, _332, _231));
        float _351 = mad(_269, _346, mad(_270, _332, _271));
        float _352 = mad(_250, _346, mad(_251, _332, _252));
        float _353 = asfloat(_303);
        float _354 = _353 * _344;
        float _355 = abs(_353);
        float _356 = abs(_344);
        float _359 = _354;
        float _360 = _336 * _344;
        float _364 = _130 * _350;
        float _365 = abs(_130);
        float _371 = _130 * _351;
        float _377 = _336 * _359;
        float _381 = _377;
        float _382 = mad(_360, _342, -1.0f);
        float _383 = (-0.0f) - _334;
        uint _386 = WaveReadLaneFirst(asuint(_364));
        uint _387 = WaveReadLaneFirst(asuint(_371));
        float _388 = _334 * _381;
        float _392 = _388;
        float _393 = _130 * _352;
        float _397 = _393;
        bool _400 = (0.0f < _330) || (0.0f > _330);
        float _401 = 1.0f / _330;
        float _404 = asfloat(2147483647u & asuint(_273));
        float _405 = asfloat(2147483647u & asuint(_283)) - _404;
        float _408 = _400 ? mad(_400 ? _405 : _404, _400 ? _401 : 0.0f, 1.0f) : _404;
        float _409 = 0.785398185253143310546875f * _408;
        float _413 = _400 ? (_409) : 0.0f;
        uint _416 = (_61 >> 5u) & 134217720u;
        uint _418 = (_61 << 3u) & 2040u;
        uint _420 = _416 + _161;
        uint _421 = _418 | _162;
        float _422 = (-0.0f) - _330;
        float _423 = mad(_422, _330, 1.0f);
        uint _426 = _129 >> 26u;
        uint _437 = table_lists.Load((((((_70 + 896u) >> 5u) << 2u)) & 0xFFFFFFFCu));
        bool _438 = int(_437) < int(0u);
        uint _440 = _437 << 4u;
        uint _441 = min((_438 ? 606783u : _437), 999999u);
        uint _451;
        if (_438)
        {
            _451 = _440;
        }
        else
        {
            uint _444 = min(_437, 2097151u);
            _451 = view_shifts.Load(((_444) << 2u));
        }
        uint _452 = 1796u + _451;
        uint _456 = ((_452 < _451) ? 1796u : _452) >> 2u;
        float3 _466 = asfloat(heap_ByteAddressBuffer(_441).Load3(((_456) << 2u)));
        uint _468 = asuint(_466.x);
        uint _470 = asuint(_466.y);
        uint _472 = asuint(_466.z);
        float4 _487 = heap_Texture2D_float4(min(table_lists.Load((((((_70 + 2080u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_155, _160), 0u));
        float _492 = 0.15915493667125701904296875f * _413;
        uint _506 = min(table_lists.Load((((((_67 + 192u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
        float4 _509 = heap_Texture2D_float4(_506).Load(int3(uint2(_421, _420), 0u));
        float _511 = _509.x;
        uint _512 = asuint(_511);
        uint _523 = min(table_lists.Load((((((_70 + 2560u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
        float4 _526 = heap_Texture2D_float4(_523).Load(int3(uint2(0u, 0u), 0u));
        float _528 = _526.x;
        float _529 = sqrt(mad(_422, _330, 2.0f));
        float _531 = (-0.0f) - trunc(_492);
        float _532 = mad(_413, 0.15915493667125701904296875f, _531);
        float _534 = _529 * _330;
        float _539 = _534;
        float _541 = _532 - round(_532);
        float _543 = (_532 == 0.0f) ? _532 : _541;
        float _544 = _543 * 6.283185482025146484375f;
        float _547 = abs(_543);
        float _549 = (_547 == 0.25f) ? 0.0f : cos(_544);
        float _553 = (-0.0f) - abs(_423);
        float _554 = (0.0f > _322) ? _553 : asfloat(2147483647u & asuint(_423));
        float _560 = (_547 == 0.5f) ? 0.0f : sin(_544);
        float _563 = 1.0f / float(_472);
        uint _574 = table_lists.Load((((((_67 + 512u) >> 5u) << 2u)) & 0xFFFFFFFCu));
        bool _575 = int(_574) < int(0u);
        uint _578 = _575 ? (_574 << 4u) : 0u;
        uint _579 = min((_575 ? 606783u : _574), 999999u);
        float2 _590 = asfloat(uint2(_585, heap_ByteAddressBuffer(_579).Load(((((_578 + 80u) >> 2u) + 1u) << 2u))));
        float _591 = _590.y;
        float _594 = (-0.0f) - abs(_549);
        float _595 = (0.0f > _273) ? _594 : asfloat(2147483647u & asuint(_549));
        float _601 = asfloat(heap_ByteAddressBuffer(_579).Load((((_578 + 112u)) & 0xFFFFFFFCu)));
        float _602 = 4294966784.0f * _563;
        float _608 = _595 * _539;
        float _610 = abs(_539);
        float _613 = _608;
        uint _623 = asuint(asfloat(uint2(_585, heap_ByteAddressBuffer(_579).Load(((((_578 + 496u) >> 2u) + 1u) << 2u)))).y);
        float4 _632 = asfloat(uint4(_585, _585, _585, heap_ByteAddressBuffer(_579).Load(((((_578 + 256u) >> 2u) + 3u) << 2u))));
        float _633 = _632.w;
        float _636 = (-0.0f) - abs(_560);
        float _637 = (0.0f > _283) ? _636 : asfloat(2147483647u & asuint(_560));
        uint _640 = (_578 + 368u) >> 2u;
        float3 _650 = asfloat(heap_ByteAddressBuffer(_579).Load3(((_640) << 2u)));
        float _651 = _650.x;
        float _652 = _650.y;
        float _653 = _650.z;
        float _654 = _613 * _342;
        float _655 = abs(_613);
        uint _660 = WaveReadLaneFirst(uint(_602));
        float _661 = _637 * _539;
        float _665 = _661;
        float _666 = _613 * _382;
        float _671 = _392 * _613;
        float _677 = float(_468);
        float _685 = float(_470);
        float _687 = 1.0f - _601;
        uint64_t _689 = uint64_t(_660 + uint((uint64_t(_660) * uint64_t((-_472) * _660)) >> 32ull));
        uint _692 = uint((uint64_t(_155) * _689) >> 32ull);
        uint _696 = _155 - (_692 * _472);
        bool _698 = _472 <= _696;
        uint _700 = _698 ? (_692 + 1u) : _692;
        float _702 = 1.0f / _687;
        uint _703 = asuint(_702);
        uint _707 = (_472 <= (_698 ? (_696 - _472) : _696)) ? (_700 + 1u) : _700;
        float _709 = mad(_336, _554, mad(_665, _381, _666));
        float _710 = mad(_353, _554, mad(_665, mad(_359, _353, _383), _671));
        float _711 = mad(_312, _554, mad(_353, _665, _654));
        bool _712 = int(_623) > int(0u);
        float _713 = _487.x + _253;
        float _714 = _487.y + _168;
        float _715 = _211 * _713;
        float _720 = _212 * _714;
        uint _730 = WaveReadLaneFirst(uint(int(mad(_677, _715, -0.5f))));
        uint _731 = WaveReadLaneFirst(uint(int(mad(_685, _720, -0.5f))));
        uint _740 = table_lists.Load((((((_67 + 128u) >> 5u) << 2u)) & 0xFFFFFFFCu));
        bool _741 = int(_740) < int(0u);
        uint _743 = _740 << 4u;
        uint _744 = min((_741 ? 606783u : _740), 999999u);
        uint _757 = min(table_lists.Load((((((_67 + 64u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
        uint _769 = min(table_lists.Load(((min(((_67 >> 5u) << 2u), 2147483584u)) & 0xFFFFFFFCu)), 999999u);
        uint _782 = min(table_lists.Load((((((_67 + 32u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
        uint _795 = min(table_lists.Load((((((_67 + 288u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
        uint _808 = min(table_lists.Load((((((_67 + 224u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
        uint _812;
        uint _814;
        uint _816;
        uint _818;
        uint _820;
        uint _822;
        uint _824;
        uint _826;
        uint _828;
        uint _830;
        uint _832;
        uint _834;
        uint _836;
        uint _838;
        uint _840;
        uint _841;
        uint _842;
        uint _843;
        uint _844;
        uint _845;
        uint _846;
        uint _847;
        uint _848;
        uint _849;
        uint _850;
        uint _851;
        uint _811 = 0u;
        uint _813 = 0u;
        uint _815 = 0u;
        uint _817 = 0u;
        uint _819 = 0u;
        uint _821 = 0u;
        uint _823 = 0u;
        uint _825 = 0u;
        uint _827 = 0u;
        uint _829 = 0u;
        uint _831 = 0u;
        uint _833 = 0u;
        uint _835 = 0u;
        uint _837;
        for (;;)
        {
            _837 = _811 + _730;
            _838 = 0u;
            _840 = _813;
            _841 = _815;
            _842 = _817;
            _843 = _819;
            _844 = _821;
            _845 = _823;
            _846 = _825;
            _847 = _827;
            _848 = _829;
            _849 = _831;
            _850 = _833;
            _851 = _835;
            uint _852;
            bool _854;
            for (;;)
            {
                _852 = _838 + _731;
                _854 = int(_852 | _837) < int(0u);
                if (_854)
                {
                    _814 = _840;
                    _816 = _841;
                    _818 = _842;
                    _820 = _843;
                    _822 = _844;
                    _824 = _845;
                    _826 = _846;
                    _828 = _847;
                    _830 = _848;
                    _832 = _849;
                    _834 = _850;
                    _836 = _851;
                }
                else
                {
                    uint _4561;
                    uint _4564;
                    uint _4567;
                    uint _4570;
                    uint _4573;
                    uint _4576;
                    uint _4579;
                    uint _4582;
                    uint _4585;
                    uint _4588;
                    uint _4591;
                    uint _4594;
                    if ((_468 <= _837) || (_470 <= _852))
                    {
                        _4561 = _840;
                        _4564 = _841;
                        _4567 = _842;
                        _4570 = _843;
                        _4573 = _844;
                        _4576 = _845;
                        _4579 = _846;
                        _4582 = _847;
                        _4585 = _848;
                        _4588 = _849;
                        _4591 = _850;
                        _4594 = _851;
                    }
                    else
                    {
                        uint _4560;
                        uint _4563;
                        uint _4566;
                        uint _4569;
                        uint _4572;
                        uint _4575;
                        uint _4578;
                        uint _4581;
                        uint _4584;
                        uint _4587;
                        uint _4590;
                        uint _4593;
                        if (_712)
                        {
                            uint _859 = (_468 * _852) + _837;
                            uint _873;
                            uint _875;
                            uint _877;
                            uint _879;
                            uint _881;
                            uint _883;
                            uint _885;
                            uint _887;
                            uint _865;
                            uint _867;
                            uint _869;
                            uint _871;
                            uint _4559;
                            uint _4562;
                            uint _4565;
                            uint _4568;
                            uint _4571;
                            uint _4574;
                            uint _4577;
                            uint _4580;
                            uint _4583;
                            uint _4586;
                            uint _4589;
                            uint _4592;
                            uint _860 = 0u;
                            uint _862 = 0u;
                            uint _864 = _840;
                            uint _866 = _841;
                            uint _868 = _842;
                            uint _870 = _843;
                            uint _872 = _844;
                            uint _874 = _845;
                            uint _876 = _846;
                            uint _878 = _847;
                            uint _880 = _848;
                            uint _882 = _849;
                            uint _884 = _850;
                            uint _886 = _851;
                            uint _890;
                            uint _891;
                            for (;;)
                            {
                                _890 = _859 + ((_468 * _862) * _470);
                                _891 = _890 * 12u;
                                uint _899;
                                if (_741)
                                {
                                    _899 = _743;
                                }
                                else
                                {
                                    uint _892 = min(_740, 2097151u);
                                    _899 = view_shifts.Load(((_892) << 2u));
                                }
                                uint _900 = _891 + _899;
                                uint _903 = ((_900 < _899) ? _891 : _900) >> 2u;
                                float3 _913 = asfloat(heap_ByteAddressBuffer(_744).Load3(((_903) << 2u)));
                                uint _915 = asuint(_913.x);
                                float _916 = _913.y;
                                uint _918 = asuint(_913.z);
                                if (_916 < 0.0f)
                                {
                                    _4559 = _864;
                                    _4562 = _866;
                                    _4565 = _868;
                                    _4568 = _870;
                                    _4571 = _872;
                                    _4574 = _874;
                                    _4577 = _876;
                                    _4580 = _878;
                                    _4583 = _880;
                                    _4586 = _882;
                                    _4589 = _884;
                                    _4592 = _886;
                                    break;
                                }
                                else
                                {
                                    float _932 = mad(0.007843137718737125396728515625f, float(_918 & 255u), -1.0f);
                                    float _934 = 0.5f + float((_915 >> 13u) & 8191u);
                                    float _944 = mad(0.007843137718737125396728515625f, float((_918 >> 8u) & 255u), -1.0f);
                                    float _948 = 0.5f + float(_915 & 8191u);
                                    float _949 = (-0.0f) - _934;
                                    float _950 = mad(_212, _949, _331);
                                    float _951 = 1.0f / ((((925353388u | _131) & 2147483647u) == 0u) ? asfloat(925353388u & _131) : max(9.9999997473787516355514526367188e-06f, _130));
                                    float _952 = _944 * _944;
                                    float _953 = mad(0.007843137718737125396728515625f, float((_918 >> 16u) & 255u), -1.0f);
                                    float _954 = (-0.0f) - _948;
                                    float _955 = mad(_211, _954, _345);
                                    float _956 = _633 + _916;
                                    float _957 = _685 * _950;
                                    float _962 = _957;
                                    float _964 = _916 - _130;
                                    float _965 = _677 * _955;
                                    float _970 = _965;
                                    float _971 = _956 - _130;
                                    float _972 = _962 * _962;
                                    float _974 = abs(_964);
                                    float _975 = _974 * _951;
                                    float _977 = abs(_951);
                                    float _980 = _975;
                                    float _983 = abs(_971);
                                    float _984 = _983 * _951;
                                    float _988 = _984;
                                    float _991 = rsqrt(mad(_953, _953, mad(_932, _932, _952)));
                                    uint _992 = _915 >> 26u;
                                    float _997 = _953 * _991;
                                    float _999 = abs(_991);
                                    float _1002 = _997;
                                    float _1003 = _991 * _944;
                                    float _1007 = _1003;
                                    uint _1009 = asuint(_980) | asuint(_988);
                                    float _1014 = _991 * _932;
                                    float _1018 = _1014;
                                    float _1021 = _353 * _1007;
                                    float _1022 = abs(_1007);
                                    float _1026 = (-0.0f) - (((_1009 & 2147483647u) == 0u) ? asfloat(_1009) : min(_980, _988));
                                    float _1027 = _1026 * 4.0f;
                                    float _1031 = (_1027) + 1.0f;
                                    float _1032 = clamp(_1031, 0.0f, 1.0f);
                                    float _1033 = 1.0f / mad(0.25f, mad(_970, _970, _972), 1.0f);
                                    float _1037 = _1032 + asfloat(_878);
                                    _879 = asuint(_1037);
                                    _881 = asuint(mad(float(asuint(heap_Buffer_float4(_757).Load(_890).x)), _1032, asfloat(_880)));
                                    float _1040 = asfloat((0.0f <= _1002) ? 1065353216u : 3212836864u);
                                    float _1042 = mad(_312, _1002, mad(_336, _1018, _1021));
                                    float _1044 = _211 * _948;
                                    float _1049 = _1033 * _1032;
                                    float _1051 = abs(_1032);
                                    float _1054 = _1049;
                                    float _1055 = 1.0f / mad(_953, _991, _1040);
                                    float _1056 = _212 * _934;
                                    float _1061 = _1040 * _1018;
                                    float _1062 = abs(_1040);
                                    float _1063 = abs(_1018);
                                    float _1066 = _1061;
                                    float _1070 = ((asuint(_1042) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _1042);
                                    float _1071 = _1007 * _1055;
                                    float _1072 = abs(_1055);
                                    float _1075 = _1071;
                                    float _1076 = _1055 * _1018;
                                    float _1080 = _1075 * _1018;
                                    float _1084 = _1080;
                                    float _1085 = mad(_1076, _1066, -1.0f);
                                    float _1086 = (-0.0f) - _1040;
                                    float _1088 = _1040 * _1084;
                                    float _1089 = abs(_1084);
                                    if ((_862 != 0u) || ((_992 & 1u) == 0u))
                                    {
                                        _865 = _864;
                                        _867 = _866;
                                        _869 = _868;
                                        _871 = _870;
                                    }
                                    else
                                    {
                                        float _1093 = _1054 * _1070;
                                        float _1098 = _1093;
                                        uint _1105 = WaveReadLaneFirst(asuint(heap_Buffer_float4(_769).Load(_890).x));
                                        float _1121 = exp2(float(int((_1105 >> 27u) - 24u)));
                                        float _1122 = _1121 * _1098;
                                        float _1127 = _1122;
                                        _865 = asuint(mad(_1127, float((_1105 >> 18u) & 511u), asfloat(_864)));
                                        _867 = asuint(mad(_1127, float(_1105 & 511u), asfloat(_866)));
                                        _869 = asuint(mad(_1127, float((_1105 >> 9u) & 511u), asfloat(_868)));
                                        _871 = asuint(mad(_1054, _1070, asfloat(_870)));
                                    }
                                    float _1138 = _1085 * _709;
                                    float _1140 = abs(_709);
                                    float _1144 = _1084 * _709;
                                    float _1148 = _1018 * _709;
                                    float _1157 = mad(_1066, _711, mad(_1088, _710, _1138));
                                    float _1159 = mad(_1007, _711, mad(mad(_1075, _1007, _1086), _710, _1144));
                                    float _1162 = mad(_1002, _711, mad(_1007, _710, _1148));
                                    float _1163 = mad(_1056, -2.0f, 1.0f);
                                    float _1164 = mad(_1044, 2.0f, -1.0f);
                                    float _1165 = abs(_1157);
                                    float _1166 = abs(_1159);
                                    uint _1168 = asuint(_1165);
                                    uint _1169 = asuint(_1166);
                                    uint _1170 = _1168 | _1169;
                                    bool _1172 = (_1170 & 2147483647u) == 0u;
                                    float _1178 = _1172 ? asfloat(_1170) : min(_1165, _1166);
                                    float _1183 = 5.4210108624275221700372640043497e-20f + (_1172 ? asfloat(_1168 & _1169) : max(_1165, _1166));
                                    _887 = asuint(mad(_1070, _1032, asfloat(_886)));
                                    float _1188 = 1.0f / _1183;
                                    float _1189 = _1178 * _1188;
                                    float _1194 = _1189;
                                    float _1207 = 1.0f - abs(_1162);
                                    float _1208 = mad(mad(mad(mad(mad(_1194, -0.0251390971243381500244140625f, 0.0419038832187652587890625f), _1194, 0.08817707002162933349609375f), _1194, -0.2473337352275848388671875f), _1194, 0.006157201714813709259033203125f), _1194, 0.63622653484344482421875f);
                                    float _1210 = sqrt(_1207);
                                    float _1211 = (-0.0f) - _1208;
                                    bool _1219 = 0.0f > _1162;
                                    float _1220 = asfloat((_1165 < _1166) ? asuint(mad(_1211, _1194, 0.9999959468841552734375f)) : asuint(mad(_1208, _1194, 4.0675854506844189018011093139648e-06f)));
                                    float _1221 = (-0.0f) - _1220;
                                    float _1222 = mad(_1210, _1221, _1210);
                                    float _1224 = _1220 * _1210;
                                    float _1233 = 1.0f - _1222;
                                    uint _1239 = (_703 >> 23u) & 255u;
                                    bool _1245 = _1239 == 255u;
                                    bool _1246 = (_703 & 8388607u) == 0u;
                                    uint _1253 = _1245 ? 9u : ((_1239 == 0u) ? (_1246 ? 6u : 7u) : 8u);
                                    float _1268 = asfloat((_1219 ? asuint(mad(_1221, _1210, 1.0f)) : asuint(_1222)) ^ (2147483648u & asuint(_1157)));
                                    float _1269 = asfloat((_1219 ? asuint(_1233) : asuint(_1224)) ^ (2147483648u & asuint(_1159)));
                                    float _1270 = _1268 - _1269;
                                    float _1271 = _1269 + _1268;
                                    uint _1278 = ((_890 >> 5u) & 134217720u) | min(7u, uint(mad(_1270, 4.0f, 4.0f)));
                                    uint _1279 = ((_890 << 3u) & 2040u) | min(7u, uint(mad(_1271, 4.0f, 4.0f)));
                                    uint _1285 = (_578 + 336u) >> 2u;
                                    float3 _1295 = asfloat(heap_ByteAddressBuffer(_579).Load3(((_1285) << 2u)));
                                    uint _1301 = (_578 + 352u) >> 2u;
                                    float3 _1311 = asfloat(heap_ByteAddressBuffer(_579).Load3(((_1301) << 2u)));
                                    float4 _1315 = heap_Texture2D_float4(_795).Load(int3(uint2(_1279, _1278), 0u));
                                    float _1317 = _1315.x;
                                    float4 _1319 = heap_Texture2D_float4(_808).Load(int3(uint2(_1279, _1278), 0u));
                                    float _1330 = (-0.0f) - asfloat(_387);
                                    float _1333 = (-0.0f) - asfloat(_386);
                                    float _1335 = (-0.0f) - _397;
                                    uint _1340 = _512 | asuint(_1317);
                                    float _1344 = ((_1340 & 2147483647u) == 0u) ? asfloat(_1340) : min(_511, _1317);
                                    float _1345 = mad(_1344, _710, mad(mad(_1311.x, _1164, mad(_1311.y, _1163, _1311.z)), _956, _1330));
                                    float _1346 = mad(_1344, _709, mad(mad(_1295.x, _1164, mad(_1295.y, _1163, _1295.z)), _956, _1333));
                                    float _1347 = mad(_1344, _711, mad(mad(_651, _1164, mad(_652, _1163, _653)), _956, _1335));
                                    float _1348 = _1345 * _1345;
                                    float _1351 = rsqrt(mad(_1347, _1347, mad(_1346, _1346, _1348)));
                                    float _1352 = _1345 * _1351;
                                    float _1354 = abs(_1351);
                                    float _1357 = _1352;
                                    float _1358 = _1346 * _1351;
                                    float _1363 = _1347 * _1351;
                                    float _1370 = _1357 * _710;
                                    float _1378 = mad(_1363, _711, mad(_1358, _709, _1370)) - _601;
                                    float _1380 = asfloat((((516u >> (((!_1246) && _1245) ? uint((_703 & 4194304u) != 0u) : (((_703 >> 31u) != 0u) ? (11u - _1253) : _1253))) & 1u) != 0u) ? (2147483647u & _703) : _703);
                                    float _1381 = _1380 * _1378;
                                    float _1387 = clamp(_1381, 0.0f, 1.0f);
                                    float _1389 = _1054 * _1387;
                                    float _1394 = _1389;
                                    float _1395 = _1070 * _1032;
                                    float _1400 = asfloat((0.0f < _1162) ? 1065353216u : 0u);
                                    float _1401 = _1394 * _1400;
                                    float _1406 = _1401;
                                    _883 = asuint(mad(float(asuint(heap_Buffer_float4(_782).Load(_890).x)), _1395, asfloat(_882)));
                                    _885 = asuint(mad(_1394, _1400, asfloat(_884)));
                                    _873 = asuint(mad(_1406, _1319.z, asfloat(_872)));
                                    _875 = asuint(mad(_1406, _1319.y, asfloat(_874)));
                                    _877 = asuint(mad(_1406, _1319.x, asfloat(_876)));
                                    if (!((_992 & 32u) == 0u))
                                    {
                                        uint _863 = _862 + 1u;
                                        uint _861 = _860 + 1u;
                                        if ((int(_863) >= int(_623)) || (_861 >= 4096u))
                                        {
                                            _4559 = _865;
                                            _4562 = _867;
                                            _4565 = _869;
                                            _4568 = _871;
                                            _4571 = _873;
                                            _4574 = _875;
                                            _4577 = _877;
                                            _4580 = _879;
                                            _4583 = _881;
                                            _4586 = _883;
                                            _4589 = _885;
                                            _4592 = _887;
                                            break;
                                        }
                                        else
                                        {
                                            _860 = _861;
                                            _862 = _863;
                                            _864 = _865;
                                            _866 = _867;
                                            _868 = _869;
                                            _870 = _871;
                                            _872 = _873;
                                            _874 = _875;
                                            _876 = _877;
                                            _878 = _879;
                                            _880 = _881;
                                            _882 = _883;
                                            _884 = _885;
                                            _886 = _887;
                                            continue;
                                        }
                                    }
                                    _4559 = _865;
                                    _4562 = _867;
                                    _4565 = _869;
                                    _4568 = _871;
                                    _4571 = _873;
                                    _4574 = _875;
                                    _4577 = _877;
                                    _4580 = _879;
                                    _4583 = _881;
                                    _4586 = _883;
                                    _4589 = _885;
                                    _4592 = _887;
                                    break;
                                }
                            }
                            _4560 = _4559;
                            _4563 = _4562;
                            _4566 = _4565;
                            _4569 = _4568;
                            _4572 = _4571;
                            _4575 = _4574;
                            _4578 = _4577;
                            _4581 = _4580;
                            _4584 = _4583;
                            _4587 = _4586;
                            _4590 = _4589;
                            _4593 = _4592;
                        }
                        else
                        {
                            _4560 = _840;
                            _4563 = _841;
                            _4566 = _842;
                            _4569 = _843;
                            _4572 = _844;
                            _4575 = _845;
                            _4578 = _846;
                            _4581 = _847;
                            _4584 = _848;
                            _4587 = _849;
                            _4590 = _850;
                            _4593 = _851;
                        }
                        _4561 = _4560;
                        _4564 = _4563;
                        _4567 = _4566;
                        _4570 = _4569;
                        _4573 = _4572;
                        _4576 = _4575;
                        _4579 = _4578;
                        _4582 = _4581;
                        _4585 = _4584;
                        _4588 = _4587;
                        _4591 = _4590;
                        _4594 = _4593;
                    }
                    _814 = _4561;
                    _816 = _4564;
                    _818 = _4567;
                    _820 = _4570;
                    _822 = _4573;
                    _824 = _4576;
                    _826 = _4579;
                    _828 = _4582;
                    _830 = _4585;
                    _832 = _4588;
                    _834 = _4591;
                    _836 = _4594;
                }
                uint _839 = _838 + 1u;
                if (_839 == 2u)
                {
                    break;
                }
                else
                {
                    _838 = _839;
                    _840 = _814;
                    _841 = _816;
                    _842 = _818;
                    _843 = _820;
                    _844 = _822;
                    _845 = _824;
                    _846 = _826;
                    _847 = _828;
                    _848 = _830;
                    _849 = _832;
                    _850 = _834;
                    _851 = _836;
                    continue;
                }
            }
            _812 = _811 + 1u;
            if (_812 == 2u)
            {
                break;
            }
            else
            {
                _811 = _812;
                _813 = _814;
                _815 = _816;
                _817 = _818;
                _819 = _820;
                _821 = _822;
                _823 = _824;
                _825 = _826;
                _827 = _828;
                _829 = _830;
                _831 = _832;
                _833 = _834;
                _835 = _836;
                continue;
            }
        }
        uint _1426 = uint((uint64_t(_160) * _689) >> 32ull);
        float _1427 = _591 * _528;
        uint _1436 = _160 - (_1426 * _472);
        bool _1437 = _472 <= _1436;
        uint _1438 = WaveReadLaneFirst(asuint(_1427));
        uint _1439 = _1437 ? (_1426 + 1u) : _1426;
        uint _1445 = (_472 <= (_1437 ? (_1436 - _472) : _1436)) ? (_1439 + 1u) : _1439;
        uint _1446 = WaveReadLaneFirst(((_470 * _468) <= _61) ? 1u : 2u);
        float _1447 = asfloat(_834);
        bool _1448 = 0.0f < _1447;
        uint _1516;
        uint _1517;
        uint _1518;
        if (_1448)
        {
            float _1449 = 1.0f / _1447;
            float _1450 = asfloat(_826);
            float _1451 = _1450 * _1449;
            float _1453 = abs(_1449);
            float _1456 = _1451;
            float _1457 = asfloat(_824);
            float _1458 = _1457 * _1449;
            float _1462 = _1458;
            float _1463 = asfloat(_822);
            float _1464 = _1463 * _1449;
            float _1468 = _1464;
            uint _1478 = table_lists.Load((((((_70 + 1216u) >> 5u) << 2u)) & 0xFFFFFFFCu));
            bool _1479 = int(_1478) < int(0u);
            uint _1492;
            if (_1479)
            {
                _1492 = _1478 << 4u;
            }
            else
            {
                uint _1485 = min(_1478, 2097151u);
                _1492 = view_shifts.Load(((_1485) << 2u));
            }
            float _1496 = asfloat(heap_ByteAddressBuffer(min((_1479 ? 606783u : _1478), 999999u)).Load(((_1492) & 0xFFFFFFFCu)));
            float _1497 = _1496 * _1456;
            float _1498 = abs(_1496);
            float _1504 = _1496 * _1462;
            float _1510 = _1496 * _1468;
            _1516 = asuint(_1510);
            _1517 = asuint(_1504);
            _1518 = asuint(_1497);
        }
        else
        {
            _1516 = _822;
            _1517 = _824;
            _1518 = _826;
        }
        float _1519 = asfloat(_836);
        float _1520 = 1.0f / _1519;
        uint _1521 = asuint(_1520);
        uint _1522 = _836 & 8388607u;
        uint _1523 = _1522 | 8388608u;
        uint _1525 = _836 >> 23u;
        float _1538 = asfloat(_1521 & 2147483647u) * asfloat(_836 & 2139095040u);
        float _1539 = _1538 * 1.1920928955078125e-07f;
        float _1542 = float(int(_1523 * ((_1521 & 8388607u) | 8388608u))) * _1539;
        uint _1545 = _1521 - uint(int(round(_1542)));
        uint _1549 = (_1523 * ((_1545 & 8388607u) | 8388608u)) << 1u;
        float _1560 = asfloat(_832);
        float _1564 = asfloat(_820);
        uint _1566 = WaveReadLaneFirst((0.0f < _1519) ? uint(mad(_1560, asfloat((((_1525 & 255u) - 1u) <= 250u) ? ((_1545 - uint(int(_1549) > int(_1523))) + uint(int(_1549) < int(-_1523))) : _1521), 0.5f)) : 0u);
        uint _1633;
        uint _1634;
        uint _1635;
        uint _1636;
        if (0.0f >= _1564)
        {
            _1633 = _814;
            _1634 = _816;
            _1635 = _818;
            _1636 = _820;
        }
        else
        {
            float _1567 = 1.0f / _1564;
            float _1568 = asfloat(_816);
            float _1569 = _1568 * _1567;
            float _1571 = abs(_1567);
            float _1574 = _1569;
            float _1575 = asfloat(_818);
            float _1576 = _1575 * _1567;
            float _1580 = _1576;
            float _1581 = asfloat(_814);
            float _1582 = _1581 * _1567;
            float _1586 = _1582;
            uint _1595 = table_lists.Load((((((_70 + 1216u) >> 5u) << 2u)) & 0xFFFFFFFCu));
            bool _1596 = int(_1595) < int(0u);
            uint _1609;
            if (_1596)
            {
                _1609 = _1595 << 4u;
            }
            else
            {
                uint _1602 = min(_1595, 2097151u);
                _1609 = view_shifts.Load(((_1602) << 2u));
            }
            float _1613 = asfloat(heap_ByteAddressBuffer(min((_1596 ? 606783u : _1595), 999999u)).Load(((_1609) & 0xFFFFFFFCu)));
            float _1614 = _1613 * _1574;
            float _1615 = abs(_1613);
            float _1621 = _1613 * _1580;
            float _1627 = _1613 * _1586;
            _1633 = asuint(_1627);
            _1634 = asuint(_1614);
            _1635 = asuint(_1621);
            _1636 = 1065353216u;
        }
        float _1637 = asfloat(_828);
        float _1638 = 1.0f / _1637;
        bool _1639 = 0.0f < _1637;
        uint _1640 = -_1446;
        float _1642 = asfloat(_830);
        float _1643 = _1642 * _1638;
        uint _1650 = _1639 ? asuint(_1643) : _830;
        uint _1660 = table_lists.Load((((((_70 + 736u) >> 5u) << 2u)) & 0xFFFFFFFCu));
        bool _1661 = int(_1660) < int(0u);
        uint _1664 = min((_1661 ? 606783u : _1660), 999999u);
        uint _1674;
        if (_1661)
        {
            _1674 = _1660 << 4u;
        }
        else
        {
            uint _1667 = min(_1660, 2097151u);
            _1674 = view_shifts.Load(((_1667) << 2u));
        }
        uint _1675 = _1674 >> 2u;
        float2 _1682 = asfloat(heap_ByteAddressBuffer(_1664).Load2(((_1675) << 2u)));
        float _1683 = _1682.x;
        float _1684 = _1682.y;
        uint _1694 = min(table_lists.Load((((((_67 + 256u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
        float4 _1697 = heap_Texture2D_float4(_1694).Load(int3(uint2(_421, _420), 0u));
        float _1699 = _1697.x;
        float _1700 = _1697.y;
        float _1701 = _1697.z;
        uint _1702 = WaveReadLaneFirst(_1650);
        float _1703 = _1683 * _1700;
        float _1704 = abs(_1683);
        float _1708 = _1703;
        uint _1709 = asuint(_1708);
        float _1710 = _1683 * _1699;
        float _1714 = _1710;
        uint _1715 = asuint(_1714);
        float _1716 = _1683 * _1701;
        float _1720 = _1716;
        uint _1721 = asuint(_1720);
        float _1722 = 0.7153999805450439453125f * _1708;
        float _1726 = _1714 * _1714;
        uint _1727 = asuint(_1726);
        float _1728 = _1708 * _1708;
        uint _1729 = asuint(_1728);
        float _1730 = _1720 * _1720;
        uint _1731 = asuint(_1730);
        float _1736 = asfloat(_1438);
        float _1738 = 1.0f / mad(mad(0.07209999859333038330078125f, _1720, mad(0.2125000059604644775390625f, _1714, _1722)), _1736, 1.0f);
        uint _1739 = asuint(_1738);
        float _1740 = _1714 * _1738;
        float _1742 = abs(_1738);
        uint _1746 = asuint(_1740);
        float _1747 = _1708 * _1738;
        uint _1752 = asuint(_1747);
        float _1753 = _1720 * _1738;
        uint _1758 = asuint(_1753);
        uint _2616;
        uint _2617;
        uint _2618;
        uint _2619;
        uint _2620;
        uint _2621;
        uint _2622;
        uint _2623;
        uint _2624;
        uint _2625;
        uint _2626;
        uint _2627;
        uint _2628;
        uint _2629;
        uint _2630;
        uint _2631;
        uint _2632;
        uint _2633;
        uint _2634;
        uint _2635;
        uint _2636;
        uint _2637;
        bool _4340;
        bool _4597;
        if (int(_1446) < int(_1640))
        {
            _2616 = 0u;
            _2617 = 1065353216u;
            _2618 = 0u;
            _2619 = 0u;
            _2620 = 0u;
            _2621 = 0u;
            _2622 = 0u;
            _2623 = 0u;
            _2624 = _1721;
            _2625 = _1709;
            _2626 = _1715;
            _2627 = _1727;
            _2628 = _1731;
            _2629 = _1729;
            _2630 = _1758;
            _2631 = _1752;
            _2632 = _1746;
            _2633 = _1739;
            _2634 = 0u;
            _2635 = 0u;
            _2636 = 0u;
            _2637 = 0u;
            _4597 = false;
            _4340 = true;
        }
        else
        {
            bool _1763 = _623 != 0u;
            float _1764 = asfloat((_1566 == 0u) ? 1031798784u : 1056964608u);
            float _1765 = _1764 * _677;
            uint _1767 = WaveReadLaneFirst(asuint(_1765));
            float _1768 = _1764 * _685;
            bool _1771 = (1u & _426) == 1u;
            uint _1772 = WaveReadLaneFirst(asuint(_1768));
            bool _1774 = (_426 & 32u) == 0u;
            uint _1785 = min(table_lists.Load((((((_67 + 160u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
            uint _1789;
            uint _1791;
            uint _1793;
            uint _1795;
            uint _1797;
            uint _1799;
            uint _1801;
            uint _1803;
            uint _1805;
            uint _1807;
            uint _1809;
            uint _1811;
            uint _1813;
            uint _1815;
            uint _1817;
            uint _1819;
            uint _1821;
            uint _1823;
            uint _1825;
            uint _1827;
            uint _1829;
            uint _1831;
            uint _1833;
            uint _1835;
            uint _1837;
            uint _1839;
            uint _1841;
            uint _1842;
            uint _1843;
            uint _1844;
            uint _1845;
            uint _1846;
            uint _1847;
            uint _1848;
            uint _1849;
            uint _1850;
            uint _1851;
            uint _1852;
            uint _1853;
            uint _1854;
            uint _1855;
            uint _1856;
            uint _1857;
            uint _1858;
            uint _1859;
            uint _1860;
            uint _1861;
            uint _1862;
            uint _4383;
            uint _4384;
            uint _4385;
            uint _4386;
            uint _4387;
            uint _4388;
            uint _4389;
            uint _4390;
            uint _4391;
            uint _4392;
            uint _4393;
            uint _4394;
            uint _4395;
            uint _4396;
            uint _4397;
            uint _4398;
            uint _4399;
            uint _4400;
            uint _4401;
            uint _4402;
            uint _4403;
            uint _4404;
            bool _4596;
            bool _4599;
            uint _1788 = 0u;
            uint _1790 = _1640;
            uint _1792 = 0u;
            uint _1794 = 1065353216u;
            uint _1796 = 0u;
            uint _1798 = 0u;
            uint _1800 = 0u;
            uint _1802 = 0u;
            uint _1804 = 0u;
            uint _1806 = 0u;
            uint _1808 = _1721;
            uint _1810 = _1709;
            uint _1812 = _1715;
            uint _1814 = _1727;
            uint _1816 = _1731;
            uint _1818 = _1729;
            uint _1820 = _1758;
            uint _1822 = _1752;
            uint _1824 = _1746;
            uint _1826 = _1739;
            uint _1828 = 0u;
            uint _1830 = 0u;
            uint _1832 = 0u;
            uint _1834 = 0u;
            uint _1836;
            for (;;)
            {
                _1836 = _1790 + _707;
                _1837 = 0u;
                _1839 = _1640;
                _1841 = _1792;
                _1842 = _1794;
                _1843 = _1796;
                _1844 = _1798;
                _1845 = _1800;
                _1846 = _1802;
                _1847 = _1804;
                _1848 = _1806;
                _1849 = _1808;
                _1850 = _1810;
                _1851 = _1812;
                _1852 = _1814;
                _1853 = _1816;
                _1854 = _1818;
                _1855 = _1820;
                _1856 = _1822;
                _1857 = _1824;
                _1858 = _1826;
                _1859 = _1828;
                _1860 = _1830;
                _1861 = _1832;
                _1862 = _1834;
                bool _4345;
                bool _4595;
                uint _1863;
                bool _1865;
                for (;;)
                {
                    _1863 = _1839 + _1445;
                    _1865 = int(_1863 | _1836) < int(0u);
                    if (_1865)
                    {
                        _1793 = _1841;
                        _1795 = _1842;
                        _1797 = _1843;
                        _1799 = _1844;
                        _1801 = _1845;
                        _1803 = _1846;
                        _1805 = _1847;
                        _1807 = _1848;
                        _1809 = _1849;
                        _1811 = _1850;
                        _1813 = _1851;
                        _1815 = _1852;
                        _1817 = _1853;
                        _1819 = _1854;
                        _1821 = _1855;
                        _1823 = _1856;
                        _1825 = _1857;
                        _1827 = _1858;
                        _1829 = _1859;
                        _1831 = _1860;
                        _1833 = _1861;
                        _1835 = _1862;
                    }
                    else
                    {
                        uint _4407;
                        uint _4410;
                        uint _4413;
                        uint _4416;
                        uint _4419;
                        uint _4422;
                        uint _4425;
                        uint _4428;
                        uint _4431;
                        uint _4434;
                        uint _4437;
                        uint _4440;
                        uint _4443;
                        uint _4446;
                        uint _4449;
                        uint _4452;
                        uint _4455;
                        uint _4458;
                        uint _4461;
                        uint _4464;
                        uint _4467;
                        uint _4470;
                        if ((_468 <= _1836) || (_470 <= _1863))
                        {
                            _4407 = _1841;
                            _4410 = _1842;
                            _4413 = _1843;
                            _4416 = _1844;
                            _4419 = _1845;
                            _4422 = _1846;
                            _4425 = _1847;
                            _4428 = _1848;
                            _4431 = _1849;
                            _4434 = _1850;
                            _4437 = _1851;
                            _4440 = _1852;
                            _4443 = _1853;
                            _4446 = _1854;
                            _4449 = _1855;
                            _4452 = _1856;
                            _4455 = _1857;
                            _4458 = _1858;
                            _4461 = _1859;
                            _4464 = _1860;
                            _4467 = _1861;
                            _4470 = _1862;
                        }
                        else
                        {
                            uint _4406;
                            uint _4409;
                            uint _4412;
                            uint _4415;
                            uint _4418;
                            uint _4421;
                            uint _4424;
                            uint _4427;
                            uint _4430;
                            uint _4433;
                            uint _4436;
                            uint _4439;
                            uint _4442;
                            uint _4445;
                            uint _4448;
                            uint _4451;
                            uint _4454;
                            uint _4457;
                            uint _4460;
                            uint _4463;
                            uint _4466;
                            uint _4469;
                            if (_1763)
                            {
                                bool _1871 = (_1839 | _1790) != 0u;
                                uint _1872 = (_468 * _1863) + _1836;
                                uint _1878;
                                uint _1880;
                                uint _1882;
                                uint _1884;
                                uint _1886;
                                uint _1888;
                                uint _1890;
                                uint _1892;
                                uint _1894;
                                uint _1896;
                                uint _1898;
                                uint _1900;
                                uint _1902;
                                uint _1904;
                                uint _1906;
                                uint _1908;
                                uint _1910;
                                uint _1912;
                                uint _1914;
                                uint _1916;
                                uint _1918;
                                uint _1920;
                                uint _4405;
                                uint _4408;
                                uint _4411;
                                uint _4414;
                                uint _4417;
                                uint _4420;
                                uint _4423;
                                uint _4426;
                                uint _4429;
                                uint _4432;
                                uint _4435;
                                uint _4438;
                                uint _4441;
                                uint _4444;
                                uint _4447;
                                uint _4450;
                                uint _4453;
                                uint _4456;
                                uint _4459;
                                uint _4462;
                                uint _4465;
                                uint _4468;
                                uint _1873 = 0u;
                                uint _1875 = 0u;
                                uint _1877 = _1841;
                                uint _1879 = _1842;
                                uint _1881 = _1843;
                                uint _1883 = _1844;
                                uint _1885 = _1845;
                                uint _1887 = _1846;
                                uint _1889 = _1847;
                                uint _1891 = _1848;
                                uint _1893 = _1849;
                                uint _1895 = _1850;
                                uint _1897 = _1851;
                                uint _1899 = _1852;
                                uint _1901 = _1853;
                                uint _1903 = _1854;
                                uint _1905 = _1855;
                                uint _1907 = _1856;
                                uint _1909 = _1857;
                                uint _1911 = _1858;
                                uint _1913 = _1859;
                                uint _1915 = _1860;
                                uint _1917 = _1861;
                                uint _1919 = _1862;
                                bool _1922;
                                for (;;)
                                {
                                    _1922 = _1871 && (int(_1875) > int(0u));
                                    if (_1922)
                                    {
                                        _4405 = _1877;
                                        _4408 = _1879;
                                        _4411 = _1881;
                                        _4414 = _1883;
                                        _4417 = _1885;
                                        _4420 = _1887;
                                        _4423 = _1889;
                                        _4426 = _1891;
                                        _4429 = _1893;
                                        _4432 = _1895;
                                        _4435 = _1897;
                                        _4438 = _1899;
                                        _4441 = _1901;
                                        _4444 = _1903;
                                        _4447 = _1905;
                                        _4450 = _1907;
                                        _4453 = _1909;
                                        _4456 = _1911;
                                        _4459 = _1913;
                                        _4462 = _1915;
                                        _4465 = _1917;
                                        _4468 = _1919;
                                        break;
                                    }
                                    else
                                    {
                                        uint _1925 = _1872 + ((_468 * _1875) * _470);
                                        uint _1926 = _1925 * 12u;
                                        uint _1934;
                                        if (_86)
                                        {
                                            _1934 = _89;
                                        }
                                        else
                                        {
                                            uint _1927 = min(_84, 2097151u);
                                            _1934 = view_shifts.Load(((_1927) << 2u));
                                        }
                                        uint _1935 = _1926 + _1934;
                                        uint _1938 = ((_1935 < _1934) ? _1926 : _1935) >> 2u;
                                        float3 _1948 = asfloat(heap_ByteAddressBuffer(_91).Load3(((_1938) << 2u)));
                                        uint _1950 = asuint(_1948.x);
                                        float _1951 = _1948.y;
                                        uint _1953 = asuint(_1948.z);
                                        if (_1951 < 0.0f)
                                        {
                                            _4405 = _1877;
                                            _4408 = _1879;
                                            _4411 = _1881;
                                            _4414 = _1883;
                                            _4417 = _1885;
                                            _4420 = _1887;
                                            _4423 = _1889;
                                            _4426 = _1891;
                                            _4429 = _1893;
                                            _4432 = _1895;
                                            _4435 = _1897;
                                            _4438 = _1899;
                                            _4441 = _1901;
                                            _4444 = _1903;
                                            _4447 = _1905;
                                            _4450 = _1907;
                                            _4453 = _1909;
                                            _4456 = _1911;
                                            _4459 = _1913;
                                            _4462 = _1915;
                                            _4465 = _1917;
                                            _4468 = _1919;
                                            break;
                                        }
                                        else
                                        {
                                            float _1964 = mad(0.007843137718737125396728515625f, float((_1953 >> 8u) & 255u), -1.0f);
                                            float _1965 = mad(0.007843137718737125396728515625f, float(_1953 & 255u), -1.0f);
                                            float _1966 = mad(0.007843137718737125396728515625f, float((_1953 >> 16u) & 255u), -1.0f);
                                            float _1967 = _1964 * _1964;
                                            float _1970 = rsqrt(mad(_1966, _1966, mad(_1965, _1965, _1967)));
                                            float _1971 = _1970 * _1965;
                                            float _1972 = abs(_1970);
                                            uint _1978 = WaveReadLaneFirst(asuint(_1971));
                                            float _1979 = _1970 * _1964;
                                            uint _1985 = WaveReadLaneFirst(asuint(_1979));
                                            float _1986 = _1966 * _1970;
                                            uint _1992 = WaveReadLaneFirst(asuint(_1986));
                                            float _1993 = asfloat(_1992);
                                            float _1996 = asfloat((_1993 >= 0.0f) ? 1065353216u : 3212836864u);
                                            float _1998 = 1.0f / mad(_1966, _1970, _1996);
                                            float _1999 = asfloat(_1985);
                                            float _2000 = _1999 * _1998;
                                            float _2001 = abs(_1999);
                                            float _2002 = abs(_1998);
                                            float _2005 = _2000;
                                            float _2006 = asfloat(_1978);
                                            float _2007 = _2006 * _2005;
                                            float _2008 = abs(_2006);
                                            float _2014 = (-0.0f) - _1996;
                                            uint _2016 = WaveReadLaneFirst(asuint(_2007));
                                            float _2017 = asfloat(_2016);
                                            float _2018 = _2017 * _1996;
                                            float _2019 = abs(_2017);
                                            float _2020 = abs(_1996);
                                            uint _2025 = WaveReadLaneFirst(asuint(_2018));
                                            float _2026 = _2006 * _1998;
                                            float _2030 = _2006 * _1996;
                                            uint _2035 = WaveReadLaneFirst(asuint(_2030));
                                            float _2043 = 1.0f / ((((925353388u | _131) & 2147483647u) == 0u) ? asfloat(925353388u & _131) : max(9.9999997473787516355514526367188e-06f, _130));
                                            float _2044 = asfloat(_2035);
                                            float _2045 = mad(_2026, _2044, -1.0f);
                                            float _2046 = _1951 - _130;
                                            float _2047 = abs(_2046);
                                            float _2048 = _2047 * _2043;
                                            float _2054 = (-0.0f) - (_2048);
                                            float _2055 = _2054 * 4.0f;
                                            float _2058 = (_2055) + 1.0f;
                                            uint _2061 = WaveReadLaneFirst(asuint(clamp(_2058, 0.0f, 1.0f)));
                                            float _2067 = 0.5f + float(_1950 & 8191u);
                                            float _2068 = _211 * _2067;
                                            float _2073 = 0.5f + float((_1950 >> 13u) & 8191u);
                                            float _2074 = _212 * _2073;
                                            float _2080 = mad(_2068, 2.0f, -1.0f);
                                            float _2082 = mad(_2074, -2.0f, 1.0f);
                                            float _2087 = mad(_229, _2080, mad(_230, _2082, _231));
                                            float _2088 = _1951 * _2087;
                                            float _2089 = abs(_1951);
                                            uint _2095 = WaveReadLaneFirst(asuint(_2088));
                                            float _2098 = mad(_269, _2080, mad(_270, _2082, _271));
                                            float _2099 = mad(_250, _2080, mad(_251, _2082, _252));
                                            float _2100 = _1951 * _2098;
                                            float _2106 = _1951 * _2099;
                                            uint _2111 = WaveReadLaneFirst(asuint(_2100));
                                            float _2112 = (-0.0f) - _345;
                                            float _2113 = mad(_2067, _211, _2112);
                                            float _2114 = asfloat(_1767);
                                            float _2115 = _2114 * _2113;
                                            float _2120 = _2115;
                                            float _2121 = (-0.0f) - _331;
                                            float _2122 = mad(_2073, _212, _2121);
                                            float _2123 = asfloat(_1772);
                                            float _2124 = _2123 * _2122;
                                            float _2129 = _2124;
                                            float _2132 = 1.0f / mad(_2120, _2120, mad(_2129, _2129, 1.0f));
                                            float _2133 = asfloat(_2061);
                                            float _2134 = _2133 * _2132;
                                            float _2135 = abs(_2133);
                                            uint _2141 = WaveReadLaneFirst(asuint(_2134));
                                            uint _2285;
                                            uint _2286;
                                            uint _2287;
                                            uint _2288;
                                            uint _2289;
                                            uint _2290;
                                            uint _2291;
                                            uint _2292;
                                            uint _2293;
                                            uint _2294;
                                            uint _2295;
                                            bool _4343;
                                            uint _4473;
                                            uint _4476;
                                            uint _4479;
                                            uint _4482;
                                            uint _4485;
                                            uint _4488;
                                            uint _4491;
                                            uint _4494;
                                            uint _4497;
                                            uint _4500;
                                            uint _4503;
                                            uint _4506;
                                            uint _4509;
                                            uint _4512;
                                            uint _4515;
                                            uint _4518;
                                            uint _4521;
                                            uint _4524;
                                            uint _4527;
                                            uint _4530;
                                            uint _4533;
                                            uint _4536;
                                            if (_1771 && ((_1875 == 0u) && ((1u & (_1950 >> 26u)) == 1u)))
                                            {
                                                uint _2146 = WaveReadLaneFirst(asuint(heap_Buffer_float4(_1785).Load(_1925).x));
                                                float _2152 = float((_2146 >> 9u) & 511u);
                                                float _2158 = float((_2146 >> 18u) & 511u);
                                                float _2159 = exp2(float(int((_2146 >> 27u) - 24u)));
                                                float _2161 = _2152 * _2159;
                                                float _2163 = abs(_2159);
                                                float _2166 = _2161;
                                                float _2167 = _2158 * _2159;
                                                float _2171 = _2167;
                                                float _2172 = asfloat(WaveReadLaneFirst(asuint(float(_2146 & 511u))));
                                                float _2173 = _2172 * _2159;
                                                float _2180 = _1683 * _2166;
                                                float _2186 = asfloat(WaveReadLaneFirst(asuint(_2173)));
                                                float _2187 = _2186 * _1683;
                                                float _2191 = _2187;
                                                float _2193 = _1683 * _2171;
                                                float _2199 = asfloat(WaveReadLaneFirst(asuint(_2180)));
                                                float _2200 = 0.7153999805450439453125f * _2199;
                                                float _2204 = _1999 * _353;
                                                float _2210 = asfloat(WaveReadLaneFirst(asuint(_2193)));
                                                float _2213 = clamp(mad(_312, _1993, mad(_2006, _336, _2204)), 0.0f, 1.0f);
                                                float _2215 = 1.0f / mad(mad(0.07209999859333038330078125f, _2210, mad(0.2125000059604644775390625f, _2191, _2200)), _1736, 1.0f);
                                                float _2216 = asfloat(_2141);
                                                float _2217 = _2216 * _2213;
                                                float _2224 = _2191 * _2215;
                                                float _2226 = abs(_2215);
                                                float _2229 = _2224;
                                                float _2230 = _2199 * _2215;
                                                uint _2236 = WaveReadLaneFirst(asuint(_2217));
                                                float _2237 = _2210 * _2215;
                                                uint _2245 = asuint(mad(_2216, _2213, asfloat(_1919)));
                                                uint _2246 = WaveReadLaneFirst(asuint(_2230));
                                                uint _2249 = asuint(mad(_2216, _2213, asfloat(_1877)));
                                                float _2250 = asfloat(_2236);
                                                uint _2253 = asuint(mad(_2250, _2229, asfloat(_1917)));
                                                uint _2254 = WaveReadLaneFirst(asuint(_2237));
                                                float _2255 = _2229 * _2229;
                                                uint _2258 = asuint(mad(_2250, _2229, asfloat(_1883)));
                                                float _2259 = asfloat(_2246);
                                                float _2260 = _2259 * _2259;
                                                float _2261 = asfloat(_2254);
                                                float _2262 = _2261 * _2261;
                                                uint _2265 = asuint(mad(_2259, _2250, asfloat(_1915)));
                                                uint _2268 = asuint(mad(_2261, _2250, asfloat(_1913)));
                                                uint _2271 = asuint(mad(_2259, _2250, asfloat(_1885)));
                                                uint _2274 = asuint(mad(_2261, _2250, asfloat(_1881)));
                                                uint _2277 = asuint(mad(_2250, _2255, asfloat(_1889)));
                                                uint _2280 = asuint(mad(_2250, _2260, asfloat(_1891)));
                                                uint _2283 = asuint(mad(_2250, _2262, asfloat(_1887)));
                                                uint _4472;
                                                uint _4475;
                                                uint _4478;
                                                uint _4481;
                                                uint _4484;
                                                uint _4487;
                                                uint _4490;
                                                uint _4493;
                                                uint _4496;
                                                uint _4499;
                                                uint _4502;
                                                uint _4505;
                                                uint _4508;
                                                uint _4511;
                                                uint _4514;
                                                uint _4517;
                                                uint _4520;
                                                uint _4523;
                                                uint _4526;
                                                uint _4529;
                                                uint _4532;
                                                uint _4535;
                                                uint _4538;
                                                uint _4540;
                                                uint _4542;
                                                uint _4544;
                                                uint _4546;
                                                uint _4548;
                                                uint _4550;
                                                uint _4552;
                                                uint _4554;
                                                uint _4556;
                                                uint _4558;
                                                bool _4601;
                                                if (_1925 == _61)
                                                {
                                                    if (_1774)
                                                    {
                                                        _4405 = _2249;
                                                        _4408 = _1879;
                                                        _4411 = _2274;
                                                        _4414 = _2258;
                                                        _4417 = _2271;
                                                        _4420 = _2283;
                                                        _4423 = _2277;
                                                        _4426 = _2280;
                                                        _4429 = _1893;
                                                        _4432 = _1895;
                                                        _4435 = _1897;
                                                        _4438 = _1899;
                                                        _4441 = _1901;
                                                        _4444 = _1903;
                                                        _4447 = _1905;
                                                        _4450 = _1907;
                                                        _4453 = _1909;
                                                        _4456 = _1911;
                                                        _4459 = _2268;
                                                        _4462 = _2265;
                                                        _4465 = _2253;
                                                        _4468 = _2245;
                                                        break;
                                                    }
                                                    _4472 = _2249;
                                                    _4475 = _1879;
                                                    _4478 = _2274;
                                                    _4481 = _2258;
                                                    _4484 = _2271;
                                                    _4487 = _2283;
                                                    _4490 = _2277;
                                                    _4493 = _2280;
                                                    _4496 = _1893;
                                                    _4499 = _1895;
                                                    _4502 = _1897;
                                                    _4505 = _1899;
                                                    _4508 = _1901;
                                                    _4511 = _1903;
                                                    _4514 = _1905;
                                                    _4517 = _1907;
                                                    _4520 = _1909;
                                                    _4523 = _1911;
                                                    _4526 = _2268;
                                                    _4529 = _2265;
                                                    _4532 = _2253;
                                                    _4535 = _2245;
                                                    _4538 = _585;
                                                    _4540 = _585;
                                                    _4542 = _585;
                                                    _4544 = _585;
                                                    _4546 = _585;
                                                    _4548 = _585;
                                                    _4550 = _585;
                                                    _4552 = _585;
                                                    _4554 = _585;
                                                    _4556 = _585;
                                                    _4558 = _585;
                                                    _4601 = false;
                                                }
                                                else
                                                {
                                                    _4472 = _585;
                                                    _4475 = _585;
                                                    _4478 = _585;
                                                    _4481 = _585;
                                                    _4484 = _585;
                                                    _4487 = _585;
                                                    _4490 = _585;
                                                    _4493 = _585;
                                                    _4496 = _585;
                                                    _4499 = _585;
                                                    _4502 = _585;
                                                    _4505 = _585;
                                                    _4508 = _585;
                                                    _4511 = _585;
                                                    _4514 = _585;
                                                    _4517 = _585;
                                                    _4520 = _585;
                                                    _4523 = _585;
                                                    _4526 = _585;
                                                    _4529 = _585;
                                                    _4532 = _585;
                                                    _4535 = _585;
                                                    _4538 = _2249;
                                                    _4540 = _2274;
                                                    _4542 = _2258;
                                                    _4544 = _2271;
                                                    _4546 = _2283;
                                                    _4548 = _2277;
                                                    _4550 = _2280;
                                                    _4552 = _2268;
                                                    _4554 = _2265;
                                                    _4556 = _2253;
                                                    _4558 = _2245;
                                                    _4601 = true;
                                                }
                                                _4473 = _4472;
                                                _4476 = _4475;
                                                _4479 = _4478;
                                                _4482 = _4481;
                                                _4485 = _4484;
                                                _4488 = _4487;
                                                _4491 = _4490;
                                                _4494 = _4493;
                                                _4497 = _4496;
                                                _4500 = _4499;
                                                _4503 = _4502;
                                                _4506 = _4505;
                                                _4509 = _4508;
                                                _4512 = _4511;
                                                _4515 = _4514;
                                                _4518 = _4517;
                                                _4521 = _4520;
                                                _4524 = _4523;
                                                _4527 = _4526;
                                                _4530 = _4529;
                                                _4533 = _4532;
                                                _4536 = _4535;
                                                _2285 = _4538;
                                                _2286 = _4540;
                                                _2287 = _4542;
                                                _2288 = _4544;
                                                _2289 = _4546;
                                                _2290 = _4548;
                                                _2291 = _4550;
                                                _2292 = _4552;
                                                _2293 = _4554;
                                                _2294 = _4556;
                                                _2295 = _4558;
                                                _4343 = _4601;
                                            }
                                            else
                                            {
                                                uint _4471;
                                                uint _4474;
                                                uint _4477;
                                                uint _4480;
                                                uint _4483;
                                                uint _4486;
                                                uint _4489;
                                                uint _4492;
                                                uint _4495;
                                                uint _4498;
                                                uint _4501;
                                                uint _4504;
                                                uint _4507;
                                                uint _4510;
                                                uint _4513;
                                                uint _4516;
                                                uint _4519;
                                                uint _4522;
                                                uint _4525;
                                                uint _4528;
                                                uint _4531;
                                                uint _4534;
                                                uint _4537;
                                                uint _4539;
                                                uint _4541;
                                                uint _4543;
                                                uint _4545;
                                                uint _4547;
                                                uint _4549;
                                                uint _4551;
                                                uint _4553;
                                                uint _4555;
                                                uint _4557;
                                                bool _4600;
                                                if (_1925 == _61)
                                                {
                                                    if (_1774)
                                                    {
                                                        _4405 = _1877;
                                                        _4408 = _1879;
                                                        _4411 = _1881;
                                                        _4414 = _1883;
                                                        _4417 = _1885;
                                                        _4420 = _1887;
                                                        _4423 = _1889;
                                                        _4426 = _1891;
                                                        _4429 = _1893;
                                                        _4432 = _1895;
                                                        _4435 = _1897;
                                                        _4438 = _1899;
                                                        _4441 = _1901;
                                                        _4444 = _1903;
                                                        _4447 = _1905;
                                                        _4450 = _1907;
                                                        _4453 = _1909;
                                                        _4456 = _1911;
                                                        _4459 = _1913;
                                                        _4462 = _1915;
                                                        _4465 = _1917;
                                                        _4468 = _1919;
                                                        break;
                                                    }
                                                    _4471 = _1877;
                                                    _4474 = _1879;
                                                    _4477 = _1881;
                                                    _4480 = _1883;
                                                    _4483 = _1885;
                                                    _4486 = _1887;
                                                    _4489 = _1889;
                                                    _4492 = _1891;
                                                    _4495 = _1893;
                                                    _4498 = _1895;
                                                    _4501 = _1897;
                                                    _4504 = _1899;
                                                    _4507 = _1901;
                                                    _4510 = _1903;
                                                    _4513 = _1905;
                                                    _4516 = _1907;
                                                    _4519 = _1909;
                                                    _4522 = _1911;
                                                    _4525 = _1913;
                                                    _4528 = _1915;
                                                    _4531 = _1917;
                                                    _4534 = _1919;
                                                    _4537 = _585;
                                                    _4539 = _585;
                                                    _4541 = _585;
                                                    _4543 = _585;
                                                    _4545 = _585;
                                                    _4547 = _585;
                                                    _4549 = _585;
                                                    _4551 = _585;
                                                    _4553 = _585;
                                                    _4555 = _585;
                                                    _4557 = _585;
                                                    _4600 = false;
                                                }
                                                else
                                                {
                                                    _4471 = _585;
                                                    _4474 = _585;
                                                    _4477 = _585;
                                                    _4480 = _585;
                                                    _4483 = _585;
                                                    _4486 = _585;
                                                    _4489 = _585;
                                                    _4492 = _585;
                                                    _4495 = _585;
                                                    _4498 = _585;
                                                    _4501 = _585;
                                                    _4504 = _585;
                                                    _4507 = _585;
                                                    _4510 = _585;
                                                    _4513 = _585;
                                                    _4516 = _585;
                                                    _4519 = _585;
                                                    _4522 = _585;
                                                    _4525 = _585;
                                                    _4528 = _585;
                                                    _4531 = _585;
                                                    _4534 = _585;
                                                    _4537 = _1877;
                                                    _4539 = _1881;
                                                    _4541 = _1883;
                                                    _4543 = _1885;
                                                    _4545 = _1887;
                                                    _4547 = _1889;
                                                    _4549 = _1891;
                                                    _4551 = _1913;
                                                    _4553 = _1915;
                                                    _4555 = _1917;
                                                    _4557 = _1919;
                                                    _4600 = true;
                                                }
                                                _4473 = _4471;
                                                _4476 = _4474;
                                                _4479 = _4477;
                                                _4482 = _4480;
                                                _4485 = _4483;
                                                _4488 = _4486;
                                                _4491 = _4489;
                                                _4494 = _4492;
                                                _4497 = _4495;
                                                _4500 = _4498;
                                                _4503 = _4501;
                                                _4506 = _4504;
                                                _4509 = _4507;
                                                _4512 = _4510;
                                                _4515 = _4513;
                                                _4518 = _4516;
                                                _4521 = _4519;
                                                _4524 = _4522;
                                                _4527 = _4525;
                                                _4530 = _4528;
                                                _4533 = _4531;
                                                _4536 = _4534;
                                                _2285 = _4537;
                                                _2286 = _4539;
                                                _2287 = _4541;
                                                _2288 = _4543;
                                                _2289 = _4545;
                                                _2290 = _4547;
                                                _2291 = _4549;
                                                _2292 = _4551;
                                                _2293 = _4553;
                                                _2294 = _4555;
                                                _2295 = _4557;
                                                _4343 = _4600;
                                            }
                                            if (_4343)
                                            {
                                                float _2296 = _2045 * _709;
                                                float _2298 = abs(_709);
                                                float _2302 = _2017 * _709;
                                                float _2306 = _2006 * _709;
                                                uint _2316 = (_1925 >> 5u) & 134217720u;
                                                uint _2317 = (_1925 << 3u) & 2040u;
                                                float _2318 = mad(_2044, _711, mad(asfloat(_2025), _710, _2296));
                                                float _2320 = mad(_1999, _711, mad(mad(_2005, _1999, _2014), _710, _2302));
                                                float _2322 = mad(_1993, _711, mad(_1999, _710, _2306));
                                                float _2323 = (_2106) - _397;
                                                float _2324 = abs(_2318);
                                                float _2325 = abs(_2320);
                                                uint _2327 = asuint(_2324);
                                                uint _2328 = asuint(_2325);
                                                uint _2329 = _2327 | _2328;
                                                bool _2331 = (_2329 & 2147483647u) == 0u;
                                                float _2337 = _2331 ? asfloat(_2329) : min(_2324, _2325);
                                                float _2339 = 1.0f - abs(_2322);
                                                float _2342 = 5.4210108624275221700372640043497e-20f + (_2331 ? asfloat(_2327 & _2328) : max(_2324, _2325));
                                                float _2344 = sqrt(_2339);
                                                float _2345 = 1.0f / _2342;
                                                uint _2353;
                                                if (_438)
                                                {
                                                    _2353 = _440;
                                                }
                                                else
                                                {
                                                    uint _2346 = min(_437, 2097151u);
                                                    _2353 = view_shifts.Load(((_2346) << 2u));
                                                }
                                                uint _2354 = 1812u + _2353;
                                                uint _2358 = ((_2354 < _2353) ? 1812u : _2354) >> 2u;
                                                float2 _2365 = asfloat(heap_ByteAddressBuffer(_441).Load2(((_2358) << 2u)));
                                                float _2366 = _2365.x;
                                                float _2367 = _2365.y;
                                                float _2368 = _2337 * _2345;
                                                float _2373 = _2368;
                                                float _2378 = mad(mad(mad(mad(mad(_2373, -0.0251390971243381500244140625f, 0.0419038832187652587890625f), _2373, 0.08817707002162933349609375f), _2373, -0.2473337352275848388671875f), _2373, 0.006157201714813709259033203125f), _2373, 0.63622653484344482421875f);
                                                float _2381 = (-0.0f) - _2378;
                                                bool _2385 = 0.0f > _2322;
                                                float _2386 = asfloat((_2324 < _2325) ? asuint(mad(_2381, _2373, 0.9999959468841552734375f)) : asuint(mad(_2378, _2373, 4.0675854506844189018011093139648e-06f)));
                                                float _2387 = (-0.0f) - _2386;
                                                float _2388 = mad(_2344, _2387, _2344);
                                                float _2390 = _2386 * _2344;
                                                float _2399 = 1.0f - _2388;
                                                float _2407 = asfloat((_2385 ? asuint(_2399) : asuint(_2390)) ^ (2147483648u & asuint(_2320)));
                                                float _2408 = asfloat((_2385 ? asuint(mad(_2387, _2344, 1.0f)) : asuint(_2388)) ^ (2147483648u & asuint(_2318)));
                                                float _2409 = _2407 + _2408;
                                                float _2410 = _2408 - _2407;
                                                float _2411 = mad(_2409, 4.0f, 4.0f);
                                                float _2413 = mad(_2410, 4.0f, 4.0f);
                                                uint _2417 = 1088421888u | asuint(_2411);
                                                uint _2424 = 1088421888u | asuint(_2413);
                                                float _2436 = min(max(_2413, 0.5f), 7.5f) + float(_2316);
                                                float _2439 = min(max(_2411, 0.5f), 7.5f) + float(_2317);
                                                float _2440 = _2367 * _2436;
                                                float _2447 = _2366 * _2439;
                                                float4 _2456 = heap_Texture2D_float4(_1694).SampleLevel(_42, float2(_2447, _2440), 0.0f);
                                                float _2458 = _2456.x;
                                                float _2459 = _2456.y;
                                                float _2460 = _2456.z;
                                                float4 _2461 = heap_Texture2D_float4(_506).Load(int3(uint2(_2317 + uint(((_2417 & 2147483647u) == 0u) ? asfloat(_2417) : min(7.0f, _2411)), _2316 + uint(((_2424 & 2147483647u) == 0u) ? asfloat(_2424) : min(7.0f, _2413))), 0u));
                                                float _2463 = _2461.x;
                                                float _2467 = asfloat(_2111) - asfloat(_387);
                                                float _2470 = asfloat(_2095) - asfloat(_386);
                                                float _2471 = _1683 * _2459;
                                                float _2475 = _2471;
                                                float _2476 = _1683 * _2458;
                                                float _2480 = _2476;
                                                float _2481 = _1683 * _2460;
                                                float _2485 = _2481;
                                                float _2486 = _2485 * _2485;
                                                uint _2488 = _512 | asuint(_2463);
                                                float _2492 = ((_2488 & 2147483647u) == 0u) ? asfloat(_2488) : min(_511, _2463);
                                                float _2493 = mad(_2492, _710, _2467);
                                                float _2494 = mad(_2492, _709, _2470);
                                                float _2495 = mad(_2492, _711, _2323);
                                                float _2496 = _2493 * _2493;
                                                float _2499 = rsqrt(mad(_2495, _2495, mad(_2494, _2494, _2496)));
                                                float _2500 = _2493 * _2499;
                                                float _2502 = abs(_2499);
                                                float _2505 = _2500;
                                                float _2506 = _2494 * _2499;
                                                float _2511 = _2495 * _2499;
                                                float _2516 = _2505 * _710;
                                                float _2523 = 0.7153999805450439453125f * _2475;
                                                float _2528 = (-0.949999988079071044921875f) + mad(_2511, _711, mad(_2506, _709, _2516));
                                                float _2532 = 19.999996185302734375f * _2528;
                                                float _2536 = clamp(_2532, 0.0f, 1.0f);
                                                float _2538 = asfloat((0.0f < _2322) ? 1065353216u : 0u);
                                                uint _2541 = asuint(mad(_2133, _2538, asfloat(_1879)));
                                                float _2542 = asfloat(_2141);
                                                float _2543 = _2542 * _2536;
                                                float _2548 = _2543;
                                                float _2549 = 1.0f / mad(mad(0.07209999859333038330078125f, _2485, mad(0.2125000059604644775390625f, _2480, _2523)), _1736, 1.0f);
                                                float _2550 = _2548 * _2538;
                                                float _2552 = abs(_2538);
                                                float _2555 = _2550;
                                                float _2556 = _2555 * _2549;
                                                float _2561 = _2556;
                                                uint _2564 = asuint(mad(_2555, _2549, asfloat(_1911)));
                                                float _2565 = _2133 * _2538;
                                                float _2568 = _2565;
                                                uint _2571 = asuint(mad(_2561, _2480, asfloat(_1909)));
                                                uint _2574 = asuint(mad(_2561, _2475, asfloat(_1907)));
                                                uint _2577 = asuint(mad(_2561, _2485, asfloat(_1905)));
                                                uint _2580 = asuint(mad(_2568, _2475, asfloat(_1895)));
                                                float _2581 = _2480 * _2480;
                                                float _2582 = _2475 * _2475;
                                                uint _2585 = asuint(mad(_2568, _2480, asfloat(_1897)));
                                                uint _2588 = asuint(mad(_2568, _2485, asfloat(_1893)));
                                                uint _2591 = asuint(mad(_2486, _2568, asfloat(_1901)));
                                                uint _2594 = asuint(mad(_2581, _2568, asfloat(_1899)));
                                                uint _2597 = asuint(mad(_2582, _2568, asfloat(_1903)));
                                                if (_1774)
                                                {
                                                    _4405 = _2285;
                                                    _4408 = _2541;
                                                    _4411 = _2286;
                                                    _4414 = _2287;
                                                    _4417 = _2288;
                                                    _4420 = _2289;
                                                    _4423 = _2290;
                                                    _4426 = _2291;
                                                    _4429 = _2588;
                                                    _4432 = _2580;
                                                    _4435 = _2585;
                                                    _4438 = _2594;
                                                    _4441 = _2591;
                                                    _4444 = _2597;
                                                    _4447 = _2577;
                                                    _4450 = _2574;
                                                    _4453 = _2571;
                                                    _4456 = _2564;
                                                    _4459 = _2292;
                                                    _4462 = _2293;
                                                    _4465 = _2294;
                                                    _4468 = _2295;
                                                    break;
                                                }
                                                _1878 = _2285;
                                                _1880 = _2541;
                                                _1882 = _2286;
                                                _1884 = _2287;
                                                _1886 = _2288;
                                                _1888 = _2289;
                                                _1890 = _2290;
                                                _1892 = _2291;
                                                _1894 = _2588;
                                                _1896 = _2580;
                                                _1898 = _2585;
                                                _1900 = _2594;
                                                _1902 = _2591;
                                                _1904 = _2597;
                                                _1906 = _2577;
                                                _1908 = _2574;
                                                _1910 = _2571;
                                                _1912 = _2564;
                                                _1914 = _2292;
                                                _1916 = _2293;
                                                _1918 = _2294;
                                                _1920 = _2295;
                                            }
                                            else
                                            {
                                                _1878 = _4473;
                                                _1880 = _4476;
                                                _1882 = _4479;
                                                _1884 = _4482;
                                                _1886 = _4485;
                                                _1888 = _4488;
                                                _1890 = _4491;
                                                _1892 = _4494;
                                                _1894 = _4497;
                                                _1896 = _4500;
                                                _1898 = _4503;
                                                _1900 = _4506;
                                                _1902 = _4509;
                                                _1904 = _4512;
                                                _1906 = _4515;
                                                _1908 = _4518;
                                                _1910 = _4521;
                                                _1912 = _4524;
                                                _1914 = _4527;
                                                _1916 = _4530;
                                                _1918 = _4533;
                                                _1920 = _4536;
                                            }
                                            uint _1876 = _1875 + 1u;
                                            uint _1874 = _1873 + 1u;
                                            if ((_1876 >= _623) || (_1874 >= 4096u))
                                            {
                                                _4405 = _1878;
                                                _4408 = _1880;
                                                _4411 = _1882;
                                                _4414 = _1884;
                                                _4417 = _1886;
                                                _4420 = _1888;
                                                _4423 = _1890;
                                                _4426 = _1892;
                                                _4429 = _1894;
                                                _4432 = _1896;
                                                _4435 = _1898;
                                                _4438 = _1900;
                                                _4441 = _1902;
                                                _4444 = _1904;
                                                _4447 = _1906;
                                                _4450 = _1908;
                                                _4453 = _1910;
                                                _4456 = _1912;
                                                _4459 = _1914;
                                                _4462 = _1916;
                                                _4465 = _1918;
                                                _4468 = _1920;
                                                break;
                                            }
                                            else
                                            {
                                                _1873 = _1874;
                                                _1875 = _1876;
                                                _1877 = _1878;
                                                _1879 = _1880;
                                                _1881 = _1882;
                                                _1883 = _1884;
                                                _1885 = _1886;
                                                _1887 = _1888;
                                                _1889 = _1890;
                                                _1891 = _1892;
                                                _1893 = _1894;
                                                _1895 = _1896;
                                                _1897 = _1898;
                                                _1899 = _1900;
                                                _1901 = _1902;
                                                _1903 = _1904;
                                                _1905 = _1906;
                                                _1907 = _1908;
                                                _1909 = _1910;
                                                _1911 = _1912;
                                                _1913 = _1914;
                                                _1915 = _1916;
                                                _1917 = _1918;
                                                _1919 = _1920;
                                                continue;
                                            }
                                        }
                                    }
                                }
                                _4406 = _4405;
                                _4409 = _4408;
                                _4412 = _4411;
                                _4415 = _4414;
                                _4418 = _4417;
                                _4421 = _4420;
                                _4424 = _4423;
                                _4427 = _4426;
                                _4430 = _4429;
                                _4433 = _4432;
                                _4436 = _4435;
                                _4439 = _4438;
                                _4442 = _4441;
                                _4445 = _4444;
                                _4448 = _4447;
                                _4451 = _4450;
                                _4454 = _4453;
                                _4457 = _4456;
                                _4460 = _4459;
                                _4463 = _4462;
                                _4466 = _4465;
                                _4469 = _4468;
                            }
                            else
                            {
                                _4406 = _1841;
                                _4409 = _1842;
                                _4412 = _1843;
                                _4415 = _1844;
                                _4418 = _1845;
                                _4421 = _1846;
                                _4424 = _1847;
                                _4427 = _1848;
                                _4430 = _1849;
                                _4433 = _1850;
                                _4436 = _1851;
                                _4439 = _1852;
                                _4442 = _1853;
                                _4445 = _1854;
                                _4448 = _1855;
                                _4451 = _1856;
                                _4454 = _1857;
                                _4457 = _1858;
                                _4460 = _1859;
                                _4463 = _1860;
                                _4466 = _1861;
                                _4469 = _1862;
                            }
                            _4407 = _4406;
                            _4410 = _4409;
                            _4413 = _4412;
                            _4416 = _4415;
                            _4419 = _4418;
                            _4422 = _4421;
                            _4425 = _4424;
                            _4428 = _4427;
                            _4431 = _4430;
                            _4434 = _4433;
                            _4437 = _4436;
                            _4440 = _4439;
                            _4443 = _4442;
                            _4446 = _4445;
                            _4449 = _4448;
                            _4452 = _4451;
                            _4455 = _4454;
                            _4458 = _4457;
                            _4461 = _4460;
                            _4464 = _4463;
                            _4467 = _4466;
                            _4470 = _4469;
                        }
                        _1793 = _4407;
                        _1795 = _4410;
                        _1797 = _4413;
                        _1799 = _4416;
                        _1801 = _4419;
                        _1803 = _4422;
                        _1805 = _4425;
                        _1807 = _4428;
                        _1809 = _4431;
                        _1811 = _4434;
                        _1813 = _4437;
                        _1815 = _4440;
                        _1817 = _4443;
                        _1819 = _4446;
                        _1821 = _4449;
                        _1823 = _4452;
                        _1825 = _4455;
                        _1827 = _4458;
                        _1829 = _4461;
                        _1831 = _4464;
                        _1833 = _4467;
                        _1835 = _4470;
                    }
                    if (int(_1839) >= int(_1446))
                    {
                        _4595 = false;
                        _4345 = false;
                        break;
                    }
                    else
                    {
                        uint _1838 = _1837 + 1u;
                        if (_1838 < 4096u)
                        {
                            _1837 = _1838;
                            _1839++;
                            _1841 = _1793;
                            _1842 = _1795;
                            _1843 = _1797;
                            _1844 = _1799;
                            _1845 = _1801;
                            _1846 = _1803;
                            _1847 = _1805;
                            _1848 = _1807;
                            _1849 = _1809;
                            _1850 = _1811;
                            _1851 = _1813;
                            _1852 = _1815;
                            _1853 = _1817;
                            _1854 = _1819;
                            _1855 = _1821;
                            _1856 = _1823;
                            _1857 = _1825;
                            _1858 = _1827;
                            _1859 = _1829;
                            _1860 = _1831;
                            _1861 = _1833;
                            _1862 = _1835;
                            continue;
                        }
                        else
                        {
                            _4595 = true;
                            _4345 = true;
                            break;
                        }
                    }
                }
                if (_4345)
                {
                    _4383 = _585;
                    _4384 = _585;
                    _4385 = _585;
                    _4386 = _585;
                    _4387 = _585;
                    _4388 = _585;
                    _4389 = _585;
                    _4390 = _585;
                    _4391 = _585;
                    _4392 = _585;
                    _4393 = _585;
                    _4394 = _585;
                    _4395 = _585;
                    _4396 = _585;
                    _4397 = _585;
                    _4398 = _585;
                    _4399 = _585;
                    _4400 = _585;
                    _4401 = _585;
                    _4402 = _585;
                    _4403 = _585;
                    _4404 = _585;
                    _4596 = _4595;
                    _4599 = false;
                    break;
                }
                if (int(_1790) >= int(_1446))
                {
                    _4383 = _1793;
                    _4384 = _1795;
                    _4385 = _1797;
                    _4386 = _1799;
                    _4387 = _1801;
                    _4388 = _1803;
                    _4389 = _1805;
                    _4390 = _1807;
                    _4391 = _1809;
                    _4392 = _1811;
                    _4393 = _1813;
                    _4394 = _1815;
                    _4395 = _1817;
                    _4396 = _1819;
                    _4397 = _1821;
                    _4398 = _1823;
                    _4399 = _1825;
                    _4400 = _1827;
                    _4401 = _1829;
                    _4402 = _1831;
                    _4403 = _1833;
                    _4404 = _1835;
                    _4596 = _4595;
                    _4599 = true;
                    break;
                }
                else
                {
                    _1791 = _1790 + 1u;
                    _1789 = _1788 + 1u;
                    if (_1789 < 4096u)
                    {
                        _1788 = _1789;
                        _1790 = _1791;
                        _1792 = _1793;
                        _1794 = _1795;
                        _1796 = _1797;
                        _1798 = _1799;
                        _1800 = _1801;
                        _1802 = _1803;
                        _1804 = _1805;
                        _1806 = _1807;
                        _1808 = _1809;
                        _1810 = _1811;
                        _1812 = _1813;
                        _1814 = _1815;
                        _1816 = _1817;
                        _1818 = _1819;
                        _1820 = _1821;
                        _1822 = _1823;
                        _1824 = _1825;
                        _1826 = _1827;
                        _1828 = _1829;
                        _1830 = _1831;
                        _1832 = _1833;
                        _1834 = _1835;
                        continue;
                    }
                    else
                    {
                        _4383 = _585;
                        _4384 = _585;
                        _4385 = _585;
                        _4386 = _585;
                        _4387 = _585;
                        _4388 = _585;
                        _4389 = _585;
                        _4390 = _585;
                        _4391 = _585;
                        _4392 = _585;
                        _4393 = _585;
                        _4394 = _585;
                        _4395 = _585;
                        _4396 = _585;
                        _4397 = _585;
                        _4398 = _585;
                        _4399 = _585;
                        _4400 = _585;
                        _4401 = _585;
                        _4402 = _585;
                        _4403 = _585;
                        _4404 = _585;
                        _4596 = true;
                        _4599 = false;
                        break;
                    }
                }
            }
            _2616 = _4383;
            _2617 = _4384;
            _2618 = _4385;
            _2619 = _4386;
            _2620 = _4387;
            _2621 = _4388;
            _2622 = _4389;
            _2623 = _4390;
            _2624 = _4391;
            _2625 = _4392;
            _2626 = _4393;
            _2627 = _4394;
            _2628 = _4395;
            _2629 = _4396;
            _2630 = _4397;
            _2631 = _4398;
            _2632 = _4399;
            _2633 = _4400;
            _2634 = _4401;
            _2635 = _4402;
            _2636 = _4403;
            _2637 = _4404;
            _4597 = _4596;
            _4340 = _4599;
        }
        bool _4338;
        if (_4340)
        {
            float _2638 = asfloat(_2637);
            float _2639 = 1.0f / _2638;
            bool _2640 = 0.0f < _2638;
            float _2641 = asfloat(_2633);
            bool _2642 = 0.0f < _2641;
            float _2643 = 1.0f / _2641;
            float _2645 = asfloat(_2636);
            float _2646 = _2645 * _2639;
            float _2648 = abs(_2639);
            float _2653 = asfloat(_2635);
            float _2654 = _2653 * _2639;
            float _2660 = asfloat(_2634);
            float _2661 = _2660 * _2639;
            float _2667 = asfloat(_2632);
            float _2668 = _2667 * _2643;
            float _2670 = abs(_2643);
            float _2675 = asfloat(_2631);
            float _2676 = _2675 * _2643;
            float _2682 = asfloat(_2630);
            float _2683 = _2682 * _2643;
            uint _2689 = _2642 ? asuint(_2668) : _2632;
            uint _2690 = _2642 ? asuint(_2676) : _2631;
            uint _2691 = _2642 ? asuint(_2683) : _2630;
            uint _2692 = _2640 ? asuint(_2646) : _2636;
            uint _2693 = _2640 ? asuint(_2661) : _2634;
            bool _2694 = 0u == (gl_LocalInvocationID.y | gl_LocalInvocationID.x);
            uint _2695 = _2640 ? asuint(_2654) : _2635;
            uint _2696 = _2694 ? 0u : _2630;
            uint _2697 = _2696 >> 2u;
            if (_2694)
            {
                _46[_2697] = _2696;
                _46[_2697 + 1u] = _2696;
            }
            AllMemoryBarrierWithGroupSync();
            uint _2703 = 4294967295u + _161;
            uint _2704 = 1u + _161;
            bool _2705 = int(7u) < int(_161);
            bool _2706 = int(7u) < int(_2703);
            uint _2707 = _416 + _2703;
            bool _2708 = int(7u) < int(_2704);
            uint _2709 = _416 + _2704;
            uint _2715;
            uint _2717;
            uint _2719;
            uint _2721;
            uint _2723;
            uint _2725;
            uint _2727;
            uint _2901;
            uint _2902;
            uint _2903;
            uint _2904;
            uint _2905;
            uint _2906;
            uint _2907;
            bool _4347;
            bool _4598;
            uint _2710 = 0u;
            uint _2712 = 4294967295u;
            uint _2714 = _2617;
            uint _2716 = _2624;
            uint _2718 = _2625;
            uint _2720 = _2626;
            uint _2722 = _2627;
            uint _2724 = _2628;
            uint _2726 = _2629;
            uint _2728;
            uint _2729;
            bool _2730;
            for (;;)
            {
                _2728 = _2712 + _162;
                _2729 = _2703 | _2728;
                _2730 = int(4294967295u) < int(_2729);
                uint _2782;
                uint _2783;
                uint _2784;
                uint _2785;
                uint _2786;
                uint _2787;
                uint _2788;
                if (_2730)
                {
                    uint _4376;
                    uint _4377;
                    uint _4378;
                    uint _4379;
                    uint _4380;
                    uint _4381;
                    uint _4382;
                    if (((int(7u) < int(_2728)) || _2706) || (0u == _2729))
                    {
                        _4376 = _2714;
                        _4377 = _2716;
                        _4378 = _2718;
                        _4379 = _2720;
                        _4380 = _2722;
                        _4381 = _2724;
                        _4382 = _2726;
                    }
                    else
                    {
                        float _2737 = 1.0f + asfloat(_2714);
                        float _2742 = asfloat(heap_ByteAddressBuffer(_1664).Load(((_1674) & 0xFFFFFFFCu)));
                        float4 _2743 = heap_Texture2D_float4(_1694).Load(int3(uint2(_418 + _2728, _2707), 0u));
                        float _2745 = _2743.x;
                        float _2746 = _2743.y;
                        float _2747 = _2743.z;
                        float _2748 = _2742 * _2745;
                        float _2749 = abs(_2742);
                        float _2753 = _2748;
                        float _2754 = _2742 * _2746;
                        float _2758 = _2754;
                        float _2759 = _2742 * _2747;
                        float _2763 = _2759;
                        _4376 = asuint(_2737);
                        _4377 = asuint(mad(_2742, _2747, asfloat(_2716)));
                        _4378 = asuint(mad(_2742, _2746, asfloat(_2718)));
                        _4379 = asuint(mad(_2742, _2745, asfloat(_2720)));
                        _4380 = asuint(mad(_2753, _2753, asfloat(_2722)));
                        _4381 = asuint(mad(_2763, _2763, asfloat(_2724)));
                        _4382 = asuint(mad(_2758, _2758, asfloat(_2726)));
                    }
                    _2782 = _4376;
                    _2783 = _4377;
                    _2784 = _4378;
                    _2785 = _4379;
                    _2786 = _4380;
                    _2787 = _4381;
                    _2788 = _4382;
                }
                else
                {
                    _2782 = _2714;
                    _2783 = _2716;
                    _2784 = _2718;
                    _2785 = _2720;
                    _2786 = _2722;
                    _2787 = _2724;
                    _2788 = _2726;
                }
                uint _2789 = _161 | _2728;
                uint _2842;
                uint _2843;
                uint _2844;
                uint _2845;
                uint _2846;
                uint _2847;
                uint _2848;
                if (int(4294967295u) < int(_2789))
                {
                    uint _4369;
                    uint _4370;
                    uint _4371;
                    uint _4372;
                    uint _4373;
                    uint _4374;
                    uint _4375;
                    if (((int(7u) < int(_2728)) || _2705) || (0u == _2789))
                    {
                        _4369 = _2782;
                        _4370 = _2783;
                        _4371 = _2784;
                        _4372 = _2785;
                        _4373 = _2786;
                        _4374 = _2787;
                        _4375 = _2788;
                    }
                    else
                    {
                        float _2797 = 1.0f + asfloat(_2782);
                        float _2802 = asfloat(heap_ByteAddressBuffer(_1664).Load(((_1674) & 0xFFFFFFFCu)));
                        float4 _2803 = heap_Texture2D_float4(_1694).Load(int3(uint2(_418 + _2728, _420), 0u));
                        float _2805 = _2803.x;
                        float _2806 = _2803.y;
                        float _2807 = _2803.z;
                        float _2808 = _2802 * _2805;
                        float _2809 = abs(_2802);
                        float _2813 = _2808;
                        float _2814 = _2802 * _2806;
                        float _2818 = _2814;
                        float _2819 = _2802 * _2807;
                        float _2823 = _2819;
                        _4369 = asuint(_2797);
                        _4370 = asuint(mad(_2802, _2807, asfloat(_2783)));
                        _4371 = asuint(mad(_2802, _2806, asfloat(_2784)));
                        _4372 = asuint(mad(_2802, _2805, asfloat(_2785)));
                        _4373 = asuint(mad(_2813, _2813, asfloat(_2786)));
                        _4374 = asuint(mad(_2823, _2823, asfloat(_2787)));
                        _4375 = asuint(mad(_2818, _2818, asfloat(_2788)));
                    }
                    _2842 = _4369;
                    _2843 = _4370;
                    _2844 = _4371;
                    _2845 = _4372;
                    _2846 = _4373;
                    _2847 = _4374;
                    _2848 = _4375;
                }
                else
                {
                    _2842 = _2782;
                    _2843 = _2783;
                    _2844 = _2784;
                    _2845 = _2785;
                    _2846 = _2786;
                    _2847 = _2787;
                    _2848 = _2788;
                }
                if ((int(0u) > int(_2704 | _2728)) || ((int(7u) < int(_2728)) || _2708))
                {
                    _2901 = _2842;
                    _2902 = _2843;
                    _2903 = _2844;
                    _2904 = _2845;
                    _2905 = _2846;
                    _2906 = _2847;
                    _2907 = _2848;
                }
                else
                {
                    float _2856 = 1.0f + asfloat(_2842);
                    float _2861 = asfloat(heap_ByteAddressBuffer(_1664).Load(((_1674) & 0xFFFFFFFCu)));
                    float4 _2862 = heap_Texture2D_float4(_1694).Load(int3(uint2(_418 + _2728, _2709), 0u));
                    float _2864 = _2862.x;
                    float _2865 = _2862.y;
                    float _2866 = _2862.z;
                    float _2867 = _2861 * _2864;
                    float _2868 = abs(_2861);
                    float _2872 = _2867;
                    float _2873 = _2861 * _2865;
                    float _2877 = _2873;
                    float _2878 = _2861 * _2866;
                    float _2882 = _2878;
                    _2901 = asuint(_2856);
                    _2902 = asuint(mad(_2861, _2866, asfloat(_2843)));
                    _2903 = asuint(mad(_2861, _2865, asfloat(_2844)));
                    _2904 = asuint(mad(_2861, _2864, asfloat(_2845)));
                    _2905 = asuint(mad(_2872, _2872, asfloat(_2846)));
                    _2906 = asuint(mad(_2882, _2882, asfloat(_2847)));
                    _2907 = asuint(mad(_2877, _2877, asfloat(_2848)));
                }
                uint _2908 = _2712 + 1u;
                if (_2908 == 2u)
                {
                    _4598 = false;
                    _4347 = true;
                    break;
                }
                uint _2910 = _2908 + _162;
                uint _2911 = _2703 | _2910;
                uint _2964;
                uint _2965;
                uint _2966;
                uint _2967;
                uint _2968;
                uint _2969;
                uint _2970;
                if (int(4294967295u) < int(_2911))
                {
                    uint _4362;
                    uint _4363;
                    uint _4364;
                    uint _4365;
                    uint _4366;
                    uint _4367;
                    uint _4368;
                    if (((7u < _2910) || _2706) || (0u == _2911))
                    {
                        _4362 = _2901;
                        _4363 = _2902;
                        _4364 = _2903;
                        _4365 = _2904;
                        _4366 = _2905;
                        _4367 = _2906;
                        _4368 = _2907;
                    }
                    else
                    {
                        float _2919 = 1.0f + asfloat(_2901);
                        float _2924 = asfloat(heap_ByteAddressBuffer(_1664).Load(((_1674) & 0xFFFFFFFCu)));
                        float4 _2925 = heap_Texture2D_float4(_1694).Load(int3(uint2(_418 + _2910, _2707), 0u));
                        float _2927 = _2925.x;
                        float _2928 = _2925.y;
                        float _2929 = _2925.z;
                        float _2930 = _2924 * _2927;
                        float _2931 = abs(_2924);
                        float _2935 = _2930;
                        float _2936 = _2924 * _2928;
                        float _2940 = _2936;
                        float _2941 = _2924 * _2929;
                        float _2945 = _2941;
                        _4362 = asuint(_2919);
                        _4363 = asuint(mad(_2924, _2929, asfloat(_2902)));
                        _4364 = asuint(mad(_2924, _2928, asfloat(_2903)));
                        _4365 = asuint(mad(_2924, _2927, asfloat(_2904)));
                        _4366 = asuint(mad(_2935, _2935, asfloat(_2905)));
                        _4367 = asuint(mad(_2945, _2945, asfloat(_2906)));
                        _4368 = asuint(mad(_2940, _2940, asfloat(_2907)));
                    }
                    _2964 = _4362;
                    _2965 = _4363;
                    _2966 = _4364;
                    _2967 = _4365;
                    _2968 = _4366;
                    _2969 = _4367;
                    _2970 = _4368;
                }
                else
                {
                    _2964 = _2901;
                    _2965 = _2902;
                    _2966 = _2903;
                    _2967 = _2904;
                    _2968 = _2905;
                    _2969 = _2906;
                    _2970 = _2907;
                }
                uint _2971 = _161 | _2910;
                uint _3024;
                uint _3025;
                uint _3026;
                uint _3027;
                uint _3028;
                uint _3029;
                uint _3030;
                if (int(4294967295u) < int(_2971))
                {
                    uint _4355;
                    uint _4356;
                    uint _4357;
                    uint _4358;
                    uint _4359;
                    uint _4360;
                    uint _4361;
                    if (((7u < _2910) || _2705) || (0u == _2971))
                    {
                        _4355 = _2964;
                        _4356 = _2965;
                        _4357 = _2966;
                        _4358 = _2967;
                        _4359 = _2968;
                        _4360 = _2969;
                        _4361 = _2970;
                    }
                    else
                    {
                        float _2979 = 1.0f + asfloat(_2964);
                        float _2984 = asfloat(heap_ByteAddressBuffer(_1664).Load(((_1674) & 0xFFFFFFFCu)));
                        float4 _2985 = heap_Texture2D_float4(_1694).Load(int3(uint2(_418 + _2910, _420), 0u));
                        float _2987 = _2985.x;
                        float _2988 = _2985.y;
                        float _2989 = _2985.z;
                        float _2990 = _2984 * _2987;
                        float _2991 = abs(_2984);
                        float _2995 = _2990;
                        float _2996 = _2984 * _2988;
                        float _3000 = _2996;
                        float _3001 = _2984 * _2989;
                        float _3005 = _3001;
                        _4355 = asuint(_2979);
                        _4356 = asuint(mad(_2984, _2989, asfloat(_2965)));
                        _4357 = asuint(mad(_2984, _2988, asfloat(_2966)));
                        _4358 = asuint(mad(_2984, _2987, asfloat(_2967)));
                        _4359 = asuint(mad(_2995, _2995, asfloat(_2968)));
                        _4360 = asuint(mad(_3005, _3005, asfloat(_2969)));
                        _4361 = asuint(mad(_3000, _3000, asfloat(_2970)));
                    }
                    _3024 = _4355;
                    _3025 = _4356;
                    _3026 = _4357;
                    _3027 = _4358;
                    _3028 = _4359;
                    _3029 = _4360;
                    _3030 = _4361;
                }
                else
                {
                    _3024 = _2964;
                    _3025 = _2965;
                    _3026 = _2966;
                    _3027 = _2967;
                    _3028 = _2968;
                    _3029 = _2969;
                    _3030 = _2970;
                }
                if ((int(0u) > int(_2704 | _2910)) || ((7u < _2910) || _2708))
                {
                    _2715 = _3024;
                    _2717 = _3025;
                    _2719 = _3026;
                    _2721 = _3027;
                    _2723 = _3028;
                    _2725 = _3029;
                    _2727 = _3030;
                }
                else
                {
                    float _3038 = 1.0f + asfloat(_3024);
                    float _3043 = asfloat(heap_ByteAddressBuffer(_1664).Load(((_1674) & 0xFFFFFFFCu)));
                    float4 _3044 = heap_Texture2D_float4(_1694).Load(int3(uint2(_418 + _2910, _2709), 0u));
                    float _3046 = _3044.x;
                    float _3047 = _3044.y;
                    float _3048 = _3044.z;
                    float _3049 = _3043 * _3046;
                    float _3050 = abs(_3043);
                    float _3054 = _3049;
                    float _3055 = _3043 * _3047;
                    float _3059 = _3055;
                    float _3060 = _3043 * _3048;
                    float _3064 = _3060;
                    _2715 = asuint(_3038);
                    _2717 = asuint(mad(_3043, _3048, asfloat(_3025)));
                    _2719 = asuint(mad(_3043, _3047, asfloat(_3026)));
                    _2721 = asuint(mad(_3043, _3046, asfloat(_3027)));
                    _2723 = asuint(mad(_3054, _3054, asfloat(_3028)));
                    _2725 = asuint(mad(_3064, _3064, asfloat(_3029)));
                    _2727 = asuint(mad(_3059, _3059, asfloat(_3030)));
                }
                uint _2711 = _2710 + 1u;
                if (_2711 < 4096u)
                {
                    _2710 = _2711;
                    _2712 += 2u;
                    _2714 = _2715;
                    _2716 = _2717;
                    _2718 = _2719;
                    _2720 = _2721;
                    _2722 = _2723;
                    _2724 = _2725;
                    _2726 = _2727;
                    continue;
                }
                else
                {
                    _4598 = true;
                    _4347 = false;
                    break;
                }
            }
            if (_4347)
            {
                uint _3085 = (_578 + 32u) >> 2u;
                float4 _3092 = asfloat(uint4(heap_ByteAddressBuffer(_579).Load(((_3085) << 2u)), _585, _585, heap_ByteAddressBuffer(_579).Load(((_3085 + 3u) << 2u))));
                uint _3428;
                uint _3429;
                uint _3430;
                uint _3431;
                uint _3432;
                uint _3433;
                uint _3434;
                if (asuint(_3092.x) == 0u)
                {
                    _3428 = 1u;
                    _3429 = 0u;
                    _3430 = 0u;
                    _3431 = _1516;
                    _3432 = _2690;
                    _3433 = _2691;
                    _3434 = _2689;
                }
                else
                {
                    uint _3098 = _1566 + 1u;
                    float3 _3106 = asfloat(uint3(_585, _585, heap_ByteAddressBuffer(_579).Load(((((_578 + 48u) >> 2u) + 2u) << 2u))));
                    float _3107 = _3106.z;
                    uint _3118 = asuint(asfloat(uint3(_585, _585, heap_ByteAddressBuffer(_579).Load(((((_578 + 448u) >> 2u) + 2u) << 2u)))).z);
                    uint _3120 = (_3118 < _3098) ? _3118 : _3098;
                    float _3122 = 1.0f / float(int(_3120));
                    float _3123 = 1.0f - _3122;
                    uint _3126 = asuint(_3107) | asuint(_3123);
                    float _3130 = ((_3126 & 2147483647u) == 0u) ? asfloat(_3126) : min(_3107, _3123);
                    uint _3131 = asuint(_3130);
                    uint _4348;
                    uint _4349;
                    uint _4350;
                    uint _4351;
                    uint _4352;
                    uint _4353;
                    uint _4354;
                    if (_1448)
                    {
                        float _3133 = 1.0f / asfloat(_2901);
                        float _3134 = asfloat(_2903);
                        float _3135 = _3134 * _3133;
                        float _3137 = abs(_3133);
                        float _3140 = _3135;
                        float _3141 = asfloat(_2907);
                        float _3142 = _3141 * _3133;
                        float _3147 = asfloat(_2904);
                        float _3148 = _3147 * _3133;
                        float _3152 = _3148;
                        float _3153 = asfloat(_2905);
                        float _3154 = _3153 * _3133;
                        float _3159 = asfloat(_2902);
                        float _3160 = _3159 * _3133;
                        float _3164 = _3160;
                        float _3165 = asfloat(_2906);
                        float _3166 = _3165 * _3133;
                        float _3171 = (-0.0f) - _3140;
                        float _3176 = (-0.0f) - _3152;
                        float _3179 = sqrt(abs(mad(_3171, _3140, _3142)));
                        float _3180 = (-0.0f) - _3164;
                        float _3183 = sqrt(abs(mad(_3176, _3152, _3154)));
                        float _3185 = sqrt(abs(mad(_3180, _3164, _3166)));
                        float _3186 = (-0.0f) - _3179;
                        float _3187 = mad(_3134, _3133, _3186);
                        uint _3191 = (_578 + 528u) >> 2u;
                        float3 _3201 = asfloat(heap_ByteAddressBuffer(_579).Load3(((_3191) << 2u)));
                        float _3205 = mad(_3201.x, heap_Texture2D_float4(_523).Load(int3(uint2(0u, 0u), 0u)).x, _3201.y);
                        float _3206 = asfloat(_1517);
                        float _3207 = _3205 * _3206;
                        float _3208 = abs(_3205);
                        float _3212 = _3207;
                        float _3213 = _3205 * _3140;
                        float _3217 = _3213;
                        float _3218 = _3205 * _3179;
                        float _3222 = _3218;
                        float _3223 = asfloat(_1518);
                        float _3224 = _3205 * _3223;
                        float _3229 = _3205 * _3152;
                        float _3234 = 0.7153999805450439453125f * _3212;
                        float _3237 = 0.7153999805450439453125f * _3217;
                        float _3240 = _3205 * _3183;
                        float _3245 = 0.7153999805450439453125f * _3222;
                        float _3248 = asfloat(_1516);
                        float _3249 = _3205 * _3248;
                        float _3255 = _3205 * _3185;
                        float _3260 = _3205 * _3164;
                        float _3267 = mad(0.07209999859333038330078125f, _3249, mad(0.2125000059604644775390625f, _3224, _3234));
                        float _3269 = mad(0.07209999859333038330078125f, _3255, mad(0.2125000059604644775390625f, _3240, _3245));
                        uint _3270 = asuint(_3269);
                        float _3271 = mad(0.07209999859333038330078125f, _3260, mad(0.2125000059604644775390625f, _3229, _3237));
                        float _3276 = mad(_3147, _3133, _3183);
                        float _3286 = (((1008981770u | _3270) & 2147483647u) == 0u) ? asfloat(1008981770u & _3270) : max(0.00999999977648258209228515625f, _3269);
                        float _3288 = (-0.0f) - _3183;
                        float _3289 = mad(_3147, _3133, _3288);
                        float _3293 = min(_3223, _3289);
                        float _3311 = (((((_1518 & 2147483647u) > 2139095040u) || ((asuint(_3289) & 2147483647u) > 2139095040u)) || ((asuint(_3276) & 2147483647u) > 2139095040u)) ? min(_3293, _3276) : max(_3293, min(max(_3223, _3289), _3276))) - _3223;
                        float _3314 = mad(_3134, _3133, _3179);
                        float _3318 = asfloat((1.0f < _3267) ? asuint(sqrt(_3267)) : asuint(_3267)) - asfloat((1.0f < _3271) ? asuint(sqrt(_3271)) : asuint(_3271));
                        float _3320 = min(_3206, _3187);
                        float _3334 = mad(_3159, _3133, _3185);
                        float _3336 = (-0.0f) - _3185;
                        float _3337 = mad(_3159, _3133, _3336);
                        float _3339 = asfloat(_2690);
                        float _3342 = (-0.0f) - _3201.z;
                        float _3345 = mad(_3342, asfloat((1.0f < _3286) ? asuint(sqrt(_3286)) : asuint(_3286)), abs(_3318));
                        float _3346 = (((((_1517 & 2147483647u) > 2139095040u) || ((asuint(_3187) & 2147483647u) > 2139095040u)) || ((asuint(_3314) & 2147483647u) > 2139095040u)) ? min(_3320, _3314) : max(_3320, min(max(_3206, _3187), _3314))) - _3206;
                        float _3347 = asfloat(_2689);
                        float _3349 = min(_3248, _3337);
                        float _3365 = asfloat(0x7f800000u /* inf */) * _3345;
                        float _3372 = clamp(_3365, 0.0f, 1.0f);
                        float _3374 = (((((_1516 & 2147483647u) > 2139095040u) || ((asuint(_3337) & 2147483647u) > 2139095040u)) || ((asuint(_3334) & 2147483647u) > 2139095040u)) ? min(_3349, _3334) : max(_3349, min(max(_3248, _3337), _3334))) - _3248;
                        float _3375 = mad(_3372, _3346, _3206);
                        float _3377 = mad(_3372, _3311, _3223);
                        float _3379 = asfloat(_2691);
                        float _3382 = mad(_3372, _3374, _3248);
                        float _3399 = asfloat((1.0f < _3347) ? asuint(sqrt(_3347)) : _2689);
                        float _3400 = asfloat((1.0f < _3377) ? asuint(sqrt(_3377)) : asuint(_3377)) - _3399;
                        float _3403 = mad(_3400, _3130, _3399);
                        float _3406 = asfloat((1.0f < _3339) ? asuint(sqrt(_3339)) : _2690);
                        float _3407 = asfloat((1.0f < _3375) ? asuint(sqrt(_3375)) : asuint(_3375)) - _3406;
                        float _3409 = _3403 * _3403;
                        uint _3410 = asuint(_3409);
                        float _3413 = asfloat((1.0f < _3379) ? asuint(sqrt(_3379)) : _2691);
                        float _3414 = asfloat((1.0f < _3382) ? asuint(sqrt(_3382)) : asuint(_3382)) - _3413;
                        float _3415 = mad(_3407, _3130, _3406);
                        float _3418 = mad(_3414, _3130, _3413);
                        float _3420 = _3415 * _3415;
                        float _3423 = _3418 * _3418;
                        _4348 = _3120;
                        _4349 = _3131;
                        _4350 = asuint(_3372);
                        _4351 = _3410;
                        _4352 = (1.0f < _3415) ? asuint(_3420) : asuint(_3415);
                        _4353 = (1.0f < _3418) ? asuint(_3423) : asuint(_3418);
                        _4354 = (1.0f < _3403) ? _3410 : asuint(_3403);
                    }
                    else
                    {
                        _4348 = _3120;
                        _4349 = _3131;
                        _4350 = 0u;
                        _4351 = _1516;
                        _4352 = _2690;
                        _4353 = _2691;
                        _4354 = _2689;
                    }
                    _3428 = _4348;
                    _3429 = _4349;
                    _3430 = _4350;
                    _3431 = _4351;
                    _3432 = _4352;
                    _3433 = _4353;
                    _3434 = _4354;
                }
                float _3435 = asfloat(_3430);
                bool _3436 = 0.0f < _3435;
                float _3437 = 2047.0f * _3435;
                float _3441 = _3436 ? (_3437) : _3435;
                if (_3436)
                {
                    uint _3449;
                    InterlockedAdd(_46[((_3436 ? 0u : _3431) >> 2u) + 1u], _3436 ? uint(_3441) : asuint(_3441), _3449);
                }
                float _3450 = asfloat(_3433);
                float _3451 = _1684 * _3450;
                float _3452 = abs(_1684);
                float _3456 = _3451;
                uint _3457 = asuint(_3456);
                uint _3460;
                InterlockedAdd(_46[0u], 2047u, _3460);
                AllMemoryBarrierWithGroupSync();
                float _3462 = asfloat(_3434);
                float _3463 = _1684 * _3462;
                float _3467 = _3463;
                uint _3468 = asuint(_3467);
                float _3469 = asfloat(_3432);
                float _3470 = _1684 * _3469;
                float _3474 = _3470;
                uint _3475 = asuint(_3474);
                uint _3568;
                uint _3569;
                uint _3570;
                uint _3571;
                uint _3572;
                if (asuint(_3092.w) == 0u)
                {
                    _3568 = _3468;
                    _3569 = _3475;
                    _3570 = _3457;
                    _3571 = 0u;
                    _3572 = table_lists.Load((((((_67 + 416u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                }
                else
                {
                    float _3476 = min(_3467, 0.0f);
                    float _3484 = ((_3468 & 2147483647u) > 2139095040u) ? min(_3476, 65408.0f) : max(_3476, min(max(_3467, 0.0f), 65408.0f));
                    uint _3485 = asuint(_3484);
                    float _3486 = min(_3474, 0.0f);
                    float _3493 = ((_3475 & 2147483647u) > 2139095040u) ? min(_3486, 65408.0f) : max(_3486, min(max(_3474, 0.0f), 65408.0f));
                    uint _3494 = asuint(_3493);
                    float _3495 = min(_3456, 0.0f);
                    float _3502 = ((_3457 & 2147483647u) > 2139095040u) ? min(_3495, 65408.0f) : max(_3495, min(max(_3456, 0.0f), 65408.0f));
                    uint _3503 = asuint(_3502);
                    float _3512 = (((931135488u | _3485) & 2147483647u) == 0u) ? asfloat(931135488u & _3485) : max(1.52587890625e-05f, _3484);
                    uint _3514 = asuint(_3512);
                    float _3520 = (((_3514 | _3494) & 2147483647u) == 0u) ? asfloat(_3514 & _3494) : max(_3512, _3493);
                    uint _3521 = asuint(_3520);
                    uint _3532 = 2139095040u & (125845504u + asuint((((_3521 | _3503) & 2147483647u) == 0u) ? asfloat(_3521 & _3503) : max(_3520, _3502)));
                    float _3533 = asfloat(_3532);
                    float _3534 = _3533 + _3493;
                    float _3536 = _3533 + _3484;
                    float _3538 = _3533 + _3502;
                    uint _3548 = (((asuint(_3538) << 18u) | ((_3532 << 4u) + 268435456u)) | (asuint(_3534) << 9u)) | (511u & asuint(_3536));
                    _3568 = _3548;
                    _3569 = _3548;
                    _3570 = _3548;
                    _3571 = _3548;
                    _3572 = table_lists.Load((((((_67 + 448u) >> 5u) << 2u)) & 0xFFFFFFFCu));
                }
                heap_RWTexture2D_float4(NonUniformResourceIndex(min(_3572, 999999u)))[uint2(_421, _420)] = float4(asfloat(_3568), asfloat(_3569), asfloat(_3570), asfloat(_3571));
                if (_2694)
                {
                    uint _3633;
                    if (0u == _46[1u])
                    {
                        _3633 = 0u;
                    }
                    else
                    {
                        float _3586 = float(_46[1u]);
                        float _3588 = 0.000488519784994423389434814453125f * _3586;
                        float _3591 = _3588;
                        float2 _3599 = asfloat(uint2(_585, heap_ByteAddressBuffer(_579).Load(((((_578 + 464u) >> 2u) + 1u) << 2u))));
                        float _3600 = _3599.y;
                        float _3601 = float(_46[0u]);
                        float _3602 = 0.000488519784994423389434814453125f * _3601;
                        float _3605 = 1.0f / (_3602);
                        float _3606 = _3591 * _3605;
                        float _3611 = _3606;
                        float _3612 = _3600 * _3611;
                        float _3619 = (-0.100000001490116119384765625f) + clamp(_3612, 0.0f, 1.0f);
                        float _3621 = 1.111111164093017578125f * _3619;
                        float _3626 = log2(clamp(_3621, 0.0f, 1.0f));
                        float _3627 = 0.1500000059604644775390625f * _3626;
                        _3633 = asuint(exp2(_3627));
                    }
                    uint _3634 = _133 >> 24u;
                    uint _3651 = min(table_lists.Load((((((_67 + 320u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                    uint _3683;
                    if ((((_3634 & 7u) != 2u) && ((_3634 & 3u) != 1u)) && _1639)
                    {
                        float2 _3665 = asfloat(uint2(_585, heap_ByteAddressBuffer(_579).Load(((((_578 + 480u) >> 2u) + 1u) << 2u))));
                        float _3666 = _3665.y;
                        float _3669 = float(asuint(heap_RWBuffer_float4(_3651)[_61].x)) - asfloat(_1702);
                        float _3670 = abs(_3669);
                        float _3671 = 0.0039215688593685626983642578125f * _3670;
                        float _3674 = _3671;
                        float _3675 = _3666 * _3674;
                        _3683 = asuint(clamp(_3675, 0.0f, 1.0f));
                    }
                    else
                    {
                        _3683 = 0u;
                    }
                    float _3686 = asfloat(_3633);
                    float _3687 = asfloat(_3683);
                    uint _3892;
                    uint _3893;
                    uint _3894;
                    if (0.0f >= asfloat(_1636))
                    {
                        _3892 = _2693;
                        _3893 = _2692;
                        _3894 = _2695;
                    }
                    else
                    {
                        float _3695 = asfloat(_1635);
                        float _3696 = 0.7153999805450439453125f * _3695;
                        float _3700 = 1.0f / asfloat(_2616);
                        float _3701 = 1.0f - _3686;
                        float _3702 = asfloat(_1634);
                        float _3705 = 1.0f / asfloat(_2901);
                        float _3706 = asfloat(_1633);
                        float _3708 = asfloat(_2623);
                        float _3709 = _3708 * _3700;
                        float _3711 = abs(_3700);
                        float _3715 = log2(_3701);
                        float _3716 = asfloat(_2622);
                        float _3717 = _3716 * _3700;
                        float _3722 = asfloat(_2621);
                        float _3723 = _3722 * _3700;
                        float _3729 = asfloat(_2620);
                        float _3730 = _3729 * _3705;
                        float _3732 = abs(_3705);
                        float _3735 = _3730;
                        float _3736 = asfloat(_2619);
                        float _3737 = _3736 * _3705;
                        float _3741 = _3737;
                        float _3746 = asfloat(heap_ByteAddressBuffer(_579).Load((((_578 + 128u)) & 0xFFFFFFFCu)));
                        float _3747 = 1.0f / mad(mad(0.07209999859333038330078125f, _3706, mad(0.2125000059604644775390625f, _3702, _3696)), _1736, 1.0f);
                        float _3748 = (-0.0f) - _3735;
                        float _3750 = asfloat(_2618);
                        float _3751 = _3750 * _3705;
                        float _3755 = _3751;
                        float _3756 = (-0.0f) - _3741;
                        float _3759 = sqrt(abs(mad(_3748, _3735, _3709)));
                        float _3760 = (-0.0f) - _3755;
                        float _3762 = _3747 * _3695;
                        float _3763 = abs(_3747);
                        float _3767 = _3762;
                        float _3770 = sqrt(abs(mad(_3756, _3741, _3717)));
                        float _3771 = _3747 * _3702;
                        float _3775 = _3771;
                        float _3778 = sqrt(abs(mad(_3760, _3755, _3723)));
                        float _3779 = mad(_3729, _3705, _3759);
                        float _3781 = (-0.0f) - _3759;
                        float _3782 = mad(_3729, _3705, _3781);
                        float _3784 = _3746 * _3715;
                        float _3790 = mad(_3736, _3705, _3770);
                        float _3792 = (-0.0f) - _3770;
                        float _3793 = mad(_3736, _3705, _3792);
                        float _3795 = min(_3767, _3782);
                        float _3809 = exp2(_3784);
                        float _3810 = _3747 * _3706;
                        float _3814 = _3810;
                        float _3816 = mad(_3750, _3705, _3778);
                        float _3818 = (-0.0f) - _3778;
                        float _3819 = mad(_3750, _3705, _3818);
                        float _3821 = min(_3775, _3793);
                        float _3835 = asfloat(_2695);
                        float _3836 = (((((asuint(_3767) & 2147483647u) > 2139095040u) || ((asuint(_3782) & 2147483647u) > 2139095040u)) || ((asuint(_3779) & 2147483647u) > 2139095040u)) ? min(_3795, _3779) : max(_3795, min(max(_3767, _3782), _3779))) - _3835;
                        float _3837 = min(_3814, _3819);
                        float _3851 = asfloat(_2692);
                        float _3852 = (((((asuint(_3775) & 2147483647u) > 2139095040u) || ((asuint(_3793) & 2147483647u) > 2139095040u)) || ((asuint(_3790) & 2147483647u) > 2139095040u)) ? min(_3821, _3790) : max(_3821, min(max(_3775, _3793), _3790))) - _3851;
                        float _3853 = asfloat(_3429);
                        float _3854 = _3809 * _3853;
                        float _3859 = _3854;
                        float _3860 = asfloat(_2693);
                        float _3861 = (((((asuint(_3814) & 2147483647u) > 2139095040u) || ((asuint(_3819) & 2147483647u) > 2139095040u)) || ((asuint(_3816) & 2147483647u) > 2139095040u)) ? min(_3837, _3816) : max(_3837, min(max(_3814, _3819), _3816))) - _3860;
                        float _3862 = mad(_3859, _3836, _3835);
                        float _3863 = mad(_3859, _3852, _3851);
                        float _3864 = mad(_3859, _3861, _3860);
                        float _3865 = 0.7153999805450439453125f * _3862;
                        float _3870 = (-0.0f) - mad(0.07209999859333038330078125f, _3864, mad(0.2125000059604644775390625f, _3863, _3865));
                        float _3872 = 1.0f / mad(_3870, _1736, 1.0f);
                        float _3873 = _3863 * _3872;
                        float _3875 = abs(_3872);
                        float _3880 = _3862 * _3872;
                        float _3886 = _3864 * _3872;
                        _3892 = asuint(_3886);
                        _3893 = asuint(_3873);
                        _3894 = asuint(_3880);
                    }
                    float _3895 = asfloat(_3893);
                    float _3896 = _1684 * _3895;
                    float _3900 = _3896;
                    float _3902 = asfloat(_3894);
                    float _3903 = _1684 * _3902;
                    float _3907 = _3903;
                    float _3909 = asfloat(_3892);
                    float _3910 = _1684 * _3909;
                    float _3914 = _3910;
                    float _3916 = 15.0f * _3687;
                    float4 _3920 = heap_RWBuffer_float4(_3651)[_61];
                    float _3924 = min(_3900, 0.0f);
                    float _3931 = ((asuint(_3900) & 2147483647u) > 2139095040u) ? min(_3924, 65408.0f) : max(_3924, min(max(_3900, 0.0f), 65408.0f));
                    uint _3932 = asuint(_3931);
                    float _3933 = min(_3907, 0.0f);
                    float _3940 = ((asuint(_3907) & 2147483647u) > 2139095040u) ? min(_3933, 65408.0f) : max(_3933, min(max(_3907, 0.0f), 65408.0f));
                    uint _3941 = asuint(_3940);
                    float _3942 = 1.0f - ((((_3633 | _3683) & 2147483647u) == 0u) ? asfloat(_3633 & _3683) : max(_3686, _3687));
                    float _3943 = min(_3914, 0.0f);
                    float _3950 = ((asuint(_3914) & 2147483647u) > 2139095040u) ? min(_3943, 65408.0f) : max(_3943, min(max(_3914, 0.0f), 65408.0f));
                    uint _3951 = asuint(_3950);
                    float _3952 = 15.0f * _3686;
                    float _3955 = float(int(_3428));
                    float _3962 = (((931135488u | _3932) & 2147483647u) == 0u) ? asfloat(931135488u & _3932) : max(1.52587890625e-05f, _3931);
                    uint _3964 = asuint(_3962);
                    float _3970 = (((_3964 | _3941) & 2147483647u) == 0u) ? asfloat(_3964 & _3941) : max(_3962, _3940);
                    uint _3971 = asuint(_3970);
                    float _3974 = _3942 * _3955;
                    uint _3994 = WaveReadLaneFirst(uint(int(_3974)));
                    uint _3995 = 2139095040u & (125845504u + asuint((((_3971 | _3951) & 2147483647u) == 0u) ? asfloat(_3971 & _3951) : max(_3970, _3950)));
                    float _3998 = asfloat(_3995);
                    float _3999 = _3998 + _3940;
                    float _4001 = _3998 + _3950;
                    float _4005 = _3998 + _3931;
                    heap_RWBuffer_float4(_3651)[_61] = float4(_3920.x, asfloat((WaveReadLaneFirst(uint(_3916)) << 4u) | WaveReadLaneFirst(uint(_3952))), _3920.zw);
                    heap_RWBuffer_float4(min(table_lists.Load((((((_67 + 352u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[_61] = float4(asfloat((((asuint(_4001) << 18u) | ((_3995 << 4u) + 268435456u)) | (asuint(_3999) << 9u)) | (511u & asuint(_4005))), 0.0f, 0.0f, 0.0f);
                    heap_RWBuffer_float4(min(table_lists.Load((((((_67 + 384u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[_61] = asfloat((int(_3994) > int(1u)) ? _3994 : 1u).xxxx;
                    return;
                }
            }
            _4338 = _4598;
        }
        else
        {
            _4338 = _4597;
        }
        if (_4338)
        {
            return;
        }
    }
}

[numthreads(8, 8, 1)]
void main(SPIRV_Cross_Input stage_input)
{
    gl_WorkGroupID = stage_input.gl_WorkGroupID;
    gl_LocalInvocationID = stage_input.gl_LocalInvocationID;
    comp_main();
}
