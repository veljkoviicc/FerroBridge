#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>

// 64-bit QWORD streaming memory bandwidth benchmark with per-thread first-touch
// and synchronized start. Separates true DDR3 memory bandwidth from scalar
// byte-loop instruction overhead under Intel Pin/SDE.
// usage: membench64.exe <threads> <total_mb> <iters> [affinity_hex_mask]
typedef struct {
    uint64_t* base;
    size_t count;
    int iters;
    uint64_t sum;
    HANDLE ready;
    HANDLE start;
} Work;

static DWORD WINAPI worker(LPVOID p) {
    Work* w = (Work*)p;
    size_t n = w->count;
    uint64_t* a = w->base;
    // First-touch pages on this thread's NUMA node
    for (size_t i = 0; i < n; i += 512) a[i] = 1ULL;
    for (size_t i = 0; i < n; i++) a[i] = (uint64_t)i;
    SetEvent(w->ready);
    WaitForSingleObject(w->start, INFINITE);

    uint64_t sum = 0;
    for (int it = 0; it < w->iters; it++) {
        // Streaming write-modify-read (64-bit words, unrolled 4x)
        size_t i = 0;
        for (; i + 4 <= n; i += 4) {
            a[i]     += 1ULL;
            a[i + 1] += 1ULL;
            a[i + 2] += 1ULL;
            a[i + 3] += 1ULL;
        }
        for (; i < n; i++) a[i] += 1ULL;

        i = 0;
        for (; i + 4 <= n; i += 4) {
            sum += a[i] + a[i + 1] + a[i + 2] + a[i + 3];
        }
        for (; i < n; i++) sum += a[i];
    }
    w->sum = sum;
    return 0;
}

int main(int argc, char** argv) {
    int threads = argc > 1 ? atoi(argv[1]) : 8;
    size_t total_mb = argc > 2 ? (size_t)strtoull(argv[2], NULL, 10) : 128;
    int iters = argc > 3 ? atoi(argv[3]) : 1;
    uint64_t mask = argc > 4 ? strtoull(argv[4], NULL, 16) : 0ULL;
    if (threads < 1) threads = 1;
    if (total_mb < (size_t)threads) total_mb = (size_t)threads;

    if (mask != 0ULL) {
        if (!SetProcessAffinityMask(GetCurrentProcess(), (DWORD_PTR)mask)) {
            fprintf(stderr, "SetProcessAffinityMask(0x%llX) failed: %lu\n", (unsigned long long)mask, GetLastError());
            return 3;
        }
    }

    size_t total = total_mb * 1024ULL * 1024ULL;
    unsigned char* buf = (unsigned char*)VirtualAlloc(NULL, total, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if (!buf) { fprintf(stderr, "VirtualAlloc failed: %lu\n", GetLastError()); return 2; }
    size_t chunk_bytes = (total / (size_t)threads) & ~4095ULL;
    size_t chunk_words = chunk_bytes / sizeof(uint64_t);

    HANDLE* th = (HANDLE*)calloc((size_t)threads, sizeof(HANDLE));
    Work* wk = (Work*)calloc((size_t)threads, sizeof(Work));
    for (int i = 0; i < threads; i++) {
        wk[i].base = (uint64_t*)(buf + (size_t)i * chunk_bytes);
        wk[i].count = chunk_words;
        wk[i].iters = iters;
        wk[i].sum = 0;
        wk[i].ready = CreateEventA(NULL, TRUE, FALSE, NULL);
        wk[i].start = CreateEventA(NULL, TRUE, FALSE, NULL);
        th[i] = CreateThread(NULL, 0, worker, &wk[i], 0, NULL);
    }
    for (int i = 0; i < threads; i++) WaitForSingleObject(wk[i].ready, INFINITE);

    LARGE_INTEGER f, t0, t1;
    QueryPerformanceFrequency(&f);
    QueryPerformanceCounter(&t0);
    for (int i = 0; i < threads; i++) SetEvent(wk[i].start);
    WaitForMultipleObjects((DWORD)threads, th, TRUE, INFINITE);
    QueryPerformanceCounter(&t1);

    double ms = (double)(t1.QuadPart - t0.QuadPart) * 1000.0 / (double)f.QuadPart;
    // Traffic: RMW pass (read + write = 2x) + Read pass (1x) = 3x chunk bytes
    double bytes = (double)chunk_bytes * (double)threads * (double)iters * 3.0;
    double gbs = bytes / (ms / 1000.0) / 1e9;
    unsigned long long chk = 0;
    for (int i = 0; i < threads; i++) chk += wk[i].sum;
    printf("membench64 threads=%d mb=%zu iters=%d affinity=0x%llX elapsed_ms=%.1f gb_per_s=%.2f checksum=%llu\n",
           threads, total_mb, iters, (unsigned long long)mask, ms, gbs, chk);
    for (int i = 0; i < threads; i++) { CloseHandle(wk[i].ready); CloseHandle(wk[i].start); CloseHandle(th[i]); }
    VirtualFree(buf, 0, MEM_RELEASE);
    return 0;
}
