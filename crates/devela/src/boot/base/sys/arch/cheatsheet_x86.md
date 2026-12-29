# x86 cheat sheet

What you can call in the body of an `#[x86(..)]` kernel, by the feature to name.

A name reads as width, operation and element type:
- `_mm` works on 128-bit registers and `_mm256` on 256-bit ones.
- `epi8` to `epi64` are signed integers, and `epu8` to `epu64` unsigned ones.
- `ps` and `pd` are `f32` and `f64` lanes, `ss` and `sd` only the lowest lane.
- `si128` and `si256` are the whole register.

A feature includes the ones it builds on: `avx2` covers every section from `sse` to `avx`.
Name several when you need them, as in `#[x86("avx2", "bmi2")]`.

Braces stand for one name per item. Shift counts and shuffle masks must be constants.
Names taking or returning a 64-bit integer in a general register exist only on x86-64.

- 128-bit vectors: [`sse`](#sse-f32-in-__m128), [`sse2`](#sse2-integers-in-__m128i-f64-in-__m128d),
  [`sse3`](#sse3-sideways-f32-and-f64), [`ssse3`](#ssse3-more-for-__m128i),
  [`sse4.1`](#sse41-blends-rounding-widening), [`sse4.2`](#sse42-strings-and-crc-32c).
- 256-bit vectors: [`avx`](#avx-f32-in-__m256-f64-in-__m256d),
  [`avx2`](#avx2-integers-in-__m256i).
- both widths: [`fma`](#fma-multiply-and-add-in-one-step).
- [bits and integers](#bits-and-integers): `popcnt`, `lzcnt`, `bmi1`, `bmi2`, `adx`.
- [cryptography and randomness](#cryptography-and-randomness): `aes`, `pclmulqdq`,
  `rdrand`, `rdseed`.

## `sse`: `f32` in `__m128`

- memory, `unsafe`:
  - load: `_mm_{load,loadr,loadu}_ps`, `_mm_load_ss`.
  - store: `_mm_{store,store1,storer,storeu}_ps`, `_mm_store_ss`.
- arithmetic:
  - basic: `_mm_{add,sub,mul,div}_{ps,ss}`.
  - min, max, roots, reciprocals: `_mm_{min,max,sqrt,rcp,rsqrt}_{ps,ss}`.
- bit logic: `_mm_{and,andnot,or,xor}_ps`.
- compare:
  - into a mask: `_mm_cmp{eq,ge,gt,le,lt,neq,nge,ngt,nle,nlt,ord,unord}_{ps,ss}`.
  - into an `i32`: `_mm_comi{eq,ge,gt,le,lt,neq}_ss`.
  - sign bits to an integer: `_mm_movemask_ps`.
- build: `_mm_{set,set1,setr,setzero}_ps`, `_mm_set_ss`.
- rearrange: `_mm_shuffle_ps`, `_mm_unpack{hi,lo}_ps`, `_mm_move_ss`, `_mm_move{hl,lh}_ps`.
- convert: `_mm_cvtsi32_ss`, `_mm_cvtss_{f32,si32}`.
- prefetch: `_mm_prefetch`.

## `sse2`: integers in `__m128i`, `f64` in `__m128d`

- memory:
  - safe: `arch_load_128`, `arch_store_128`.
  - load, `unsafe`: `_mm_{load,loadu}_si128`, `_mm_loadl_epi64`,
    `_mm_{load,load1,loadh,loadl,loadr,loadu}_pd`, `_mm_load_sd`.
  - store, `unsafe`: `_mm_store{,u}_si128`, `_mm_storel_epi64`,
    `_mm_{store,store1,storeh,storer,storeu}_pd`, `_mm_store_sd`.
- arithmetic:
  - add, subtract: `_mm_{add,sub}_epi{8,16,32,64}`, `_mm_{add,sub}_{pd,sd}`.
  - saturating: `_mm_{adds,subs}_ep{i,u}{8,16}`.
  - multiply: `_mm_mullo_epi16`, `_mm_mulhi_ep{i,u}16`, `_mm_mul_epu32`,
    `_mm_{mul,div}_{pd,sd}`.
  - multiply and add pairs: `_mm_madd_epi16`.
  - min, max: `_mm_{min,max}_epi16`, `_mm_{min,max}_epu8`, `_mm_{min,max}_{pd,sd}`.
  - average, sum of byte differences: `_mm_avg_epu{8,16}`, `_mm_sad_epu8`.
  - square root: `_mm_sqrt_{pd,sd}`.
- bit logic: `_mm_{and,andnot,or,xor}_{si128,pd}`.
- compare:
  - integers: `_mm_cmp{eq,gt,lt}_epi{8,16,32}`.
  - `f64`: `_mm_cmp{eq,ge,gt,le,lt,neq,nge,ngt,nle,nlt,ord,unord}_{pd,sd}`,
    `_mm_comi{eq,ge,gt,le,lt,neq}_sd`.
  - top bits to an integer: `_mm_movemask_{epi8,pd}`.
- shift:
  - by a constant: `_mm_{slli,srli}_epi{16,32,64}`, `_mm_srai_epi{16,32}`.
  - by a register: `_mm_{sll,srl}_epi{16,32,64}`, `_mm_sra_epi{16,32}`.
  - whole bytes: `_mm_{slli,srli,bslli,bsrli}_si128`.
- build:
  - integers: `_mm_{set,set1,setr}_epi{8,16,32}`, `_mm_{set,set1}_epi64x`, `_mm_setzero_si128`.
  - `f64`: `_mm_{set,set1,setr,setzero}_pd`, `_mm_set_sd`.
- rearrange:
  - one lane: `_mm_{extract,insert}_epi16`.
  - interleave: `_mm_unpack{hi,lo}_epi{8,16,32,64}`, `_mm_unpack{hi,lo}_pd`.
  - shuffle, move: `_mm_shuffle_epi32`, `_mm_shuffle{hi,lo}_epi16`, `_mm_shuffle_pd`,
    `_mm_move_{epi64,sd}`.
  - narrow, saturating: `_mm_packs_epi{16,32}`, `_mm_packus_epi16`.
- convert:
  - lanes: `_mm_cvtepi32_{ps,pd}`, `_mm_{cvt,cvtt}{ps,pd}_epi32`, `_mm_cvtps_pd`,
    `_mm_cvtpd_ps`, `_mm_cvtsd_ss`, `_mm_cvtss_sd`.
  - to and from scalars: `_mm_cvtsi{32,64}_si128`, `_mm_cvtsi128_si{32,64}`,
    `_mm_cvtsi{32,64}_sd`, `_mm_cvtsd_{f64,si32,si64}`, `_mm_cvttsd_si{32,64}`.
  - reinterpret: `_mm_castps_{pd,si128}`, `_mm_castpd_{ps,si128}`, `_mm_castsi128_{ps,pd}`.

## `sse3`: sideways `f32` and `f64`

- add or subtract across: `_mm_{hadd,hsub}_p{s,d}`.
- alternate subtract and add: `_mm_addsub_p{s,d}`.
- duplicate lanes: `_mm_movedup_pd`, `_mm_move{h,l}dup_ps`.

## `ssse3`: more for `__m128i`

- shuffle bytes by a register: `_mm_shuffle_epi8`.
- join and shift: `_mm_alignr_epi8`.
- absolute value, apply signs: `_mm_{abs,sign}_epi{8,16,32}`.
- add or subtract across: `_mm_{hadd,hsub}_epi{16,32}`, `_mm_{hadds,hsubs}_epi16`.
- multiply: `_mm_maddubs_epi16`, `_mm_mulhrs_epi16`.

## `sse4.1`: blends, rounding, widening

- pick from two: `_mm_blend_{epi16,ps,pd}`, `_mm_blendv_{epi8,ps,pd}`.
- round: `_mm_{ceil,floor,round}_{ps,pd,ss,sd}`.
- widen: `_mm_cvtepi8_epi{16,32,64}`, `_mm_cvtepi16_epi{32,64}`, `_mm_cvtepi32_epi64`,
  `_mm_cvtepu8_epi{16,32,64}`, `_mm_cvtepu16_epi{32,64}`, `_mm_cvtepu32_epi64`.
- one lane: `_mm_{extract,insert}_epi{8,32,64}`, `_mm_{extract,insert}_ps`.
- min, max: `_mm_{min,max}_epi{8,32}`, `_mm_{min,max}_epu{16,32}`, `_mm_minpos_epu16`.
- multiply: `_mm_mul_epi32`, `_mm_mullo_epi32`, `_mm_dp_p{s,d}`.
- compare, narrow: `_mm_cmpeq_epi64`, `_mm_packus_epi32`.
- test bits: `_mm_test{c,z}_si128`, `_mm_test_all_{ones,zeros}`, `_mm_test_mix_ones_zeros`.
- differences of byte blocks: `_mm_mpsadbw_epu8`.

## `sse4.2`: strings and CRC-32C

- search bytes: `_mm_cmpistr{i,m}`.
- compare: `_mm_cmpgt_epi64`.
- CRC-32C (Castagnoli): `_mm_crc32_u{8,16,32,64}`.

## `avx`: `f32` in `__m256`, `f64` in `__m256d`

- memory:
  - safe: `arch_load_256`, `arch_store_256`.
  - load, `unsafe`: `_mm256_{load,loadu}_{ps,pd,si256}`, `_mm256_loadu2_m128{,d,i}`,
    `_mm256_maskload_p{s,d}`, `_mm_maskload_p{s,d}`.
  - store, `unsafe`: `_mm256_{store,storeu}_{ps,pd,si256}`, `_mm256_storeu2_m128{,d,i}`,
    `_mm256_maskstore_p{s,d}`, `_mm_maskstore_p{s,d}`.
- arithmetic:
  - basic: `_mm256_{add,sub,mul,div}_p{s,d}`.
  - across or alternating: `_mm256_{hadd,hsub,addsub}_p{s,d}`.
  - min, max, roots, reciprocals: `_mm256_{min,max,sqrt}_p{s,d}`, `_mm256_{rcp,rsqrt}_ps`,
    `_mm256_dp_ps`.
  - round: `_mm256_{ceil,floor,round}_p{s,d}`.
- bit logic: `_mm256_{and,andnot,or,xor}_p{s,d}`.
- compare:
  - into a mask: `_mm256_cmp_p{s,d}`, `_mm_cmp_{ps,pd,ss,sd}`.
  - test bits: `_mm256_test{c,z}_{ps,pd,si256}`, `_mm_test{c,z}_p{s,d}`.
  - sign bits to an integer: `_mm256_movemask_p{s,d}`.
- build: `_mm256_{set,set1,setr}_epi{8,16,32}`, `_mm256_set1_epi64x`,
  `_mm256_{set,setr}_epi64x`, `_mm256_{set,set1,setr,setzero}_p{s,d}`, `_mm256_setzero_si256`.
- rearrange:
  - pick from two: `_mm256_{blend,blendv}_p{s,d}`.
  - shuffle, permute: `_mm256_{shuffle,permute,permutevar}_p{s,d}`,
    `_mm_{permute,permutevar}_p{s,d}`, `_mm256_permute2f128_{ps,pd,si256}`,
    `_mm256_unpack{hi,lo}_p{s,d}`, `_mm256_movedup_pd`, `_mm256_move{h,l}dup_ps`.
  - repeat one value: `_mm256_broadcast_{ss,sd,ps,pd}`.
  - one lane: `_mm256_extract_epi{32,64}`, `_mm256_insert_epi{8,16,32,64}`, `_mm256_cvtss_f32`,
    `_mm256_cvtsd_f64`, `_mm256_cvtsi256_si32`.
  - 128-bit halves: `_mm256_{extractf128,insertf128}_{ps,pd,si256}`,
    `_mm256_{set,setr}_m128{,d,i}`.
- convert:
  - lanes: `_mm256_cvtepi32_p{s,d}`, `_mm256_{cvt,cvtt}{ps,pd}_epi32`, `_mm256_cvtps_pd`,
    `_mm256_cvtpd_ps`.
  - reinterpret: `_mm256_castps_{pd,si256}`, `_mm256_castpd_{ps,si256}`,
    `_mm256_castsi256_{ps,pd}`.
  - change width: `_mm256_castps256_ps128`, `_mm256_castpd256_pd128`, `_mm256_castsi256_si128`,
    `_mm256_zext{ps128_ps256,pd128_pd256,si128_si256}`.

## `avx2`: integers in `__m256i`

- memory, `unsafe`:
  - masked load: `_mm256_maskload_epi{32,64}`, `_mm_maskload_epi{32,64}`.
  - masked store: `_mm256_maskstore_epi{32,64}`, `_mm_maskstore_epi{32,64}`.
- arithmetic:
  - add, subtract: `_mm256_{add,sub}_epi{8,16,32,64}`.
  - saturating: `_mm256_{adds,subs}_ep{i,u}{8,16}`.
  - across: `_mm256_{hadd,hsub}_epi{16,32}`, `_mm256_{hadds,hsubs}_epi16`.
  - multiply: `_mm256_mullo_epi{16,32}`, `_mm256_mulhi_ep{i,u}16`, `_mm256_mulhrs_epi16`,
    `_mm256_mul_ep{i,u}32`.
  - multiply and add pairs: `_mm256_madd_epi16`, `_mm256_maddubs_epi16`.
  - min, max: `_mm256_{min,max}_ep{i,u}{8,16,32}`.
  - absolute value, apply signs: `_mm256_{abs,sign}_epi{8,16,32}`.
  - average, differences of bytes: `_mm256_avg_epu{8,16}`, `_mm256_sad_epu8`,
    `_mm256_mpsadbw_epu8`.
- bit logic: `_mm256_{and,andnot,or,xor}_si256`.
- compare:
  - into a mask: `_mm256_cmp{eq,gt}_epi{8,16,32,64}`.
  - top bits to an integer: `_mm256_movemask_epi8`.
- shift:
  - by a constant: `_mm256_{slli,srli}_epi{16,32,64}`, `_mm256_srai_epi{16,32}`,
    `_mm256_{bslli,bsrli}_epi128`.
  - by a register: `_mm256_{sll,srl}_epi{16,32,64}`, `_mm256_sra_epi{16,32}`.
  - each lane by its own: `_mm256_{sllv,srlv}_epi{32,64}`, `_mm256_srav_epi32`,
    `_mm_{sllv,srlv}_epi{32,64}`, `_mm_srav_epi32`.
- rearrange:
  - within halves: `_mm256_shuffle_epi{8,32}`, `_mm256_shuffle{hi,lo}_epi16`,
    `_mm256_alignr_epi8`, `_mm256_unpack{hi,lo}_epi{8,16,32,64}`.
  - across halves: `_mm256_permute2x128_si256`, `_mm256_permute4x64_{epi64,pd}`,
    `_mm256_permutevar8x32_{epi32,ps}`.
  - pick from two: `_mm256_blend_epi{16,32}`, `_mm256_blendv_epi8`, `_mm_blend_epi32`.
  - repeat one value:
    `_mm256_broadcast{b_epi8,w_epi16,d_epi32,q_epi64,ss_ps,sd_pd,si128_si256}`,
    `_mm_broadcast{b_epi8,w_epi16,d_epi32,q_epi64,ss_ps,sd_pd}`.
  - one lane, one half: `_mm256_extract_epi{8,16}`, `_mm256_{extracti128,inserti128}_si256`.
  - narrow, saturating: `_mm256_{packs,packus}_epi{16,32}`.
  - widen: `_mm256_cvtepi8_epi{16,32,64}`, `_mm256_cvtepi16_epi{32,64}`,
    `_mm256_cvtepi32_epi64`, `_mm256_cvtepu8_epi{16,32,64}`, `_mm256_cvtepu16_epi{32,64}`,
    `_mm256_cvtepu32_epi64`.

## `fma`: multiply and add in one step

- lanes: `_mm_{fmadd,fmsub,fnmadd,fnmsub}_p{s,d}`, `_mm256_{fmadd,fmsub,fnmadd,fnmsub}_p{s,d}`.
- alternating: `_mm_{fmaddsub,fmsubadd}_p{s,d}`, `_mm256_{fmaddsub,fmsubadd}_p{s,d}`.
- lowest lane: `_mm_{fmadd,fmsub,fnmadd,fnmsub}_s{s,d}`.

## bits and integers

- `popcnt`, count ones: `_popcnt{32,64}`.
- `lzcnt`, count leading zeros: `_lzcnt_u{32,64}`.
- `bmi1`, bit tricks:
  - count trailing zeros: `_tzcnt_u{32,64}`.
  - lowest set bit: `_bls{i,r,msk}_u{32,64}`.
  - and not, extract a field: `_andn_u{32,64}`, `_bextr{,2}_u{32,64}`.
- `bmi2`, more bit tricks:
  - gather or scatter bits: `_{pext,pdep}_u{32,64}`.
  - clear high bits, full multiply: `_bzhi_u{32,64}`, `_mulx_u{32,64}`.
- `adx`, add with carry: `_addcarryx_u{32,64}`.

## cryptography and randomness

- `aes`, AES rounds:
  - encrypt, decrypt: `_mm_aes{enc,enclast,dec,declast}_si128`.
  - keys: `_mm_aesimc_si128`, `_mm_aeskeygenassist_si128`.
- `pclmulqdq`, carry-less multiplication: `_mm_clmulepi64_si128`.
- `rdrand`, random numbers: `_rdrand{16,32,64}_step`.
- `rdseed`, random seeds: `_rdseed{16,32,64}_step`.
