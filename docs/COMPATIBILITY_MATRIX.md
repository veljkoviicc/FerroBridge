# COMPATIBILITY MATRIX — CPU instruction compatibility methods for Rust Ferrite on Ivy Bridge (Xeon E5-2697 v2)

Target: Windows 11 x64, Ivy Bridge-EP (AVX1, SSE4.2, POPCNT; **no AVX2, FMA3, BMI1, BMI2, F16C**), GTX 1080 Ti / Vulkan 1.4.
Ferrite client `RustClient.exe` = .NET 11 NativeAOT (build 27574074), compiled for **x86-64-v3**, so it needs AVX2+FMA3+BMI1+BMI2+F16C (plus AVX1/SSE4.2 which host has).

Legend: ✅ supported / confirmed, ⚠️ partial / caveated, ❌ not supported, ❓ unverified / insufficient evidence.
"Observed" = reproducibly measured in this workspace; "Documented" = vendor/upstream docs; "Theoretical" = inference without executable test.

| Method | Windows 11 host | Executes Windows PE directly | AVX2 | FMA3 | BMI1/BMI2 | Multithreading | Native DLL deps | Vulkan GUI app | Expected overhead | Works with Ferrite? | Verdict |
|---|---|---|---|---|---|---|---|---|---|---|---|
| **Intel SDE 10.17.0** (`sde -future -- RustClient.exe`) | ✅ (Observed) | ✅ (Observed) | ✅ emulated (Observed synthetic; real client booted) | ✅ emulated (CPU leaves native identical after emulation; synthetic client reaches menu) | ✅ emulated | ✅ (supported; synthetic scaling pending measurement) | ✅ (client loaded all DLLs, SDL3, EOS, Vulkan) | ✅ GTX 1080 Ti Vulkan 1.4.312 initialized (Observed) | startup ~62×; normal code ~15×; emulated AVX2 ~83–124×; synthetic | ✅ boot to main menu, ❌ playable/EAC (no evidence) | **PARTIALLY WORKING** (best available practical method) |
| Intel SDE tuning: `-sync_avx512_state 0`, `-chip_check_disable 1`, `-chip_check_jit 1`, `-hsw` vs `-future` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | small/noisy effect in one-shot test (832–925 ms vs 870 ms); 3-rep matrix pending | pending re-test | **PARTIALLY WORKING** (documented flags, no dramatic gain expected) |
| **AVX2_FIX** (H1steria) — VEH + offline hotpatcher | ✅ source is Windows MSVC | ✅ | ⚠️ emulates listed AVX2/FMA/F16C/BMI via VEH; requires manual CPUID check bypass patch | ⚠️ 48 FMA3 variants listed | ⚠️ BMI1/BMI2 + MOVBE listed | ⚠️ VEH per-thread, untested at scale | ⚠️ needs DLL injection next to EXE | ❓ untested | theoretically lower than SDE (native execution except trapped faults) but no measurements | ❓ untested on Rust; author tested only AC4R & GoWR; requires patching original EXE → violates no-modify rule | **INSUFFICIENT EVIDENCE** (offline theoretical only); **NOT COMPATIBLE** with EAC |
| **DynamoRIO / drcpusim** | ✅ | ✅ | ❌ drcpusim only validates/checks illegal instructions; no AVX2 emulation on non-AVX2 host (Documented) | ❌ | ❌ | ✅ | ✅ | ❓ | n/a | ❌ cannot add AVX2 | **NOT COMPATIBLE** |
| **Dr.avx** (DynamoRIO 10 rewriter) | ❌ Linux-only (Documented) | ❌ (Linux ELF) | ⚠️ targets AVX-512→lower; not AVX2-on-Ivy | ❓ | ❓ | ✅ Linux | ❌ | ❌ | near native vs SDE for specific LLM binary (upstream claim; not reproduced) | ❌ wrong OS/target | **NOT COMPATIBLE** (Windows) |
| **AVXEmu** (Mavergreen) | ❌ macOS Mach-O dylib (Documented); experimental Linux port | ❌ | ✅ claims AVX2/FMA/BMI emulation using AVX1/SSE4.2 | ✅ claim | ✅ claim | ❓ | ❌ no Windows loader/VEH | ❓ | unmeasured | ❌ no Windows implementation; 0-star, new 2026-10 repo, untested in real apps | **NOT COMPATIBLE** (portable source idea only) |
| **fakeavx** | ❌ Linux kernel module | ❌ | ✅ Linux-only | ❓ | ❓ | ✅ Linux | ❌ | ❌ | kernel trap overhead unmeasured | ❌ wrong OS | **NOT COMPATIBLE** |
| **cpueaxh** | ✅ library (C) | ❌ not a PE process runner | ⚠️ subset emulation library | ❓ | ❓ | ❓ | ❌ no full Win32/Win64 loader | ❌ | interpretive, much slower than DBT | ❌ not practical for RustClient/Win32/Vulkan | **NOT COMPATIBLE** as drop-in |
| **QEMU TCG** (system emulation) | ⚠️ QEMU Windows host only full-system TCG or WHPX; no x86 user-mode on Windows | ❌ guest OS needed | ✅ TCG supports AVX2/FMA/F16C since QEMU 7.2 (Documented) | ✅ | ✅ | ✅ guest vCPUs | guest | ❌ no practical Vulkan GPU passthrough | interpretive TCG, orders of magnitude slower than SDE | ❌ no direct Windows PE; no practical GPU | **NOT COMPATIBLE** |
| **QEMU user-mode (linux-user)** | ❌ not on Windows host | ❌ Linux ELF | ✅/⚠️ | | | ✅ | Linux libs | ❌ | slow | ❌ | **NOT COMPATIBLE** |
| **Bochs** | ⚠️ runs on Windows as full-system emulator | ❌ guest OS | ✅ AVX/AVX2/FMA/BMI emulated (Documented) | ✅ | ✅ | guest | guest | ❌ no practical Vulkan passthrough | interpretive, far slower than SDE | ❌ | **NOT COMPATIBLE** |
| **FEX-Emu / box64** | ❌ ARM64 hosts only | ❌ | n/a | n/a | n/a | | | ❌ | | ❌ | **NOT COMPATIBLE** |
| **Rosetta 2** | ❌ macOS ARM only | ❌ | n/a | n/a | n/a | | | ❌ | | ❌ | **NOT COMPATIBLE** |
| **Windows x64 emulation on ARM64** (Prism) | ❌ requires ARM64 Windows host; opposite emulation direction | | | | | | | | | | **NOT COMPATIBLE** |
| **Custom selective VEH emulator** (offline prototype idea) | ✅ possible in principle (Windows VEH) | ✅ if injected/patched copy | ⚠️ type-by-type emulation required (AVX2/FMA/BMI/F16C) | ⚠️ | ⚠️ | ⚠️ VEH per thread, untested at 48 threads | ✅ if injected | ❓ | could be far below SDE for non-AVX2 code; unknown for AVX2-heavy code | ❌ no implementation; requires binary patching/injection (offline copies only) | **THEORETICALLY POSSIBLE** — **INSUFFICIENT EVIDENCE** |
| **Native x86-64-v3 hardware** (Haswell+ / Xeon E5 v3/v4, new MB) | ✅ | ✅ | ✅ native | ✅ | ✅ | ✅ | ✅ | ✅ | none (native) | not tested (hardware not present) | **CONFIRMED** by ISA requirement (not installed) |
| **Unity Rust public branch** (app 252490, build 27557750) | ✅ | ✅ | not required? (works on Ivy observed 12/21 16:25) | | | ✅ | ✅ | ✅ | native | ✅ prior game build runs on Ivy Bridge | **CONFIRMED WORKING** (alternative product branch) |

