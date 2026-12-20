/*Copyright (c) 2003-2004, Mark Borgerding
  Lots of modifications by Jean-Marc Valin
  Copyright (c) 2005-2007, Xiph.Org Foundation
  Copyright (c) 2008,      Xiph.Org Foundation, CSIRO

  All rights reserved.

  Redistribution and use in source and binary forms, with or without
   modification, are permitted provided that the following conditions are met:

    * Redistributions of source code must retain the above copyright notice,
       this list of conditions and the following disclaimer.
    * Redistributions in binary form must reproduce the above copyright notice,
       this list of conditions and the following disclaimer in the
       documentation and/or other materials provided with the distribution.

  THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
  AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
  IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
  ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE
  LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
  CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
  SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
  INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
  CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
  ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
  POSSIBILITY OF SUCH DAMAGE.*/

/* This code is originally from Mark Borgerding's KISS-FFT but has been
   heavily modified to better suit Opus */

#ifndef SKIP_CONFIG_H
#  ifdef HAVE_CONFIG_H
#    include "config.h"
#  endif
#endif

#include "_kiss_fft_guts.h"
#include "arch.h"
#include "os_support.h"
#include "mathops.h"
#include "stack_alloc.h"

#if defined(__AVX2__) && (defined(__FMA__) || defined(_MSC_VER)) && !defined(FIXED_POINT)
#include <immintrin.h>
#define VIVIVI_KISS_FFT_AVX2 1

static OPUS_INLINE __m256 vivivi_cpx_mul_avx(__m256 a, __m256 b)
{
   __m256 a_r = _mm256_moveldup_ps(a);
   __m256 a_i = _mm256_movehdup_ps(a);
   __m256 b_s = _mm256_shuffle_ps(b, b, 0xB1);
   return _mm256_fmaddsub_ps(a_r, b, _mm256_mul_ps(a_i, b_s));
}
#endif

/* The guts header contains all the multiplication and addition macros that are defined for
   complex numbers.  It also delares the kf_ internal functions.
*/

static void kf_bfly2(
                     kiss_fft_cpx * Fout,
                     int m,
                     int N
                    )
{
   kiss_fft_cpx * Fout2;
   int i;
   (void)m;
#ifdef CUSTOM_MODES
   if (m==1)
   {
      celt_assert(m==1);
      for (i=0;i<N;i++)
      {
         kiss_fft_cpx t;
         Fout2 = Fout + 1;
         t = *Fout2;
         C_SUB( *Fout2 ,  *Fout , t );
         C_ADDTO( *Fout ,  t );
         Fout += 2;
      }
   } else
#endif
   {
      opus_val16 tw;
      tw = QCONST16(0.7071067812f, 15);
      /* We know that m==4 here because the radix-2 is just after a radix-4 */
      celt_assert(m==4);
#ifdef VIVIVI_KISS_FFT_AVX2
      {
         const __m256 w  = _mm256_setr_ps(1.0f, 0.0f,  tw, -tw,  0.0f, -1.0f, -tw, -tw);
         const __m256 ws = _mm256_setr_ps(0.0f, 1.0f, -tw,  tw, -1.0f,  0.0f, -tw, -tw);
         for (i=0;i<N;i++)
         {
            __m256 a = _mm256_loadu_ps((const float *)Fout);
            __m256 b = _mm256_loadu_ps((const float *)(Fout + 4));
            __m256 b_r = _mm256_moveldup_ps(b);
            __m256 b_i = _mm256_movehdup_ps(b);
            __m256 t = _mm256_fmaddsub_ps(b_r, w, _mm256_mul_ps(b_i, ws));
            _mm256_storeu_ps((float *)Fout, _mm256_add_ps(a, t));
            _mm256_storeu_ps((float *)(Fout + 4), _mm256_sub_ps(a, t));
            Fout += 8;
         }
      }
#else
      for (i=0;i<N;i++)
      {
         kiss_fft_cpx t;
         Fout2 = Fout + 4;
         t = Fout2[0];
         C_SUB( Fout2[0] ,  Fout[0] , t );
         C_ADDTO( Fout[0] ,  t );

         t.r = S_MUL(ADD32_ovflw(Fout2[1].r, Fout2[1].i), tw);
         t.i = S_MUL(SUB32_ovflw(Fout2[1].i, Fout2[1].r), tw);
         C_SUB( Fout2[1] ,  Fout[1] , t );
         C_ADDTO( Fout[1] ,  t );

         t.r = Fout2[2].i;
         t.i = -Fout2[2].r;
         C_SUB( Fout2[2] ,  Fout[2] , t );
         C_ADDTO( Fout[2] ,  t );

         t.r = S_MUL(SUB32_ovflw(Fout2[3].i, Fout2[3].r), tw);
         t.i = S_MUL(NEG32_ovflw(ADD32_ovflw(Fout2[3].i, Fout2[3].r)), tw);
         C_SUB( Fout2[3] ,  Fout[3] , t );
         C_ADDTO( Fout[3] ,  t );
         Fout += 8;
      }
#endif
   }
}

