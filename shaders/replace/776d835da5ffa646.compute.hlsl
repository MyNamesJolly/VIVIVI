// 776d835da5ffa646.compute.hlsl (Wave 14A native HLSL rebuild, mode=full)
// Restored via dxil-spirv + spirv-cross SM 6.6; bindings: ResourceDescriptorHeap + raw t252/t253.
// Optimizations: coalesced_loads=102, precise_removed=951, legacy_mul_removed=505, simp={'asuint_asfloat': 83, 't252_clamp': 62, 'byte_addr_mask': 13, 'double_clamp': 0, 'unmask_aligned': 0, 't253_clamp': 0}.

static uint _739;

static const uint _74[70] = { 0u, 2u, 1u, 3u, 0u, 0u, 0u, 1056964608u, 0u, 0u, 0u, 1056964608u, 0u, 0u, 0u, 1056964608u, 1056964608u, 1056964608u, 0u, 1056964608u, 0u, 1056964608u, 0u, 1056964608u, 1056964608u, 1056964608u, 1056964608u, 1056964608u, 0u, 0u, 0u, 3212902400u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u, 3214868480u };

cbuffer _53_55 : register(b0, space0)
{
    float4 _55_m0[2] : packoffset(c0);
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

SamplerState _58 : register(s0, space0);
SamplerState _59 : register(s1, space0);
SamplerState _60 : register(s2, space0);
SamplerState _61 : register(s3, space0);
SamplerState _62 : register(s4, space0);
SamplerState _63 : register(s5, space0);
SamplerState _64 : register(s6, space0);
SamplerComparisonState _65 : register(s7, space0);

static uint3 gl_WorkGroupID;
static uint3 gl_LocalInvocationID;
struct SPIRV_Cross_Input
{
    uint3 gl_WorkGroupID : SV_GroupID;
    uint3 gl_LocalInvocationID : SV_GroupThreadID;
};

uint ByteAddressMask(uint index, uint stride)
{
    return index & (4294967295u / stride);
}

void comp_main()
{
    uint4 _87 = asuint(_55_m0[1u]);
    uint _95 = _87.y;
    uint _96 = _87.x;
    uint _110 = table_lists.Load((((((_96 + 3232u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _112 = int(_110) < int(0u);
    uint _117 = _112 ? (_110 << 4u) : 0u;
    uint _118 = min((_112 ? 606783u : _110), 999999u);
    uint _124 = (_117 + 432u) >> 2u;
    float2 _133 = asfloat(heap_ByteAddressBuffer(_118).Load2(((_124) << 2u)));
    uint _138 = (_117 + 2400u) >> 2u;
    float4 _151 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_138) << 2u)));
    uint _153 = asuint(_151.w);
    uint _156 = (_117 + 2416u) >> 2u;
    float2 _163 = asfloat(heap_ByteAddressBuffer(_118).Load2(((_156) << 2u)));
    uint _177 = table_lists.Load((((((_95 + 64u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _178 = int(_177) < int(0u);
    uint _181 = min((_178 ? 606783u : _177), 999999u);
    uint _202;
    if (!_178)
    {
        uint _186 = min(_177, 2097151u);
        _202 = view_shifts.Load(((_186) << 2u));
    }
    else
    {
        _202 = _177 << 4u;
    }
    uint _203 = 40u + _202;
    uint _207 = ((_203 < _202) ? 40u : _203) >> 2u;
    float3 _218 = asfloat(heap_ByteAddressBuffer(_181).Load3(((_207) << 2u)));
    uint _222 = 68u + _202;
    uint _226 = ((_222 < _202) ? 68u : _222) >> 2u;
    float2 _233 = asfloat(heap_ByteAddressBuffer(_181).Load2(((_226) << 2u)));
    uint _245 = table_lists.Load((((((_96 + 288u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _246 = int(_245) < int(0u);
    uint _248 = _245 << 4u;
    uint _249 = min((_246 ? 606783u : _245), 999999u);
    bool _252 = !_246;
    uint _260;
    if (_252)
    {
        uint _253 = min(_245, 2097151u);
        _260 = view_shifts.Load(((_253) << 2u));
    }
    else
    {
        _260 = _248;
    }
    uint _261 = 900u + _260;
    uint _265 = ((_261 < _260) ? 900u : _261) >> 2u;
    float2 _272 = asfloat(heap_ByteAddressBuffer(_249).Load2(((_265) << 2u)));
    uint _277 = 16u + _202;
    uint _281 = ((_277 < _202) ? 16u : _277) >> 2u;
    float3 _291 = asfloat(heap_ByteAddressBuffer(_181).Load3(((_281) << 2u)));
    uint _295 = 28u + _202;
    uint _299 = ((_295 < _202) ? 28u : _295) >> 2u;
    float3 _309 = asfloat(heap_ByteAddressBuffer(_181).Load3(((_299) << 2u)));
    uint _336 = WaveReadLaneFirst(asuint(heap_Buffer_float4(min(table_lists.Load((((((_95 + 32u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(((asuint(_163.x) * asuint(_163.y)) * 18u) + (gl_WorkGroupID.x + _87.w)).x));
    uint _345 = (((_336 >> 8u) & 255u) << 2u) + gl_LocalInvocationID.y;
    uint _346 = ((_336 << 3u) & 2040u) + gl_LocalInvocationID.x;
    uint _347 = _345 << 1u;
    uint _358 = min(table_lists.Load((((((_95 + 160u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
    float4 _362 = heap_Texture2D_float4(_358).Load(int3(uint2(_346, _345), 0u));
    float _365 = _362.y;
    uint _366 = asuint(_365);
    uint _367 = _346 << 1u;
    uint _374 = uint((2863311531ull * uint64_t(_346)) >> 32ull);
    uint _378 = uint((2863311531ull * uint64_t(_345)) >> 32ull);
    uint _381 = _374 >> 1u;
    uint _382 = _378 >> 1u;
    uint _385 = (_374 & 4294967294u) + _381;
    uint _387 = (_378 & 4294967294u) + _382;
    uint _388 = 1u + _385;
    float4 _389 = heap_Texture2D_float4(_358).Load(int3(uint2(_385, _387), 0u));
    float _391 = _389.y;
    uint _393 = 2u + _385;
    uint _394 = 1u + _387;
    uint _395 = 2u + _387;
    float4 _396 = heap_Texture2D_float4(_358).Load(int3(uint2(_388, _387), 0u));
    float _398 = _396.y;
    uint _399 = asuint(_398);
    float4 _400 = heap_Texture2D_float4(_358).Load(int3(uint2(_393, _387), 0u));
    float _402 = _400.y;
    uint _403 = asuint(_402);
    float4 _404 = heap_Texture2D_float4(_358).Load(int3(uint2(_385, _394), 0u));
    float _406 = _404.y;
    uint _407 = asuint(_406);
    float4 _408 = heap_Texture2D_float4(_358).Load(int3(uint2(_388, _394), 0u));
    float _410 = _408.y;
    uint _411 = asuint(_410);
    uint _412 = uint(_362.x);
    bool _414 = 2u == _412;
    bool _415 = 3u == _412;
    uint _419 = (_415 || _414) ? (1u | _347) : _347;
    float4 _420 = heap_Texture2D_float4(_358).Load(int3(uint2(_385, _395), 0u));
    float _422 = _420.y;
    uint _423 = asuint(_422);
    float4 _424 = heap_Texture2D_float4(_358).Load(int3(uint2(_393, _394), 0u));
    float _426 = _424.y;
    uint _427 = asuint(_426);
    float4 _428 = heap_Texture2D_float4(_358).Load(int3(uint2(_388, _395), 0u));
    float _430 = _428.y;
    uint _431 = asuint(_430);
    uint _432 = _415 ? _367 : ((_414 || (1u == _412)) ? (1u | _367) : _367);
    float4 _434 = heap_Texture2D_float4(_358).Load(int3(uint2(_393, _395), 0u));
    float _436 = _434.y;
    uint _437 = asuint(_436);
    float _443 = ((asuint(_391) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _391);
    uint _444 = asuint(_443);
    float _446 = 0.5f + float(_419);
    float _454 = (((_444 | _399) & 2147483647u) == 0u) ? asfloat(_444 & _399) : max(_443, _398);
    uint _456 = asuint(_454);
    float _462 = (((_456 | _403) & 2147483647u) == 0u) ? asfloat(_456 & _403) : max(_454, _402);
    uint _463 = asuint(_462);
    float _464 = 0.5f + float(_432);
    float _465 = _133.y * _446;
    float _472 = (((_463 | _407) & 2147483647u) == 0u) ? asfloat(_463 & _407) : max(_462, _406);
    uint _474 = asuint(_472);
    float _480 = (((_474 | _411) & 2147483647u) == 0u) ? asfloat(_474 & _411) : max(_472, _410);
    uint _481 = asuint(_480);
    float _482 = _133.x * _464;
    float _483 = _233.y * _465;
    float _484 = _233.x * _482;
    uint _485 = uint(_483);
    float _486 = mad(_482, 2.0f, -1.0f);
    float _518 = (((_481 | _427) & 2147483647u) == 0u) ? asfloat(_481 & _427) : max(_480, _426);
    uint _520 = asuint(_518);
    float _526 = (((_520 | _423) & 2147483647u) == 0u) ? asfloat(_520 & _423) : max(_518, _422);
    uint _527 = asuint(_526);
    float _528 = mad(_465, -2.0f, 1.0f);
    float _537 = (((_527 | _431) & 2147483647u) == 0u) ? asfloat(_527 & _431) : max(_526, _430);
    uint _539 = asuint(_537);
    bool _550 = _365 == ((((_539 | _437) & 2147483647u) == 0u) ? asfloat(_539 & _437) : max(_537, _436));
    float _551 = mad(_291.x, _486, mad(_528, _291.y, _291.z));
    float _552 = mad(_309.x, _486, mad(_528, _309.y, _309.z));
    float _553 = mad(_218.x, _486, mad(_528, _218.y, _218.z));
    uint _631;
    if (0u != (heap_Texture2D_uint4(min(table_lists.Load((((((_96 + 2272u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(min((asuint(_272.x) + 4294967295u), uint(_484)), min((asuint(_272.y) + 4294967295u), (_485 >> 4u))), 0u)).x & (1u << (15u & _485))))
    {
        float4 _573 = heap_Texture2D_float4(min(table_lists.Load((((((_95 + 128u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).GatherRed(_58, float2(_482, _465));
        float _574 = _573.x;
        float _576 = _573.y;
        float _578 = _573.z;
        float _580 = _573.w;
        uint _583 = asuint(_574) | asuint(_576);
        float _587 = ((_583 & 2147483647u) == 0u) ? asfloat(_583) : min(_574, _576);
        uint _590 = asuint(_587) | asuint(_578);
        float _594 = ((_590 & 2147483647u) == 0u) ? asfloat(_590) : min(_587, _578);
        uint _597 = asuint(_594) | asuint(_580);
        float _601 = ((_597 & 2147483647u) == 0u) ? asfloat(_597) : min(_594, _580);
        uint _10533;
        if (0.0f < _601)
        {
            uint _603 = 8u + _202;
            uint _606 = ((_603 < _202) ? 8u : _603) >> 2u;
            float2 _613 = asfloat(heap_ByteAddressBuffer(_181).Load2(((_606) << 2u)));
            float _614 = _613.x;
            float _616 = _613.y + 1.0f;
            float _617 = _616 - _601;
            float _618 = 1.0f / _617;
            float _619 = _614 * _618;
            float _624 = _619;
            _10533 = asuint(((asuint(_624) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _624));
        }
        else
        {
            _10533 = 0u;
        }
        _631 = _10533;
    }
    else
    {
        _631 = 0u;
    }
    float _632 = _552 * _552;
    float _634 = mad(_553, _553, mad(_551, _551, _632));
    float _635 = 4.0f * _634;
    float _638 = _635;
    uint _649 = table_lists.Load((((((_95 + 640u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _650 = int(_649) < int(0u);
    uint _653 = _650 ? (_649 << 4u) : 0u;
    uint _654 = min((_650 ? 606783u : _649), 999999u);
    uint _659 = (_653 + 192u) >> 2u;
    float3 _669 = asfloat(heap_ByteAddressBuffer(_654).Load3(((_659) << 2u)));
    float _670 = _669.x;
    float _671 = _669.y;
    float _672 = _669.z;
    uint _682 = table_lists.Load((((((_96 + 256u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _683 = int(_682) < int(0u);
    uint _685 = _682 << 4u;
    uint _686 = min((_683 ? 606783u : _682), 999999u);
    bool _689 = !_683;
    uint _697;
    if (_689)
    {
        uint _690 = min(_682, 2097151u);
        _697 = view_shifts.Load(((_690) << 2u));
    }
    else
    {
        _697 = _685;
    }
    uint _698 = 592u + _697;
    uint _702 = ((_698 < _697) ? 592u : _698) >> 2u;
    float4 _715 = asfloat(heap_ByteAddressBuffer(_686).Load4(((_702) << 2u)));
    float _716 = _715.x;
    float _717 = _715.y;
    float _718 = _715.z;
    float _719 = _715.w;
    uint _722 = (_117 + 992u) >> 2u;
    float3 _732 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_722) << 2u)));
    float _733 = _732.x;
    float _735 = _732.z;
    uint _738 = (_117 + 2320u) >> 2u;
    float4 _750 = asfloat(uint4(_739, heap_ByteAddressBuffer(_118).Load(((_738 + 1u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_738 + 2u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_738 + 3u) << 2u))));
    uint _752 = asuint(_750.y);
    float _753 = _750.z;
    float _754 = _750.w;
    float _755 = 0.0f - _670;
    float _756 = (-0.0f) - _671;
    float _758 = _756 - _719;
    float _759 = (-0.0f) - _670;
    float _760 = _759 - _718;
    float _761 = (-0.0f) - _672;
    float _762 = _753 + _761;
    float _763 = _732.y + _753;
    float _764 = 0.0f - _671;
    float _765 = _758 * _758;
    float _766 = _760 * _760;
    float _767 = _762 * _762;
    float _768 = _758 * _552;
    float _770 = abs(_552);
    float _774 = _763 * _763;
    float _775 = 0.0f - _672;
    float _776 = _765 + _766;
    float _778 = _767 + _776;
    float _780 = mad(_762, _553, mad(_760, _551, _768)) * 2.0f;
    float _781 = _778 - _774;
    float _782 = _781 * _638;
    float _784 = abs(_638);
    float _788 = (-0.0f) - (_782);
    float _789 = mad(_780, _780, _788);
    bool _791 = !(0.0f == _634);
    bool _792 = (0.0f > _789) ? false : _791;
    float _795 = _792 ? sqrt(_789) : (-1.0f);
    float _796 = _634 + _634;
    float _798 = 1.0f / (_792 ? _796 : (-1.0f));
    float _799 = _792 ? _798 : _789;
    float _800 = (-0.0f) - _780;
    float _801 = _800 - _795;
    float _802 = _792 ? _801 : _767;
    float _803 = _795 - _780;
    float _804 = _792 ? _803 : (-1.0f);
    float _805 = _802 * _799;
    float _807 = abs(_799);
    float _811 = _792 ? (_805) : (-1.0f);
    uint _812 = asuint(_811);
    float _813 = _804 * _799;
    float _818 = _792 ? (_813) : (-1.0f);
    uint _819 = asuint(_818);
    float _820 = 0.001000000047497451305389404296875f * _775;
    float _824 = 0.001000000047497451305389404296875f * _755;
    float _827 = 0.001000000047497451305389404296875f * _764;
    uint _839 = table_lists.Load((((((_96 + 3168u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _840 = int(_839) < int(0u);
    uint _843 = _840 ? (_839 << 4u) : 0u;
    uint _844 = min((_840 ? 606783u : _839), 999999u);
    uint _848 = (_843 + 32u) >> 2u;
    float4 _861 = asfloat(heap_ByteAddressBuffer(_844).Load4(((_848) << 2u)));
    float _862 = _861.x;
    float _866 = (_820) - _861.w;
    float _867 = (_824) - _861.y;
    float _868 = (_827) - _861.z;
    float _869 = _862 + _866;
    float _870 = _867 * _867;
    float _871 = _868 * _868;
    float _872 = _868 * _552;
    float _877 = _869 * _869;
    float _878 = _871 + _870;
    float _879 = _862 * _862;
    float _881 = _877 + _878;
    float _883 = mad(_869, _553, mad(_867, _551, _872)) * 2.0f;
    float _884 = _881 - _879;
    float _885 = _884 * _638;
    float _889 = _885;
    float _890 = (-0.0f) - _889;
    float _891 = mad(_883, _883, _890);
    bool _893 = (0.0f > _891) ? false : _791;
    float _895 = _893 ? sqrt(_891) : _889;
    float _898 = 1.0f / (_893 ? _796 : (-1000.0f));
    float _899 = _893 ? _898 : (-1000.0f);
    float _900 = (-0.0f) - _883;
    float _901 = _900 - _895;
    float _902 = _893 ? _901 : _891;
    float _903 = _895 - _883;
    float _904 = _893 ? _903 : _889;
    float _905 = _904 * _899;
    float _907 = abs(_899);
    float _911 = _893 ? (_905) : _889;
    float _913 = _902 * _899;
    float _919 = 1000.0f * _911;
    float _921 = _893 ? _919 : (-1000.0f);
    float _923 = 1000.0f * (_893 ? (_913) : _868);
    float _924 = _893 ? _923 : (-1000.0f);
    uint _925 = asuint(_924);
    bool _929 = (0.0f < _921) ? (!(0.0f < _924)) : true;
    uint _958;
    uint _959;
    if (_929)
    {
        _958 = asuint(_911);
        _959 = _925;
    }
    else
    {
        uint _931 = 56u + _202;
        bool _939 = asfloat(heap_ByteAddressBuffer(_181).Load(((((_931 < _202) ? 56u : _931)) & 0xFFFFFFFCu))) < _365;
        uint _941 = _366 | _925;
        float _945 = ((_941 & 2147483647u) == 0u) ? asfloat(_941) : min(_365, _924);
        uint _948 = asuint(_945) | asuint(_921);
        _958 = asuint(_939 ? (((_948 & 2147483647u) == 0u) ? asfloat(_948) : min(_945, _921)) : _911);
        _959 = (!_939) ? 1u : (_939 ? 0u : _925);
    }
    bool _961 = 0u != (_929 ? 1u : _959);
    float _969 = _961 ? ((((_812 | _819) & 2147483647u) == 0u) ? asfloat(_812 & _819) : max(_811, _818)) : _902;
    uint _974 = _366 | asuint(_969);
    uint _984 = _961 ? (((0.0f < _811) ? _961 : ((0.0f < _818) && _961)) ? asuint(_961 ? (((_974 & 2147483647u) == 0u) ? asfloat(_974) : min(_365, _969)) : _818) : 0u) : _958;
    uint _994 = table_lists.Load((((((_96 + 3200u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _995 = int(_994) < int(0u);
    uint _999 = min((_995 ? 606783u : _994), 999999u);
    uint _1002 = (_995 ? (_994 << 4u) : 0u) >> 2u;
    float4 _1010 = asfloat(uint4(_739, _739, heap_ByteAddressBuffer(_999).Load(((_1002 + 2u) << 2u)), heap_ByteAddressBuffer(_999).Load(((_1002 + 3u) << 2u))));
    float _1011 = _1010.z;
    float _1012 = _1010.w;
    uint _1023 = (_117 + 2048u) >> 2u;
    float4 _1034 = asfloat(uint4(_739, heap_ByteAddressBuffer(_118).Load(((_1023 + 1u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_1023 + 2u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_1023 + 3u) << 2u))));
    float _1035 = _1034.y;
    float _1036 = _1034.z;
    float _1038 = _1034.w;
    uint _1042 = asuint(_1036) | _984;
    float _1046 = ((_1042 & 2147483647u) == 0u) ? asfloat(_1042) : min(_1036, asfloat(_984));
    uint _1047 = asuint(_1046);
    uint _1048 = WaveReadLaneFirst(uint(int(asfloat(heap_ByteAddressBuffer(_118).Load((((_117 + 1200u)) & 0xFFFFFFFCu))))));
    float _1068 = _1011 * _482;
    float _1070 = abs(_482);
    float _1074 = _1012 * _465;
    float _1076 = abs(_465);
    uint _1094 = ((uint((uint64_t(_1048) | (uint64_t(uint(int(_1048) >> int(31u))) << 32ull)) << 2ull) + 17960u) - 17960u) >> 2u;
    float4 _1113 = heap_Texture2D_float4(min(table_lists.Load((((((_95 + 192u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(uint(_1068), uint(_1074)), 0u));
    float _1115 = _1113.x;
    float _1116 = float(int(_74[(_1094 > 69u) ? 69u : _1094]));
    uint _1119 = (_153 >> 9u) & 1u;
    float _1121 = 0.25f * _1116;
    float _1125 = (_1121) + heap_Texture2DArray_float4(min(table_lists.Load((((((_96 + 2400u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int4(uint3(63u & _432, 63u & _419, 0u), 0u)).x;
    float _1126 = frac(_1125);
    float _1128 = (_1126 >= 1.0f) ? 0.999999940395355224609375f : _1126;
    uint _1149;
    uint _1150;
    if ((_153 & 512u) == 0u)
    {
        _1149 = 4294967295u;
        _1150 = _1119;
    }
    else
    {
        uint _1145 = asuint(heap_Texture2D_float4(min(table_lists.Load((((((_95 + 256u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int3(uint2(_346, _345), 0u)).x);
        _1149 = _1145;
        _1150 = _1119 & uint(4294967295u != _1145);
    }
    float _1151 = asfloat(_631);
    bool _1152 = _1151 <= _1046;
    uint _1155 = (_117 + 1040u) >> 2u;
    float4 _1163 = asfloat(uint4(_739, _739, heap_ByteAddressBuffer(_118).Load(((_1155 + 2u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_1155 + 3u) << 2u))));
    float _1164 = _1163.z;
    float _1165 = _1163.w;
    bool _1166 = _1164 < 1.0f;
    uint _9313;
    uint _9314;
    uint _9315;
    uint _9316;
    uint _9317;
    uint _9318;
    uint _9319;
    uint _9320;
    uint _9321;
    uint _9322;
    uint _9323;
    uint _9324;
    uint _9325;
    uint _9326;
    uint _9327;
    uint _9328;
    uint _9329;
    uint _9330;
    uint _9331;
    uint _9332;
    uint _9333;
    uint _9334;
    uint _9335;
    uint _9336;
    uint _9337;
    if (_1166 ? (!_1152) : true)
    {
        _9313 = 0u;
        _9314 = 0u;
        _9315 = 0u;
        _9316 = 0u;
        _9317 = 0u;
        _9318 = 0u;
        _9319 = 0u;
        _9320 = 0u;
        _9321 = 0u;
        _9322 = 0u;
        _9323 = _631;
        _9324 = 0u;
        _9325 = 0u;
        _9326 = 0u;
        _9327 = 1065353216u;
        _9328 = 1065353216u;
        _9329 = 1065353216u;
        _9330 = 0u;
        _9331 = 0u;
        _9332 = 1065353216u;
        _9333 = 1065353216u;
        _9334 = 1065353216u;
        _9335 = _631;
        _9336 = 0u;
        _9337 = 0u;
    }
    else
    {
        float _1169 = rsqrt(_634);
        float _1170 = _1169 * _552;
        float _1171 = abs(_1169);
        float _1174 = _1170;
        float _1175 = _1169 * _551;
        float _1179 = _1175;
        float _1180 = _1169 * _553;
        float _1184 = _1180;
        uint _1187 = (_117 + 1136u) >> 2u;
        float2 _1194 = asfloat(heap_ByteAddressBuffer(_118).Load2(((_1187) << 2u)));
        uint _1201 = (_117 + 1168u) >> 2u;
        float3 _1211 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_1201) << 2u)));
        float _1212 = _1211.x;
        float _1213 = _1211.y;
        float _1214 = _1211.z;
        uint _1217 = (_117 + 2016u) >> 2u;
        float4 _1230 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_1217) << 2u)));
        float _1231 = _1230.x;
        float _1232 = _1230.y;
        float _1233 = _1230.z;
        float _1234 = _1230.w;
        uint _1237 = (_117 + 2448u) >> 2u;
        float3 _1247 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_1237) << 2u)));
        float _1248 = _1247.x;
        float _1249 = _1247.y;
        float _1250 = _1247.z;
        uint _1253 = (_117 + 2560u) >> 2u;
        float4 _1266 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_1253) << 2u)));
        float _1267 = _1266.x;
        float _1268 = _1266.y;
        float _1269 = _1266.z;
        float _1270 = _1266.w;
        uint _1273 = (_117 + 2848u) >> 2u;
        float2 _1280 = asfloat(heap_ByteAddressBuffer(_118).Load2(((_1273) << 2u)));
        float _1281 = _1280.x;
        float _1282 = _1280.y;
        float4 _1290 = asfloat(uint4(_739, _739, _739, heap_ByteAddressBuffer(_844).Load(((((_843 + 96u) >> 2u) + 3u) << 2u))));
        float _1291 = _1290.w;
        float _1292 = _1213 * _1174;
        float _1293 = abs(_1213);
        float _1294 = abs(_1174);
        float _1298 = (-1.6715400218963623046875f) + _1234;
        float _1300 = 5.528250217437744140625f + _1234;
        float _1302 = _1267 * _1267;
        float _1303 = (-0.641583025455474853515625f) + _1234;
        float _1306 = 1.0f / _1298;
        float _1307 = _1291 * _1291;
        float _1308 = 1.0f - _1302;
        float _1309 = 1.0f + _1302;
        float _1311 = 1.0f / _1300;
        float _1312 = 2.0f + _1307;
        float _1313 = 1.0f - _1307;
        float _1314 = 1.0f + _1307;
        float _1316 = min(max(mad(_1214, _1184, mad(_1212, _1179, _1292)), -1.0f), 1.0f);
        float _1317 = (-0.1429086029529571533203125f) * _1306;
        float _1321 = 1.0f / _1312;
        float _1322 = 0.119366206228733062744140625f * _1313;
        float _1325 = _1322;
        float _1326 = abs(_1316);
        float _1330 = 1.0f - _1326;
        float _1333 = exp2(_1317);
        float _1336 = 11.96409702301025390625f * _1311;
        float _1340 = _1325 * _1321;
        float _1345 = _1340;
        float _1346 = mad(_1316, _1316, 1.0f);
        float _1347 = sqrt(_1330);
        float _1348 = mad(_1326, mad(_1326, mad(_1326, -0.0187292993068695068359375f, 0.074261002242565155029296875f), -0.212114393711090087890625f), 1.570728778839111328125f);
        float _1350 = 5.229610919952392578125f - (_1336);
        bool _1352 = _1166 && _1152;
        bool _1353 = (0.0f < _1316) && _1352;
        float _1355 = _1333 * _1333;
        float _1356 = 1.0f / _1303;
        float _1357 = _1347 * _1348;
        uint _1358 = asuint(_1357);
        float _1359 = (-0.0f) - _1347;
        uint _1362 = asuint(mad(_1359, _1348, 3.1415927410125732421875f));
        float _1366 = 3.9102900028228759765625f + _1234;
        float _1368 = 1.0f + _1355;
        float _1369 = exp2(_1350);
        float _1372 = 0.86429691314697265625f * _1356;
        float _1376 = 1.0f - _1355;
        float _1377 = _1316 * _1316;
        float _1378 = 1.0f / _1366;
        float _1379 = asfloat(((!(_1326 >= 0.0f)) && _1352) ? _1362 : _1358);
        float _1380 = 2.86478900909423828125f * _1379;
        float _1385 = (-0.96067333221435546875f) - (_1372);
        float _1387 = 0.079577468335628509521484375f * _1376;
        float _1390 = _1387;
        uint _1402 = min(table_lists.Load((((((_96 + 1088u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
        float4 _1408 = heap_Texture2D_float4(_1402).SampleLevel(_58, float2(asfloat(_1353 ? 1054867456u : 1058013184u), clamp(_1380, 0.0f, 1.0f)), 0.0f);
        float _1410 = _1408.x;
        float _1411 = _1408.y;
        float _1412 = _1408.z;
        float _1413 = 3.183724880218505859375f * _1378;
        float _1417 = 0.0596831031143665313720703125f * _1346;
        float _1420 = _1417;
        float _1421 = (-0.618820965290069580078125f) - (_1413);
        float _1423 = exp2(_1421);
        float _1424 = _1316 + _1316;
        float _1427 = (-0.0f) - _1424;
        float _1431 = 0.3333333432674407958984375f * _1369;
        float _1434 = _1431;
        float _1435 = _1423 * _1423;
        float _1436 = log2(mad(_1427, _1333, _1368));
        float _1438 = (-0.52359879016876220703125f) + asfloat(((!((-0.0f) >= _1316)) && _1352) ? _1362 : _1358);
        float _1440 = 1.0f + _1435;
        float _1441 = log2(mad(_1267, _1427, _1309));
        float _1442 = _1435 + _1435;
        float _1443 = 1.0f - _1435;
        float _1445 = log2(mad(_1291, _1427, _1314));
        float _1446 = 1.5f * _1436;
        float _1450 = 1.0f + _1442;
        float _1451 = 0.079577468335628509521484375f * _1443;
        float _1453 = _1451;
        float _1454 = log2(mad(_1427, _1423, _1440));
        float _1455 = 1.5f * _1441;
        float _1458 = _1450 * _1434;
        float _1465 = 1.5f * _1445;
        float _1468 = 1.0f + (_1458);
        float _1469 = 1.5f * _1454;
        float _1475 = 1.0f / exp2(_1469);
        float _1476 = 1.0f / exp2(_1455);
        float _1477 = 1.0f / exp2(_1446);
        float _1478 = _1453 * _1475;
        float _1483 = _1478;
        float _1485 = mad(_1377, _1369, 1.0f);
        float _1486 = _1308 * _1476;
        float _1491 = _1486;
        float _1492 = _1345 * _1346;
        float _1497 = _1492;
        float _1498 = 1.0f / _1468;
        float _1499 = _1390 * _1477;
        float _1504 = _1499;
        float _1505 = _1483 * _1485;
        float _1511 = 0.079577468335628509521484375f * _1491;
        float _1513 = _1511;
        float _1514 = 1.90985929965972900390625f * _1438;
        float _1518 = clamp(_1514, 0.0f, 1.0f);
        float _1519 = 1.0f / exp2(_1465);
        float _1520 = (-0.0f) - _1504;
        float _1522 = _1268 * _1513;
        float _1527 = _1522;
        float _1528 = _1497 * _1519;
        float _1533 = _1528;
        float _1534 = mad(exp2(_1385), mad(_1505, _1498, _1520), _1504);
        float _1535 = asfloat(_1353 ? asuint(_1194.x) : asuint(_1194.y));
        float _1536 = _1535 * _1410;
        float _1537 = abs(_1535);
        float _1541 = _1536;
        float _1542 = _1535 * _1411;
        float _1546 = _1542;
        float _1547 = _1535 * _1412;
        float _1551 = _1547;
        uint _1557;
        uint _1559;
        uint _1561;
        uint _1563;
        uint _1565;
        uint _1567;
        uint _1569;
        uint _1571;
        uint _1573;
        uint _1575;
        uint _1577;
        uint _1579;
        uint _1588;
        uint _1590;
        uint _1592;
        uint _1608;
        uint _1612;
        float _8600;
        float _8634;
        uint _8635;
        float _8853;
        float _8898;
        float _8922;
        uint _1581;
        uint _1583;
        uint _1585;
        uint _1595;
        uint _1597;
        uint _1599;
        uint _1601;
        uint _1603;
        uint _1605;
        uint _1610;
        uint _1552 = 0u;
        uint _1554 = 0u;
        uint _1556 = 0u;
        uint _1558 = 0u;
        uint _1560 = 0u;
        uint _1562 = _631;
        uint _1564 = 0u;
        uint _1566 = 0u;
        uint _1568 = 0u;
        uint _1570 = 0u;
        uint _1572 = 0u;
        uint _1574 = 0u;
        uint _1576 = 0u;
        uint _1578 = _631;
        uint _1580 = 0u;
        uint _1582 = 0u;
        uint _1584 = 0u;
        uint _1586 = 1065353216u;
        uint _1589 = 1065353216u;
        uint _1591 = 1065353216u;
        uint _1593 = 0u;
        uint _1594 = 0u;
        uint _1596 = 0u;
        uint _1598 = 1065353216u;
        uint _1600 = 1065353216u;
        uint _1602 = 1065353216u;
        uint _1604 = _752;
        uint _1606 = 1036831949u;
        uint _1609 = 0u;
        uint _1611 = 0u;
        float _1613;
        float _1634;
        uint _1635;
        float _1636;
        float _1643;
        float _1644;
        float _1645;
        float _1646;
        float _1652;
        uint _1653;
        float _1656;
        uint _1657;
        float _1662;
        uint _1663;
        float _1664;
        float _1668;
        float _1672;
        float _1676;
        bool _1677;
        for (;;)
        {
            _1613 = asfloat(_1562);
            float _1614 = _1046 - _1613;
            uint _1615 = asuint(_1614);
            float _1616 = 0.0500000007450580596923828125f + _862;
            float _1626 = (((1008981770u | _1615) & 2147483647u) == 0u) ? asfloat(1008981770u & _1615) : max(0.00999999977648258209228515625f, _1614);
            uint _1630 = _1606 | asuint(_1626);
            _1634 = ((_1630 & 2147483647u) == 0u) ? asfloat(_1630) : min(asfloat(_1606), _1626);
            _1635 = asuint(_1634);
            _1636 = mad(_1634, _1128, _1613);
            uint _1639 = asuint(_1636) | _1047;
            _1643 = ((_1639 & 2147483647u) == 0u) ? asfloat(_1639) : min(_1636, _1046);
            _1644 = mad(_1643, _552, _764);
            _1645 = mad(_1643, _551, _755);
            _1646 = mad(_1643, _553, _775);
            float _1647 = _1644 - _719;
            float _1648 = _1645 - _718;
            float _1649 = _753 + _1646;
            float _1650 = 0.001000000047497451305389404296875f * _1644;
            _1652 = _1650;
            _1653 = asuint(_1652);
            float _1654 = 0.001000000047497451305389404296875f * _1645;
            _1656 = _1654;
            _1657 = asuint(_1656);
            float _1658 = _1647 * _1647;
            float _1661 = _1652 * _1652;
            _1662 = mad(0.001000000047497451305389404296875f, _1646, _862);
            _1663 = asuint(_1662);
            _1664 = sqrt(mad(_1649, _1649, mad(_1648, _1648, _1658)));
            float _1667 = _1664 - _753;
            _1668 = sqrt(mad(_1662, _1662, mad(_1656, _1656, _1661)));
            float _1669 = _1667 - _733;
            float _1670 = _1669 * _735;
            _1672 = abs(_735);
            _1676 = clamp(_1670, 0.0f, 1.0f);
            _1677 = _1616 >= _1668;
            uint _1737;
            uint _1738;
            uint _1739;
            if (_1677)
            {
                float _1678 = _1668 - _862;
                float _1680 = 1.0f / _1668;
                float _1681 = _1652 * _1680;
                float _1683 = abs(_1680);
                float _1686 = _1681;
                float _1687 = _1662 * _1680;
                float _1691 = _1687;
                float _1698 = asfloat(heap_ByteAddressBuffer(_844).Load((((_843 + 80u)) & 0xFFFFFFFCu))) - _862;
                float _1700 = min(_1678, 0.0500000007450580596923828125f);
                float _1712 = _1656 * _1680;
                float _1716 = _1712;
                float _1717 = _862 + ((((asuint(_1678) & 2147483647u) > 2139095040u) || ((asuint(_1698) & 2147483647u) > 2139095040u)) ? min(_1700, _1698) : max(_1700, min(max(_1678, 0.0500000007450580596923828125f), _1698)));
                float _1718 = _1717 * _1716;
                float _1719 = abs(_1717);
                float _1725 = _1717 * _1686;
                float _1731 = _1717 * _1691;
                _1737 = asuint(_1731);
                _1738 = asuint(_1718);
                _1739 = asuint(_1725);
            }
            else
            {
                _1737 = _1663;
                _1738 = _1657;
                _1739 = _1653;
            }
            float _1740 = _1038 * _1643;
            float _1742 = abs(_1643);
            float _1746 = sqrt(_1740);
            float _1747 = asfloat(_1739);
            float _1748 = _1213 * _1747;
            float _1753 = asfloat(_1738);
            float4 _1772 = heap_Texture3D_float4(min(table_lists.Load((((((_96 + 2784u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_59, float3(_482, _465, _1746), 0.0f);
            float _1774 = _1772.x;
            float _1775 = _1772.y;
            float _1776 = _1772.z;
            float4 _1791 = heap_Texture3D_float4(min(table_lists.Load((((((_96 + 1280u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_59, float3(_482, _465, _1746), 0.0f);
            float _1793 = _1791.x;
            float _1794 = _1791.y;
            float _1795 = _1791.z;
            float _1796 = asfloat(_1737);
            float _1797 = mad(_1214, _1796, mad(_1212, _1753, _1748));
            float4 _1811 = heap_Texture3D_float4(min(table_lists.Load((((((_96 + 2560u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_59, float3(_482, _465, _1746), 0.0f);
            float _1813 = _1811.x;
            float _1814 = _1811.y;
            float _1815 = _1811.z;
            float4 _1830 = heap_Texture3D_float4(min(table_lists.Load((((((_96 + 2944u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_59, float3(_482, _465, _1746), 0.0f);
            float _1832 = _1830.x;
            float _1833 = _1830.y;
            float _1834 = _1830.z;
            float4 _1849 = heap_Texture3D_float4(min(table_lists.Load((((((_96 + 2656u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_59, float3(_482, _465, _1746), 0.0f);
            float _1854 = (-0.0f) - _1797;
            float _1855 = mad(_1854, _1213, _1747);
            float _1856 = mad(_1854, _1212, _1753);
            float _1857 = mad(_1854, _1214, _1796);
            float _1859 = _1855 * _1855;
            float _1862 = 1.0f - _862;
            uint _1865 = (_843 + 176u) >> 2u;
            float4 _1876 = asfloat(uint4(_739, heap_ByteAddressBuffer(_844).Load(((_1865 + 1u) << 2u)), heap_ByteAddressBuffer(_844).Load(((_1865 + 2u) << 2u)), heap_ByteAddressBuffer(_844).Load(((_1865 + 3u) << 2u))));
            float _1878 = _1876.z;
            float _1879 = _1876.w;
            uint _1881 = (_843 + 192u) >> 2u;
            float2 _1888 = asfloat(heap_ByteAddressBuffer(_844).Load2(((_1881) << 2u)));
            float _1889 = _1888.x;
            uint _1892 = (_843 + 224u) >> 2u;
            float3 _1902 = asfloat(heap_ByteAddressBuffer(_844).Load3(((_1892) << 2u)));
            float _1903 = _1902.x;
            uint _1907 = (0.0f < _1797) ? 1065353216u : 0u;
            float _1908 = _1862 + sqrt(mad(_1857, _1857, mad(_1856, _1856, _1859)));
            float _1909 = clamp(_1908, 0.0f, 1.0f);
            uint _1910 = asuint(_1909);
            float _1918 = (((_1907 | _1910) & 2147483647u) == 0u) ? asfloat(_1907 & _1910) : max(asfloat(_1907), _1909);
            float _1919 = _1903 * _1643;
            float _1924 = clamp(_1919, 0.0f, 1.0f);
            float _1925 = _1878 - _1924;
            float _1926 = _1879 * _1925;
            float _1931 = _1926;
            float _1932 = _1774 * _1420;
            float _1934 = abs(_1420);
            float _1938 = _1775 * _1420;
            float _1943 = _1776 * _1420;
            float _1948 = _1793 * _1533;
            float _1950 = abs(_1533);
            float _1954 = _1794 * _1533;
            float _1959 = _1795 * _1533;
            bool _1964 = _1878 > _1924;
            float _1965 = _1931 + _1924;
            float _1967 = _1878 * _1924;
            float _1973 = _1964 ? (_1967) : _1924;
            float _1974 = 1.0f / (_1964 ? _1965 : _1931);
            float _1975 = _1964 ? _1974 : _1931;
            float _1976 = _1973 * _1975;
            float _1982 = _1964 ? (_1976) : _1924;
            bool _1983 = !_1964;
            float _1984 = 1.00000095367431640625f - _1982;
            float _1988 = 1.0f - _1878;
            float _1989 = _1983 ? _1988 : _1793;
            float _1990 = (-1.0f) + _1982;
            float _1991 = _1983 ? _1990 : _1982;
            float _1992 = (_1983 ? _1984 : asfloat(_1609)) - _1975;
            float _1994 = _1989 * _1991;
            float _2001 = 1.0f / (_1983 ? _1992 : _1975);
            float _2004 = _1983 ? mad(_1983 ? (_1994) : _1982, _1983 ? _2001 : _1975, 1.0f) : _1982;
            float _2006 = (_1948) + (_1932);
            float _2007 = (_1959) + (_1943);
            float _2008 = (_1954) + (_1938);
            float _2014 = _1876.y + (-1.0f);
            float _2017 = mad(_2006, _1918, _1849.x);
            float _2018 = mad(_2008, _1918, _1849.y);
            float _2019 = mad(_2007, _1918, _1849.z);
            float _2020 = mad(_2014, clamp(((asuint(_2004) & 2147483647u) == 0u) ? _2004 : max(_2004, _2004), 0.0f, 1.0f), 1.0f);
            float _2023 = 9.9999997473787516355514526367188e-05f * _2020;
            float _2026 = _2023;
            uint _2030 = (_117 + 2592u) >> 2u;
            float4 _2043 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_2030) << 2u)));
            float _2044 = _2043.x;
            float _2045 = _2043.y;
            float _2046 = _2043.z;
            float _2047 = _2043.w;
            uint _2050 = (_117 + 1152u) >> 2u;
            float2 _2057 = asfloat(heap_ByteAddressBuffer(_118).Load2(((_2050) << 2u)));
            float _2058 = _2057.x;
            float _2060 = _1888.y - _1889;
            float _2061 = _2044 * _2017;
            float _2066 = _2061;
            float _2067 = _2045 * _2018;
            float _2072 = _2067;
            float _2073 = _2046 * _2019;
            float _2078 = _2073;
            float _2079 = mad(_2060, clamp(mad(_1664, _1902.y, _1902.z), 0.0f, 1.0f), _1889);
            float _2080 = _2026 * _2079;
            float _2085 = _2080;
            float _2086 = _2085 * _1813;
            float _2087 = abs(_2085);
            float _2091 = _2086;
            uint _2092 = asuint(_2091);
            float _2093 = _2085 * _1814;
            float _2097 = _2093;
            uint _2098 = asuint(_2097);
            float _2099 = _2085 * _1815;
            float _2103 = _2099;
            uint _2104 = asuint(_2103);
            float _2105 = _2085 * _1832;
            float _2109 = _2105;
            float _2111 = _2085 * _1833;
            float _2115 = _2111;
            float _2117 = _2085 * _1834;
            float _2121 = _2117;
            float _2123 = _2078 * _2085;
            float _2127 = _2123;
            float _2134 = (((_2092 | _2098) & 2147483647u) == 0u) ? asfloat(_2092 & _2098) : max(_2091, _2097);
            uint _2136 = asuint(_2134);
            float _2142 = (((_2136 | _2104) & 2147483647u) == 0u) ? asfloat(_2136 & _2104) : max(_2134, _2103);
            float _2144 = _2066 * _2085;
            float _2148 = _2144;
            float _2149 = _2072 * _2085;
            float _2153 = _2149;
            float _2154 = _2058 * _2142;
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
            if ((_1281 > _1676) ? (!(0.0f < _1676)) : true)
            {
                _3443 = asuint(_2115);
                _3444 = asuint(_2109);
                _3445 = asuint(_2121);
                _3446 = 0u;
                _3447 = 0u;
                _3448 = 0u;
                _3449 = 0u;
                _3450 = 0u;
                _3451 = 0u;
                _3452 = 0u;
                _3453 = asuint(_2142);
                _3454 = 0u;
                _3455 = 0u;
                _3456 = 0u;
                _3457 = 0u;
            }
            else
            {
                float _2167 = asfloat(heap_ByteAddressBuffer(_118).Load((((_117 + 1008u)) & 0xFFFFFFFCu)));
                float4 _2185 = heap_Texture3D_float4(min(table_lists.Load((((((_96 + 832u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_60, float3(mad(_2167, _1645, 0.5f), mad(_2167, _1644, 0.5f), _1676), 0.0f);
                float _2187 = _2185.x;
                float _2188 = _2185.y;
                float _2189 = _2185.z;
                float _2190 = _2185.w;
                bool _2191 = 0.0f < _2188;
                bool _2192 = 0.0f < _2187;
                bool _2193 = 0.0f < _2189;
                bool _2194 = 0.0f < _2190;
                uint _3268;
                if (_2194 ? false : (_2193 ? false : (_2192 ? false : (!_2191))))
                {
                    _3268 = 0u;
                }
                else
                {
                    float _2199 = _671 + _1644;
                    float _2200 = _670 + _1645;
                    float _2201 = _672 + _1646;
                    float _2202 = _2199 * _2199;
                    uint _2207 = (_117 + 2624u) >> 2u;
                    float3 _2217 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_2207) << 2u)));
                    float _2220 = _2217.z;
                    float _2221 = sqrt(mad(_2201, _2201, mad(_2200, _2200, _2202)));
                    float _2222 = 32.0f * _1676;
                    float _2226 = clamp(_2222, 0.0f, 1.0f);
                    float _2227 = _2226 * _2187;
                    float _2228 = abs(_2226);
                    float _2232 = _2227;
                    float _2233 = _2226 * _2188;
                    float _2237 = _2233;
                    float _2238 = _2226 * _2189;
                    float _2242 = _2238;
                    float _2243 = _2226 * _2190;
                    float _2247 = _2243;
                    float _2249 = clamp(mad(_2221, _2217.x, _2217.y), 0.0f, 1.0f);
                    bool _2250 = 0.0f < _2249;
                    uint _2335;
                    uint _2336;
                    if (_2250 ? false : true)
                    {
                        _2335 = 0u;
                        _2336 = 0u;
                    }
                    else
                    {
                        float _2255 = _2242 + _2247;
                        float4 _2271 = heap_Texture3D_float4(min(table_lists.Load((((((_96 + 768u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_61, float3(mad(_2220, _1645, _1231), mad(_2220, _1644, _1232), mad(_2220, _1646, _1233)), 0.0f);
                        float _2275 = _2232 + _2237;
                        float _2276 = _2275 + _2255;
                        float _2277 = 1.0f / _2276;
                        uint _2280 = (_117 + 2608u) >> 2u;
                        float4 _2293 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_2280) << 2u)));
                        float _2295 = _2293.y;
                        float _2298 = _2295 * _2237;
                        float _2306 = mad(_2293.z, _2242, mad(_2293.w, _2247, mad(_2293.x, _2232, _2298)));
                        float _2307 = _2306 * _2277;
                        float _2312 = _2307;
                        float _2313 = _2312 * _2249;
                        float _2318 = _2313;
                        float _2319 = (-0.5f) + _2271.x;
                        float _2321 = (-0.5f) + _2271.y;
                        float _2322 = _2319 * _2318;
                        float _2324 = abs(_2318);
                        float _2329 = _2321 * _2318;
                        _2335 = asuint(_2329);
                        _2336 = asuint(_2322);
                    }
                    bool _2340 = _2250 ? false : (_2194 || (_2193 || (_2192 || _2191)));
                    float _2343 = asfloat(_2340 ? 0u : _2336);
                    float _2344 = _2343 + _1646;
                    float _2346 = asfloat(_2340 ? 0u : _2335) + _1644;
                    float _2347 = _2343 + _1645;
                    uint _2350 = (_117 + 1968u) >> 2u;
                    float3 _2360 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_2350) << 2u)));
                    uint _2366 = (_117 + 1984u) >> 2u;
                    float3 _2376 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_2366) << 2u)));
                    float _2380 = _151.x;
                    float _2381 = _151.y;
                    float _2382 = _151.z;
                    uint _2398 = min(table_lists.Load((((((_96 + 768u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                    float4 _2403 = heap_Texture3D_float4(_2398).SampleLevel(_62, float3(mad(_2381, _2347, _2376.x), mad(_2381, _2346, _2376.y), mad(_2381, _2344, _2376.z)), 0.0f);
                    float4 _2407 = heap_Texture3D_float4(_2398).SampleLevel(_62, float3(mad(_2380, _2347, _2360.x), mad(_2380, _2346, _2360.y), mad(_2380, _2344, _2360.z)), 0.0f);
                    uint _2440;
                    uint _2441;
                    if ((_2221 < abs(_1035)) ? false : true)
                    {
                        _2440 = 1056964608u;
                        _2441 = 1056964608u;
                    }
                    else
                    {
                        uint _2416 = (_117 + 2000u) >> 2u;
                        float3 _2426 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_2416) << 2u)));
                        float4 _2434 = heap_Texture3D_float4(_2398).SampleLevel(_62, float3(mad(_2382, _2347, _2426.x), mad(_2382, _2346, _2426.y), mad(_2382, _2344, _2426.z)), 0.0f);
                        _2440 = asuint(_2434.x);
                        _2441 = asuint(_2434.y);
                    }
                    float _2442 = mad(_2407.x, 2.0f, -1.0f);
                    float _2443 = mad(_2403.x, 2.0f, -1.0f);
                    float _2445 = mad(asfloat(_2440), 2.0f, -1.0f);
                    float _2446 = mad(_2407.y, 2.0f, -1.0f);
                    float _2447 = mad(_2403.y, 2.0f, -1.0f);
                    float _2449 = mad(asfloat(_2441), 2.0f, -1.0f);
                    uint _2652;
                    if ((0.0f < _2232) ? false : true)
                    {
                        _2652 = 0u;
                    }
                    else
                    {
                        uint _2454 = (_117 + 2384u) >> 2u;
                        float4 _2467 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_2454) << 2u)));
                        float _2470 = _2467.z;
                        uint _2474 = (_117 + 2976u) >> 2u;
                        float4 _2487 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_2474) << 2u)));
                        float _2488 = _2487.x;
                        float _2489 = _2487.y;
                        float _2490 = _2487.z;
                        float _2491 = _2487.w;
                        uint _2494 = (_117 + 2992u) >> 2u;
                        float4 _2507 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_2494) << 2u)));
                        uint _2514 = (_117 + 3008u) >> 2u;
                        float4 _2524 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_2514) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_2514 + 2u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_2514 + 3u) << 2u))));
                        float _2525 = _2524.x;
                        uint _2530 = (_117 + 3024u) >> 2u;
                        float4 _2543 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_2530) << 2u)));
                        float _2544 = _2543.x;
                        float _2545 = _2543.y;
                        float _2546 = _2543.z;
                        float _2547 = _2543.w;
                        uint _2550 = (_117 + 3040u) >> 2u;
                        float4 _2563 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_2550) << 2u)));
                        float _2568 = _2467.w - _2470;
                        float _2569 = _2545 * _2443;
                        float _2575 = _2507.y - _2489;
                        float _2577 = clamp(mad(_1676, _2524.w, _2524.z), 0.0f, 1.0f);
                        float _2578 = _2507.x - _2488;
                        float _2579 = _2544 * _2442;
                        float _2585 = mad(_2563.y, _2447, _2569);
                        float _2586 = _2546 * _2445;
                        float _2592 = mad(_2575, _2577, _2489);
                        float _2593 = _2507.z - _2490;
                        float _2596 = _2563.w - _2547;
                        float _2597 = _2585 * _2592;
                        float _2604 = _2507.w - _2491;
                        float _2608 = _2525 * _2232;
                        float _2614 = clamp(_2608, 0.0f, 1.0f);
                        float _2615 = mad(_2604, _2577, _2491);
                        float _2617 = _2615 * _2614;
                        float _2622 = _2617;
                        float _2623 = mad(_2596, _2232, _2547) + mad(mad(_2563.z, _2449, _2586), mad(_2593, _2577, _2490), mad(mad(_2563.x, _2446, _2579), mad(_2578, _2577, _2488), _2597));
                        float _2624 = _2622 * _2623;
                        float _2629 = _2624;
                        float _2634 = ((asuint(_2629) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2629);
                        float _2635 = _2232 - _2634;
                        float _2639 = mad(_2568, clamp(mad(abs(_2635), _2467.y, _2467.x), 0.0f, 1.0f), _2470);
                        float _2640 = _2639 * _2634;
                        float _2645 = _2640;
                        _2652 = asuint(((asuint(_2645) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2645));
                    }
                    uint _2858;
                    if ((0.0f < _2237) ? false : true)
                    {
                        _2858 = _2652;
                    }
                    else
                    {
                        uint _2656 = (_117 + 2384u) >> 2u;
                        float4 _2669 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_2656) << 2u)));
                        float _2672 = _2669.z;
                        uint _2676 = (_117 + 3088u) >> 2u;
                        float4 _2689 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_2676) << 2u)));
                        float _2690 = _2689.x;
                        float _2691 = _2689.y;
                        float _2692 = _2689.z;
                        float _2693 = _2689.w;
                        uint _2696 = (_117 + 3104u) >> 2u;
                        float4 _2709 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_2696) << 2u)));
                        uint _2716 = (_117 + 3120u) >> 2u;
                        float4 _2726 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_2716) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_2716 + 2u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_2716 + 3u) << 2u))));
                        float _2727 = _2726.x;
                        uint _2732 = (_117 + 3136u) >> 2u;
                        float4 _2745 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_2732) << 2u)));
                        float _2746 = _2745.x;
                        float _2747 = _2745.y;
                        float _2748 = _2745.z;
                        float _2749 = _2745.w;
                        uint _2752 = (_117 + 3152u) >> 2u;
                        float4 _2765 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_2752) << 2u)));
                        float _2770 = _2669.w - _2672;
                        float _2771 = _2747 * _2443;
                        float _2777 = _2709.y - _2691;
                        float _2779 = clamp(mad(_1676, _2726.w, _2726.z), 0.0f, 1.0f);
                        float _2780 = _2709.x - _2690;
                        float _2781 = _2746 * _2442;
                        float _2787 = mad(_2765.y, _2447, _2771);
                        float _2788 = _2748 * _2445;
                        float _2794 = mad(_2777, _2779, _2691);
                        float _2795 = _2709.z - _2692;
                        float _2798 = _2765.w - _2749;
                        float _2799 = _2787 * _2794;
                        float _2806 = _2709.w - _2693;
                        float _2810 = _2727 * _2237;
                        float _2816 = clamp(_2810, 0.0f, 1.0f);
                        float _2817 = mad(_2806, _2779, _2693);
                        float _2819 = _2817 * _2816;
                        float _2824 = _2819;
                        float _2825 = mad(_2798, _2237, _2749) + mad(mad(_2765.z, _2449, _2788), mad(_2795, _2779, _2692), mad(mad(_2765.x, _2446, _2781), mad(_2780, _2779, _2690), _2799));
                        float _2826 = _2824 * _2825;
                        float _2831 = _2826;
                        float _2836 = ((asuint(_2831) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _2831);
                        float _2837 = _2237 - _2836;
                        float _2841 = mad(_2770, clamp(mad(abs(_2837), _2669.y, _2669.x), 0.0f, 1.0f), _2672);
                        float _2842 = _2841 * _2836;
                        float _2847 = _2842;
                        uint _2848 = asuint(_2847);
                        _2858 = asuint((((_2652 | _2848) & 2147483647u) == 0u) ? asfloat(_2652 & _2848) : max(asfloat(_2652), _2847));
                    }
                    uint _3062;
                    if ((0.0f < _2242) ? false : true)
                    {
                        _3062 = _2858;
                    }
                    else
                    {
                        uint _2862 = (_117 + 2384u) >> 2u;
                        float4 _2875 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_2862) << 2u)));
                        float _2878 = _2875.z;
                        uint _2881 = (_117 + 3200u) >> 2u;
                        float4 _2894 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_2881) << 2u)));
                        float _2895 = _2894.x;
                        float _2896 = _2894.y;
                        float _2897 = _2894.z;
                        float _2898 = _2894.w;
                        uint _2901 = (_117 + 3216u) >> 2u;
                        float4 _2914 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_2901) << 2u)));
                        uint _2920 = (_117 + 3232u) >> 2u;
                        float4 _2930 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_2920) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_2920 + 2u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_2920 + 3u) << 2u))));
                        float _2931 = _2930.x;
                        uint _2936 = (_117 + 3248u) >> 2u;
                        float4 _2949 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_2936) << 2u)));
                        float _2950 = _2949.x;
                        float _2951 = _2949.y;
                        float _2952 = _2949.z;
                        float _2953 = _2949.w;
                        uint _2956 = (_117 + 3264u) >> 2u;
                        float4 _2969 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_2956) << 2u)));
                        float _2974 = _2875.w - _2878;
                        float _2975 = _2951 * _2443;
                        float _2981 = _2914.y - _2896;
                        float _2983 = clamp(mad(_1676, _2930.w, _2930.z), 0.0f, 1.0f);
                        float _2984 = _2914.x - _2895;
                        float _2985 = _2950 * _2442;
                        float _2991 = mad(_2969.y, _2447, _2975);
                        float _2992 = _2952 * _2445;
                        float _2998 = mad(_2981, _2983, _2896);
                        float _2999 = _2914.z - _2897;
                        float _3002 = _2969.w - _2953;
                        float _3003 = _2991 * _2998;
                        float _3010 = _2914.w - _2898;
                        float _3014 = _2931 * _2242;
                        float _3020 = clamp(_3014, 0.0f, 1.0f);
                        float _3021 = mad(_3010, _2983, _2898);
                        float _3023 = _3021 * _3020;
                        float _3028 = _3023;
                        float _3029 = mad(_3002, _2242, _2953) + mad(mad(_2969.z, _2449, _2992), mad(_2999, _2983, _2897), mad(mad(_2969.x, _2446, _2985), mad(_2984, _2983, _2895), _3003));
                        float _3030 = _3028 * _3029;
                        float _3035 = _3030;
                        float _3040 = ((asuint(_3035) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3035);
                        float _3041 = _2242 - _3040;
                        float _3045 = mad(_2974, clamp(mad(abs(_3041), _2875.y, _2875.x), 0.0f, 1.0f), _2878);
                        float _3046 = _3045 * _3040;
                        float _3051 = _3046;
                        uint _3052 = asuint(_3051);
                        _3062 = asuint((((_2858 | _3052) & 2147483647u) == 0u) ? asfloat(_2858 & _3052) : max(asfloat(_2858), _3051));
                    }
                    uint _10532;
                    if ((0.0f < _2247) ? false : true)
                    {
                        _10532 = _3062;
                    }
                    else
                    {
                        uint _3066 = (_117 + 2384u) >> 2u;
                        float4 _3079 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_3066) << 2u)));
                        float _3082 = _3079.z;
                        uint _3086 = (_117 + 3312u) >> 2u;
                        float4 _3099 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_3086) << 2u)));
                        float _3100 = _3099.x;
                        float _3101 = _3099.y;
                        float _3102 = _3099.z;
                        float _3103 = _3099.w;
                        uint _3106 = (_117 + 3328u) >> 2u;
                        float4 _3119 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_3106) << 2u)));
                        uint _3126 = (_117 + 3344u) >> 2u;
                        float4 _3136 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_3126) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_3126 + 2u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_3126 + 3u) << 2u))));
                        float _3137 = _3136.x;
                        uint _3142 = (_117 + 3360u) >> 2u;
                        float4 _3155 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_3142) << 2u)));
                        float _3156 = _3155.x;
                        float _3157 = _3155.y;
                        float _3158 = _3155.z;
                        float _3159 = _3155.w;
                        uint _3162 = (_117 + 3376u) >> 2u;
                        float4 _3175 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_3162) << 2u)));
                        float _3180 = _3079.w - _3082;
                        float _3181 = _3157 * _2443;
                        float _3187 = _3119.y - _3101;
                        float _3189 = clamp(mad(_1676, _3136.w, _3136.z), 0.0f, 1.0f);
                        float _3190 = _3119.x - _3100;
                        float _3191 = _3156 * _2442;
                        float _3197 = mad(_3175.y, _2447, _3181);
                        float _3198 = _3158 * _2445;
                        float _3204 = mad(_3187, _3189, _3101);
                        float _3205 = _3119.z - _3102;
                        float _3209 = _3197 * _3204;
                        float _3215 = _3119.w - _3103;
                        float _3216 = _3175.w - _3159;
                        float _3218 = _3137 * _2247;
                        float _3224 = clamp(_3218, 0.0f, 1.0f);
                        float _3226 = mad(_3215, _3189, _3103);
                        float _3229 = _3226 * _3224;
                        float _3234 = _3229;
                        float _3235 = mad(_3216, _2247, _3159) + mad(mad(_3175.z, _2449, _3198), mad(_3205, _3189, _3102), mad(mad(_3175.x, _2446, _3191), mad(_3190, _3189, _3100), _3209));
                        float _3236 = _3234 * _3235;
                        float _3241 = _3236;
                        float _3246 = ((asuint(_3241) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _3241);
                        float _3247 = _2247 - _3246;
                        float _3251 = mad(_3180, clamp(mad(abs(_3247), _3079.y, _3079.x), 0.0f, 1.0f), _3082);
                        float _3252 = _3251 * _3246;
                        float _3257 = _3252;
                        uint _3258 = asuint(_3257);
                        _10532 = asuint((((_3062 | _3258) & 2147483647u) == 0u) ? asfloat(_3062 & _3258) : max(asfloat(_3062), _3257));
                    }
                    _3268 = _10532;
                }
                float _3269 = asfloat(_3268);
                float _3274 = clamp(((_3268 & 2147483647u) == 0u) ? _3269 : max(_3269, _3269), 0.0f, 1.0f);
                uint _3278 = (_117 + 656u) >> 2u;
                float3 _3288 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_3278) << 2u)));
                float _3289 = _3288.x;
                float _3290 = _3288.y;
                float _3291 = _3288.z;
                uint _3294 = (_117 + 848u) >> 2u;
                float3 _3304 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_3294) << 2u)));
                float _3305 = _3304.x;
                float _3306 = _3304.y;
                float _3307 = _3304.z;
                uint _3310 = (_117 + 944u) >> 2u;
                float3 _3320 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_3310) << 2u)));
                float _3321 = _3320.x;
                float _3322 = _3320.y;
                float _3323 = _3320.z;
                uint _3326 = (_117 + 1952u) >> 2u;
                float3 _3336 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_3326) << 2u)));
                float _3340 = _3305 * _3274;
                float _3342 = abs(_3274);
                float _3345 = _3340;
                uint _3346 = asuint(_3345);
                float _3347 = _3306 * _3274;
                float _3351 = _3347;
                uint _3352 = asuint(_3351);
                float _3353 = _3307 * _3274;
                float _3357 = _3353;
                uint _3358 = asuint(_3357);
                float _3371 = (((_3346 | _3352) & 2147483647u) == 0u) ? asfloat(_3346 & _3352) : max(_3345, _3351);
                uint _3373 = asuint(_3371);
                float _3379 = (((_3373 | _3358) & 2147483647u) == 0u) ? asfloat(_3373 & _3358) : max(_3371, _3357);
                float _3380 = _3322 * _3379;
                float _3382 = abs(_3379);
                float _3385 = _3380;
                float _3386 = _3321 * _3379;
                float _3390 = _3386;
                float _3391 = _3323 * _3379;
                float _3395 = _3391;
                float _3396 = _3289 * _3379;
                float _3402 = _3290 * _3379;
                float _3408 = _3385 * _3385;
                float _3409 = _3291 * _3379;
                float _3415 = _3379 + _2142;
                float _3419 = sqrt(mad(_3395, _3395, mad(_3390, _3390, _3408)));
                float _3421 = (-0.0f) - _3336.x;
                float _3422 = _3419 * _3421;
                float _3423 = abs(_3419);
                float _3429 = (-0.0f) - _3336.y;
                float _3430 = _3419 * _3429;
                float _3436 = (-0.0f) - _3336.z;
                float _3437 = _3419 * _3436;
                _3443 = asuint(mad(_3322, _3274, _2115));
                _3444 = asuint(mad(_3321, _3274, _2109));
                _3445 = asuint(mad(_3323, _3274, _2121));
                _3446 = asuint(_3437);
                _3447 = asuint(_3419);
                _3448 = asuint(_3430);
                _3449 = asuint(_3422);
                _3450 = _3358;
                _3451 = _3352;
                _3452 = _3346;
                _3453 = asuint(_3415);
                _3454 = asuint(_3409);
                _3455 = asuint(_3396);
                _3456 = asuint(_3402);
                _3457 = asuint(_3274);
            }
            uint _3458 = 1756u + _260;
            uint _3786;
            uint _3787;
            uint _3788;
            uint _3789;
            uint _3790;
            uint _3791;
            uint _3792;
            uint _3793;
            uint _3794;
            uint _3795;
            uint _3796;
            uint _3797;
            uint _3798;
            if (asfloat(heap_ByteAddressBuffer(_249).Load(((((_3458 < _260) ? 1756u : _3458)) & 0xFFFFFFFCu))) > _1646)
            {
                float4 _3473 = asfloat(uint4(_739, _739, _739, heap_ByteAddressBuffer(_118).Load(((((_117 + 1968u) >> 2u) + 3u) << 2u))));
                float _3474 = _3473.w;
                uint _3476 = (_117 + 2624u) >> 2u;
                float2 _3483 = asfloat(heap_ByteAddressBuffer(_118).Load2(((_3476) << 2u)));
                float _3487 = clamp(mad(_1643, _3483.x, _3483.y), 0.0f, 1.0f);
                float _3488 = _3474 * _3487;
                float _3493 = _3488;
                uint _3556;
                uint _3557;
                if (0.0f < _3493)
                {
                    uint _3497 = (_117 + 2032u) >> 2u;
                    float3 _3507 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_3497) << 2u)));
                    float3 _3518 = asfloat(uint3(_739, _739, heap_ByteAddressBuffer(_118).Load(((((_117 + 2640u) >> 2u) + 2u) << 2u))));
                    float _3519 = _3518.z;
                    float4 _3537 = heap_Texture3D_float4(min(table_lists.Load((((((_96 + 768u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_61, float3(mad(_3519, _1645, _3507.x), mad(_3519, _1644, _3507.y), mad(_3519, _1646, _3507.z)), 0.0f);
                    float _3541 = (-0.5f) + _3537.x;
                    float _3542 = (-0.5f) + _3537.y;
                    float _3543 = _3541 * _3493;
                    float _3545 = abs(_3493);
                    float _3550 = _3542 * _3493;
                    _3556 = asuint(_3543);
                    _3557 = asuint(_3550);
                }
                else
                {
                    _3556 = 0u;
                    _3557 = 0u;
                }
                float _3558 = asfloat(_3556);
                float _3559 = _3558 + _1645;
                float _3561 = asfloat(_3557) + _1644;
                float _3562 = _3558 + _1646;
                uint _3565 = (_117 + 528u) >> 2u;
                float2 _3572 = asfloat(heap_ByteAddressBuffer(_118).Load2(((_3565) << 2u)));
                uint _3577 = (_117 + 544u) >> 2u;
                float2 _3584 = asfloat(heap_ByteAddressBuffer(_118).Load2(((_3577) << 2u)));
                uint _3602 = 56u + _202;
                float _3609 = 1.0f - _3584.y;
                float _3611 = 1.0000000116860974230803549289703e-07f + asfloat(uint4(_739, _739, _739, heap_ByteAddressBuffer(_118).Load(((((_117 + 2672u) >> 2u) + 3u) << 2u)))).w;
                float _3613 = (-0.0f) - _3572.y;
                float _3615 = 1.0f / _3611;
                float4 _3631 = heap_Texture2D_float4(min(table_lists.Load((((((_96 + 800u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_63, float2(mad(_3572.x, _3559, _3584.x), mad(_3561, _3613, _3609)), 0.0f);
                float _3634 = _3631.y;
                float _3635 = _3631.z;
                float _3638 = _3634 - asfloat(heap_ByteAddressBuffer(_118).Load((((_117 + 2864u)) & 0xFFFFFFFCu)));
                float _3639 = _3631.x - _3562;
                float _3641 = _3639 * _3615;
                float _3647 = clamp(_3641, 0.0f, 1.0f);
                uint _3650 = (_1646 < _3638) ? 0u : 1065353216u;
                float _3652 = _3647 * _3635;
                float _3657 = _3652;
                uint _3658 = (asfloat(heap_ByteAddressBuffer(_181).Load(((((_3602 < _202) ? 56u : _3602)) & 0xFFFFFFFCu))) < _1613) ? (((_3562 < _3634) && (0.0f < _3634)) ? 1065353216u : 0u) : _1596;
                uint _10518;
                uint _10519;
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
                if (0.0f < _3657)
                {
                    uint _3662 = (_117 + 624u) >> 2u;
                    float3 _3672 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_3662) << 2u)));
                    uint _3678 = (_117 + 720u) >> 2u;
                    float2 _3685 = asfloat(heap_ByteAddressBuffer(_118).Load2(((_3678) << 2u)));
                    float _3686 = _3685.x;
                    float _3687 = _3685.y;
                    uint _3690 = (_117 + 816u) >> 2u;
                    float3 _3700 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_3690) << 2u)));
                    float _3701 = _3700.x;
                    float _3702 = _3700.y;
                    float _3703 = _3700.z;
                    uint _3706 = (_117 + 912u) >> 2u;
                    float3 _3716 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_3706) << 2u)));
                    float _3720 = _3701 * _3657;
                    float _3722 = abs(_3657);
                    float _3725 = _3720;
                    uint _3726 = asuint(_3725);
                    float _3727 = _3702 * _3657;
                    float _3731 = _3727;
                    uint _3732 = asuint(_3731);
                    float _3733 = _3703 * _3657;
                    float _3737 = _3733;
                    uint _3738 = asuint(_3737);
                    float _3754 = (((_3726 | _3732) & 2147483647u) == 0u) ? asfloat(_3726 & _3732) : max(_3725, _3731);
                    uint _3756 = asuint(_3754);
                    float _3762 = (((_3756 | _3738) & 2147483647u) == 0u) ? asfloat(_3756 & _3738) : max(_3754, _3737);
                    float _3773 = _3686 * _3762;
                    float _3775 = abs(_3762);
                    float _3780 = _3687 * _3762;
                    _10518 = _3658;
                    _10519 = asuint(mad(_3716.y, _3657, asfloat(_3443)));
                    _10520 = asuint(mad(_3716.x, _3657, asfloat(_3444)));
                    _10521 = asuint(mad(_3716.z, _3657, asfloat(_3445)));
                    _10522 = _3738;
                    _10523 = _3650;
                    _10524 = _3732;
                    _10525 = _3726;
                    _10526 = asuint(_3780);
                    _10527 = asuint(_3773);
                    _10528 = asuint(_3762);
                    _10529 = asuint(mad(_3672.z, _3762, asfloat(_3454)));
                    _10530 = asuint(mad(_3672.x, _3762, asfloat(_3455)));
                    _10531 = asuint(mad(_3672.y, _3762, asfloat(_3456)));
                }
                else
                {
                    _10518 = _3658;
                    _10519 = _3443;
                    _10520 = _3444;
                    _10521 = _3445;
                    _10522 = 0u;
                    _10523 = _3650;
                    _10524 = 0u;
                    _10525 = 0u;
                    _10526 = 0u;
                    _10527 = 0u;
                    _10528 = 0u;
                    _10529 = _3454;
                    _10530 = _3455;
                    _10531 = _3456;
                }
                _1597 = _10518;
                _3786 = _10519;
                _3787 = _10520;
                _3788 = _10521;
                _3789 = _10522;
                _3790 = _10523;
                _3791 = _10524;
                _3792 = _10525;
                _3793 = _10526;
                _3794 = _10527;
                _3795 = _10528;
                _3796 = _10529;
                _3797 = _10530;
                _3798 = _10531;
            }
            else
            {
                _1597 = _1596;
                _3786 = _3443;
                _3787 = _3444;
                _3788 = _3445;
                _3789 = 0u;
                _3790 = 1065353216u;
                _3791 = 0u;
                _3792 = 0u;
                _3793 = 0u;
                _3794 = 0u;
                _3795 = 0u;
                _3796 = _3454;
                _3797 = _3455;
                _3798 = _3456;
            }
            float _3799 = asfloat(_3795);
            float _3801 = _3799 + asfloat(_3453);
            float _3802 = mad(_2057.y, _3799, _2154);
            uint _3805 = (_117 + 496u) >> 2u;
            float4 _3818 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_3805) << 2u)));
            float _3823 = _3818.w;
            uint _3825 = (_117 + 512u) >> 2u;
            float4 _3838 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_3825) << 2u)));
            float _3839 = _3838.x;
            float _3840 = _3838.y;
            float _3841 = _3838.z;
            float _3842 = _3838.w;
            float _3843 = _3842 * _3799;
            float _3848 = _3843;
            bool _3849 = 0.0f < _3801;
            float _3850 = 1.0f / _3801;
            float _3851 = _3849 ? _3850 : _3799;
            float _3852 = _3851 * _3802;
            float _3853 = abs(_3851);
            float _3858 = _3849 ? (_3852) : _3802;
            float _3859 = _3851 * _3801;
            float _3864 = _3849 ? (_3859) : 1.0f;
            uint _3865 = asuint(_3864);
            float _3866 = _3851 * _3848;
            float _3871 = _3849 ? (_3866) : _3848;
            float _3872 = asfloat(_3794);
            float _3873 = _3851 * _3872;
            float _3878 = _3849 ? (_3873) : _3872;
            float _3879 = asfloat(_3793);
            float _3880 = _3851 * _3879;
            float _3885 = _3849 ? (_3880) : _3879;
            float _3886 = asfloat(_3797);
            float _3887 = _3851 * _3886;
            float _3892 = _3849 ? (_3887) : _3886;
            float _3893 = asfloat(_3798);
            float _3894 = _3851 * _3893;
            float _3899 = _3849 ? (_3894) : _3893;
            float _3900 = asfloat(_3796);
            float _3901 = _3851 * _3900;
            float _3906 = _3849 ? (_3901) : _3900;
            float _3908 = clamp(mad(_3818.x, _1613, _3818.y), 0.0f, 1.0f);
            uint _4197;
            uint _4198;
            uint _4199;
            uint _4200;
            uint _4201;
            if (1.0f > _3908)
            {
                uint _10512;
                uint _10513;
                uint _10514;
                uint _10515;
                uint _10516;
                uint _10517;
                if (((0.0f < _3885) || (0.0f > _3885)) ? (!((0.0f < _3878) || (0.0f > _3878))) : true)
                {
                    _10512 = _3786;
                    _10513 = _3787;
                    _10514 = _3788;
                    _10515 = _3789;
                    _10516 = _3791;
                    _10517 = _3792;
                }
                else
                {
                    float _3918 = 1.0f / _3885;
                    uint _3921 = (_117 + 480u) >> 2u;
                    float4 _3929 = asfloat(uint4(_739, _739, heap_ByteAddressBuffer(_118).Load(((_3921 + 2u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_3921 + 3u) << 2u))));
                    float _3930 = _3929.z;
                    float _3931 = _3929.w;
                    float _3932 = _3930 * _1645;
                    float _3933 = abs(_3930);
                    float _3937 = _3932;
                    uint _3938 = asuint(_3818.z) * 3u;
                    float _3939 = _3930 * _1644;
                    float _3943 = _3939;
                    float _3945 = _3931 * _1646;
                    float _3950 = _3945;
                    float _3959 = _3839 * _3871;
                    float _3961 = abs(_3871);
                    float _3964 = _3959;
                    uint _3966 = ((uint((uint64_t(_3938) | (uint64_t(uint(int(_3938) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _3971 = _3938 + 1u;
                    float _3972 = _3823 + (-1.0f);
                    float _3974 = _3840 * _3871;
                    float _3978 = _3974;
                    float _3985 = _3841 * _3871;
                    float _3989 = _3985;
                    float _3991 = _3972 * _3964;
                    float _3992 = abs(_3972);
                    float _3993 = abs(_3964);
                    uint _3998 = ((uint((uint64_t(_3971) | (uint64_t(uint(int(_3971) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _4003 = _3938 + 2u;
                    float _4004 = _3972 * _3978;
                    float _4005 = abs(_3978);
                    float _4010 = (-0.0f) - (_3991);
                    float _4018 = _3972 * _3989;
                    float _4019 = abs(_3989);
                    float _4024 = _3823 * _3964;
                    float _4025 = abs(_3823);
                    uint _4030 = ((uint((uint64_t(_4003) | (uint64_t(uint(int(_4003) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _4035 = _3938 + 3u;
                    float _4036 = _3823 * _3978;
                    float _4041 = _3823 * _3989;
                    float _4051 = (-0.0f) - (_4024);
                    float _4054 = (-0.0f) - (_4004);
                    uint _4057 = ((uint((uint64_t(_4035) | (uint64_t(uint(int(_4035) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _4062 = _3938 + 4u;
                    float _4063 = (-0.0f) - (_4036);
                    float _4066 = (-0.0f) - (_4018);
                    float _4074 = (-0.0f) - (_4041);
                    uint _4077 = _3938 + 5u;
                    uint _4079 = ((uint((uint64_t(_4062) | (uint64_t(uint(int(_4062) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _4099 = ((uint((uint64_t(_4077) | (uint64_t(uint(int(_4077) >> int(31u))) << 32ull)) << 2ull) + 17976u) - 17960u) >> 2u;
                    uint _4120 = min(table_lists.Load((((((_96 + 1376u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                    float4 _4125 = heap_Texture3D_float4(_4120).SampleLevel(_62, float3(mad(asfloat(_74[(_3966 > 69u) ? 69u : _3966]), _3871, mad(_3937, 4.0f, _4051)), mad(asfloat(_74[(_3998 > 69u) ? 69u : _3998]), _3871, mad(_3943, 4.0f, _4063)), mad(asfloat(_74[(_4030 > 69u) ? 69u : _4030]), _3871, mad(_3950, 4.0f, _4074))), 0.0f);
                    float _4127 = _4125.x;
                    float _4131 = heap_Texture3D_float4(_4120).SampleLevel(_62, float3(mad(asfloat(_74[(_4057 > 69u) ? 69u : _4057]), _3871, mad(_3937, 4.0f, _4010)), mad(asfloat(_74[(_4079 > 69u) ? 69u : _4079]), _3871, mad(_3943, 4.0f, _4054)), mad(asfloat(_74[(_4099 > 69u) ? 69u : _4099]), _3871, mad(_3950, 4.0f, _4066))), 0.0f).x - _4127;
                    float _4132 = _4127 - _3878;
                    float _4133 = mad(_3823, _4131, _4132);
                    float _4134 = _4133 * _3918;
                    float _4140 = clamp(_4134, 0.0f, 1.0f);
                    float _4141 = _4140 * _4140;
                    float _4142 = (-2.0f) * _4140;
                    float _4143 = _4142 + 3.0f;
                    float _4145 = _4141 * _4143;
                    float _4151 = (-0.0f) - _4141;
                    float _4153 = mad(mad(_4151, _4143, 1.0f), _3908, _4145);
                    float _4154 = asfloat(_3792);
                    float _4155 = _4153 * _4154;
                    float _4156 = abs(_4153);
                    float _4162 = asfloat(_3791);
                    float _4163 = _4153 * _4162;
                    float _4169 = asfloat(_3789);
                    float _4170 = _4153 * _4169;
                    float _4176 = asfloat(_3787);
                    float _4177 = _4153 * _4176;
                    float _4183 = asfloat(_3786);
                    float _4184 = _4153 * _4183;
                    float _4190 = asfloat(_3788);
                    float _4191 = _4153 * _4190;
                    _10512 = asuint(_4184);
                    _10513 = asuint(_4177);
                    _10514 = asuint(_4191);
                    _10515 = asuint(_4170);
                    _10516 = asuint(_4163);
                    _10517 = asuint(_4155);
                }
                _4197 = _10512;
                _4198 = _10513;
                _4199 = _10514;
                _4200 = _10515;
                _4201 = _10516;
                _1610 = _10517;
            }
            else
            {
                _4197 = _3786;
                _4198 = _3787;
                _4199 = _3788;
                _4200 = _3789;
                _4201 = _3791;
                _1610 = _3792;
            }
            float _4202 = _670 + _1645;
            float _4203 = _671 + _1644;
            float _4204 = _672 + _1646;
            uint _4214 = table_lists.Load((((((_95 + 608u) >> 5u) << 2u)) & 0xFFFFFFFCu));
            bool _4215 = int(_4214) < int(0u);
            uint _4218 = _4215 ? (_4214 << 4u) : 0u;
            uint _4219 = min((_4215 ? 606783u : _4214), 999999u);
            uint _4223 = (_4218 + 528u) >> 2u;
            float4 _4236 = asfloat(heap_ByteAddressBuffer(_4219).Load4(((_4223) << 2u)));
            float _4237 = _4236.x;
            uint _4242 = (_4218 + 544u) >> 2u;
            float4 _4255 = asfloat(heap_ByteAddressBuffer(_4219).Load4(((_4242) << 2u)));
            float _4256 = _4255.x;
            uint _4262 = (_4218 + 560u) >> 2u;
            float4 _4275 = asfloat(heap_ByteAddressBuffer(_4219).Load4(((_4262) << 2u)));
            float _4276 = _4275.x;
            float _4280 = _4237 * _4202;
            float _4282 = abs(_4202);
            float _4286 = _4256 * _4202;
            float _4291 = _4276 * _4202;
            float _4302 = _4236.w + mad(_4236.z, _4204, mad(_4236.y, _4203, _4280));
            float _4303 = _4255.w + mad(_4255.z, _4204, mad(_4255.y, _4203, _4286));
            float _4304 = _4275.w + mad(_4275.z, _4204, mad(_4275.y, _4203, _4291));
            float _4305 = mad(_4302, 2.0f, -1.0f);
            float _4307 = mad(_4303, 2.0f, -1.0f);
            uint _4313 = 2147483647u & asuint(_4307);
            uint _4314 = 2147483647u & asuint(_4305);
            uint _4354;
            uint _4355;
            uint _4356;
            uint _4357;
            if ((abs(_4307) > 1.0f) || (abs(_4305) > 1.0f))
            {
                _4354 = 1065353216u;
                _4355 = 0u;
                _4356 = 0u;
                _4357 = 0u;
            }
            else
            {
                float4 _4329 = heap_Texture2D_float4(min(table_lists.Load((((((_96 + 2048u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_58, float2(_4302, _4303), 1.0f);
                float _4346 = (-0.89999997615814208984375f) + ((((_4314 | _4313) & 2147483647u) == 0u) ? asfloat(_4314 & _4313) : max(asfloat(_4314), asfloat(_4313)));
                float _4348 = 10.0f * _4346;
                _4354 = asuint(clamp(_4348, 0.0f, 1.0f));
                _4355 = asuint(_4329.x);
                _4356 = asuint(_4329.y);
                _4357 = asuint(_4329.z);
            }
            float _4360 = (-0.0f) - asfloat(_4355);
            float _4361 = mad(asfloat(_4356), _4304, _4360);
            float _4366 = ((asuint(_4361) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4361);
            uint _4370 = _4357 | asuint(_4366);
            float _4374 = ((_4370 & 2147483647u) == 0u) ? asfloat(_4370) : min(asfloat(_4357), _4366);
            float _4375 = (-1.44269502162933349609375f) * _4374;
            uint _4380 = (_117 + 1088u) >> 2u;
            float3 _4388 = asfloat(uint3(_739, heap_ByteAddressBuffer(_118).Load(((_4380 + 1u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_4380 + 2u) << 2u))));
            uint _4393 = (_117 + 2960u) >> 2u;
            float4 _4401 = asfloat(uint4(_739, _739, heap_ByteAddressBuffer(_118).Load(((_4393 + 2u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_4393 + 3u) << 2u))));
            float _4415 = _4388.y + exp2(_4375);
            float _4418 = clamp(mad(_1613, _4401.z, _4401.w), 0.0f, 1.0f);
            bool _4419 = asuint(asfloat(uint4(_739, _739, _739, heap_ByteAddressBuffer(_4219).Load(((((_4218 + 48u) >> 2u) + 3u) << 2u)))).w) == 0u;
            float _4424 = clamp(((asuint(_4415) & 2147483647u) == 0u) ? _4415 : max(_4415, _4415), 0.0f, 1.0f);
            float _4425 = 1.0f - _4415;
            float _4426 = clamp(_4425, 0.0f, 1.0f);
            float _4427 = _4418 * _3864;
            float _4429 = abs(_3864);
            float _4432 = _4427;
            uint _4433 = asuint(_4432);
            float _4434 = _4388.z - _4424;
            float _4435 = asfloat(_4354);
            float _4436 = _4426 * _4435;
            float _4442 = mad(_4434, _4435, _4424);
            uint _5968;
            uint _5969;
            uint _5970;
            uint _5971;
            uint _5972;
            uint _5973;
            if (_4419)
            {
                _5968 = 1065353216u;
                _5969 = 1065353216u;
                _5970 = 1065353216u;
                _5971 = _4433;
                _5972 = _4433;
                _5973 = _4433;
            }
            else
            {
                uint _10474;
                uint _10479;
                uint _10484;
                uint _10489;
                uint _10494;
                uint _10499;
                if (_1269 > _1636)
                {
                    float _4444 = (-16.0f) + _1613;
                    float _4446 = 0.071428574621677398681640625f * _4444;
                    uint _4458 = table_lists.Load(((min(((_95 >> 5u) << 2u), 2147483584u)) & 0xFFFFFFFCu));
                    bool _4459 = int(_4458) < int(0u);
                    uint _4462 = min((_4459 ? 606783u : _4458), 999999u);
                    uint _4473;
                    if (!_4459)
                    {
                        uint _4466 = min(_4458, 2097151u);
                        _4473 = view_shifts.Load(((_4466) << 2u));
                    }
                    else
                    {
                        _4473 = _4458 << 4u;
                    }
                    uint _4474 = 272u + _4473;
                    uint _4478 = ((_4474 < _4473) ? 272u : _4474) >> 2u;
                    float3 _4488 = asfloat(heap_ByteAddressBuffer(_4462).Load3(((_4478) << 2u)));
                    uint _4501 = asuint(asfloat(uint2(_739, heap_ByteAddressBuffer(_4219).Load(((((_4218 + 448u) >> 2u) + 1u) << 2u)))).y);
                    float3 _4509 = asfloat(uint3(_739, _739, heap_ByteAddressBuffer(_4219).Load(((((_4218 + 368u) >> 2u) + 2u) << 2u))));
                    float _4510 = _4509.z;
                    float _4511 = (-0.0f) - _4488.y;
                    float _4512 = _1174 * _4511;
                    bool _4517 = _4501 != 0u;
                    float _4518 = _4510 + _4510;
                    float _4519 = (-0.0f) - _4488.x;
                    float _4522 = 0.5f - _4518;
                    float _4523 = (-0.0f) - _4488.z;
                    float _4524 = mad(_1184, _4523, mad(_1179, _4519, _4512));
                    uint _4525 = _4218 >> 2u;
                    float3 _4535 = asfloat(heap_ByteAddressBuffer(_4219).Load3(((_4525) << 2u)));
                    float _4536 = _4535.x;
                    float _4537 = _4535.y;
                    float _4538 = _4535.z;
                    uint _4540 = (_4218 + 16u) >> 2u;
                    float3 _4550 = asfloat(heap_ByteAddressBuffer(_4219).Load3(((_4540) << 2u)));
                    float _4551 = _4550.x;
                    float _4552 = _4550.y;
                    float _4553 = _4550.z;
                    uint _4555 = (_4218 + 32u) >> 2u;
                    float3 _4565 = asfloat(heap_ByteAddressBuffer(_4219).Load3(((_4555) << 2u)));
                    float _4566 = _4565.x;
                    float _4567 = _4565.y;
                    float _4568 = _4565.z;
                    float _4569 = _4524 * _4524;
                    float _4575 = _1282 + (-2.0f);
                    float _4576 = (-0.0f) - mad(mad(_4569, -0.698131024837493896484375f, -0.872663974761962890625f), _4524, 1.57079637050628662109375f);
                    float _4577 = 0.3183098733425140380859375f * _4576;
                    float _4581 = (_4577) + 1.0f;
                    float _4582 = clamp(_4581, 0.0f, 1.0f);
                    float _4583 = _4536 * _4202;
                    float _4584 = abs(_4536);
                    float _4588 = _4537 * _4202;
                    float _4589 = abs(_4537);
                    float _4593 = _4538 * _4202;
                    float _4594 = abs(_4538);
                    uint _4604 = (_4218 + 144u) >> 2u;
                    float3 _4614 = asfloat(heap_ByteAddressBuffer(_4219).Load3(((_4604) << 2u)));
                    float _4615 = _4614.x;
                    float _4616 = _4614.y;
                    float _4617 = _4614.z;
                    uint _4619 = (_4218 + 160u) >> 2u;
                    float3 _4629 = asfloat(heap_ByteAddressBuffer(_4219).Load3(((_4619) << 2u)));
                    float _4630 = _4629.x;
                    float _4631 = _4629.y;
                    float _4632 = _4629.z;
                    uint _4634 = (_4218 + 176u) >> 2u;
                    float3 _4644 = asfloat(heap_ByteAddressBuffer(_4219).Load3(((_4634) << 2u)));
                    float _4645 = _4644.x;
                    float _4646 = _4644.y;
                    float _4647 = _4644.z;
                    uint _4649 = (_4218 + 192u) >> 2u;
                    float3 _4659 = asfloat(heap_ByteAddressBuffer(_4219).Load3(((_4649) << 2u)));
                    float _4660 = _4659.x;
                    float _4661 = _4659.y;
                    float _4662 = _4659.z;
                    uint _4665 = (_4218 + 208u) >> 2u;
                    float3 _4675 = asfloat(heap_ByteAddressBuffer(_4219).Load3(((_4665) << 2u)));
                    float _4676 = _4675.x;
                    uint _4677 = asuint(_4676);
                    float _4678 = _4675.y;
                    uint _4679 = asuint(_4678);
                    float _4680 = _4675.z;
                    uint _4681 = asuint(_4680);
                    uint _4683 = (_4218 + 224u) >> 2u;
                    float3 _4693 = asfloat(heap_ByteAddressBuffer(_4219).Load3(((_4683) << 2u)));
                    float _4694 = _4693.x;
                    float _4695 = _4693.y;
                    float _4696 = _4693.z;
                    uint _4699 = (_4218 + 240u) >> 2u;
                    float3 _4709 = asfloat(heap_ByteAddressBuffer(_4219).Load3(((_4699) << 2u)));
                    float _4710 = _4709.x;
                    float _4711 = _4709.y;
                    float _4712 = _4709.z;
                    uint _4714 = (_4218 + 256u) >> 2u;
                    float3 _4724 = asfloat(heap_ByteAddressBuffer(_4219).Load3(((_4714) << 2u)));
                    float _4725 = _4724.x;
                    float _4726 = _4724.y;
                    float _4727 = _4724.z;
                    float _4728 = (-0.0f) - _4582;
                    float _4730 = mad(_4566, _4204, mad(_4551, _4203, _4583));
                    float _4731 = mad(_4567, _4204, mad(_4552, _4203, _4588));
                    float _4732 = mad(_4568, _4204, mad(_4553, _4203, _4593));
                    float _4734 = round(mad(mad(_4728, _4575, -1.0f), clamp(_4446, 0.0f, 1.0f), mad(_4582, _4575, 2.0f)));
                    uint _4735 = asuint(_4734);
                    float _4742 = (((1065353216u | _4735) & 2147483647u) == 0u) ? asfloat(1065353216u & _4735) : max(1.0f, _4734);
                    float _4744 = mad(_4615, _4730, _4676);
                    float _4746 = mad(_4616, _4731, _4678);
                    float _4748 = mad(_4617, _4732, _4680);
                    float _4750 = abs(_4744);
                    float _4751 = abs(_4746);
                    uint _4753 = asuint(_4750);
                    uint _4754 = asuint(_4751);
                    float _4760 = (((_4753 | _4754) & 2147483647u) == 0u) ? asfloat(_4753 & _4754) : max(_4750, _4751);
                    uint _4761 = asuint(_4760);
                    uint _4784;
                    if (_4501 == 0u)
                    {
                        _4784 = _4761;
                    }
                    else
                    {
                        float _4762 = (-0.5f) + _4748;
                        float _4764 = (-0.4000000059604644775390625f) + abs(_4762);
                        float _4770 = ((asuint(_4764) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4764);
                        float _4771 = 5.000000476837158203125f * _4770;
                        float _4774 = _4771;
                        uint _4775 = asuint(_4774);
                        _4784 = asuint((((_4775 | _4761) & 2147483647u) == 0u) ? asfloat(_4775 & _4761) : max(_4774, _4760));
                    }
                    uint _4798;
                    if (_4522 > asfloat(_4784))
                    {
                        uint _4787 = 1324u + _260;
                        _4798 = (heap_ByteAddressBuffer(_249).Load(((((_4787 < _260) ? 1324u : _4787)) & 0xFFFFFFFCu)) == 1065353216u) ? 9u : 8u;
                    }
                    else
                    {
                        _4798 = 8u;
                    }
                    float _4799 = mad(_4630, _4730, _4694);
                    float _4801 = mad(_4631, _4731, _4695);
                    float _4803 = mad(_4632, _4732, _4696);
                    float _4805 = abs(_4799);
                    float _4806 = abs(_4801);
                    uint _4808 = asuint(_4805);
                    uint _4809 = asuint(_4806);
                    float _4815 = (((_4808 | _4809) & 2147483647u) == 0u) ? asfloat(_4808 & _4809) : max(_4805, _4806);
                    uint _4816 = asuint(_4815);
                    uint _4837;
                    if (_4517)
                    {
                        float _4817 = (-0.5f) + _4803;
                        float _4819 = (-0.4000000059604644775390625f) + abs(_4817);
                        float _4824 = ((asuint(_4819) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4819);
                        float _4825 = 5.000000476837158203125f * _4824;
                        float _4827 = _4825;
                        uint _4828 = asuint(_4827);
                        _4837 = asuint((((_4828 | _4816) & 2147483647u) == 0u) ? asfloat(_4828 & _4816) : max(_4827, _4815));
                    }
                    else
                    {
                        _4837 = _4816;
                    }
                    uint _4841 = (_4522 > asfloat(_4837)) ? (2u | _4798) : _4798;
                    float _4842 = mad(_4645, _4730, _4710);
                    float _4844 = mad(_4646, _4731, _4711);
                    float _4846 = mad(_4647, _4732, _4712);
                    float _4848 = abs(_4842);
                    float _4849 = abs(_4844);
                    uint _4851 = asuint(_4848);
                    uint _4852 = asuint(_4849);
                    float _4858 = (((_4851 | _4852) & 2147483647u) == 0u) ? asfloat(_4851 & _4852) : max(_4848, _4849);
                    uint _4859 = asuint(_4858);
                    uint _4880;
                    if (_4517)
                    {
                        float _4860 = (-0.5f) + _4846;
                        float _4862 = (-0.4000000059604644775390625f) + abs(_4860);
                        float _4867 = ((asuint(_4862) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4862);
                        float _4868 = 5.000000476837158203125f * _4867;
                        float _4870 = _4868;
                        uint _4871 = asuint(_4870);
                        _4880 = asuint((((_4871 | _4859) & 2147483647u) == 0u) ? asfloat(_4871 & _4859) : max(_4870, _4858));
                    }
                    else
                    {
                        _4880 = _4859;
                    }
                    float _4885 = mad(_4661, _4731, _4726);
                    float _4887 = mad(_4660, _4730, _4725);
                    float _4889 = mad(_4662, _4732, _4727);
                    float _4891 = abs(_4887);
                    float _4892 = abs(_4885);
                    uint _4894 = asuint(_4891);
                    uint _4895 = asuint(_4892);
                    float _4901 = (((_4894 | _4895) & 2147483647u) == 0u) ? asfloat(_4894 & _4895) : max(_4891, _4892);
                    uint _4902 = asuint(_4901);
                    uint _4923;
                    if (_4517)
                    {
                        float _4903 = (-0.5f) + _4889;
                        float _4905 = (-0.4000000059604644775390625f) + abs(_4903);
                        float _4910 = ((asuint(_4905) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _4905);
                        float _4911 = 5.000000476837158203125f * _4910;
                        float _4913 = _4911;
                        uint _4914 = asuint(_4913);
                        _4923 = asuint((((_4914 | _4902) & 2147483647u) == 0u) ? asfloat(_4914 & _4902) : max(_4913, _4901));
                    }
                    else
                    {
                        _4923 = _4902;
                    }
                    uint _4924 = firstbitlow((_4522 > asfloat(_4880)) ? (4u | _4841) : _4841);
                    bool _4925 = 1u == _4924;
                    bool _4926 = 2u == _4924;
                    bool _4927 = 3u == _4924;
                    float _4932 = 0.5f + float(int(_4924));
                    uint _4935 = _4926 ? asuint(_4846) : (_4925 ? asuint(_4803) : asuint(_4748));
                    uint _4937 = _4927 ? asuint(_4887) : (_4926 ? asuint(_4842) : (_4925 ? asuint(_4799) : asuint(_4744)));
                    uint _4938 = _4927 ? asuint(_4889) : _4935;
                    float _4940 = _4932 + asfloat(_4927 ? asuint(_4885) : (_4926 ? asuint(_4844) : (_4925 ? asuint(_4801) : asuint(_4746))));
                    float _4942 = 0.5f + asfloat(_4937);
                    uint _4943 = asuint(_4942);
                    float _4944 = 0.25f * _4940;
                    float _4946 = _4944;
                    uint _4947 = asuint(_4946);
                    bool _4948 = 1.0f < _4742;
                    uint _5832;
                    uint _5833;
                    uint _5834;
                    uint _5835;
                    uint _5836;
                    uint _5837;
                    uint _5838;
                    uint _5839;
                    uint _5840;
                    uint _5841;
                    uint _5842;
                    uint _5843;
                    if (_4948)
                    {
                        float _4949 = _1634 + _1613;
                        float _4953 = 1.0f / _4742;
                        float _4956 = _670 + mad(_1613, _551, _755);
                        float _4958 = _671 + mad(_1613, _552, _764);
                        float _4959 = _670 + mad(_4949, _551, _755);
                        float _4960 = _671 + mad(_4949, _552, _764);
                        float _4961 = _672 + mad(_4949, _553, _775);
                        float _4962 = _672 + mad(_1613, _553, _775);
                        float _4963 = _1128 * _4953;
                        float _4965 = abs(_4953);
                        float _4968 = _4963;
                        float _4969 = _4536 * _4956;
                        float _4970 = abs(_4956);
                        float _4974 = _4537 * _4956;
                        float _4978 = _4538 * _4956;
                        float _4982 = _4536 * _4959;
                        float _4983 = abs(_4959);
                        float _4987 = _4537 * _4959;
                        float _4991 = _4538 * _4959;
                        float _5001 = mad(_4566, _4962, mad(_4551, _4958, _4969));
                        float _5002 = mad(_4567, _4962, mad(_4552, _4958, _4974));
                        float _5005 = mad(_4568, _4962, mad(_4553, _4958, _4978));
                        float _5007 = (-1.0f) + _1128;
                        float _5008 = mad(_4567, _4961, mad(_4552, _4960, _4987)) - _5002;
                        uint _5009 = asuint(_5008);
                        float _5010 = mad(_4566, _4961, mad(_4551, _4960, _4982)) - _5001;
                        uint _5011 = asuint(_5010);
                        float _5012 = mad(_4568, _4961, mad(_4553, _4960, _4991)) - _5005;
                        uint _5013 = asuint(_5012);
                        float _5014 = _5007 + _4742;
                        float _5015 = mad(_4968, _5008, _5002);
                        uint _5016 = asuint(_5015);
                        float _5017 = mad(_4968, _5010, _5001);
                        float _5018 = _5014 * _4953;
                        float _5022 = _5018;
                        float _5023 = mad(_4968, _5012, _5005);
                        float _5024 = mad(_4615, _5017, _4676);
                        float _5026 = mad(_4616, _5015, _4678);
                        float _5028 = mad(_5022, _5010, _5001);
                        float _5029 = mad(_5022, _5008, _5002);
                        float _5030 = mad(_5022, _5012, _5005);
                        float _5031 = mad(_4617, _5023, _4680);
                        float _5033 = abs(_5024);
                        float _5034 = abs(_5026);
                        uint _5036 = asuint(_5033);
                        uint _5037 = asuint(_5034);
                        float _5043 = (((_5036 | _5037) & 2147483647u) == 0u) ? asfloat(_5036 & _5037) : max(_5033, _5034);
                        uint _5044 = asuint(_5043);
                        uint _5065;
                        if (_4517)
                        {
                            float _5045 = (-0.5f) + _5031;
                            float _5047 = (-0.4000000059604644775390625f) + abs(_5045);
                            float _5052 = ((asuint(_5047) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5047);
                            float _5053 = 5.000000476837158203125f * _5052;
                            float _5055 = _5053;
                            uint _5056 = asuint(_5055);
                            _5065 = asuint((((_5056 | _5044) & 2147483647u) == 0u) ? asfloat(_5056 & _5044) : max(_5055, _5043));
                        }
                        else
                        {
                            _5065 = _5044;
                        }
                        uint _5086;
                        if (_4522 > asfloat(_5065))
                        {
                            uint _5075;
                            if (_252)
                            {
                                uint _5068 = min(_245, 2097151u);
                                _5075 = view_shifts.Load(((_5068) << 2u));
                            }
                            else
                            {
                                _5075 = _248;
                            }
                            uint _5076 = 1324u + _5075;
                            _5086 = (heap_ByteAddressBuffer(_249).Load(((((_5076 < _5075) ? 1324u : _5076)) & 0xFFFFFFFCu)) == 1065353216u) ? 9u : 8u;
                        }
                        else
                        {
                            _5086 = 8u;
                        }
                        float _5087 = mad(_4630, _5017, _4694);
                        float _5089 = mad(_4631, _5015, _4695);
                        float _5091 = mad(_4632, _5023, _4696);
                        float _5093 = abs(_5087);
                        float _5094 = abs(_5089);
                        uint _5096 = asuint(_5093);
                        uint _5097 = asuint(_5094);
                        float _5103 = (((_5096 | _5097) & 2147483647u) == 0u) ? asfloat(_5096 & _5097) : max(_5093, _5094);
                        uint _5104 = asuint(_5103);
                        uint _5125;
                        if (_4517)
                        {
                            float _5105 = (-0.5f) + _5091;
                            float _5107 = (-0.4000000059604644775390625f) + abs(_5105);
                            float _5112 = ((asuint(_5107) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5107);
                            float _5113 = 5.000000476837158203125f * _5112;
                            float _5115 = _5113;
                            uint _5116 = asuint(_5115);
                            _5125 = asuint((((_5116 | _5104) & 2147483647u) == 0u) ? asfloat(_5116 & _5104) : max(_5115, _5103));
                        }
                        else
                        {
                            _5125 = _5104;
                        }
                        uint _5129 = (_4522 > asfloat(_5125)) ? (2u | _5086) : _5086;
                        float _5130 = mad(_4645, _5017, _4710);
                        float _5132 = mad(_4646, _5015, _4711);
                        float _5134 = mad(_4647, _5023, _4712);
                        float _5136 = abs(_5130);
                        float _5137 = abs(_5132);
                        uint _5139 = asuint(_5136);
                        uint _5140 = asuint(_5137);
                        float _5146 = (((_5139 | _5140) & 2147483647u) == 0u) ? asfloat(_5139 & _5140) : max(_5136, _5137);
                        uint _5147 = asuint(_5146);
                        uint _5168;
                        if (_4517)
                        {
                            float _5148 = (-0.5f) + _5134;
                            float _5150 = (-0.4000000059604644775390625f) + abs(_5148);
                            float _5155 = ((asuint(_5150) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5150);
                            float _5156 = 5.000000476837158203125f * _5155;
                            float _5158 = _5156;
                            uint _5159 = asuint(_5158);
                            _5168 = asuint((((_5159 | _5147) & 2147483647u) == 0u) ? asfloat(_5159 & _5147) : max(_5158, _5146));
                        }
                        else
                        {
                            _5168 = _5147;
                        }
                        float _5173 = mad(_4660, _5017, _4725);
                        float _5175 = mad(_4661, _5015, _4726);
                        float _5177 = mad(_4662, _5023, _4727);
                        float _5179 = abs(_5173);
                        float _5180 = abs(_5175);
                        uint _5182 = asuint(_5179);
                        uint _5183 = asuint(_5180);
                        float _5189 = (((_5182 | _5183) & 2147483647u) == 0u) ? asfloat(_5182 & _5183) : max(_5179, _5180);
                        uint _5190 = asuint(_5189);
                        uint _5211;
                        if (_4517)
                        {
                            float _5191 = (-0.5f) + _5177;
                            float _5193 = (-0.4000000059604644775390625f) + abs(_5191);
                            float _5198 = ((asuint(_5193) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5193);
                            float _5199 = 5.000000476837158203125f * _5198;
                            float _5201 = _5199;
                            uint _5202 = asuint(_5201);
                            _5211 = asuint((((_5202 | _5190) & 2147483647u) == 0u) ? asfloat(_5202 & _5190) : max(_5201, _5189));
                        }
                        else
                        {
                            _5211 = _5190;
                        }
                        uint _5212 = firstbitlow((_4522 > asfloat(_5168)) ? (4u | _5129) : _5129);
                        bool _5213 = 1u == _5212;
                        bool _5214 = 2u == _5212;
                        bool _5215 = 3u == _5212;
                        float _5222 = 0.5f + float(int(_5212));
                        float _5226 = mad(_4615, _5028, _4676);
                        float _5228 = mad(_4616, _5029, _4678);
                        float _5231 = _5222 + asfloat(_5215 ? asuint(_5175) : (_5214 ? asuint(_5132) : (_5213 ? asuint(_5089) : asuint(_5026))));
                        float _5233 = mad(_4617, _5030, _4680);
                        float _5236 = 0.5f + asfloat(_5215 ? asuint(_5173) : (_5214 ? asuint(_5130) : (_5213 ? asuint(_5087) : asuint(_5024))));
                        float _5237 = abs(_5226);
                        float _5238 = abs(_5228);
                        uint _5240 = asuint(_5237);
                        uint _5241 = asuint(_5238);
                        float _5247 = (((_5240 | _5241) & 2147483647u) == 0u) ? asfloat(_5240 & _5241) : max(_5237, _5238);
                        uint _5248 = asuint(_5247);
                        float _5249 = 0.25f * _5231;
                        float _5251 = _5249;
                        uint _5272;
                        if (_4517)
                        {
                            float _5252 = (-0.5f) + _5233;
                            float _5254 = (-0.4000000059604644775390625f) + abs(_5252);
                            float _5259 = ((asuint(_5254) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5254);
                            float _5260 = 5.000000476837158203125f * _5259;
                            float _5262 = _5260;
                            uint _5263 = asuint(_5262);
                            _5272 = asuint((((_5263 | _5248) & 2147483647u) == 0u) ? asfloat(_5263 & _5248) : max(_5262, _5247));
                        }
                        else
                        {
                            _5272 = _5248;
                        }
                        uint _5293;
                        if (_4522 > asfloat(_5272))
                        {
                            uint _5282;
                            if (_252)
                            {
                                uint _5275 = min(_245, 2097151u);
                                _5282 = view_shifts.Load(((_5275) << 2u));
                            }
                            else
                            {
                                _5282 = _248;
                            }
                            uint _5283 = 1324u + _5282;
                            _5293 = (heap_ByteAddressBuffer(_249).Load(((((_5283 < _5282) ? 1324u : _5283)) & 0xFFFFFFFCu)) == 1065353216u) ? 9u : 8u;
                        }
                        else
                        {
                            _5293 = 8u;
                        }
                        float _5294 = mad(_4630, _5028, _4694);
                        float _5296 = mad(_4631, _5029, _4695);
                        float _5298 = mad(_4632, _5030, _4696);
                        float _5300 = abs(_5294);
                        float _5301 = abs(_5296);
                        uint _5303 = asuint(_5300);
                        uint _5304 = asuint(_5301);
                        float _5310 = (((_5303 | _5304) & 2147483647u) == 0u) ? asfloat(_5303 & _5304) : max(_5300, _5301);
                        uint _5311 = asuint(_5310);
                        uint _5332;
                        if (_4517)
                        {
                            float _5312 = (-0.5f) + _5298;
                            float _5314 = (-0.4000000059604644775390625f) + abs(_5312);
                            float _5319 = ((asuint(_5314) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5314);
                            float _5320 = 5.000000476837158203125f * _5319;
                            float _5322 = _5320;
                            uint _5323 = asuint(_5322);
                            _5332 = asuint((((_5323 | _5311) & 2147483647u) == 0u) ? asfloat(_5323 & _5311) : max(_5322, _5310));
                        }
                        else
                        {
                            _5332 = _5311;
                        }
                        uint _5336 = (_4522 > asfloat(_5332)) ? (2u | _5293) : _5293;
                        float _5337 = mad(_4645, _5028, _4710);
                        float _5339 = mad(_4646, _5029, _4711);
                        float _5341 = mad(_4647, _5030, _4712);
                        float _5343 = abs(_5337);
                        float _5344 = abs(_5339);
                        uint _5346 = asuint(_5343);
                        uint _5347 = asuint(_5344);
                        float _5353 = (((_5346 | _5347) & 2147483647u) == 0u) ? asfloat(_5346 & _5347) : max(_5343, _5344);
                        uint _5354 = asuint(_5353);
                        uint _5375;
                        if (_4517)
                        {
                            float _5355 = (-0.5f) + _5341;
                            float _5357 = (-0.4000000059604644775390625f) + abs(_5355);
                            float _5362 = ((asuint(_5357) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5357);
                            float _5363 = 5.000000476837158203125f * _5362;
                            float _5365 = _5363;
                            uint _5366 = asuint(_5365);
                            _5375 = asuint((((_5366 | _5354) & 2147483647u) == 0u) ? asfloat(_5366 & _5354) : max(_5365, _5353));
                        }
                        else
                        {
                            _5375 = _5354;
                        }
                        float _5379 = asfloat(_5215 ? asuint(_5177) : (_5214 ? asuint(_5134) : (_5213 ? asuint(_5091) : asuint(_5031))));
                        bool _5380 = 1.0f < _5379;
                        bool _5382 = 0.0f > _5379;
                        uint _5383 = firstbitlow((_4522 > asfloat(_5375)) ? (4u | _5336) : _5336);
                        bool _5384 = 1u == _5383;
                        bool _5385 = 2u == _5383;
                        bool _5386 = 3u == _5383;
                        float _5397 = 0.5f + float(int(_5383));
                        uint _5402 = _5386 ? asuint(mad(_4660, _5028, _4725)) : (_5385 ? asuint(_5337) : (_5384 ? asuint(_5294) : asuint(_5226)));
                        float _5404 = _5397 + asfloat(_5386 ? asuint(mad(_4661, _5029, _4726)) : (_5385 ? asuint(_5339) : (_5384 ? asuint(_5296) : asuint(_5228))));
                        uint _5405 = _5386 ? asuint(mad(_4662, _5030, _4727)) : (_5385 ? asuint(_5341) : (_5384 ? asuint(_5298) : asuint(_5233)));
                        float _5407 = 0.5f + asfloat(_5402);
                        float _5408 = 0.25f * _5404;
                        float _5410 = _5408;
                        bool _5412 = _5382 ? false : (!_5380);
                        uint _10500;
                        uint _10501;
                        uint _10502;
                        uint _10503;
                        uint _10504;
                        uint _10505;
                        uint _10506;
                        uint _10507;
                        uint _10508;
                        uint _10509;
                        uint _10510;
                        uint _10511;
                        if (4294967295u == (_5412 ? (((abs(asfloat(_5412 ? (_5215 ? _5211 : (_5412 ? (_5214 ? _5168 : (_5412 ? (_5213 ? _5125 : _5065) : _5402)) : _5402)) : _5402)) <= 0.5f) && (_5382 ? false : (_5380 ? false : true))) ? 4294967295u : 0u) : 0u))
                        {
                            uint _5470;
                            uint _5471;
                            uint _5472;
                            if (heap_Texture2D_float4(min(table_lists.Load((((((_96 + 1600u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_64, float2(_4942, _4946), 0.0f).x < asfloat(_4938))
                            {
                                float4 _5462 = heap_Texture2D_float4(min(table_lists.Load((((((_96 + 1344u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_58, float2(_4942, _4946), 0.0f);
                                _5470 = asuint(_5462.x);
                                _5471 = asuint(_5462.y);
                                _5472 = asuint(_5462.z);
                            }
                            else
                            {
                                _5470 = 1065353216u;
                                _5471 = 1065353216u;
                                _5472 = 1065353216u;
                            }
                            float _5473 = (-1.0f) + _4742;
                            bool _5475 = 1.0f < _5473;
                            uint _5485 = min(table_lists.Load((((((_96 + 640u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                            uint _5496 = asuint(heap_Texture2D_float4(_5485).SampleCmpLevelZero(_65, float2(_5236, _5251), _5379).xxxx.x);
                            bool _5497 = _5212 == _5383;
                            uint _5552;
                            uint _5553;
                            uint _5554;
                            uint _5555;
                            uint _5556;
                            uint _5557;
                            if (_5497)
                            {
                                uint _5538;
                                uint _5539;
                                uint _5540;
                                uint _5541;
                                uint _5542;
                                if (_5475)
                                {
                                    uint _5498 = 0u;
                                    uint _5500 = 1065353216u;
                                    uint _5502 = _5496;
                                    uint _5499;
                                    uint _5501;
                                    uint _5503;
                                    uint _5509;
                                    uint _5522;
                                    uint _5524;
                                    bool _5537;
                                    for (;;)
                                    {
                                        float _5504 = 1.0f / _5473;
                                        float _5505 = _5404 - _5231;
                                        float _5506 = _5407 - _5236;
                                        float _5508 = asfloat(_5405) - _5379;
                                        _5509 = asuint(_5508);
                                        float _5510 = 0.25f * _5505;
                                        float _5513 = asfloat(_5500);
                                        float _5514 = _5513 * _5504;
                                        float _5519 = _5514;
                                        float _5520 = 1.0f + _5513;
                                        _5501 = asuint(_5520);
                                        float _5521 = mad(_5519, _5506, _5236);
                                        _5522 = asuint(_5521);
                                        float _5523 = mad(_5510, _5519, _5251);
                                        _5524 = asuint(_5523);
                                        float _5532 = heap_Texture2D_float4(_5485).SampleCmpLevelZero(_65, float2(_5521, _5523), mad(_5519, _5508, _5379)).xxxx.x + asfloat(_5502);
                                        _5503 = asuint(_5532);
                                        _5499 = _5498 + 1u;
                                        _5537 = (!(_5520 >= _5473)) && (_5499 < 4096u);
                                        if (_5537)
                                        {
                                            _5498 = _5499;
                                            _5500 = _5501;
                                            _5502 = _5503;
                                            continue;
                                        }
                                        else
                                        {
                                            break;
                                        }
                                    }
                                    _5538 = _5524;
                                    _5539 = _5522;
                                    _5540 = _5509;
                                    _5541 = _5501;
                                    _5542 = _5503;
                                }
                                else
                                {
                                    _5538 = _4679;
                                    _5539 = _4681;
                                    _5540 = _5011;
                                    _5541 = _5009;
                                    _5542 = _5496;
                                }
                                float _5550 = heap_Texture2D_float4(_5485).SampleCmpLevelZero(_65, float2(_5407, _5410), asfloat(_5405)).xxxx.x + asfloat(_5542);
                                _5552 = asuint(_5550);
                                _5553 = _5538;
                                _5554 = _5539;
                                _5555 = _5540;
                                _5556 = _5541;
                                _5557 = _5542;
                            }
                            else
                            {
                                _5552 = _4677;
                                _5553 = _4679;
                                _5554 = _4681;
                                _5555 = _5011;
                                _5556 = _5009;
                                _5557 = _5496;
                            }
                            uint _5801;
                            uint _5802;
                            uint _5803;
                            if (_5497)
                            {
                                _5801 = _5552;
                                _5802 = _5557;
                                _5803 = _4938;
                            }
                            else
                            {
                                uint _5790;
                                uint _5791;
                                if (_5475)
                                {
                                    uint _5561;
                                    uint _5663;
                                    uint _5665;
                                    uint _5667;
                                    uint _5704;
                                    uint _5706;
                                    uint _5708;
                                    uint _5710;
                                    uint _5783;
                                    uint _5743;
                                    uint _5558 = 0u;
                                    uint _5560 = _5557;
                                    uint _5562 = 1065353216u;
                                    float _5571;
                                    float _5596;
                                    float _5597;
                                    float _5598;
                                    uint _5601;
                                    uint _5604;
                                    float _5606;
                                    uint _5607;
                                    float _5618;
                                    uint _5619;
                                    for (;;)
                                    {
                                        float _5564 = _5014 - _1128;
                                        float _5565 = 1.0f / _5473;
                                        float _5566 = _5564 * _4953;
                                        float _5570 = _5566;
                                        _5571 = asfloat(_5562);
                                        float _5572 = _5571 * _5565;
                                        float _5577 = _5572;
                                        float _5578 = asfloat(_5555);
                                        float _5579 = _5578 * _5570;
                                        float _5581 = abs(_5570);
                                        float _5585 = asfloat(_5556);
                                        float _5586 = _5585 * _5570;
                                        float _5591 = _5012 * _5570;
                                        _5596 = mad(_5577, _5579, _5017);
                                        _5597 = mad(_5577, _5586, _5015);
                                        _5598 = mad(_5577, _5591, _5023);
                                        float _5600 = mad(_4615, _5596, asfloat(_5552));
                                        _5601 = asuint(_5600);
                                        float _5603 = mad(_4616, _5597, asfloat(_5553));
                                        _5604 = asuint(_5603);
                                        _5606 = mad(_4617, _5598, asfloat(_5554));
                                        _5607 = asuint(_5606);
                                        float _5608 = abs(_5600);
                                        float _5609 = abs(_5603);
                                        uint _5611 = asuint(_5608);
                                        uint _5612 = asuint(_5609);
                                        _5618 = (((_5611 | _5612) & 2147483647u) == 0u) ? asfloat(_5611 & _5612) : max(_5608, _5609);
                                        _5619 = asuint(_5618);
                                        uint _5640;
                                        if (_4517)
                                        {
                                            float _5620 = (-0.5f) + _5606;
                                            float _5622 = (-0.4000000059604644775390625f) + abs(_5620);
                                            float _5627 = ((asuint(_5622) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5622);
                                            float _5628 = 5.000000476837158203125f * _5627;
                                            float _5630 = _5628;
                                            uint _5631 = asuint(_5630);
                                            _5640 = asuint((((_5631 | _5619) & 2147483647u) == 0u) ? asfloat(_5631 & _5619) : max(_5630, _5618));
                                        }
                                        else
                                        {
                                            _5640 = _5619;
                                        }
                                        uint _5661;
                                        if (_4522 > asfloat(_5640))
                                        {
                                            uint _5650;
                                            if (_252)
                                            {
                                                uint _5643 = min(_245, 2097151u);
                                                _5650 = view_shifts.Load(((_5643) << 2u));
                                            }
                                            else
                                            {
                                                _5650 = _248;
                                            }
                                            uint _5651 = 1324u + _5650;
                                            _5661 = (heap_ByteAddressBuffer(_249).Load(((((_5651 < _5650) ? 1324u : _5651)) & 0xFFFFFFFCu)) == 1065353216u) ? 9u : 8u;
                                        }
                                        else
                                        {
                                            _5661 = 8u;
                                        }
                                        float _5662 = mad(_4630, _5596, _4694);
                                        _5663 = asuint(_5662);
                                        float _5664 = mad(_4631, _5597, _4695);
                                        _5665 = asuint(_5664);
                                        float _5666 = mad(_4632, _5598, _4696);
                                        _5667 = asuint(_5666);
                                        float _5668 = abs(_5662);
                                        float _5669 = abs(_5664);
                                        uint _5671 = asuint(_5668);
                                        uint _5672 = asuint(_5669);
                                        float _5678 = (((_5671 | _5672) & 2147483647u) == 0u) ? asfloat(_5671 & _5672) : max(_5668, _5669);
                                        uint _5679 = asuint(_5678);
                                        uint _5700;
                                        if (_4517)
                                        {
                                            float _5680 = (-0.5f) + _5666;
                                            float _5682 = (-0.4000000059604644775390625f) + abs(_5680);
                                            float _5687 = ((asuint(_5682) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5682);
                                            float _5688 = 5.000000476837158203125f * _5687;
                                            float _5690 = _5688;
                                            uint _5691 = asuint(_5690);
                                            _5700 = asuint((((_5691 | _5679) & 2147483647u) == 0u) ? asfloat(_5691 & _5679) : max(_5690, _5678));
                                        }
                                        else
                                        {
                                            _5700 = _5679;
                                        }
                                        _5704 = (_4522 > asfloat(_5700)) ? (2u | _5661) : _5661;
                                        float _5705 = mad(_4645, _5596, _4710);
                                        _5706 = asuint(_5705);
                                        float _5707 = mad(_4646, _5597, _4711);
                                        _5708 = asuint(_5707);
                                        float _5709 = mad(_4647, _5598, _4712);
                                        _5710 = asuint(_5709);
                                        float _5711 = abs(_5705);
                                        float _5712 = abs(_5707);
                                        uint _5714 = asuint(_5711);
                                        uint _5715 = asuint(_5712);
                                        float _5721 = (((_5714 | _5715) & 2147483647u) == 0u) ? asfloat(_5714 & _5715) : max(_5711, _5712);
                                        uint _5722 = asuint(_5721);
                                        if (_4517)
                                        {
                                            float _5723 = (-0.5f) + _5709;
                                            float _5725 = (-0.4000000059604644775390625f) + abs(_5723);
                                            float _5730 = ((asuint(_5725) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _5725);
                                            float _5731 = 5.000000476837158203125f * _5730;
                                            float _5733 = _5731;
                                            uint _5734 = asuint(_5733);
                                            _5743 = asuint((((_5734 | _5722) & 2147483647u) == 0u) ? asfloat(_5734 & _5722) : max(_5733, _5721));
                                        }
                                        else
                                        {
                                            _5743 = _5722;
                                        }
                                        float _5748 = 1.0f + _5571;
                                        uint _5749 = firstbitlow((_4522 > asfloat(_5743)) ? (4u | _5704) : _5704);
                                        bool _5750 = 1u == _5749;
                                        bool _5751 = 2u == _5749;
                                        bool _5752 = 3u == _5749;
                                        float _5763 = 0.5f + float(int(_5749));
                                        float _5770 = _5763 + asfloat(_5752 ? asuint(mad(_4661, _5597, _4726)) : (_5751 ? _5708 : (_5750 ? _5665 : _5604)));
                                        float _5773 = 0.5f + asfloat(_5752 ? asuint(mad(_4660, _5596, _4725)) : (_5751 ? _5706 : (_5750 ? _5663 : _5601)));
                                        float _5774 = 0.25f * _5770;
                                        float4 _5781 = heap_Texture2D_float4(_5485).SampleCmpLevelZero(_65, float2(_5773, _5774), asfloat(_5752 ? asuint(mad(_4662, _5598, _4727)) : (_5751 ? _5710 : (_5750 ? _5667 : _5607)))).xxxx;
                                        float _5782 = _5781.x;
                                        _5783 = asuint(_5782);
                                        float _5785 = _5782 + asfloat(_5560);
                                        _5561 = asuint(_5785);
                                        uint _5559 = _5558 + 1u;
                                        if ((!(_5748 >= _5473)) && (_5559 < 4096u))
                                        {
                                            _5558 = _5559;
                                            _5560 = _5561;
                                            _5562 = asuint(_5748);
                                            continue;
                                        }
                                        else
                                        {
                                            break;
                                        }
                                    }
                                    _5790 = _5561;
                                    _5791 = _5783;
                                }
                                else
                                {
                                    _5790 = _5557;
                                    _5791 = _4938;
                                }
                                float _5799 = heap_Texture2D_float4(_5485).SampleCmpLevelZero(_65, float2(_5407, _5410), asfloat(_5405)).xxxx.x + asfloat(_5790);
                                _5801 = asuint(_5799);
                                _5802 = _5790;
                                _5803 = _5791;
                            }
                            float _5804 = asfloat(_5801);
                            float _5805 = _5804 * _4953;
                            float _5809 = _5805;
                            float _5810 = asfloat(_5470);
                            float _5811 = _5809 * _5810;
                            float _5812 = abs(_5809);
                            uint _5817 = asuint(_5811);
                            float _5818 = asfloat(_5471);
                            float _5819 = _5809 * _5818;
                            uint _5824 = asuint(_5819);
                            float _5825 = asfloat(_5472);
                            float _5826 = _5809 * _5825;
                            uint _5831 = asuint(_5826);
                            _10500 = _5817;
                            _10501 = _5824;
                            _10502 = _5831;
                            _10503 = _5824;
                            _10504 = _5817;
                            _10505 = _5831;
                            _10506 = _5556;
                            _10507 = _5013;
                            _10508 = _5016;
                            _10509 = _5802;
                            _10510 = asuint(_5473);
                            _10511 = _5803;
                        }
                        else
                        {
                            _10500 = _3865;
                            _10501 = _3865;
                            _10502 = _3865;
                            _10503 = _3865;
                            _10504 = _3865;
                            _10505 = _3865;
                            _10506 = _5009;
                            _10507 = _5013;
                            _10508 = _5016;
                            _10509 = _4943;
                            _10510 = _4947;
                            _10511 = _4938;
                        }
                        _5832 = _10500;
                        _5833 = _10501;
                        _5834 = _10502;
                        _5835 = _10503;
                        _5836 = _10504;
                        _5837 = _10505;
                        _5838 = _10506;
                        _5839 = _10507;
                        _5840 = _10508;
                        _5841 = _10509;
                        _5842 = _10510;
                        _5843 = _10511;
                    }
                    else
                    {
                        _5832 = _4784;
                        _5833 = _4935;
                        _5834 = _4937;
                        _5835 = asuint(_4742);
                        _5836 = _4677;
                        _5837 = _4679;
                        _5838 = _4837;
                        _5839 = _4923;
                        _5840 = _4880;
                        _5841 = _4943;
                        _5842 = _4947;
                        _5843 = _4938;
                    }
                    uint _10473;
                    uint _10478;
                    uint _10483;
                    uint _10488;
                    uint _10493;
                    uint _10498;
                    if (_4948)
                    {
                        _10473 = _5832;
                        _10478 = _5833;
                        _10483 = _5834;
                        _10488 = _5835;
                        _10493 = _5836;
                        _10498 = _5837;
                    }
                    else
                    {
                        float _5844 = asfloat(_5843);
                        bool _5845 = 0.0f > _5844;
                        bool _5846 = 1.0f < _5844;
                        bool _5848 = _5846 ? false : (!_5845);
                        uint _10472;
                        uint _10477;
                        uint _10482;
                        uint _10487;
                        uint _10492;
                        uint _10497;
                        if (4294967295u == (_5848 ? (((abs(asfloat(_5848 ? (_4927 ? _5839 : (_5848 ? (_4926 ? _5840 : (_5848 ? (_4925 ? _5838 : _5832) : _5832)) : _5832)) : _5832)) <= 0.5f) && (_5846 ? false : (_5845 ? false : true))) ? 4294967295u : 0u) : 0u))
                        {
                            float _5878 = asfloat(_5841);
                            float _5879 = asfloat(_5842);
                            float4 _5881 = heap_Texture2D_float4(min(table_lists.Load((((((_96 + 2144u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_64, float2(_5878, _5879), 0.0f);
                            uint _10471;
                            uint _10476;
                            uint _10481;
                            uint _10486;
                            uint _10491;
                            uint _10496;
                            if (_5844 <= _5881.y)
                            {
                                uint _5924;
                                uint _5925;
                                uint _5926;
                                if (heap_Texture2D_float4(min(table_lists.Load((((((_96 + 1600u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_64, float2(_5878, _5879), 0.0f).x < _5844)
                                {
                                    float4 _5916 = heap_Texture2D_float4(min(table_lists.Load((((((_96 + 1344u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_58, float2(_5878, _5879), 0.0f);
                                    _5924 = asuint(_5916.x);
                                    _5925 = asuint(_5916.y);
                                    _5926 = asuint(_5916.z);
                                }
                                else
                                {
                                    _5924 = 1065353216u;
                                    _5925 = 1065353216u;
                                    _5926 = 1065353216u;
                                }
                                uint _10470;
                                uint _10475;
                                uint _10480;
                                uint _10485;
                                uint _10490;
                                uint _10495;
                                if (_5844 >= _5881.x)
                                {
                                    float4 _5944 = heap_Texture2D_float4(min(table_lists.Load((((((_96 + 640u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleCmpLevelZero(_65, float2(_5878, _5879), _5844).xxxx;
                                    float _5945 = _5944.x;
                                    float _5946 = asfloat(_5924);
                                    float _5947 = _5945 * _5946;
                                    float _5948 = abs(_5945);
                                    uint _5953 = asuint(_5947);
                                    float _5954 = asfloat(_5925);
                                    float _5955 = _5945 * _5954;
                                    uint _5960 = asuint(_5955);
                                    float _5961 = asfloat(_5926);
                                    float _5962 = _5945 * _5961;
                                    uint _5967 = asuint(_5962);
                                    _10470 = _5953;
                                    _10475 = _5960;
                                    _10480 = _5967;
                                    _10485 = _5960;
                                    _10490 = _5953;
                                    _10495 = _5967;
                                }
                                else
                                {
                                    _10470 = _5924;
                                    _10475 = _5925;
                                    _10480 = _5926;
                                    _10485 = _5925;
                                    _10490 = _5924;
                                    _10495 = _5926;
                                }
                                _10471 = _10470;
                                _10476 = _10475;
                                _10481 = _10480;
                                _10486 = _10485;
                                _10491 = _10490;
                                _10496 = _10495;
                            }
                            else
                            {
                                _10471 = 0u;
                                _10476 = 0u;
                                _10481 = 0u;
                                _10486 = 0u;
                                _10491 = 0u;
                                _10496 = 0u;
                            }
                            _10472 = _10471;
                            _10477 = _10476;
                            _10482 = _10481;
                            _10487 = _10486;
                            _10492 = _10491;
                            _10497 = _10496;
                        }
                        else
                        {
                            _10472 = _3865;
                            _10477 = _3865;
                            _10482 = _3865;
                            _10487 = _3865;
                            _10492 = _3865;
                            _10497 = _3865;
                        }
                        _10473 = _10472;
                        _10478 = _10477;
                        _10483 = _10482;
                        _10488 = _10487;
                        _10493 = _10492;
                        _10498 = _10497;
                    }
                    _10474 = _10473;
                    _10479 = _10478;
                    _10484 = _10483;
                    _10489 = _10488;
                    _10494 = _10493;
                    _10499 = _10498;
                }
                else
                {
                    _10474 = 1065353216u;
                    _10479 = 1065353216u;
                    _10484 = 1065353216u;
                    _10489 = _3865;
                    _10494 = _3865;
                    _10499 = _3865;
                }
                _5968 = _10474;
                _5969 = _10479;
                _5970 = _10484;
                _5971 = _10489;
                _5972 = _10494;
                _5973 = _10499;
            }
            float _5974 = 0.00012500000593718141317367553710938f * _1646;
            float _5978 = log2(_5974);
            uint _5979 = 1024u + _697;
            uint _5983 = ((_5979 < _697) ? 1024u : _5979) >> 2u;
            float2 _5990 = asfloat(heap_ByteAddressBuffer(_686).Load2(((_5983) << 2u)));
            float _5991 = _5990.x;
            uint _6001 = table_lists.Load((((((_96 + 192u) >> 5u) << 2u)) & 0xFFFFFFFCu));
            bool _6002 = int(_6001) < int(0u);
            uint _6005 = min((_6002 ? 606783u : _6001), 999999u);
            uint _6016;
            if (!_6002)
            {
                uint _6009 = min(_6001, 2097151u);
                _6016 = view_shifts.Load(((_6009) << 2u));
            }
            else
            {
                _6016 = _6001 << 4u;
            }
            uint _6017 = 8u + _6016;
            float _6023 = asfloat(heap_ByteAddressBuffer(_6005).Load(((((_6017 < _6016) ? 8u : _6017)) & 0xFFFFFFFCu)));
            uint _6024 = 1996u + _697;
            uint _6028 = ((_6024 < _697) ? 1996u : _6024) >> 2u;
            float3 _6038 = asfloat(heap_ByteAddressBuffer(_686).Load3(((_6028) << 2u)));
            float _6041 = _6038.z;
            float _6042 = 0.25f * _5978;
            float _6046 = mad(_6041, _4202, _6038.x);
            float _6047 = mad(_6041, _4203, _6038.y);
            float4 _6062 = heap_Texture2DArray_float4(min(table_lists.Load((((((_96 + 992u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_58, float3(_6046, _6047, 0.0f), 0.0f);
            float4 _6080 = heap_Texture2DArray_float4(min(table_lists.Load((((((_96 + 1152u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_58, float3(_6046, _6047, 0.0f), 0.0f);
            float _6082 = _6080.x;
            float _6083 = _6080.y;
            float _6084 = _6080.z;
            uint _6094 = table_lists.Load((((((_96 + 352u) >> 5u) << 2u)) & 0xFFFFFFFCu));
            bool _6095 = int(_6094) < int(0u);
            uint _6098 = min((_6095 ? 606783u : _6094), 999999u);
            uint _6109;
            if (!_6095)
            {
                uint _6102 = min(_6094, 2097151u);
                _6109 = view_shifts.Load(((_6102) << 2u));
            }
            else
            {
                _6109 = _6094 << 4u;
            }
            uint _6110 = 144u + _6109;
            uint _6113 = ((_6110 < _6109) ? 144u : _6110) >> 2u;
            float4 _6126 = asfloat(heap_ByteAddressBuffer(_6098).Load4(((_6113) << 2u)));
            float _6127 = _6126.x;
            float _6128 = _6126.y;
            float _6129 = _6126.z;
            float _6130 = _6126.w;
            float4 _6146 = heap_Texture1D_float4(min(table_lists.Load((((((_96 + 2848u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_58, exp2(_6042), 0.0f);
            float _6147 = _6146.x;
            float _6148 = _6146.y;
            float _6149 = _6146.z;
            uint _6152 = (_117 + 1104u) >> 2u;
            float4 _6165 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_6152) << 2u)));
            float _6166 = _6165.x;
            float _6167 = _6165.y;
            float _6168 = _6165.z;
            float4 _6176 = asfloat(uint4(_739, _739, _739, heap_ByteAddressBuffer(_118).Load(((((_117 + 2144u) >> 2u) + 3u) << 2u))));
            float _6177 = _6176.w;
            float _6178 = _6062.y - _6083;
            float _6179 = _6062.x - _6082;
            float _6180 = 0.886227548122406005859375f * _6083;
            float _6183 = _6180;
            float _6184 = _6062.z - _6084;
            float _6185 = _6177 * _1646;
            float _6187 = abs(_1646);
            float _6191 = clamp(_6185, 0.0f, 1.0f);
            float _6192 = 0.886227548122406005859375f * _6178;
            float _6194 = _6192;
            float _6195 = 0.886227548122406005859375f * _6082;
            float _6197 = _6195;
            float _6198 = _6023 * _6183;
            float _6199 = abs(_6023);
            float _6204 = 0.886227548122406005859375f * _6179;
            float _6206 = _6204;
            float _6207 = 0.886227548122406005859375f * _6184;
            float _6209 = _6207;
            float _6210 = _6023 * _6194;
            float _6215 = _6023 * _6197;
            float _6220 = 0.886227548122406005859375f * _6084;
            float _6222 = _6220;
            float _6223 = _6023 * _6206;
            float _6228 = _6023 * _6209;
            float _6233 = mad(_6210, _6191, _6198);
            uint _6234 = 240u + _6109;
            float _6240 = asfloat(heap_ByteAddressBuffer(_6098).Load(((((_6234 < _6109) ? 240u : _6234)) & 0xFFFFFFFCu)));
            float _6241 = _6023 * _6222;
            float _6246 = mad(_6223, _6191, _6215);
            float _6248 = asfloat(_5972) - _4432;
            float _6249 = _6233 * _3864;
            float _6253 = _6249;
            float _6256 = asfloat(_5971) - _4432;
            float _6257 = mad(_6228, _6191, _6241);
            float _6258 = _6246 * _3864;
            float _6262 = _6258;
            float _6265 = _6253 * _6253;
            float _6267 = asfloat(_5973) - _4432;
            float _6268 = _6257 * _3864;
            float _6272 = _6268;
            float _6274 = _6166 * _6147;
            float _6279 = _6274;
            float _6280 = log2(mad(_5990.y, _1636, 1.0f));
            float _6282 = _6167 * _6148;
            float _6287 = _6282;
            float _6288 = _6168 * _6149;
            float _6293 = _6288;
            float _6294 = mad(_1270, _6267, _4432);
            float _6295 = mad(_1270, _6256, _4432);
            float _6297 = mad(_1270, _6248, _4432);
            float _6298 = _6130 * _6287;
            float _6299 = abs(_6130);
            float _6300 = abs(_6287);
            float _6303 = _6298;
            float _6304 = _6130 * _6279;
            float _6305 = abs(_6279);
            float _6308 = _6304;
            float _6309 = _5991 * _6280;
            float _6314 = _6309;
            float _6315 = sqrt(mad(_6272, _6272, mad(_6262, _6262, _6265)));
            float _6316 = _6130 * _6293;
            float _6317 = abs(_6293);
            float _6320 = _6316;
            uint _6434;
            uint _6435;
            uint _6436;
            if (1.0f > _6314)
            {
                float _6325 = asfloat(heap_ByteAddressBuffer(_6005).Load(((_6016) & 0xFFFFFFFCu)));
                uint _6326 = 1012u + _697;
                float _6336 = 1.0f / float(heap_ByteAddressBuffer(_686).Load(((((_6326 < _697) ? 1012u : _6326)) & 0xFFFFFFFCu)));
                float _6337 = _6314 - _6336;
                float _6339 = (-0.949999988079071044921875f) + _6314;
                float _6345 = 19.999996185302734375f * _6339;
                float _6349 = clamp(_6345, 0.0f, 1.0f);
                float4 _6364 = heap_Texture3D_float4(min(table_lists.Load((((((_96 + 2528u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_58, float3(_482, _465, ((asuint(_6337) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6337)), 0.0f);
                float _6366 = _6364.x;
                float _6367 = _6364.y;
                float _6368 = _6364.z;
                float _6369 = 0.886227548122406005859375f * _6368;
                float _6371 = _6369;
                float _6373 = 0.886227548122406005859375f * _6367;
                float _6375 = _6373;
                float _6377 = 0.886227548122406005859375f * _6366;
                float _6379 = _6377;
                float _6384 = ((asuint(_6371) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6371);
                float _6388 = ((asuint(_6375) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6375);
                float _6392 = ((asuint(_6379) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _6379);
                float _6393 = (-0.0f) - _6325;
                float _6395 = _6325 * _6384;
                float _6396 = abs(_6325);
                float _6402 = _6325 * _6392;
                float _6408 = _6325 * _6388;
                float _6413 = mad(mad(_6393, _6384, _6257), _6349, _6395);
                float _6414 = mad(mad(_6393, _6392, _6246), _6349, _6402);
                float _6415 = mad(mad(_6393, _6388, _6233), _6349, _6408);
                float _6416 = _6413 * _3864;
                float _6422 = _6414 * _3864;
                float _6428 = _6415 * _3864;
                _6434 = asuint(_6428);
                _6435 = asuint(_6416);
                _6436 = asuint(_6422);
            }
            else
            {
                _6434 = asuint(_6253);
                _6435 = asuint(_6272);
                _6436 = asuint(_6262);
            }
            bool _6438 = 0.0f < asfloat(_3457);
            float3 _6446 = asfloat(uint3(_739, _739, heap_ByteAddressBuffer(_118).Load(((((_117 + 2576u) >> 2u) + 2u) << 2u))));
            float _6447 = _6446.z;
            float _6448 = asfloat(_3790);
            float _6449 = _6447 * _6448;
            float _6451 = abs(_6448);
            float _6454 = _6449;
            float _6455 = asfloat(_6436);
            float _6456 = _6454 * _6455;
            float _6457 = abs(_6454);
            float _6461 = _6456;
            float _6462 = asfloat(_6434);
            float _6463 = _6454 * _6462;
            float _6467 = _6463;
            float _6468 = asfloat(_6435);
            float _6469 = _6454 * _6468;
            float _6473 = _6469;
            float _6474 = _2047 * _6461;
            float _6475 = abs(_2047);
            float _6480 = _2047 * _6467;
            float _6485 = _2047 * _6473;
            uint _6534;
            uint _6535;
            uint _6536;
            if (_6438)
            {
                float _6494 = asfloat(heap_ByteAddressBuffer(_118).Load((((_117 + 1008u)) & 0xFFFFFFFCu)));
                float4 _6511 = heap_Texture3D_float4(min(table_lists.Load((((((_96 + 3104u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_60, float3(mad(_6494, _1645, 0.5f), mad(_6494, _1644, 0.5f), _1676), 0.0f);
                float _6513 = _6511.x;
                float _6514 = _6511.y;
                float _6515 = _6511.z;
                float _6516 = _6023 * _6513;
                float _6522 = _6023 * _6514;
                float _6528 = _6023 * _6515;
                _6534 = asuint(_6528);
                _6535 = asuint(_6522);
                _6536 = asuint(_6516);
            }
            else
            {
                _6534 = 0u;
                _6535 = 0u;
                _6536 = 0u;
            }
            float _6537 = asfloat(_1610);
            float _6538 = asfloat(_4201);
            float _6539 = asfloat(_4200);
            float _6546 = (((_1610 | _4201) & 2147483647u) == 0u) ? asfloat(_1610 & _4201) : max(_6537, _6538);
            uint _6548 = asuint(_6546);
            uint _6557 = (_117 + 2368u) >> 2u;
            float4 _6565 = asfloat(uint4(_739, _739, heap_ByteAddressBuffer(_118).Load(((_6557 + 2u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_6557 + 3u) << 2u))));
            float _6568 = mad(_6565.z, (((_6548 | _4200) & 2147483647u) == 0u) ? asfloat(_6548 & _4200) : max(_6546, _6539), -1.0f);
            float _6569 = _6568 * (-2.0f);
            float _6575 = clamp(_6569, 0.0f, 1.0f);
            float _6576 = _6575 * _3858;
            float _6581 = _6576;
            float _6584 = (-0.0f) - _6581;
            float _6585 = mad(_6584, _6581, 1.0f);
            float _6586 = log2(mad(_1427, _6581, mad(_6581, _6581, 1.0f)));
            float _6587 = 1.5f * _6586;
            float _6591 = 1.0f / exp2(_6587);
            float _6592 = _6585 * _6591;
            float _6597 = _6592;
            float _6598 = 0.079577468335628509521484375f * _6597;
            float _6600 = _6598;
            uint _6631;
            uint _6632;
            uint _6633;
            if (0.0f < _3892)
            {
                float _6602 = 0.3125f * _3899;
                float4 _6607 = heap_Texture2D_float4(_1402).SampleLevel(_58, float2(_6602, _1518), 0.0f);
                float _6609 = _6607.x;
                float _6610 = _6607.y;
                float _6611 = _6607.z;
                float _6612 = _6609 * _3892;
                float _6614 = abs(_3892);
                float _6619 = _6610 * _3892;
                float _6625 = _6611 * _3892;
                _6631 = asuint(_6625);
                _6632 = asuint(_6619);
                _6633 = asuint(_6612);
            }
            else
            {
                _6631 = 0u;
                _6632 = 0u;
                _6633 = 0u;
            }
            bool _6634 = 0.0f < _3906;
            float _6635 = 1.25f * _1676;
            float _6640 = _6634 ? clamp(_6635, 0.0f, 1.0f) : _1676;
            float _6641 = _1541 * _3906;
            float _6643 = abs(_3906);
            float _6648 = _1546 * _3906;
            float _6654 = _1551 * _3906;
            float _6660 = asfloat(_6633);
            float _6662 = _6634 ? mad(_6634 ? (_6641) : _3892, _6640, _6660) : _6660;
            float _6663 = asfloat(_6632);
            float _6665 = _6634 ? mad(_6634 ? (_6648) : _3899, _6640, _6663) : _6663;
            float _6666 = asfloat(_6631);
            float _6668 = _6634 ? mad(_6634 ? (_6654) : _3906, _6640, _6666) : _6666;
            float _6669 = _6297 * _4442;
            float _6670 = abs(_6297);
            float _6671 = abs(_4442);
            float _6674 = _6669;
            float _6675 = _6295 * _4442;
            float _6676 = abs(_6295);
            float _6679 = _6675;
            float _6680 = _4442 + (-0.5f);
            float _6681 = _6680 * 2.0f;
            float _6682 = clamp(_6681, 0.0f, 1.0f);
            float _6683 = _6448 * _1527;
            float _6687 = _6683;
            float _6688 = _6294 * _4442;
            float _6689 = abs(_6294);
            float _6692 = _6688;
            float _6693 = _6674 * _6279;
            float _6697 = _6693;
            float _6698 = _6679 * _6287;
            float _6702 = _6698;
            float _6703 = _6682 * _6662;
            float _6704 = abs(_6682);
            float _6709 = mad(_6682, _6662, _6600);
            float _6710 = mad(_6682, _6665, _6600);
            float _6711 = _6240 * _6697;
            float _6712 = abs(_6240);
            float _6716 = _6711;
            float _6717 = _6240 * _6702;
            float _6721 = _6717;
            float _6722 = _6682 * _6665;
            float _6727 = _6682 * _6668;
            float _6732 = mad(_6682, _6668, _6600);
            float _6733 = _6687 * _6297;
            float _6734 = abs(_6687);
            float _6737 = _6733;
            float _6738 = _6716 * _6709;
            float _6744 = _6721 * _6710;
            float _6750 = _6687 * _6295;
            float _6753 = _6750;
            float _6754 = _6687 * _6294;
            float _6757 = _6754;
            float _6758 = _6692 * _6293;
            float _6762 = _6758;
            float _6763 = _6737 * _6315;
            float _6765 = abs(_6315);
            float _6768 = _6763;
            float _6769 = 1.0f - _4442;
            float _6770 = _6753 * _6315;
            float _6774 = _6770;
            float _6775 = _6757 * _6315;
            float _6779 = _6775;
            float _6780 = _6240 * _6762;
            float _6784 = _6780;
            float _6785 = _6127 * _6768;
            float _6790 = _6785;
            float _6791 = mad(0.5f, _6769, _4442);
            float _6792 = _6128 * _6774;
            float _6797 = _6792;
            float _6798 = _6129 * _6779;
            float _6803 = _6798;
            float _6804 = _6784 * _6732;
            float _6810 = _6790 * _6791;
            float _6811 = abs(_6790);
            float _6812 = abs(_6791);
            float _6816 = _6797 * _6791;
            float _6817 = abs(_6797);
            float _6821 = _6803 * _6791;
            float _6822 = abs(_6803);
            uint _8191;
            uint _8192;
            uint _8193;
            if (_6438)
            {
                float _6835 = (((_1586 | _1589) & 2147483647u) == 0u) ? asfloat(_1586 & _1589) : max(asfloat(_1586), asfloat(_1589));
                uint _6837 = asuint(_6835);
                float _6844 = (-0.0f) - _1636;
                float _6845 = 0.00019999999494757503271102905273438f * _6844;
                float _6849 = (_6845) + 1.0f;
                float _6850 = clamp(_6849, 0.0f, 1.0f);
                float _6851 = sqrt((((_6837 | _1591) & 2147483647u) == 0u) ? asfloat(_6837 & _1591) : max(_6835, asfloat(_1591)));
                float _6852 = 8.0f * _6850;
                float _6855 = _6852;
                float _6856 = _6855 * _6851;
                float _6861 = _6856;
                uint _6862 = asuint(_6861);
                uint _6871 = uint(int((((1082130432u | _6862) & 2147483647u) == 0u) ? asfloat(1082130432u & _6862) : max(4.0f, _6861)));
                uint _7943;
                uint _7944;
                uint _7945;
                if (int(0u) < int(_6871))
                {
                    uint _6875 = (_117 + 1184u) >> 2u;
                    float3 _6885 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_6875) << 2u)));
                    float _6886 = _6885.x;
                    float _6887 = _6885.y;
                    float _6888 = _6885.z;
                    float _6894 = asfloat(heap_ByteAddressBuffer(_118).Load((((_117 + 3072u)) & 0xFFFFFFFCu)));
                    float _6900 = asfloat(heap_ByteAddressBuffer(_118).Load((((_117 + 3184u)) & 0xFFFFFFFCu)));
                    float _6906 = asfloat(heap_ByteAddressBuffer(_118).Load((((_117 + 3296u)) & 0xFFFFFFFCu)));
                    float _6912 = asfloat(heap_ByteAddressBuffer(_118).Load((((_117 + 3408u)) & 0xFFFFFFFCu)));
                    uint _6918;
                    uint _6920;
                    uint _6922;
                    uint _10466;
                    uint _10467;
                    uint _10468;
                    uint _6913 = 0u;
                    uint _6915 = 0u;
                    uint _6917 = 1065353216u;
                    uint _6919 = 1065353216u;
                    uint _6921 = 1065353216u;
                    uint _6923 = 0u;
                    uint _6924;
                    float _6939;
                    float _6940;
                    float _6941;
                    float _6945;
                    float _6957;
                    bool _6961;
                    for (;;)
                    {
                        float _6926 = 0.5f + float(int(_6915));
                        float _6928 = 1.0f / float(int(_6871));
                        float _6929 = _6926 * _6928;
                        float _6934 = _6929;
                        float _6935 = _6934 * _6934;
                        float _6936 = 500.0f * _6935;
                        _6939 = _6936;
                        _6924 = asuint(_6939);
                        _6940 = mad(_6887, _6939, _1644);
                        _6941 = mad(_6886, _6939, _1645);
                        float _6942 = _6940 - _719;
                        float _6943 = _6941 - _718;
                        float _6944 = _6942 * _6942;
                        _6945 = mad(_6888, _6939, _1646);
                        float _6947 = _753 + _6945;
                        float _6950 = sqrt(mad(_6947, _6947, mad(_6943, _6943, _6944))) - _753;
                        float _6951 = _6950 - _733;
                        float _6952 = _6951 * _735;
                        _6957 = clamp(_6952, 0.0f, 1.0f);
                        _6961 = (1.0f > _6957) ? (!(0.0f < _6957)) : true;
                        uint _7883;
                        uint _7884;
                        uint _7885;
                        if (_6961)
                        {
                            _7883 = 0u;
                            _7884 = 0u;
                            _7885 = 0u;
                        }
                        else
                        {
                            float _6966 = asfloat(heap_ByteAddressBuffer(_118).Load((((_117 + 1008u)) & 0xFFFFFFFCu)));
                            float4 _6983 = heap_Texture3D_float4(min(table_lists.Load((((((_96 + 832u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_60, float3(mad(_6966, _6941, 0.5f), mad(_6966, _6940, 0.5f), _6957), 0.0f);
                            float _6985 = _6983.x;
                            float _6986 = _6983.y;
                            float _6987 = _6983.z;
                            float _6988 = _6983.w;
                            uint _7842;
                            if ((0.0f < _6988) ? false : ((0.0f < _6987) ? false : ((0.0f < _6985) ? false : (!(0.0f < _6986)))))
                            {
                                _7842 = 0u;
                            }
                            else
                            {
                                uint _6998 = (_117 + 1968u) >> 2u;
                                float3 _7008 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_6998) << 2u)));
                                float _7012 = _151.x;
                                float _7013 = _151.y;
                                uint _7015 = (_117 + 1984u) >> 2u;
                                float3 _7025 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_7015) << 2u)));
                                uint _7044 = min(table_lists.Load((((((_96 + 768u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
                                float4 _7049 = heap_Texture3D_float4(_7044).SampleLevel(_62, float3(mad(_7012, _6941, _7008.x), mad(_7012, _6940, _7008.y), mad(_7012, _6945, _7008.z)), 2.0f);
                                float4 _7053 = heap_Texture3D_float4(_7044).SampleLevel(_62, float3(mad(_7013, _6941, _7025.x), mad(_7013, _6940, _7025.y), mad(_7013, _6945, _7025.z)), 2.0f);
                                float _7057 = 32.0f * _6957;
                                float _7060 = clamp(_7057, 0.0f, 1.0f);
                                float _7061 = _7060 * _6985;
                                float _7062 = abs(_7060);
                                float _7066 = _7061;
                                float _7067 = _7060 * _6986;
                                float _7071 = _7067;
                                float _7072 = _7060 * _6987;
                                float _7076 = _7072;
                                float _7077 = _7060 * _6988;
                                float _7081 = _7077;
                                float _7082 = mad(_7049.x, 2.0f, -1.0f);
                                float _7083 = mad(_7049.y, 2.0f, -1.0f);
                                float _7084 = mad(_7053.y, 2.0f, -1.0f);
                                float _7085 = mad(_7053.x, 2.0f, -1.0f);
                                uint _7272;
                                if ((0.0f < _7066) ? false : true)
                                {
                                    _7272 = 0u;
                                }
                                else
                                {
                                    uint _7089 = (_117 + 2384u) >> 2u;
                                    float4 _7102 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_7089) << 2u)));
                                    float _7105 = _7102.z;
                                    uint _7108 = (_117 + 2976u) >> 2u;
                                    float4 _7118 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7108) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7108 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7108 + 3u) << 2u))));
                                    float _7119 = _7118.x;
                                    float _7120 = _7118.y;
                                    float _7121 = _7118.w;
                                    uint _7123 = (_117 + 2992u) >> 2u;
                                    float4 _7133 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7123) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7123 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7123 + 3u) << 2u))));
                                    uint _7138 = (_117 + 3008u) >> 2u;
                                    float4 _7148 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7138) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7138 + 2u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7138 + 3u) << 2u))));
                                    float _7149 = _7148.x;
                                    uint _7153 = (_117 + 3024u) >> 2u;
                                    float4 _7163 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7153) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7153 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7153 + 3u) << 2u))));
                                    float _7164 = _7163.x;
                                    float _7165 = _7163.y;
                                    float _7166 = _7163.w;
                                    uint _7168 = (_117 + 3040u) >> 2u;
                                    float4 _7178 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7168) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7168 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7168 + 3u) << 2u))));
                                    float _7182 = _7133.y - _7120;
                                    float _7184 = _7178.w - _7166;
                                    float _7186 = _7133.x - _7119;
                                    float _7188 = _7133.w - _7121;
                                    float _7190 = _7165 * _7085;
                                    float _7197 = clamp(mad(_6957, _7148.w, _7148.z), 0.0f, 1.0f);
                                    float _7202 = _7164 * _7082;
                                    float _7214 = mad(asfloat(WaveReadLaneFirst(asuint(_7188))), _7197, _7121);
                                    float _7215 = _7149 * _7066;
                                    float _7221 = clamp(_7215, 0.0f, 1.0f);
                                    float _7226 = _7214 * _7221;
                                    float _7231 = _7226;
                                    float _7232 = mad(mad(_7178.x, _7083, _7202), mad(asfloat(WaveReadLaneFirst(asuint(_7186))), _7197, _7119), mad(mad(_7178.y, _7084, _7190), mad(asfloat(WaveReadLaneFirst(asuint(_7182))), _7197, _7120), mad(asfloat(WaveReadLaneFirst(asuint(_7184))), _7066, _7166)));
                                    float _7233 = _7102.w - _7105;
                                    float _7235 = _7231 * _7232;
                                    float _7240 = _7235;
                                    float _7246 = ((asuint(_7240) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7240);
                                    float _7247 = (-0.0f) - _7246;
                                    float _7249 = _6894 * _7246;
                                    float _7254 = _7249;
                                    float _7259 = mad(asfloat(WaveReadLaneFirst(asuint(_7233))), clamp(mad(abs(mad(_7247, _6894, _7066)), _7102.y, _7102.x), 0.0f, 1.0f), _7105);
                                    float _7260 = _7259 * _7254;
                                    float _7265 = _7260;
                                    _7272 = asuint(((asuint(_7265) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7265));
                                }
                                uint _7463;
                                if ((0.0f < _7071) ? false : true)
                                {
                                    _7463 = _7272;
                                }
                                else
                                {
                                    uint _7276 = (_117 + 2384u) >> 2u;
                                    float4 _7289 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_7276) << 2u)));
                                    float _7292 = _7289.z;
                                    uint _7295 = (_117 + 3088u) >> 2u;
                                    float4 _7305 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7295) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7295 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7295 + 3u) << 2u))));
                                    float _7306 = _7305.x;
                                    float _7307 = _7305.y;
                                    float _7308 = _7305.w;
                                    uint _7310 = (_117 + 3104u) >> 2u;
                                    float4 _7320 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7310) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7310 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7310 + 3u) << 2u))));
                                    uint _7325 = (_117 + 3120u) >> 2u;
                                    float4 _7335 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7325) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7325 + 2u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7325 + 3u) << 2u))));
                                    float _7336 = _7335.x;
                                    uint _7340 = (_117 + 3136u) >> 2u;
                                    float4 _7350 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7340) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7340 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7340 + 3u) << 2u))));
                                    float _7351 = _7350.x;
                                    float _7352 = _7350.y;
                                    float _7353 = _7350.w;
                                    uint _7355 = (_117 + 3152u) >> 2u;
                                    float4 _7365 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7355) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7355 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7355 + 3u) << 2u))));
                                    float _7369 = _7320.y - _7307;
                                    float _7371 = _7365.w - _7353;
                                    float _7373 = _7320.x - _7306;
                                    float _7375 = _7320.w - _7308;
                                    float _7377 = _7352 * _7085;
                                    float _7384 = clamp(mad(_6957, _7335.w, _7335.z), 0.0f, 1.0f);
                                    float _7389 = _7351 * _7082;
                                    float _7401 = mad(asfloat(WaveReadLaneFirst(asuint(_7375))), _7384, _7308);
                                    float _7402 = _7336 * _7071;
                                    float _7408 = clamp(_7402, 0.0f, 1.0f);
                                    float _7413 = _7401 * _7408;
                                    float _7418 = _7413;
                                    float _7419 = mad(mad(_7365.x, _7083, _7389), mad(asfloat(WaveReadLaneFirst(asuint(_7373))), _7384, _7306), mad(mad(_7365.y, _7084, _7377), mad(asfloat(WaveReadLaneFirst(asuint(_7369))), _7384, _7307), mad(asfloat(WaveReadLaneFirst(asuint(_7371))), _7071, _7353)));
                                    float _7420 = _7289.w - _7292;
                                    float _7422 = _7418 * _7419;
                                    float _7427 = _7422;
                                    float _7433 = ((asuint(_7427) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7427);
                                    float _7434 = (-0.0f) - _7433;
                                    float _7436 = _6900 * _7433;
                                    float _7441 = _7436;
                                    float _7446 = mad(asfloat(WaveReadLaneFirst(asuint(_7420))), clamp(mad(abs(mad(_7434, _6900, _7071)), _7289.y, _7289.x), 0.0f, 1.0f), _7292);
                                    float _7447 = _7446 * _7441;
                                    float _7452 = _7447;
                                    uint _7453 = asuint(_7452);
                                    _7463 = asuint((((_7272 | _7453) & 2147483647u) == 0u) ? asfloat(_7272 & _7453) : max(asfloat(_7272), _7452));
                                }
                                uint _7654;
                                if ((0.0f < _7076) ? false : true)
                                {
                                    _7654 = _7463;
                                }
                                else
                                {
                                    uint _7467 = (_117 + 2384u) >> 2u;
                                    float4 _7480 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_7467) << 2u)));
                                    float _7483 = _7480.z;
                                    uint _7486 = (_117 + 3200u) >> 2u;
                                    float4 _7496 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7486) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7486 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7486 + 3u) << 2u))));
                                    float _7497 = _7496.x;
                                    float _7498 = _7496.y;
                                    float _7499 = _7496.w;
                                    uint _7501 = (_117 + 3216u) >> 2u;
                                    float4 _7511 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7501) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7501 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7501 + 3u) << 2u))));
                                    uint _7516 = (_117 + 3232u) >> 2u;
                                    float4 _7526 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7516) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7516 + 2u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7516 + 3u) << 2u))));
                                    float _7527 = _7526.x;
                                    uint _7531 = (_117 + 3248u) >> 2u;
                                    float4 _7541 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7531) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7531 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7531 + 3u) << 2u))));
                                    float _7542 = _7541.x;
                                    float _7543 = _7541.y;
                                    float _7544 = _7541.w;
                                    uint _7546 = (_117 + 3264u) >> 2u;
                                    float4 _7556 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7546) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7546 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7546 + 3u) << 2u))));
                                    float _7560 = _7511.y - _7498;
                                    float _7562 = _7556.w - _7544;
                                    float _7564 = _7511.x - _7497;
                                    float _7566 = _7511.w - _7499;
                                    float _7568 = _7543 * _7085;
                                    float _7575 = clamp(mad(_6957, _7526.w, _7526.z), 0.0f, 1.0f);
                                    float _7580 = _7542 * _7082;
                                    float _7592 = mad(asfloat(WaveReadLaneFirst(asuint(_7566))), _7575, _7499);
                                    float _7593 = _7527 * _7076;
                                    float _7599 = clamp(_7593, 0.0f, 1.0f);
                                    float _7604 = _7592 * _7599;
                                    float _7609 = _7604;
                                    float _7610 = mad(mad(_7556.x, _7083, _7580), mad(asfloat(WaveReadLaneFirst(asuint(_7564))), _7575, _7497), mad(mad(_7556.y, _7084, _7568), mad(asfloat(WaveReadLaneFirst(asuint(_7560))), _7575, _7498), mad(asfloat(WaveReadLaneFirst(asuint(_7562))), _7076, _7544)));
                                    float _7611 = _7480.w - _7483;
                                    float _7613 = _7609 * _7610;
                                    float _7618 = _7613;
                                    float _7624 = ((asuint(_7618) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7618);
                                    float _7625 = (-0.0f) - _7624;
                                    float _7627 = _6906 * _7624;
                                    float _7632 = _7627;
                                    float _7637 = mad(asfloat(WaveReadLaneFirst(asuint(_7611))), clamp(mad(abs(mad(_7625, _6906, _7076)), _7480.y, _7480.x), 0.0f, 1.0f), _7483);
                                    float _7638 = _7637 * _7632;
                                    float _7643 = _7638;
                                    uint _7644 = asuint(_7643);
                                    _7654 = asuint((((_7463 | _7644) & 2147483647u) == 0u) ? asfloat(_7463 & _7644) : max(asfloat(_7463), _7643));
                                }
                                uint _10469;
                                if ((0.0f < _7081) ? false : true)
                                {
                                    _10469 = _7654;
                                }
                                else
                                {
                                    uint _7658 = (_117 + 2384u) >> 2u;
                                    float4 _7671 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_7658) << 2u)));
                                    float _7674 = _7671.z;
                                    uint _7677 = (_117 + 3312u) >> 2u;
                                    float4 _7687 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7677) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7677 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7677 + 3u) << 2u))));
                                    float _7688 = _7687.x;
                                    float _7689 = _7687.y;
                                    float _7690 = _7687.w;
                                    uint _7692 = (_117 + 3328u) >> 2u;
                                    float4 _7702 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7692) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7692 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7692 + 3u) << 2u))));
                                    uint _7707 = (_117 + 3344u) >> 2u;
                                    float4 _7717 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7707) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7707 + 2u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7707 + 3u) << 2u))));
                                    float _7718 = _7717.x;
                                    uint _7722 = (_117 + 3360u) >> 2u;
                                    float4 _7732 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7722) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7722 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7722 + 3u) << 2u))));
                                    float _7733 = _7732.x;
                                    float _7734 = _7732.y;
                                    float _7735 = _7732.w;
                                    uint _7737 = (_117 + 3376u) >> 2u;
                                    float4 _7747 = asfloat(uint4(heap_ByteAddressBuffer(_118).Load(((_7737) << 2u)), heap_ByteAddressBuffer(_118).Load(((_7737 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_118).Load(((_7737 + 3u) << 2u))));
                                    float _7751 = _7671.w - _7674;
                                    float _7752 = _7702.y - _7689;
                                    float _7754 = _7747.w - _7735;
                                    float _7756 = _7702.x - _7688;
                                    float _7758 = _7702.w - _7690;
                                    float _7760 = _7734 * _7085;
                                    float _7767 = clamp(mad(_6957, _7717.w, _7717.z), 0.0f, 1.0f);
                                    float _7772 = _7733 * _7082;
                                    float _7785 = mad(asfloat(WaveReadLaneFirst(asuint(_7758))), _7767, _7690);
                                    float _7786 = _7718 * _7081;
                                    float _7792 = clamp(_7786, 0.0f, 1.0f);
                                    float _7796 = _7785 * _7792;
                                    float _7801 = _7796;
                                    float _7802 = mad(mad(_7747.x, _7083, _7772), mad(asfloat(WaveReadLaneFirst(asuint(_7756))), _7767, _7688), mad(mad(_7747.y, _7084, _7760), mad(asfloat(WaveReadLaneFirst(asuint(_7752))), _7767, _7689), mad(asfloat(WaveReadLaneFirst(asuint(_7754))), _7081, _7735)));
                                    float _7803 = _7801 * _7802;
                                    float _7808 = _7803;
                                    float _7813 = ((asuint(_7808) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _7808);
                                    float _7814 = (-0.0f) - _7813;
                                    float _7816 = _6912 * _7813;
                                    float _7821 = _7816;
                                    float _7825 = mad(_7751, clamp(mad(abs(mad(_7814, _6912, _7081)), _7671.y, _7671.x), 0.0f, 1.0f), _7674);
                                    float _7826 = _7825 * _7821;
                                    float _7831 = _7826;
                                    uint _7832 = asuint(_7831);
                                    _10469 = asuint((((_7654 | _7832) & 2147483647u) == 0u) ? asfloat(_7654 & _7832) : max(asfloat(_7654), _7831));
                                }
                                _7842 = _10469;
                            }
                            float _7843 = asfloat(_7842);
                            float _7848 = clamp(((_7842 & 2147483647u) == 0u) ? _7843 : max(_7843, _7843), 0.0f, 1.0f);
                            uint _7850 = (_117 + 944u) >> 2u;
                            float3 _7860 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_7850) << 2u)));
                            float _7861 = _7860.x;
                            float _7862 = _7860.y;
                            float _7863 = _7860.z;
                            float _7864 = _7861 * _7848;
                            float _7866 = abs(_7848);
                            float _7871 = _7862 * _7848;
                            float _7877 = _7863 * _7848;
                            _7883 = asuint(_7877);
                            _7884 = asuint(_7871);
                            _7885 = asuint(_7864);
                        }
                        float _7887 = _6939 - asfloat(_6923);
                        float _7888 = (-1.44269502162933349609375f) * _7887;
                        float _7890 = _7888;
                        float _7891 = asfloat(_7885);
                        float _7892 = _7890 * _7891;
                        float _7893 = abs(_7890);
                        float _7898 = asfloat(_7884);
                        float _7899 = _7890 * _7898;
                        float _7904 = asfloat(_7883);
                        float _7905 = _7890 * _7904;
                        float _7910 = exp2(_7892);
                        float _7911 = exp2(_7899);
                        float _7912 = exp2(_7905);
                        float _7913 = asfloat(_6921);
                        float _7914 = _7910 * _7913;
                        float _7919 = _7914;
                        _6922 = asuint(_7919);
                        float _7920 = asfloat(_6919);
                        float _7921 = _7911 * _7920;
                        float _7926 = _7921;
                        _6920 = asuint(_7926);
                        float _7928 = asfloat(_6917);
                        float _7929 = _7912 * _7928;
                        float _7934 = _7929;
                        _6918 = asuint(_7934);
                        if (!((0.0f == _7934) || ((0.0f == _7926) || (0.0f == _7919))))
                        {
                            uint _6916 = _6915 + 1u;
                            uint _6914 = _6913 + 1u;
                            if ((!(int(_6916) >= int(_6871))) && (_6914 < 4096u))
                            {
                                _6913 = _6914;
                                _6915 = _6916;
                                _6917 = _6918;
                                _6919 = _6920;
                                _6921 = _6922;
                                _6923 = _6924;
                                continue;
                            }
                            else
                            {
                                _10466 = _6918;
                                _10467 = _6920;
                                _10468 = _6922;
                                break;
                            }
                        }
                        _10466 = _6918;
                        _10467 = _6920;
                        _10468 = _6922;
                        break;
                    }
                    _7943 = _10466;
                    _7944 = _10467;
                    _7945 = _10468;
                }
                else
                {
                    _7943 = 1065353216u;
                    _7944 = 1065353216u;
                    _7945 = 1065353216u;
                }
                float _7946 = (-0.100000001490116119384765625f) + _4424;
                float _7949 = (-0.00999999977648258209228515625f) + asfloat(_7945);
                float _7952 = (-0.00999999977648258209228515625f) + asfloat(_7944);
                float _7954 = (-0.00999999977648258209228515625f) + asfloat(_7943);
                float _7955 = _7946 + (_4436);
                float _7956 = 1.01010096073150634765625f * _7949;
                float _7960 = clamp(_7956, 0.0f, 1.0f);
                float _7961 = (-0.0f) - _7949;
                float _7962 = _7961 * 1.01010096073150634765625f;
                float _7965 = (_7962) + 1.0f;
                float _7967 = 1.01010096073150634765625f * _7954;
                float _7970 = clamp(_7967, 0.0f, 1.0f);
                float _7971 = (-0.0f) - _7954;
                float _7972 = _7971 * 1.01010096073150634765625f;
                float _7975 = (_7972) + 1.0f;
                float _7977 = 1.01010096073150634765625f * _7952;
                float _7980 = clamp(_7977, 0.0f, 1.0f);
                float _7981 = (-0.0f) - _7952;
                float _7982 = _7981 * 1.01010096073150634765625f;
                float _7985 = (_7982) + 1.0f;
                float _7987 = 1.111111164093017578125f * _7955;
                float _7991 = clamp(_7987, 0.0f, 1.0f);
                float _8001 = (((_3452 | _3451) & 2147483647u) == 0u) ? asfloat(_3452 & _3451) : max(asfloat(_3452), asfloat(_3451));
                uint _8003 = asuint(_8001);
                float _8009 = (((_8003 | _3450) & 2147483647u) == 0u) ? asfloat(_8003 & _3450) : max(_8001, asfloat(_3450));
                float _8010 = mad(0.5f, clamp(_7975, 0.0f, 1.0f), _7970);
                float _8011 = mad(0.5f, clamp(_7965, 0.0f, 1.0f), _7960);
                float _8012 = mad(0.5f, clamp(_7985, 0.0f, 1.0f), _7980);
                float _8013 = asfloat(_5968);
                float _8014 = _7991 * _8013;
                float _8015 = abs(_7991);
                uint _8023 = (_117 + 2080u) >> 2u;
                float3 _8033 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_8023) << 2u)));
                uint _8039 = (_117 + 2096u) >> 2u;
                float3 _8049 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_8039) << 2u)));
                float _8053 = _8011 * _6790;
                float _8058 = _8012 * _6797;
                float _8063 = _8010 * _6803;
                float _8068 = asfloat(_5969);
                float _8070 = _7991 * _8068;
                float _8075 = asfloat(_5970);
                float _8076 = _7991 * _8075;
                float _8082 = abs(_6165.w);
                float _8083 = mad(_8082, mad(_7991, _8013, -1.0f), 1.0f);
                float _8084 = mad(_8082, mad(_7991, _8068, -1.0f), 1.0f);
                float _8085 = _6308 * _7960;
                float _8087 = abs(_7960);
                float _8090 = _8085;
                float _8091 = _6303 * _7980;
                float _8093 = abs(_7980);
                float _8096 = _8091;
                float _8097 = mad(_8082, mad(_7991, _8075, -1.0f), 1.0f);
                float _8098 = _8083 * _7960;
                float _8103 = (-0.0f) - _8083;
                float _8105 = _8084 * _7980;
                float _8110 = (-0.0f) - _8084;
                float _8112 = _6320 * _7970;
                float _8114 = abs(_7970);
                float _8117 = _8112;
                float _8118 = _8097 * _7970;
                float _8126 = clamp(mad(_8009, _8033.x, _8049.x), 0.0f, 1.0f);
                float _8129 = (-0.0f) - _8097;
                float _8133 = clamp(mad(_8009, _8033.z, _8049.z), 0.0f, 1.0f);
                float _8134 = _8126 * _1534;
                float _8141 = asfloat(_6536);
                float _8142 = _8133 * _8141;
                float _8143 = abs(_8133);
                float _8148 = mad(0.3183098733425140380859375f, clamp(mad(_8009, _8033.y, _8049.y), 0.0f, 1.0f), _8134);
                float _8149 = _8148 + (_6703);
                float _8150 = _8148 + (_6722);
                float _8151 = _8148 + (_6727);
                float _8152 = _8090 * _8149;
                float _8158 = _8096 * _8150;
                float _8164 = _8117 * _8151;
                float _8170 = asfloat(_6535);
                float _8171 = _8133 * _8170;
                float _8176 = asfloat(_6534);
                float _8177 = _8133 * _8176;
                _8191 = asuint(mad(_8177, mad(0.75f, mad(_8129, _7970, 1.0f), _8118), mad(_8164, _8076, _8063)));
                _8192 = asuint(mad(_8171, mad(0.75f, mad(_8110, _7980, 1.0f), _8105), mad(_8158, _8070, _8058)));
                _8193 = asuint(mad(_8142, mad(0.75f, mad(_8103, _7960, 1.0f), _8098), mad(_8152, _8014, _8053)));
            }
            else
            {
                _8191 = 0u;
                _8192 = 0u;
                _8193 = 0u;
            }
            uint _8196 = (_117 + 2176u) >> 2u;
            float3 _8206 = asfloat(heap_ByteAddressBuffer(_118).Load3(((_8196) << 2u)));
            uint _8221 = (_117 + 2224u) >> 2u;
            float4 _8234 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_8221) << 2u)));
            uint _8241 = (_117 + 2240u) >> 2u;
            float4 _8254 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_8241) << 2u)));
            float _8257 = _8254.z;
            float _8259 = 1.0f / asfloat(uint3(_739, _739, heap_ByteAddressBuffer(_118).Load(((((_117 + 2208u) >> 2u) + 2u) << 2u)))).z;
            uint _8264 = (_117 + 2256u) >> 2u;
            float4 _8277 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_8264) << 2u)));
            float _8280 = _8277.z;
            float _8281 = _8277.w;
            float _8282 = _1646 * _8259;
            float _8289 = 1.0f + log2(_8282);
            float _8290 = _6565.w + _8289;
            float4 _8311 = heap_Texture2D_float4(min(table_lists.Load((((((_96 + 2112u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_63, float2(mad(_8234.z, _1645, _8234.x), mad(_8234.w, _1644, _8234.y)), ((asuint(_8290) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _8290));
            uint _8318 = (_117 + 2192u) >> 2u;
            float4 _8329 = asfloat(uint4(_739, heap_ByteAddressBuffer(_118).Load(((_8318 + 1u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_8318 + 2u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_8318 + 3u) << 2u))));
            float _8332 = _8329.w;
            float _8333 = _4203 * _4203;
            uint _8336 = (_117 + 2880u) >> 2u;
            float4 _8347 = asfloat(uint4(_739, heap_ByteAddressBuffer(_118).Load(((_8336 + 1u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_8336 + 2u) << 2u)), heap_ByteAddressBuffer(_118).Load(((_8336 + 3u) << 2u))));
            float _8352 = _8254.w - _8257;
            float _8356 = 1.0f - mad(_8329.z, _1646, _8329.y);
            float _8360 = log2(clamp(_8356, 0.0f, 1.0f));
            float _8361 = mad(_8352, clamp(mad(sqrt(mad(_4204, _4204, mad(_4202, _4202, _8333))), _8254.x, _8254.y), 0.0f, 1.0f), _8257);
            float _8362 = _8332 * _8360;
            float _8368 = exp2(_8362);
            float _8369 = mad(_8206.x, _8311.x, _8347.y);
            float _8370 = mad(_8206.y, _8311.y, _8347.z);
            float _8371 = mad(_8206.z, _8311.z, _8347.w);
            float _8372 = _8368 * _8369;
            float _8373 = abs(_8368);
            float _8377 = _8372;
            float _8378 = _8368 * _8370;
            float _8382 = _8378;
            float _8383 = _8368 * _8371;
            float _8387 = _8383;
            float _8388 = _8377 * _8361;
            float _8390 = abs(_8361);
            float _8393 = _8388;
            float _8394 = _8382 * _8361;
            float _8398 = _8394;
            float _8399 = _8387 * _8361;
            float _8403 = _8399;
            uint _8425;
            if (_8280 == (-1.0f))
            {
                _8425 = 1065353216u;
            }
            else
            {
                float _8404 = _1644 - _8277.y;
                float _8405 = _1645 - _8277.x;
                float _8406 = 1.0f - _8281;
                float _8407 = _8404 * _8404;
                float _8410 = 1.0f / _8406;
                float _8411 = (-0.0f) - _8281;
                float _8412 = mad(_8280, sqrt(mad(_8405, _8405, _8407)), _8411);
                float _8413 = _8412 * _8410;
                float _8419 = clamp(_8413, 0.0f, 1.0f);
                float _8420 = (-2.0f) * _8419;
                float _8421 = _8420 + 3.0f;
                float _8422 = _8419 * _8419;
                _8425 = asuint(mad(_8422, _8421, 9.9999997473787516355514526367188e-05f));
            }
            float _8426 = (-0.25f) + _4442;
            float _8428 = asfloat(_8425);
            float _8429 = _8398 * _8428;
            float _8431 = abs(_8428);
            float _8434 = _8429;
            float _8436 = _8393 * _8428;
            float _8440 = _8436;
            float _8441 = _8403 * _8428;
            float _8445 = _8441;
            float _8446 = _2153 * _6295;
            float _8450 = _8446;
            float _8451 = 1.33333337306976318359375f * _8426;
            float _8455 = clamp(_8451, 0.0f, 1.0f);
            float _8456 = asfloat(_4419 ? _3865 : 1065353216u);
            float _8458 = _8434 * _6448;
            float _8463 = _2148 * _6297;
            float _8467 = _8463;
            float _8468 = _2127 * _6294;
            float _8472 = _8468;
            float _8475 = _8440 * _6448;
            float _8480 = _8445 * _6448;
            float _8486 = _8450 * _8455;
            float _8488 = abs(_8455);
            float _8491 = _8486;
            float _8493 = asfloat(_8192);
            float _8494 = asfloat(_3451);
            float _8495 = _8493 * _8494;
            float _8501 = _6461 + (_6810);
            uint _8509;
            if (_252)
            {
                uint _8502 = min(_245, 2097151u);
                _8509 = view_shifts.Load(((_8502) << 2u));
            }
            else
            {
                _8509 = _248;
            }
            uint _8510 = 1224u + _8509;
            float _8517 = asfloat(heap_ByteAddressBuffer(_249).Load(((((_8510 < _8509) ? 1224u : _8510)) & 0xFFFFFFFCu)));
            float _8519 = _6467 + (_6816);
            float _8520 = _6473 + (_6821);
            float _8521 = asfloat(_8193);
            float _8522 = asfloat(_3452);
            float _8523 = _8521 * _8522;
            float _8530 = _8467 * _8455;
            float _8534 = _8530;
            float _8536 = asfloat(_8191);
            float _8537 = asfloat(_3450);
            float _8538 = _8536 * _8537;
            float _8545 = _8472 * _8455;
            float _8549 = _8545;
            float _8551 = _8522 + _2091;
            float _8552 = _8494 + _2097;
            float _8553 = _8537 + _2103;
            float _8560 = _8551 + _6537;
            uint _8561 = asuint(_8560);
            float _8562 = _8552 + _6538;
            uint _8563 = asuint(_8562);
            float _8564 = min(_8491, 0.0f);
            bool _8572 = (asuint(_8517) & 2147483647u) > 2139095040u;
            float _8574 = (((asuint(_8491) & 2147483647u) > 2139095040u) || _8572) ? min(_8564, _8517) : max(_8564, min(max(_8491, 0.0f), _8517));
            float _8575 = min(_8534, 0.0f);
            float _8583 = (((asuint(_8534) & 2147483647u) > 2139095040u) || _8572) ? min(_8575, _8517) : max(_8575, min(max(_8534, 0.0f), _8517));
            float _8584 = min(_8549, 0.0f);
            float _8592 = (((asuint(_8549) & 2147483647u) > 2139095040u) || _8572) ? min(_8584, _8517) : max(_8584, min(max(_8549, 0.0f), _8517));
            float _8595 = _8574 * _6448;
            _8600 = _1634 + _1613;
            _1563 = asuint(_8600);
            float _8601 = _8583 * _6448;
            float _8607 = _8592 * _6448;
            float _8612 = _8553 + _6539;
            uint _8613 = asuint(_8612);
            float _8614 = asfloat(_1149);
            float _8617 = mad(_8601, _8456, mad(mad(mad(_8456, _8440, _6738), _6448, _8501), _6537, mad(mad(_8475, _8456, _6474), _2091, _8523)));
            float _8618 = mad(_8595, _8456, mad(mad(mad(_8456, _8434, _6744), _6448, _8519), _6538, mad(mad(_8458, _8456, _6480), _2097, _8495)));
            float _8619 = mad(_8607, _8456, mad(mad(mad(_8456, _8445, _6804), _6448, _8520), _6539, mad(mad(_8480, _8456, _6485), _2103, _8538)));
            float _8626 = (((_8561 | _8563) & 2147483647u) == 0u) ? asfloat(_8561 & _8563) : max(_8560, _8562);
            uint _8628 = asuint(_8626);
            _8634 = (((_8628 | _8613) & 2147483647u) == 0u) ? asfloat(_8628 & _8613) : max(_8626, _8612);
            _8635 = asuint(_8634);
            float _8636 = asfloat(_4198);
            float _8645 = (((897988541u | _4198) & 2147483647u) == 0u) ? asfloat(897988541u & _4198) : max(9.9999999747524270787835121154785e-07f, _8636);
            float _8646 = asfloat(_4197);
            float _8653 = (((897988541u | _4197) & 2147483647u) == 0u) ? asfloat(897988541u & _4197) : max(9.9999999747524270787835121154785e-07f, _8646);
            float _8654 = asfloat(_4199);
            float _8661 = (((897988541u | _4199) & 2147483647u) == 0u) ? asfloat(897988541u & _4199) : max(9.9999999747524270787835121154785e-07f, _8654);
            if ((_8614 < _8600) ? (!(_1613 < _8614)) : true)
            {
                _1581 = _1580;
                _1583 = _1582;
                _1585 = _1584;
                _1595 = _1594;
                _1599 = _1598;
                _1601 = _1600;
                _1603 = _1602;
            }
            else
            {
                float _8664 = _8614 - _1613;
                float _8665 = 1.0f / _8645;
                float _8666 = (-1.44269502162933349609375f) * _8664;
                float _8668 = _8666;
                float _8669 = 1.0f / _8653;
                float _8670 = _8668 * _8636;
                float _8671 = abs(_8668);
                float _8676 = _8668 * _8646;
                float _8681 = _8668 * _8654;
                float _8686 = 1.0f / _8661;
                float _8687 = exp2(_8670);
                float _8688 = exp2(_8676);
                float _8689 = exp2(_8681);
                float _8690 = 1.0f - _8687;
                float _8691 = 1.0f - _8688;
                float _8692 = _8690 * _8617;
                float _8697 = _8692;
                float _8698 = asfloat(_1586);
                float _8699 = _8687 * _8698;
                float _8706 = 1.0f - _8689;
                float _8707 = _8691 * _8618;
                float _8712 = _8707;
                float _8713 = _8697 * _8665;
                float _8719 = _8706 * _8619;
                float _8724 = _8719;
                float _8725 = _8712 * _8669;
                float _8731 = asfloat(_1591);
                float _8732 = _8689 * _8731;
                float _8742 = _8724 * _8686;
                float _8748 = asfloat(_1589);
                float _8749 = _8688 * _8748;
                _1581 = 1u;
                _1583 = asuint(mad(_8742, _8731, asfloat(_1560)));
                _1585 = asuint(mad(_8725, _8748, asfloat(_1558)));
                _1595 = asuint(mad(_8713, _8698, asfloat(_1556)));
                _1599 = asuint(_8732);
                _1601 = asuint(_8699);
                _1603 = asuint(_8749);
            }
            float _8762 = (-1.44269502162933349609375f) * _1634;
            float _8764 = _8762;
            float _8765 = asfloat(_3447);
            float _8766 = 1.0f / _8765;
            bool _8767 = 0.0f < _8765;
            float _8768 = asfloat(_1578);
            float _8769 = _1613 - _8768;
            float _8771 = 1.0f + asfloat(_1611);
            _1612 = asuint(_8771);
            float _8772 = _8764 * _8636;
            float _8773 = abs(_8764);
            float _8778 = _8764 * _8654;
            float _8783 = _8764 * _8646;
            float _8788 = 1.0f / _8645;
            float _8789 = asfloat(_3449);
            float _8790 = _8789 * _8766;
            float _8792 = abs(_8766);
            float _8797 = asfloat(_3446);
            float _8798 = _8797 * _8766;
            float _8804 = exp2(_8772);
            float _8805 = exp2(_8783);
            float _8806 = exp2(_8778);
            float _8807 = 1.0f - _8804;
            float _8808 = 1.0f / _8661;
            float _8809 = _8807 * _8617;
            float _8814 = _8809;
            float _8815 = 1.0f - _8805;
            float _8816 = asfloat(_3448);
            float _8817 = _8816 * _8766;
            float _8823 = 1.0f - _8806;
            float _8824 = 1.0f / _8653;
            float _8825 = _8815 * _8618;
            float _8830 = _8825;
            float _8831 = _8814 * _8788;
            float _8836 = _8831;
            uint _8837 = asuint(_8836);
            float _8838 = _8823 * _8619;
            float _8843 = _8838;
            float _8844 = 1.0f / _1165;
            float _8845 = asfloat(_1586);
            float _8847 = mad(_8836, _8845, asfloat(_1556));
            _1557 = asuint(_8847);
            float _8848 = _8804 * _8845;
            _8853 = _8848;
            _1588 = asuint(_8853);
            float _8854 = _8843 * _8808;
            float _8859 = _8854;
            uint _8860 = asuint(_8859);
            float _8861 = _8830 * _8824;
            float _8866 = _8861;
            uint _8867 = asuint(_8866);
            float _8870 = asfloat(_1591);
            float _8872 = mad(_8859, _8870, asfloat(_1560));
            _1561 = asuint(_8872);
            float _8879 = (((_8837 | _8867) & 2147483647u) == 0u) ? asfloat(_8837 & _8867) : max(_8836, _8866);
            uint _8881 = asuint(_8879);
            float _8887 = (((_8881 | _8860) & 2147483647u) == 0u) ? asfloat(_8881 & _8860) : max(_8879, _8859);
            uint _8888 = asuint(_8887);
            float _8889 = asfloat(_1589);
            float _8891 = mad(_8866, _8889, asfloat(_1558));
            _1559 = asuint(_8891);
            float _8892 = _8853 * _8853;
            float _8893 = _8806 * _8870;
            _8898 = _8893;
            _1592 = asuint(_8898);
            float _8908 = (((730643660u | _8888) & 2147483647u) == 0u) ? asfloat(730643660u & _8888) : max(9.9999999600419720025001879548654e-13f, _8887);
            float _8909 = _8600 * _8844;
            float _8910 = abs(_8600);
            float _8915 = clamp(_8909, 0.0f, 1.0f);
            float _8916 = _8892 * _8892;
            float _8917 = _8805 * _8889;
            _8922 = _8917;
            _1590 = asuint(_8922);
            _1569 = asuint(mad(_8908, _1613, asfloat(_1568)));
            float _8926 = _8908 + asfloat(_1566);
            _1567 = asuint(_8926);
            _1575 = asuint(mad(asfloat(_8767 ? asuint(_8790) : 0u), _8908, asfloat(_1574)));
            _1573 = asuint(mad(asfloat(_8767 ? asuint(_8817) : 0u), _8908, asfloat(_1572)));
            _1571 = asuint(mad(asfloat(_8767 ? asuint(_8798) : 0u), _8908, asfloat(_1570)));
            _1579 = asuint(mad(_8916, _8769, _8768));
            float _8938 = _8908 + asfloat(_1576);
            _1577 = asuint(_8938);
            uint _9186;
            if (1.0f > _8915)
            {
                float _8940 = _1250 + (-1.0f);
                uint _8943 = (_117 + 2464u) >> 2u;
                float4 _8956 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_8943) << 2u)));
                float _8957 = _8956.x;
                float _8958 = _8956.y;
                float _8960 = _8956.w;
                uint _8963 = (_117 + 2480u) >> 2u;
                float4 _8976 = asfloat(heap_ByteAddressBuffer(_118).Load4(((_8963) << 2u)));
                float _8983 = _8976.w;
                float3 _8991 = asfloat(uint3(_739, _739, heap_ByteAddressBuffer(_118).Load(((((_117 + 2496u) >> 2u) + 2u) << 2u))));
                float _8992 = _8991.z;
                float _9000 = float(asuint(_8976.y));
                float _9001 = float(asuint(_8976.x));
                float _9002 = float(asuint(_8976.z));
                float _9003 = log2(mad(_8956.z, _8600, 1.0f));
                float _9004 = (-1.0f) + _9000;
                float _9006 = _9000 * _465;
                float _9011 = (-1.0f) + _9001;
                float _9013 = _9001 * _482;
                float _9018 = (-1.0f) + _9002;
                float _9020 = floor(_9006);
                float _9022 = floor(_9013);
                float _9024 = _8960 * _9003;
                float _9029 = _9024;
                uint _9031 = asuint(_9004) | asuint(_9020);
                float _9036 = _1249 + (-1.0f);
                uint _9038 = asuint(_9011) | asuint(_9022);
                float _9043 = _9002 * _9029;
                float _9069 = floor(_9043);
                float _9071 = asfloat(_1604);
                float _9072 = 1.0f - _9071;
                uint _9076 = asuint(_9018) | asuint(_9069);
                float _9087 = (((_1588 | _1590) & 2147483647u) == 0u) ? asfloat(_1588 & _1590) : max(_8853, _8922);
                uint _9089 = asuint(_9087);
                uint _9096 = uint(int(((_9076 & 2147483647u) == 0u) ? asfloat(_9076) : min(_9018, _9069)));
                float _9097 = 1.0f - ((((_9089 | _1592) & 2147483647u) == 0u) ? asfloat(_9089 & _1592) : max(_9087, _8898));
                float _9114 = float(int(_9096));
                float _9115 = _8957 * _8600;
                float _9120 = _8992 * _9114;
                float _9125 = _9120;
                float _9127 = _8983 * _9125;
                float _9134 = (-1.0f) + exp2(_9115);
                float _9135 = _8958 * _9134;
                float _9142 = (-1.0f) + exp2(_9127);
                float _9143 = mad(clamp(_9135, 0.0f, 1.0f), mad(mad(_8915, _9036, 1.0f), _1248, -0.100000001490116119384765625f), 0.100000001490116119384765625f);
                float _9145 = (-0.0f) - asfloat(heap_ByteAddressBuffer(_118).Load((((_117 + 2512u)) & 0xFFFFFFFCu)));
                float _9146 = mad(_9142, _9145, _8600);
                float _9152 = (-0.0f) - clamp(_9072, 0.0f, 1.0f);
                float _9154 = clamp(mad(_9152, _8915, heap_Texture3D_float4(min(table_lists.Load((((((_96 + 1120u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_58, float3(_482, _465, _9029), 0.0f).x), 0.0f, 1.0f);
                float _9155 = mad(0.100000001490116119384765625f, _9097, 1.0f);
                float _9156 = mad(_8940, _9154, 1.0f);
                float _9157 = _9071 - _9154;
                float _9164 = heap_Texture3D_float4(min(table_lists.Load((((((_96 + 1696u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).Load(int4(uint3(uint(int(((_9038 & 2147483647u) == 0u) ? asfloat(_9038) : min(_9011, _9022))), uint(int(((_9031 & 2147483647u) == 0u) ? asfloat(_9031) : min(_9004, _9020))), _9096), 0u)).x - (((asuint(_9146) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _9146));
                float _9165 = _9156 * _9143;
                float _9170 = _9165;
                float _9172 = _9155 * _9164;
                float _9177 = _9172;
                uint _9180 = asuint(_9170) | asuint(_9177);
                _1605 = asuint(((asuint(_9157) & 2147483647u) == 0u) ? 0.0f : max(0.0f, _9157));
                _9186 = asuint(((_9180 & 2147483647u) == 0u) ? asfloat(_9180) : min(_9170, _9177));
            }
            else
            {
                _1605 = _1604;
                _9186 = _1635;
            }
            _1608 = asuint((((1036831949u | _9186) & 2147483647u) == 0u) ? asfloat(1036831949u & _9186) : max(0.100000001490116119384765625f, asfloat(_9186)));
            if (_550)
            {
                float _9195 = 68.0f * _716;
                float _9198 = _9195;
                uint _9206;
                if (_689)
                {
                    uint _9199 = min(_682, 2097151u);
                    _9206 = view_shifts.Load(((_9199) << 2u));
                }
                else
                {
                    _9206 = _685;
                }
                uint _9207 = 576u + _9206;
                float _9215 = 1.0f / asfloat(heap_ByteAddressBuffer(_686).Load(((((_9207 < _9206) ? 576u : _9207)) & 0xFFFFFFFCu)));
                float _9216 = asfloat(_1593);
                float _9217 = _9216 * _9215;
                float _9219 = abs(_9215);
                float _9224 = _8600 * _9215;
                float _9231 = log2(mad(clamp(_9217, 0.0f, 1.0f), _717, 1.0f));
                float _9232 = log2(mad(clamp(_9224, 0.0f, 1.0f), _717, 1.0f));
                float _9233 = _9198 * _9231;
                float _9234 = abs(_9198);
                float _9239 = _9198 * _9232;
                uint _9244 = uint(int(_9233));
                uint _9245 = uint(int(_9239));
                if (int(_9244) < int(_9245))
                {
                    uint _9247 = 0u;
                    uint _9249 = _9244;
                    uint _9248;
                    uint _9250;
                    bool _9284;
                    for (;;)
                    {
                        heap_RWTexture3D_float4(min(table_lists.Load((((((_95 + 384u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint3(_381, _382, _9249)] = float4(_8847, _8891, _8872, 0.0f);
                        heap_RWTexture3D_float4(min(table_lists.Load((((((_95 + 352u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint3(_381, _382, _9249)] = float4(_8853, _8922, _8898, 1.0f);
                        _9250 = 1u + _9249;
                        _9248 = _9247 + 1u;
                        _9284 = (!(_9250 == _9245)) && (_9248 < 4096u);
                        if (_9284)
                        {
                            _9247 = _9248;
                            _9249 = _9250;
                            continue;
                        }
                        else
                        {
                            break;
                        }
                    }
                }
            }
            uint _1555 = _1554 + 1u;
            float _9298 = asfloat(_1597);
            _1565 = (_8600 > _1115) ? _1564 : asuint((((_1564 | _8635) & 2147483647u) == 0u) ? asfloat(_1564 & _8635) : max(asfloat(_1564), _8634));
            uint _1553 = _1552 + 1u;
            if (((int(_1555) > int(9999u)) ? false : (((0.0f < _9298) || (0.0f > _9298)) ? false : ((_8600 > _1046) ? false : ((_1164 >= _8898) ? ((_1164 >= _8922) ? (!(_1164 >= _8853)) : true) : true)))) && (_1553 < 4096u))
            {
                _1552 = _1553;
                _1554 = _1555;
                _1556 = _1557;
                _1558 = _1559;
                _1560 = _1561;
                _1562 = _1563;
                _1564 = _1565;
                _1566 = _1567;
                _1568 = _1569;
                _1570 = _1571;
                _1572 = _1573;
                _1574 = _1575;
                _1576 = _1577;
                _1578 = _1579;
                _1580 = _1581;
                _1582 = _1583;
                _1584 = _1585;
                _1586 = _1588;
                _1589 = _1590;
                _1591 = _1592;
                _1593 = _1563;
                _1594 = _1595;
                _1596 = _1597;
                _1598 = _1599;
                _1600 = _1601;
                _1602 = _1603;
                _1604 = _1605;
                _1606 = _1608;
                _1609 = _1610;
                _1611 = _1612;
                continue;
            }
            else
            {
                break;
            }
        }
        _9313 = _1557;
        _9314 = _1559;
        _9315 = _1561;
        _9316 = _1565;
        _9317 = _1567;
        _9318 = _1569;
        _9319 = _1571;
        _9320 = _1573;
        _9321 = _1575;
        _9322 = _1577;
        _9323 = _1579;
        _9324 = _1581;
        _9325 = _1583;
        _9326 = _1585;
        _9327 = _1588;
        _9328 = _1590;
        _9329 = _1592;
        _9330 = _1595;
        _9331 = _1597;
        _9332 = _1599;
        _9333 = _1601;
        _9334 = _1603;
        _9335 = _1563;
        _9336 = _1612;
        _9337 = _1563;
    }
    if (_550)
    {
        uint _9338 = 576u + _697;
        float _9345 = 1.0f / asfloat(heap_ByteAddressBuffer(_686).Load(((((_9338 < _697) ? 576u : _9338)) & 0xFFFFFFFCu)));
        float _9346 = asfloat(_9337);
        float _9347 = _9346 * _9345;
        float _9349 = abs(_9345);
        float _9355 = 68.0f * _716;
        float _9357 = _9355;
        float _9358 = log2(mad(clamp(_9347, 0.0f, 1.0f), _717, 1.0f));
        float _9359 = _9357 * _9358;
        float _9360 = abs(_9357);
        uint _9365 = uint(int(_9359));
        if (int(68u) > int(_9365))
        {
            float _9367 = _1046 * _9345;
            float _9374 = log2(mad(clamp(_9367, 0.0f, 1.0f), _717, 1.0f));
            float _9375 = _9357 * _9374;
            uint _9380 = uint(int(_9375));
            uint _9381 = 0u;
            uint _9383 = _9365;
            uint _9382;
            uint _9384;
            bool _9425;
            for (;;)
            {
                heap_RWTexture3D_float4(min(table_lists.Load((((((_95 + 384u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint3(_381, _382, _9383)] = float4(asfloat(_9313), asfloat(_9314), asfloat(_9315), 0.0f);
                heap_RWTexture3D_float4(min(table_lists.Load((((((_95 + 352u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint3(_381, _382, _9383)] = float4(asfloat(_9327), asfloat(_9328), asfloat(_9329), asfloat((int(_9383) > int(_9380)) ? 0u : 1065353216u));
                _9384 = 1u + _9383;
                _9382 = _9381 + 1u;
                _9425 = (!(68u == _9384)) && (_9382 < 4096u);
                if (_9425)
                {
                    _9381 = _9382;
                    _9383 = _9384;
                    continue;
                }
                else
                {
                    break;
                }
            }
        }
    }
    float _9426 = 1.0f - _1164;
    float _9428 = asfloat(_9328) - _1164;
    float _9430 = asfloat(_9329) - _1164;
    float _9432 = asfloat(_9334) - _1164;
    float _9434 = asfloat(_9332) - _1164;
    float _9435 = 1.0f / _9426;
    uint _9437 = WaveReadLaneFirst(asuint(_9435));
    uint _9438 = 56u + _202;
    uint _9448 = (_9437 >> 23u) & 255u;
    bool _9453 = _9448 == 255u;
    bool _9454 = (_9437 & 8388607u) == 0u;
    uint _9462 = _9453 ? 9u : ((_9448 == 0u) ? (_9454 ? 6u : 7u) : 8u);
    float _9477 = asfloat(_9327) - _1164;
    float _9479 = asfloat(_9333) - _1164;
    float _9482 = asfloat((((516u >> (((!_9454) && _9453) ? uint((_9437 & 4194304u) != 0u) : (((_9437 >> 31u) != 0u) ? (11u - _9462) : _9462))) & 1u) != 0u) ? (_9437 & 2147483647u) : _9437);
    float _9483 = _9482 * _9428;
    float _9484 = abs(_9482);
    float _9489 = clamp(_9483, 0.0f, 1.0f);
    float _9491 = _9482 * _9477;
    float _9496 = clamp(_9491, 0.0f, 1.0f);
    float _9498 = _9482 * _9430;
    float _9503 = clamp(_9498, 0.0f, 1.0f);
    float _9505 = _9482 * _9479;
    float _9512 = _9482 * _9432;
    float _9519 = _9482 * _9434;
    float _9526 = asfloat(_9335);
    uint _9701;
    uint _9702;
    uint _9703;
    uint _9704;
    uint _9705;
    uint _9706;
    uint _9707;
    uint _9708;
    uint _9709;
    if ((asfloat(heap_ByteAddressBuffer(_181).Load(((((_9438 < _202) ? 56u : _9438)) & 0xFFFFFFFCu))) < _9526) ? (!(0.0f < asfloat(_9331))) : true)
    {
        _9701 = asuint(_9503);
        _9702 = _9313;
        _9703 = _9314;
        _9704 = _9315;
        _9705 = _9317;
        _9706 = _9318;
        _9707 = _9323;
        _9708 = asuint(_9496);
        _9709 = asuint(_9489);
    }
    else
    {
        uint _9532 = 1772u + _260;
        uint _9536 = ((_9532 < _260) ? 1772u : _9532) >> 2u;
        float2 _9543 = asfloat(heap_ByteAddressBuffer(_249).Load2(((_9536) << 2u)));
        uint _9546 = 1760u + _260;
        uint _9550 = ((_9546 < _260) ? 1760u : _9546) >> 2u;
        float2 _9557 = asfloat(heap_ByteAddressBuffer(_249).Load2(((_9550) << 2u)));
        float4 _9576 = heap_Texture2D_float4(min(table_lists.Load((((((_96 + 608u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u)).SampleLevel(_58, float2(mad(_9557.x, mad(_9526, _551, _755), _9543.x), mad(_9557.y, mad(_9526, _552, _764), _9543.y)), 0.0f);
        float _9578 = _9576.x;
        float _9579 = _9576.y;
        float _9580 = _9576.z;
        uint _9582 = (_117 + 2576u) >> 2u;
        float2 _9589 = asfloat(heap_ByteAddressBuffer(_118).Load2(((_9582) << 2u)));
        uint _9600 = table_lists.Load((((((_96 + 192u) >> 5u) << 2u)) & 0xFFFFFFFCu));
        bool _9601 = int(_9600) < int(0u);
        uint _9615;
        if (!_9601)
        {
            uint _9608 = min(_9600, 2097151u);
            _9615 = view_shifts.Load(((_9608) << 2u));
        }
        else
        {
            _9615 = _9600 << 4u;
        }
        uint _9616 = 8u + _9615;
        float _9622 = asfloat(heap_ByteAddressBuffer(min((_9601 ? 606783u : _9600), 999999u)).Load(((((_9616 < _9615) ? 8u : _9616)) & 0xFFFFFFFCu)));
        float _9624 = clamp(mad(_9526, _9589.x, _9589.y), 0.0f, 1.0f);
        uint _9625 = asuint(_9624);
        float _9633 = (((1028443341u | _9625) & 2147483647u) == 0u) ? asfloat(1028443341u & _9625) : max(0.0500000007450580596923828125f, _9624);
        float _9634 = _9622 * _9579;
        float _9635 = abs(_9622);
        float _9639 = _9634;
        uint _9640 = asuint(_9639);
        float _9641 = _9622 * _9580;
        float _9645 = _9641;
        uint _9646 = asuint(_9645);
        float _9647 = _9622 * _9578;
        float _9651 = _9647;
        uint _9652 = asuint(_9651);
        float _9653 = _9639 * _9489;
        float _9659 = _9645 * _9503;
        float _9665 = _9651 * _9496;
        float _9677 = (((_9652 | _9640) & 2147483647u) == 0u) ? asfloat(_9652 & _9640) : max(_9651, _9639);
        uint _9679 = asuint(_9677);
        float _9685 = (((_9679 | _9646) & 2147483647u) == 0u) ? asfloat(_9679 & _9646) : max(_9677, _9645);
        float _9699 = _9685 + asfloat(_9317);
        _9701 = 0u;
        _9702 = asuint(mad(_9665, _9633, asfloat(_9313)));
        _9703 = asuint(mad(_9653, _9633, asfloat(_9314)));
        _9704 = asuint(mad(_9659, _9633, asfloat(_9315)));
        _9705 = asuint(_9699);
        _9706 = asuint(mad(_9685, _9526, asfloat(_9318)));
        _9707 = _9335;
        _9708 = 0u;
        _9709 = 0u;
    }
    float _9712 = _754 + _754;
    bool _9713 = (0u != _9324) || (0u == _1150);
    float _9718 = asfloat(_9707);
    uint _9720 = _9707 | _366;
    uint _9774;
    uint _9775;
    uint _9776;
    if (_9712 > _365)
    {
        uint _9732 = (_117 + 2576u) >> 2u;
        float2 _9739 = asfloat(heap_ByteAddressBuffer(_118).Load2(((_9732) << 2u)));
        float _9743 = clamp(mad(_365, _9739.x, _9739.y), 0.0f, 1.0f);
        uint _9744 = asuint(_9743);
        float _9751 = (((1028443341u | _9744) & 2147483647u) == 0u) ? asfloat(1028443341u & _9744) : max(0.0500000007450580596923828125f, _9743);
        float _9752 = asfloat(_9708);
        float _9753 = _9751 * _9752;
        float _9754 = abs(_9751);
        float _9760 = asfloat(_9709);
        float _9761 = _9751 * _9760;
        float _9767 = asfloat(_9701);
        float _9768 = _9751 * _9767;
        _9774 = asuint(_9768);
        _9775 = asuint(_9753);
        _9776 = asuint(_9761);
    }
    else
    {
        _9774 = _9701;
        _9775 = _9708;
        _9776 = _9709;
    }
    float _9777 = asfloat(_9705);
    float _9778 = 1.0f / _9777;
    bool _9779 = 0.0f < _9777;
    float _9780 = asfloat(_9322);
    float _9781 = 1.0f / _9780;
    bool _9782 = 0.0f < _9780;
    float _9791 = asfloat(_9706);
    float _9792 = _9791 * _9778;
    float _9799 = asfloat(_9321);
    float _9800 = _9799 * _9781;
    float _9802 = abs(_9781);
    uint _9807 = _9779 ? asuint(_9792) : _9706;
    float _9810 = asfloat(_9320);
    float _9811 = _9810 * _9781;
    float _9817 = asfloat(_9319);
    float _9818 = _9817 * _9781;
    float _9825 = 0.5f - _465;
    uint _9828 = (_117 + 2576u) >> 2u;
    float2 _9835 = asfloat(heap_ByteAddressBuffer(_118).Load2(((_9828) << 2u)));
    uint _9840 = (_653 + 416u) >> 2u;
    float4 _9850 = asfloat(uint4(heap_ByteAddressBuffer(_654).Load(((_9840) << 2u)), heap_ByteAddressBuffer(_654).Load(((_9840 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_654).Load(((_9840 + 3u) << 2u))));
    float _9851 = _9850.x;
    float _9852 = _9850.y;
    float _9853 = _9850.w;
    uint _9855 = (_653 + 432u) >> 2u;
    float4 _9865 = asfloat(uint4(heap_ByteAddressBuffer(_654).Load(((_9855) << 2u)), heap_ByteAddressBuffer(_654).Load(((_9855 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_654).Load(((_9855 + 3u) << 2u))));
    uint _9870 = (_653 + 448u) >> 2u;
    float4 _9880 = asfloat(uint4(heap_ByteAddressBuffer(_654).Load(((_9870) << 2u)), heap_ByteAddressBuffer(_654).Load(((_9870 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_654).Load(((_9870 + 3u) << 2u))));
    uint _9886 = (_653 + 464u) >> 2u;
    float4 _9896 = asfloat(uint4(heap_ByteAddressBuffer(_654).Load(((_9886) << 2u)), heap_ByteAddressBuffer(_654).Load(((_9886 + 1u) << 2u)), _739, heap_ByteAddressBuffer(_654).Load(((_9886 + 3u) << 2u))));
    float _9902 = asfloat((_9779 || (0.0f > _9777)) ? _9807 : ((_9718 > _1151) ? asuint(((_9720 & 2147483647u) == 0u) ? asfloat(_9720) : min(_9718, _365)) : _366));
    uint _9914 = table_lists.Load((((((_96 + 192u) >> 5u) << 2u)) & 0xFFFFFFFCu));
    bool _9915 = int(_9914) < int(0u);
    uint _9929;
    if (!_9915)
    {
        uint _9922 = min(_9914, 2097151u);
        _9929 = view_shifts.Load(((_9922) << 2u));
    }
    else
    {
        _9929 = _9914 << 4u;
    }
    uint _9930 = 4u + _9929;
    float _9936 = asfloat(heap_ByteAddressBuffer(min((_9915 ? 606783u : _9914), 999999u)).Load(((((_9930 < _9929) ? 4u : _9930)) & 0xFFFFFFFCu)));
    float _9938 = mad(_9902, _551, _755) + asfloat(_9782 ? asuint(_9800) : 0u);
    float _9940 = mad(_9902, _552, _764) + asfloat(_9782 ? asuint(_9811) : 0u);
    float _9941 = 1.0f / ((((1065353216u | _9336) & 2147483647u) == 0u) ? asfloat(1065353216u & _9336) : max(1.0f, asfloat(_9336)));
    float _9942 = 0.5f - _482;
    float _9944 = mad(_9902, _553, _775) + asfloat(_9782 ? asuint(_9818) : 0u);
    float _9945 = _670 + _9938;
    float _9946 = _671 + _9940;
    float _9947 = _672 + _9944;
    float _9950 = clamp(mad(asfloat(_1149), _9835.x, _9835.y), 0.0f, 1.0f);
    uint _9951 = asuint(_9950);
    float _9952 = _9777 * _9941;
    float _9958 = _9853 * _9945;
    float _9960 = abs(_9945);
    float _9964 = _9851 * _9945;
    float _9969 = _9852 * _9945;
    float _9980 = (((1028443341u | _9951) & 2147483647u) == 0u) ? asfloat(1028443341u & _9951) : max(0.0500000007450580596923828125f, _9950);
    float _9984 = asfloat(_9702);
    float _9985 = _9936 * _9984;
    float _9986 = abs(_9936);
    float _9990 = _9985;
    float _9991 = asfloat(_9713 ? asuint(clamp(_9505, 0.0f, 1.0f)) : _9708);
    float _9992 = _9980 * _9991;
    float _9993 = abs(_9980);
    float _10001 = asfloat(_9713 ? asuint(clamp(_9512, 0.0f, 1.0f)) : _9709);
    float _10002 = _9980 * _10001;
    float _10007 = asfloat(_9713 ? asuint(clamp(_9519, 0.0f, 1.0f)) : _9701);
    float _10008 = _9980 * _10007;
    float _10013 = _9896.w + mad(_9880.w, _9947, mad(_9865.w, _9946, _9958));
    float _10014 = _9896.x + mad(_9880.x, _9947, mad(_9865.x, _9946, _9964));
    float _10015 = _9896.y + mad(_9880.y, _9947, mad(_9865.y, _9946, _9969));
    float _10016 = asfloat(_9704);
    float _10017 = _9936 * _10016;
    float _10021 = _10017;
    float _10022 = asfloat(_9703);
    float _10023 = _9936 * _10022;
    float _10027 = _10023;
    float _10028 = 1.0f / _10013;
    float _10029 = asfloat(_9713 ? _9330 : _9702);
    float _10030 = _9936 * _10029;
    float _10035 = asfloat(_9713 ? _9326 : _9703);
    float _10036 = _9936 * _10035;
    float _10041 = asfloat(_9713 ? _9325 : _9704);
    float _10042 = _9936 * _10041;
    heap_RWTexture2D_float4(min(table_lists.Load((((((_95 + 512u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_346, _345)] = float4(_9990, _10027, _10021, 0.0f);
    float _10062 = 0.7153999805450439453125f * _10027;
    heap_RWTexture2D_float4(min(table_lists.Load((((((_95 + 448u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_346, _345)] = float4(_10030, _10036, _10042, 0.0f);
    float _10080 = asfloat(_9775);
    float _10081 = asfloat(_9776);
    float _10082 = asfloat(_9774);
    heap_RWTexture2D_float4(min(table_lists.Load((((((_95 + 320u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_346, _345)] = float4(_10080, _10081, _10082, 0.0f);
    float _10098 = _10014 * _10028;
    float _10100 = abs(_10028);
    float _10104 = _10015 * _10028;
    heap_RWTexture2D_float4(min(table_lists.Load((((((_95 + 288u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_346, _345)] = float4(_9992, _10002, _10008, 0.0f);
    float _10143 = (((_9775 | _9776) & 2147483647u) == 0u) ? asfloat(_9775 & _9776) : max(_10080, _10081);
    uint _10145 = asuint(_10143);
    heap_RWTexture2D_float4(min(table_lists.Load((((((_95 + 480u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_346, _345)] = float4(mad(0.5f, _10098, _9942), mad(-0.5f, _10104, _9825), asfloat(_9807), _9952);
    uint _10176 = min(table_lists.Load((((((_95 + 576u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
    heap_RWTexture2D_float4(_10176)[uint2(_346, _345)] = float4((((897988541u | _9316) & 2147483647u) == 0u) ? asfloat(897988541u & _9316) : max(9.9999999747524270787835121154785e-07f, asfloat(_9316)), heap_RWTexture2D_float4(_10176)[uint2(_346, _345)].yzw);
    uint _10196 = min(table_lists.Load((((((_95 + 416u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u);
    float4 _10199 = heap_RWTexture2D_float4(_10196)[uint2(_346, _345)];
    heap_RWTexture2D_float4(_10196)[uint2(_346, _345)] = float4(mad(_10199.x, (((_10145 | _9774) & 2147483647u) == 0u) ? asfloat(_10145 & _9774) : max(_10143, _10082), mad(0.07209999859333038330078125f, _10021, mad(0.2125000059604644775390625f, _9990, _10062))), _10199.yzw);
    heap_RWTexture2D_float4(min(table_lists.Load((((((_95 + 544u) >> 5u) << 2u)) & 0xFFFFFFFCu)), 999999u))[uint2(_346, _345)] = 0.0f.xxxx;
}

[numthreads(8, 4, 1)]
void main(SPIRV_Cross_Input stage_input)
{
    gl_WorkGroupID = stage_input.gl_WorkGroupID;
    gl_LocalInvocationID = stage_input.gl_LocalInvocationID;
    comp_main();
}