## Notes / evidence provenance
- Native RustClient test: WER reports 18–19.12.2026 exception `0xC0000602` (`STATUS_FAIL_FAST_EXCEPTION`), faulting module `RustClient.exe`; binary contains both x86-64-v2 and NativeAOT "required instruction sets" strings; PDB path `aot-project-win-x64\artifacts\bin\Ferrite.Client\aot_release_win-x64\native\ferrite-client.pdb`.
- Native synthetic PE tests: `t-avx2.exe` → exit `-1073741795` (`0xC000001D` illegal instruction); `t-cpuid.exe` → exit 1 (leaf 7 no AVX2/BMI bits).
- Under `sde -future`: `t-avx2.exe` and `t-cpuid.exe` exit 0; CPUID leaf 7 reports AVX2/BMI1/BMI2; real `RustClient.exe` reached `[Bootstrap] Done` in 185.90 s bootstrap (17:10:56 start → 17:15:25 Done, ~4 min 29 s) on build 27574074.
- SDE default invocation without a CPU preset refuses: `SDE-ERROR: Executed instruction not valid for host's cpuid`.
- AVX2_FIX statements are from source/README inspection only (no compiler/toolchain available in workspace; not built or tested).
- QEMU TCG feature claims from public documentation/search; no Windows guest benchmark attempted.
- EAC: not compatible with SDE or patched executables; no EAC-protected server was contacted in this research phase.