static void kf_bfly4(
                     kiss_fft_cpx * Fout,
                     const size_t fstride,
                     const kiss_fft_state *st,
                     int m,
                     int N,
                     int mm
                    )
{
   int i;

   if (m==1)
   {
      /* Degenerate case where all the twiddles are 1. */
      i = 0;
#ifdef VIVIVI_KISS_FFT_AVX2
      {
         const __m256 sign_addsub = _mm256_setr_ps(1.0f, 1.0f, -1.0f, -1.0f, 1.0f, 1.0f, -1.0f, -1.0f);
         const __m256 sign_13 = _mm256_setr_ps(1.0f, -1.0f, -1.0f, 1.0f, 1.0f, -1.0f, -1.0f, 1.0f);
         for (; i + 2 <= N; i += 2)
         {
            __m256 a = _mm256_loadu_ps((const float *)Fout);
            __m256 b = _mm256_loadu_ps((const float *)(Fout + 4));
            __m256 x0 = _mm256_permute2f128_ps(a, b, 0x20);
            __m256 x2 = _mm256_permute2f128_ps(a, b, 0x31);
            __m256 add02 = _mm256_add_ps(x0, x2);
            __m256 sub02 = _mm256_sub_ps(x0, x2);
            __m256 lo_t0 = _mm256_shuffle_ps(add02, add02, 0x44);
            __m256 hi_s1 = _mm256_shuffle_ps(add02, add02, 0xEE);
            __m256 out02 = _mm256_fmadd_ps(hi_s1, sign_addsub, lo_t0);
            __m256 lo_s0 = _mm256_shuffle_ps(sub02, sub02, 0x44);
            __m256 hi_d1 = _mm256_shuffle_ps(sub02, sub02, 0xEE);
            __m256 hi_d1_rot = _mm256_shuffle_ps(hi_d1, hi_d1, 0xB1);
            __m256 out13 = _mm256_fmadd_ps(hi_d1_rot, sign_13, lo_s0);
            __m256 r_a = _mm256_castpd_ps(_mm256_unpacklo_pd(_mm256_castps_pd(out02), _mm256_castps_pd(out13)));
            __m256 r_b = _mm256_castpd_ps(_mm256_unpackhi_pd(_mm256_castps_pd(out02), _mm256_castps_pd(out13)));
            _mm256_storeu_ps((float *)Fout, _mm256_permute2f128_ps(r_a, r_b, 0x20));
            _mm256_storeu_ps((float *)(Fout + 4), _mm256_permute2f128_ps(r_a, r_b, 0x31));
            Fout += 8;
         }
      }
#endif
      for (; i < N; i++)
      {
         kiss_fft_cpx scratch0, scratch1;

         C_SUB( scratch0 , *Fout, Fout[2] );
         C_ADDTO(*Fout, Fout[2]);
         C_ADD( scratch1 , Fout[1] , Fout[3] );
         C_SUB( Fout[2], *Fout, scratch1 );
         C_ADDTO( *Fout , scratch1 );
         C_SUB( scratch1 , Fout[1] , Fout[3] );

         Fout[1].r = ADD32_ovflw(scratch0.r, scratch1.i);
         Fout[1].i = SUB32_ovflw(scratch0.i, scratch1.r);
         Fout[3].r = SUB32_ovflw(scratch0.r, scratch1.i);
         Fout[3].i = ADD32_ovflw(scratch0.i, scratch1.r);
         Fout+=4;
      }
   } else {
      int j;
      kiss_fft_cpx scratch[6];
      const kiss_twiddle_cpx *tw1,*tw2,*tw3;
      const int m2=2*m;
      const int m3=3*m;
      kiss_fft_cpx * Fout_beg = Fout;
      for (i=0;i<N;i++)
      {
         Fout = Fout_beg + i*mm;
         tw3 = tw2 = tw1 = st->twiddles;
         /* m is guaranteed to be a multiple of 4. */
         j = 0;
#ifdef VIVIVI_KISS_FFT_AVX2
         {
            const __m256 sign_pn = _mm256_setr_ps(1.0f, -1.0f, 1.0f, -1.0f, 1.0f, -1.0f, 1.0f, -1.0f);
            const size_t fs2 = fstride * 2;
            const size_t fs3 = fstride * 3;
            if (fstride == 1)
            {
               for (; j + 4 <= m; j += 4)
               {
                  __m256 x0 = _mm256_loadu_ps((const float *)Fout);
                  __m256 x1 = _mm256_loadu_ps((const float *)(Fout + m));
                  __m256 x2 = _mm256_loadu_ps((const float *)(Fout + m2));
                  __m256 x3 = _mm256_loadu_ps((const float *)(Fout + m3));
                  __m256 w1 = _mm256_loadu_ps((const float *)tw1);
                  __m256 w2 = _mm256_setr_ps(
                      tw2[0].r, tw2[0].i,
                      tw2[2].r, tw2[2].i,
                      tw2[4].r, tw2[4].i,
                      tw2[6].r, tw2[6].i);
                  __m256 w3 = _mm256_setr_ps(
                      tw3[0].r, tw3[0].i,
                      tw3[3].r, tw3[3].i,
                      tw3[6].r, tw3[6].i,
                      tw3[9].r, tw3[9].i);
                  __m256 s0 = vivivi_cpx_mul_avx(x1, w1);
                  __m256 s1 = vivivi_cpx_mul_avx(x2, w2);
                  __m256 s2 = vivivi_cpx_mul_avx(x3, w3);
                  __m256 s5 = _mm256_sub_ps(x0, s1);
                  __m256 xp = _mm256_add_ps(x0, s1);
                  __m256 s3 = _mm256_add_ps(s0, s2);
                  __m256 s4 = _mm256_sub_ps(s0, s2);
                  __m256 s4_rot = _mm256_mul_ps(_mm256_shuffle_ps(s4, s4, 0xB1), sign_pn);
                  _mm256_storeu_ps((float *)Fout, _mm256_add_ps(xp, s3));
                  _mm256_storeu_ps((float *)(Fout + m2), _mm256_sub_ps(xp, s3));
                  _mm256_storeu_ps((float *)(Fout + m), _mm256_add_ps(s5, s4_rot));
                  _mm256_storeu_ps((float *)(Fout + m3), _mm256_sub_ps(s5, s4_rot));
                  tw1 += 4;
                  tw2 += 8;
                  tw3 += 12;
                  Fout += 4;
               }
            } else {
               for (; j + 4 <= m; j += 4)
               {
                  __m256 x0 = _mm256_loadu_ps((const float *)Fout);
                  __m256 x1 = _mm256_loadu_ps((const float *)(Fout + m));
                  __m256 x2 = _mm256_loadu_ps((const float *)(Fout + m2));
                  __m256 x3 = _mm256_loadu_ps((const float *)(Fout + m3));
                  __m256 w1 = _mm256_setr_ps(
                      tw1[0].r, tw1[0].i,
                      tw1[fstride].r, tw1[fstride].i,
                      tw1[fs2].r, tw1[fs2].i,
                      tw1[fs3].r, tw1[fs3].i);
                  __m256 w2 = _mm256_setr_ps(
                      tw2[0].r, tw2[0].i,
                      tw2[fs2].r, tw2[fs2].i,
                      tw2[fs2*2].r, tw2[fs2*2].i,
                      tw2[fs2*3].r, tw2[fs2*3].i);
                  __m256 w3 = _mm256_setr_ps(
                      tw3[0].r, tw3[0].i,
                      tw3[fs3].r, tw3[fs3].i,
                      tw3[fs3*2].r, tw3[fs3*2].i,
                      tw3[fs3*3].r, tw3[fs3*3].i);
                  __m256 s0 = vivivi_cpx_mul_avx(x1, w1);
                  __m256 s1 = vivivi_cpx_mul_avx(x2, w2);
                  __m256 s2 = vivivi_cpx_mul_avx(x3, w3);
                  __m256 s5 = _mm256_sub_ps(x0, s1);
                  __m256 xp = _mm256_add_ps(x0, s1);
                  __m256 s3 = _mm256_add_ps(s0, s2);
                  __m256 s4 = _mm256_sub_ps(s0, s2);
                  __m256 s4_rot = _mm256_mul_ps(_mm256_shuffle_ps(s4, s4, 0xB1), sign_pn);
                  _mm256_storeu_ps((float *)Fout, _mm256_add_ps(xp, s3));
                  _mm256_storeu_ps((float *)(Fout + m2), _mm256_sub_ps(xp, s3));
                  _mm256_storeu_ps((float *)(Fout + m), _mm256_add_ps(s5, s4_rot));
                  _mm256_storeu_ps((float *)(Fout + m3), _mm256_sub_ps(s5, s4_rot));
                  tw1 += fstride * 4;
                  tw2 += fs2 * 4;
                  tw3 += fs3 * 4;
                  Fout += 4;
               }
            }
         }
#endif
         for (;j<m;j++)
         {
            C_MUL(scratch[0],Fout[m] , *tw1 );
            C_MUL(scratch[1],Fout[m2] , *tw2 );
            C_MUL(scratch[2],Fout[m3] , *tw3 );

            C_SUB( scratch[5] , *Fout, scratch[1] );
            C_ADDTO(*Fout, scratch[1]);
            C_ADD( scratch[3] , scratch[0] , scratch[2] );
            C_SUB( scratch[4] , scratch[0] , scratch[2] );
            C_SUB( Fout[m2], *Fout, scratch[3] );
            tw1 += fstride;
            tw2 += fstride*2;
            tw3 += fstride*3;
            C_ADDTO( *Fout , scratch[3] );

            Fout[m].r = ADD32_ovflw(scratch[5].r, scratch[4].i);
            Fout[m].i = SUB32_ovflw(scratch[5].i, scratch[4].r);
            Fout[m3].r = SUB32_ovflw(scratch[5].r, scratch[4].i);
            Fout[m3].i = ADD32_ovflw(scratch[5].i, scratch[4].r);
            ++Fout;
         }
      }
   }
}


