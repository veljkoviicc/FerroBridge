#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>

static volatile LONG g_ready = 0;
static HANDLE g_start;
static int g_threads;
static uint64_t g_iters;
static volatile uint64_t g_sink;

static DWORD WINAPI worker(LPVOID p) {
    uint64_t seed = 0x9E3779B97F4A7C15ULL ^ (uint64_t)(uintptr_t)p;
    if (seed == 0) seed = 1;
    InterlockedIncrement(&g_ready);
    WaitForSingleObject(g_start, INFINITE);
    uint64_t x = seed;
    for (uint64_t i = 0; i < g_iters; i++) {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
    }
    g_sink = x;
    return 0;
}

int main(int argc, char **argv) {
    g_threads = argc > 1 ? atoi(argv[1]) : 1;
    g_iters = argc > 2 ? _strtoui64(argv[2], NULL, 10) : 1000000ULL;
    uint64_t mask = (argc > 3) ? _strtoui64(argv[3], NULL, 16) : 0ULL;
    if (mask != 0ULL) {
        if (!SetProcessAffinityMask(GetCurrentProcess(), (DWORD_PTR)mask)) {
            fprintf(stderr, "SetProcessAffinityMask failed: %lu\n", GetLastError());
            return 3;
        }
    }
    if (g_threads < 1) g_threads = 1;
    g_start = CreateEventA(NULL, TRUE, FALSE, NULL);
    HANDLE *ths = (HANDLE *)calloc((size_t)g_threads, sizeof(HANDLE));
    for (int i = 0; i < g_threads; i++)
        ths[i] = CreateThread(NULL, 0, worker, (LPVOID)(uintptr_t)(i + 1), 0, NULL);
    while (g_ready < g_threads) Sleep(0);

    LARGE_INTEGER freq, t0, t1;
    QueryPerformanceFrequency(&freq);
    QueryPerformanceCounter(&t0);
    SetEvent(g_start);
    WaitForMultipleObjects((DWORD)g_threads, ths, TRUE, INFINITE);
    QueryPerformanceCounter(&t1);
    double ms = (double)(t1.QuadPart - t0.QuadPart) * 1000.0 / (double)freq.QuadPart;
    uint64_t total = (uint64_t)g_threads * g_iters;
    printf("threads=%d,iters=%llu,elapsed_ms=%.1f,total_ops=%llu,ops_per_sec=%.0f,affinity=0x%llX\n",
           g_threads, (unsigned long long)g_iters, ms,
           (unsigned long long)total, (double)total * 1000.0 / ms,
           (unsigned long long)(mask ? mask : 0));
    fflush(stdout);
    return 0;
}