## Verdict key (per task)
- CONFIRMED WORKING
- PARTIALLY WORKING
- THEORETICALLY POSSIBLE
- NOT COMPATIBLE
- INSUFFICIENT EVIDENCE

---

## Phase 2 measured update (2026-12-21)

- **Intel SDE 10.17.0** (`-future -sync_avx512_state 0 -chip_check_disable 1`): real `RustClient.exe` build 27574074 reached true main menu (`[Bootstrap] Done` 17:44:39.782; `completed in 185.90s` was Phase 1 baseline, optimized bootstrap **157.74 s**, launch → Done **273.6 s**, peak WS **7192 MB**, avg CPU 4.9% of 48 logical, ~110.4% CPU frequency perf). Early-killed 134 s run was a false positive (`[Bootstrap] DONE!` manifest end). Native crash measured ~9.8 s to WER dialog, 212 MB peak, no client log (WER fail-fast `0xC0000602`).
- **SDE tuning matrix (5M AVX2 loop, 3 reps, avg ms):** future default 847.4; future+sync0 833.0; future+chip_disable 840.7; future+chip_jit 864.5; future+sync0+chip_disable 841.8; hsw 833.7; hsw+sync0+chip_disable **821.3** (best, ~3% faster). Startup `t-ret42.exe`: native 12.5 ms vs SDE 635 ms (~50×).
- **XED static ISA profile (IVYBRIDGE):** 31,327,752 instructions; invalid-for-chip 41,782 (**0.13%**): AVX2 33,505; BMI2 3,514; BMI1 2,955; FMA 1,726; F16C 82. AVX1 1,702,554 (5.43%); BASE 29,526,590 (94.25%). Static linear sweep only, not dynamic profile. Selective VEH concept remains THEORETICALLY POSSIBLE / INSUFFICIENT EVIDENCE (requires patch/injection; no Rust test).
- **Multithreading / dual-socket:** native mtbench scales ~23× at 48 threads; SDE scales only **~6.3×** (87.9 → 557.0 M ops/s; t24 regressed to 266.4 M ops/s noisy). Pinning real client to socket 0 (`0xFFFFFF`) made bootstrap **191.71 s** (+21.5%) and launch → Done **299.2 s** (+9.4%) vs unrestricted 157.74 s / 273.6 s. Do not pin; default all-CPU affinity is best.
- **EAC/online:** not required for this offline phase; direct RustClient.exe runs never exercised EAC launcher. No EAC-protected server was contacted or joined; one later auto-connect to a release server was rejected (`Wrong Client Branch`).
- **Verdicts unchanged except timing:** SDE = PARTIALLY WORKING (menu offline only; not playable-quality); all other emulators NOT COMPATIBLE; custom selective VEH = THEORETICALLY POSSIBLE/INSUFFICIENT EVIDENCE; native x86-64-v3 hardware / Unity public branch = CONFIRMED WORKING alternatives. See `PHASE2_RESEARCH.md`, `PERFORMANCE_RESULTS.csv`, `PERFORMANCE_COMPARISON.md`, `NEXT_STEPS.md`.