#ifndef RADIX_TWO_ONLY

static void kf_bfly3(
                     kiss_fft_cpx * Fout,
                     const size_t fstride,
                     const kiss_fft_state *st,
                     int m,
                     int N,
                     int mm
                    )
{
   int i;
   size_t k;
   const size_t m2 = 2*m;
   const kiss_twiddle_cpx *tw1,*tw2;
   kiss_fft_cpx scratch[5];
   kiss_twiddle_cpx epi3;

   kiss_fft_cpx * Fout_beg = Fout;
#ifdef FIXED_POINT
   /*epi3.r = -16384;*/ /* Unused */
   epi3.i = -28378;
#else
   epi3 = st->twiddles[fstride*m];
#endif
   for (i=0;i<N;i++)
   {
      Fout = Fout_beg + i*mm;
      tw1=tw2=st->twiddles;
      /* For non-custom modes, m is guaranteed to be a multiple of 4. */
      k=m;
      do {

         C_MUL(scratch[1],Fout[m] , *tw1);
         C_MUL(scratch[2],Fout[m2] , *tw2);

         C_ADD(scratch[3],scratch[1],scratch[2]);
         C_SUB(scratch[0],scratch[1],scratch[2]);
         tw1 += fstride;
         tw2 += fstride*2;

         Fout[m].r = SUB32_ovflw(Fout->r, HALF_OF(scratch[3].r));
         Fout[m].i = SUB32_ovflw(Fout->i, HALF_OF(scratch[3].i));

         C_MULBYSCALAR( scratch[0] , epi3.i );

         C_ADDTO(*Fout,scratch[3]);

         Fout[m2].r = ADD32_ovflw(Fout[m].r, scratch[0].i);
         Fout[m2].i = SUB32_ovflw(Fout[m].i, scratch[0].r);

         Fout[m].r = SUB32_ovflw(Fout[m].r, scratch[0].i);
         Fout[m].i = ADD32_ovflw(Fout[m].i, scratch[0].r);

         ++Fout;
      } while(--k);
   }
}


