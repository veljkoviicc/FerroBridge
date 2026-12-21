#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>

// Memory bandwidth benchmark with per-thread first-touch and synchronized start.
// usage: membench.exe <threads> <total_mb> <iters> [affinity_hex_mask]
typedef struct {
    unsigned char* base;
    size_t bytes;
    int iters;
    uint64_t sum;
    HANDLE ready;
    HANDLE start;
} Work;

static DWORD WINAPI worker(LPVOID p) {
    Work* w = (Work*)p;
    // First-touch this thread's chunk so pages are allocated on its NUMA node.
    memset(w->base, 1, w->bytes);
    SetEvent(w->ready);
    WaitForSingleObject(w->start, INFINITE);
    uint64_t sum = 0;
    for (int it = 0; it < w->iters; it++) {
        for (size_t i = 0; i < w->bytes; i++) w->base[i] = (unsigned char)(w->base[i] + 1);
        for (size_t i = 0; i < w->bytes; i++) sum += w->base[i];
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
    size_t chunk = (total / (size_t)threads) & ~4095ULL;

    HANDLE* th = (HANDLE*)calloc((size_t)threads, sizeof(HANDLE));
    Work* wk = (Work*)calloc((size_t)threads, sizeof(Work));
    for (int i = 0; i < threads; i++) {
        wk[i].base = buf + (size_t)i * chunk;
        wk[i].bytes = chunk;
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
    double bytes = (double)chunk * (double)threads * (double)iters * 2.0;
    double gbs = bytes / (ms / 1000.0) / 1e9;
    unsigned long long chk = 0;
    for (int i = 0; i < threads; i++) chk += wk[i].sum;
    printf("membench threads=%d mb=%zu iters=%d affinity=0x%llX elapsed_ms=%.1f gb_per_s=%.2f checksum=%llu\n",
           threads, total_mb, iters, (unsigned long long)mask, ms, gbs, chk);
    for (int i = 0; i < threads; i++) { CloseHandle(wk[i].ready); CloseHandle(wk[i].start); CloseHandle(th[i]); }
    VirtualFree(buf, 0, MEM_RELEASE);
    return 0;
}
