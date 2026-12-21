#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <immintrin.h>

int main(int argc, char** argv) {
    long long N = (argc > 1) ? _strtoi64(argv[1], NULL, 10) : 5000000LL;
    if (N < 1) N = 1;

    __m256i a = _mm256_setr_epi32(1,2,3,4,5,6,7,8);
    __m256i b = _mm256_setr_epi32(8,7,6,5,4,3,2,1);
    __m256 f = _mm256_setr_ps(1.0f,2.0f,3.0f,4.0f,5.0f,6.0f,7.0f,8.0f);
    __m256 g = _mm256_set1_ps(1.0001f);
    __m128i h = _mm_setr_epi16(15360,15360,15360,15360,15360,15360,15360,15360);
    uint64_t p = 0x123456789abcdef0ULL;
    uint64_t q = 0x0f0f0f0f0f0f0f0fULL;
    uint64_t s = 0;

    LARGE_INTEGER freq, t0, t1;
    QueryPerformanceFrequency(&freq);
    QueryPerformanceCounter(&t0);
    for (long long i = 0; i < N; i++) {
        a = _mm256_add_epi32(a, b);
        a = _mm256_xor_si256(a, _mm256_slli_epi32(b, 1));
        f = _mm256_fmadd_ps(f, g, _mm256_cvtepi32_ps(a));
        __m256 c = _mm256_cvtph_ps(h);
        p = _pext_u64(p, q) ^ _pdep_u64((uint64_t)i, q);
        s += _tzcnt_u64(p) + (uint64_t)_mm256_movemask_ps(c) + (uint64_t)_mm256_extract_epi32(a, 0);
    }
    QueryPerformanceCounter(&t1);
    double loop_ms = (double)(t1.QuadPart - t0.QuadPart) * 1000.0 / (double)freq.QuadPart;

    long long r = (long long)s + (long long)_mm256_extract_epi32(a, 1);
    volatile float ff = _mm256_cvtss_f32(f);
    printf("iters=%lld loop_elapsed_ms=%.1f result=%lld f=%f\n", N, loop_ms, r, (float)ff);
    return 0;
}