#ifndef OVERRIDE_kf_bfly5
static void kf_bfly5(
                     kiss_fft_cpx * Fout,
                     const size_t fstride,
                     const kiss_fft_state *st,
                     int m,
                     int N,
                     int mm
                    )
{
   kiss_fft_cpx *Fout0,*Fout1,*Fout2,*Fout3,*Fout4;
   int i, u;
   kiss_fft_cpx scratch[13];
   const kiss_twiddle_cpx *tw;
   kiss_twiddle_cpx ya,yb;
   kiss_fft_cpx * Fout_beg = Fout;

#ifdef FIXED_POINT
   ya.r = 10126;
   ya.i = -31164;
   yb.r = -26510;
   yb.i = -19261;
#else
   ya = st->twiddles[fstride*m];
   yb = st->twiddles[fstride*2*m];
#endif
   tw=st->twiddles;

   for (i=0;i<N;i++)
   {
      Fout = Fout_beg + i*mm;
      Fout0=Fout;
      Fout1=Fout0+m;
      Fout2=Fout0+2*m;
      Fout3=Fout0+3*m;
      Fout4=Fout0+4*m;

      /* For non-custom modes, m is guaranteed to be a multiple of 4. */
      u = 0;
#ifdef VIVIVI_KISS_FFT_AVX2
      {
         const __m256 yar = _mm256_set1_ps(ya.r);
         const __m256 yai = _mm256_set1_ps(ya.i);
         const __m256 ybr = _mm256_set1_ps(yb.r);
         const __m256 ybi = _mm256_set1_ps(yb.i);
         const __m256 sign_pn = _mm256_setr_ps(1.0f, -1.0f, 1.0f, -1.0f, 1.0f, -1.0f, 1.0f, -1.0f);
         for (; u + 4 <= m; u += 4)
         {
            const size_t t1i = (size_t)u * fstride;
            const size_t t2i = 2 * t1i;
            const size_t t3i = 3 * t1i;
            const size_t t4i = 4 * t1i;
            __m256 w1 = _mm256_setr_ps(
                tw[t1i].r, tw[t1i].i,
                tw[t1i + fstride].r, tw[t1i + fstride].i,
                tw[t1i + 2*fstride].r, tw[t1i + 2*fstride].i,
                tw[t1i + 3*fstride].r, tw[t1i + 3*fstride].i);
            __m256 w2 = _mm256_setr_ps(
                tw[t2i].r, tw[t2i].i,
                tw[t2i + 2*fstride].r, tw[t2i + 2*fstride].i,
                tw[t2i + 4*fstride].r, tw[t2i + 4*fstride].i,
                tw[t2i + 6*fstride].r, tw[t2i + 6*fstride].i);
            __m256 w3 = _mm256_setr_ps(
                tw[t3i].r, tw[t3i].i,
                tw[t3i + 3*fstride].r, tw[t3i + 3*fstride].i,
                tw[t3i + 6*fstride].r, tw[t3i + 6*fstride].i,
                tw[t3i + 9*fstride].r, tw[t3i + 9*fstride].i);
            __m256 w4 = _mm256_setr_ps(
                tw[t4i].r, tw[t4i].i,
                tw[t4i + 4*fstride].r, tw[t4i + 4*fstride].i,
                tw[t4i + 8*fstride].r, tw[t4i + 8*fstride].i,
                tw[t4i + 12*fstride].r, tw[t4i + 12*fstride].i);
            __m256 s0 = _mm256_loadu_ps((const float *)Fout0);
            __m256 s1 = vivivi_cpx_mul_avx(_mm256_loadu_ps((const float *)Fout1), w1);
            __m256 s2 = vivivi_cpx_mul_avx(_mm256_loadu_ps((const float *)Fout2), w2);
            __m256 s3 = vivivi_cpx_mul_avx(_mm256_loadu_ps((const float *)Fout3), w3);
            __m256 s4 = vivivi_cpx_mul_avx(_mm256_loadu_ps((const float *)Fout4), w4);
            __m256 s7 = _mm256_add_ps(s1, s4);
            __m256 s10 = _mm256_sub_ps(s1, s4);
            __m256 s8 = _mm256_add_ps(s2, s3);
            __m256 s9 = _mm256_sub_ps(s2, s3);
            __m256 s10_s = _mm256_shuffle_ps(s10, s10, 0xB1);
            __m256 s9_s = _mm256_shuffle_ps(s9, s9, 0xB1);
            _mm256_storeu_ps((float *)Fout0, _mm256_add_ps(s0, _mm256_add_ps(s7, s8)));
            __m256 s5 = _mm256_fmadd_ps(s8, ybr, _mm256_fmadd_ps(s7, yar, s0));
            __m256 s6 = _mm256_mul_ps(_mm256_fmadd_ps(s9_s, ybi, _mm256_mul_ps(s10_s, yai)), sign_pn);
            _mm256_storeu_ps((float *)Fout1, _mm256_sub_ps(s5, s6));
            _mm256_storeu_ps((float *)Fout4, _mm256_add_ps(s5, s6));
            __m256 s11 = _mm256_fmadd_ps(s8, yar, _mm256_fmadd_ps(s7, ybr, s0));
            __m256 s12 = _mm256_mul_ps(_mm256_fnmadd_ps(s10_s, ybi, _mm256_mul_ps(s9_s, yai)), sign_pn);
            _mm256_storeu_ps((float *)Fout2, _mm256_add_ps(s11, s12));
            _mm256_storeu_ps((float *)Fout3, _mm256_sub_ps(s11, s12));
            Fout0 += 4; Fout1 += 4; Fout2 += 4; Fout3 += 4; Fout4 += 4;
         }
      }
#endif
      for ( ; u<m; ++u ) {
         scratch[0] = *Fout0;

         C_MUL(scratch[1] ,*Fout1, tw[u*fstride]);
         C_MUL(scratch[2] ,*Fout2, tw[2*u*fstride]);
         C_MUL(scratch[3] ,*Fout3, tw[3*u*fstride]);
         C_MUL(scratch[4] ,*Fout4, tw[4*u*fstride]);

         C_ADD( scratch[7],scratch[1],scratch[4]);
         C_SUB( scratch[10],scratch[1],scratch[4]);
         C_ADD( scratch[8],scratch[2],scratch[3]);
         C_SUB( scratch[9],scratch[2],scratch[3]);

         Fout0->r = ADD32_ovflw(Fout0->r, ADD32_ovflw(scratch[7].r, scratch[8].r));
         Fout0->i = ADD32_ovflw(Fout0->i, ADD32_ovflw(scratch[7].i, scratch[8].i));

         scratch[5].r = ADD32_ovflw(scratch[0].r, ADD32_ovflw(S_MUL(scratch[7].r,ya.r), S_MUL(scratch[8].r,yb.r)));
         scratch[5].i = ADD32_ovflw(scratch[0].i, ADD32_ovflw(S_MUL(scratch[7].i,ya.r), S_MUL(scratch[8].i,yb.r)));

         scratch[6].r =  ADD32_ovflw(S_MUL(scratch[10].i,ya.i), S_MUL(scratch[9].i,yb.i));
         scratch[6].i = NEG32_ovflw(ADD32_ovflw(S_MUL(scratch[10].r,ya.i), S_MUL(scratch[9].r,yb.i)));

         C_SUB(*Fout1,scratch[5],scratch[6]);
         C_ADD(*Fout4,scratch[5],scratch[6]);

         scratch[11].r = ADD32_ovflw(scratch[0].r, ADD32_ovflw(S_MUL(scratch[7].r,yb.r), S_MUL(scratch[8].r,ya.r)));
         scratch[11].i = ADD32_ovflw(scratch[0].i, ADD32_ovflw(S_MUL(scratch[7].i,yb.r), S_MUL(scratch[8].i,ya.r)));
         scratch[12].r = SUB32_ovflw(S_MUL(scratch[9].i,ya.i), S_MUL(scratch[10].i,yb.i));
         scratch[12].i = SUB32_ovflw(S_MUL(scratch[10].r,yb.i), S_MUL(scratch[9].r,ya.i));

         C_ADD(*Fout2,scratch[11],scratch[12]);
         C_SUB(*Fout3,scratch[11],scratch[12]);

         ++Fout0;++Fout1;++Fout2;++Fout3;++Fout4;
      }
   }
}
#endif /* OVERRIDE_kf_bfly5 */


#endif


#ifdef CUSTOM_MODES

static
void compute_bitrev_table(
         int Fout,
         opus_int16 *f,
         const size_t fstride,
         int in_stride,
         opus_int16 * factors,
         const kiss_fft_state *st
            )
{
   const int p=*factors++; /* the radix  */
   const int m=*factors++; /* stage's fft length/p */

    /*printf ("fft %d %d %d %d %d %d\n", p*m, m, p, s2, fstride*in_stride, N);*/
   if (m==1)
   {
      int j;
      for (j=0;j<p;j++)
      {
         *f = Fout+j;
         f += fstride*in_stride;
      }
   } else {
      int j;
      for (j=0;j<p;j++)
      {
         compute_bitrev_table( Fout , f, fstride*p, in_stride, factors,st);
         f += fstride*in_stride;
         Fout += m;
      }
   }
}

/*  facbuf is populated by p1,m1,p2,m2, ...
    where
    p[i] * m[i] = m[i-1]
    m0 = n                  */
static
int kf_factor(int n,opus_int16 * facbuf)
{
    int p=4;
    int i;
    int stages=0;
    int nbak = n;

    /*factor out powers of 4, powers of 2, then any remaining primes */
    do {
        while (n % p) {
            switch (p) {
                case 4: p = 2; break;
                case 2: p = 3; break;
                default: p += 2; break;
            }
            if (p>32000 || (opus_int32)p*(opus_int32)p > n)
                p = n;          /* no more factors, skip to end */
        }
        n /= p;
#ifdef RADIX_TWO_ONLY
        if (p!=2 && p != 4)
#else
        if (p>5)
#endif
        {
           return 0;
        }
        facbuf[2*stages] = p;
        if (p==2 && stages > 1)
        {
           facbuf[2*stages] = 4;
           facbuf[2] = 2;
        }
        stages++;
    } while (n > 1);
    n = nbak;
    /* Reverse the order to get the radix 4 at the end, so we can use the
       fast degenerate case. It turns out that reversing the order also
       improves the noise behaviour. */
    for (i=0;i<stages/2;i++)
    {
       int tmp;
       tmp = facbuf[2*i];
       facbuf[2*i] = facbuf[2*(stages-i-1)];
       facbuf[2*(stages-i-1)] = tmp;
    }
    for (i=0;i<stages;i++)
    {
        n /= facbuf[2*i];
        facbuf[2*i+1] = n;
    }
    return 1;
}

static void compute_twiddles(kiss_twiddle_cpx *twiddles, int nfft)
{
   int i;
#ifdef FIXED_POINT
   for (i=0;i<nfft;++i) {
      opus_val32 phase = -i;
      kf_cexp2(twiddles+i, DIV32(SHL32(phase,17),nfft));
   }
#else
   for (i=0;i<nfft;++i) {
      const double pi=3.14159265358979323846264338327;
      double phase = ( -2*pi /nfft ) * i;
      kf_cexp(twiddles+i, phase );
   }
#endif
}

int opus_fft_alloc_arch_c(kiss_fft_state *st) {
   (void)st;
   return 0;
}

/*
 *
 * Allocates all necessary storage space for the fft and ifft.
 * The return value is a contiguous block of memory.  As such,
 * It can be freed with free().
 * */
kiss_fft_state *opus_fft_alloc_twiddles(int nfft,void * mem,size_t * lenmem,
                                        const kiss_fft_state *base, int arch)
{
    kiss_fft_state *st=NULL;
    size_t memneeded = sizeof(struct kiss_fft_state); /* twiddle factors*/

    if ( lenmem==NULL ) {
        st = ( kiss_fft_state*)KISS_FFT_MALLOC( memneeded );
    }else{
        if (mem != NULL && *lenmem >= memneeded)
            st = (kiss_fft_state*)mem;
        *lenmem = memneeded;
    }
    if (st) {
        opus_int16 *bitrev;
        kiss_twiddle_cpx *twiddles;

        st->nfft=nfft;
#ifdef FIXED_POINT
        st->scale_shift = celt_ilog2(st->nfft);
        if (st->nfft == 1<<st->scale_shift)
           st->scale = Q15ONE;
        else
           st->scale = (1073741824+st->nfft/2)/st->nfft>>(15-st->scale_shift);
#else
        st->scale = 1.f/nfft;
#endif
        if (base != NULL)
        {
           st->twiddles = base->twiddles;
           st->shift = 0;
           while (st->shift < 32 && nfft<<st->shift != base->nfft)
              st->shift++;
           if (st->shift>=32)
              goto fail;
        } else {
           st->twiddles = twiddles = (kiss_twiddle_cpx*)KISS_FFT_MALLOC(sizeof(kiss_twiddle_cpx)*nfft);
           compute_twiddles(twiddles, nfft);
           st->shift = -1;
        }
        if (!kf_factor(nfft,st->factors))
        {
           goto fail;
        }

        /* bitrev */
        st->bitrev = bitrev = (opus_int16*)KISS_FFT_MALLOC(sizeof(opus_int16)*nfft);
        if (st->bitrev==NULL)
            goto fail;
        compute_bitrev_table(0, bitrev, 1,1, st->factors,st);

        /* Initialize architecture specific fft parameters */
        if (opus_fft_alloc_arch(st, arch))
            goto fail;
    }
    return st;
fail:
    opus_fft_free(st, arch);
    return NULL;
}

kiss_fft_state *opus_fft_alloc(int nfft,void * mem,size_t * lenmem, int arch)
{
   return opus_fft_alloc_twiddles(nfft, mem, lenmem, NULL, arch);
}

void opus_fft_free_arch_c(kiss_fft_state *st) {
   (void)st;
}

void opus_fft_free(const kiss_fft_state *cfg, int arch)
{
   if (cfg)
   {
      opus_fft_free_arch((kiss_fft_state *)cfg, arch);
      opus_free((opus_int16*)cfg->bitrev);
      if (cfg->shift < 0)
         opus_free((kiss_twiddle_cpx*)cfg->twiddles);
      opus_free((kiss_fft_state*)cfg);
   }
}

#endif /* CUSTOM_MODES */

void opus_fft_impl(const kiss_fft_state *st,kiss_fft_cpx *fout)
{
    int m2, m;
    int p;
    int L;
    int fstride[MAXFACTORS];
    int i;
    int shift;

    /* st->shift can be -1 */
    shift = st->shift>0 ? st->shift : 0;

    fstride[0] = 1;
    L=0;
    do {
       p = st->factors[2*L];
       m = st->factors[2*L+1];
       fstride[L+1] = fstride[L]*p;
       L++;
    } while(m!=1);
    m = st->factors[2*L-1];
    for (i=L-1;i>=0;i--)
    {
       if (i!=0)
          m2 = st->factors[2*i-1];
       else
          m2 = 1;
       switch (st->factors[2*i])
       {
       case 2:
          kf_bfly2(fout, m, fstride[i]);
          break;
       case 4:
          kf_bfly4(fout,fstride[i]<<shift,st,m, fstride[i], m2);
          break;
 #ifndef RADIX_TWO_ONLY
       case 3:
          kf_bfly3(fout,fstride[i]<<shift,st,m, fstride[i], m2);
          break;
       case 5:
          kf_bfly5(fout,fstride[i]<<shift,st,m, fstride[i], m2);
          break;
 #endif
       }
       m = m2;
    }
}

void opus_fft_c(const kiss_fft_state *st,const kiss_fft_cpx *fin,kiss_fft_cpx *fout)
{
   int i;
   opus_val16 scale;
#ifdef FIXED_POINT
   /* Allows us to scale with MULT16_32_Q16(), which is faster than
      MULT16_32_Q15() on ARM. */
   int scale_shift = st->scale_shift-1;
#endif
   scale = st->scale;

   celt_assert2 (fin != fout, "In-place FFT not supported");
   /* Bit-reverse the input */
   for (i=0;i<st->nfft;i++)
   {
      kiss_fft_cpx x = fin[i];
      fout[st->bitrev[i]].r = SHR32(MULT16_32_Q16(scale, x.r), scale_shift);
      fout[st->bitrev[i]].i = SHR32(MULT16_32_Q16(scale, x.i), scale_shift);
   }
   opus_fft_impl(st, fout);
}


void opus_ifft_c(const kiss_fft_state *st,const kiss_fft_cpx *fin,kiss_fft_cpx *fout)
{
   int i;
   celt_assert2 (fin != fout, "In-place FFT not supported");
   /* Bit-reverse the input */
   for (i=0;i<st->nfft;i++)
      fout[st->bitrev[i]] = fin[i];
   for (i=0;i<st->nfft;i++)
      fout[i].i = -fout[i].i;
   opus_fft_impl(st, fout);
   for (i=0;i<st->nfft;i++)
      fout[i].i = -fout[i].i;
}
