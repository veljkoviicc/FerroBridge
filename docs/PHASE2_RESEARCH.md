# Phase 2 — Rust Ferrite Engine on Ivy Bridge: Performance Optimization and Alternative CPU Compatibility

**Date:** 2026-12-21
**Target:** HP ProLiant ML350p Gen8 — 2× Intel Xeon E5-2697 v2 (Ivy Bridge-EP, 12c/24t each, 2.7 GHz base / 3.5 GHz turbo, no AVX2/FMA3/BMI1/BMI2/F16C), 192 GB DDR3 ECC, NVIDIA GTX 1080 Ti 11 GB, Windows 11 25H2 (26200)
**Subject:** `RustStaging\RustClient.exe` (build 27574074, 324,308,816 B, .NET 11 NativeAOT `ferrite-client`, PDB `D991D6EB4A574665A206233D4BC09F4C1`)
**Workspace:** `C:\compat-research\`

> Scope: offline compatibility research only. No Rust or EAC file was modified. No EAC-protected server was contacted or joined. All measurements are reproducible from the workspace.

---

## 1. Executive summary

1. **The .NET 11 NativeAOT client requires x86-64-v3** (AVX, AVX2, BMI1, BMI2, F16C, FMA, LZCNT, MOVBE). On Ivy Bridge it fail-fasts at startup (WER `0xC0000602`). NativeAOT has no runtime switch to lower the AOT baseline.
2. **Intel SDE 10.17.0 with `-future` is still the only practical, no-patch, Windows-native compatibility method.** It emulates exactly the instructions the host lacks and preserves CPUID for the NativeAOT check. Static XED analysis of `RustClient.exe` found only **41,782 of 31,327,752 instructions (0.13%)** invalid for Ivy Bridge (AVX2 33,505; BMI2 3,514; BMI1 2,955; FMA 1,726; F16C 82). AVX1 is 1,702,554 instructions (5.43%).
3. **No alternative ready-made emulator outperforms SDE on Windows x86-64.** DynamoRIO does not emulate missing ISA; Dr.avx is Linux/AVX-512-only; AVXEmu is a macOS dylib prototype; QEMU has no x86 user-mode on Windows and full-system TCG/GPU passthrough is impractical; Bochs is far slower; FEX/box64/Rosetta are ARM-only. A custom selective VEH emulator (like AVX2_FIX) is the only theoretical path faster than SDE, but requires patching/injection, is unvalidated on Rust, and violates current no-patch rules.
4. **SDE tuning helps only marginally.** `-sync_avx512_state 0` and `-chip_check_disable 1` lower synthetic AVX2 loop time ~1–3% (best measured config `hsw+sync0+chip_disable`: 821.3 ms vs default `future`: 847.4 ms). These flags do not remove the dominant Pin/DBT overhead.
5. **Optimized SDE booted the real client to the actual main menu in 273.6 s** (launch → `[Bootstrap] Done` 17:44:39.782; bootstrap phase **157.74 s**), versus the Phase 1 baseline `-future` run at ~293 s launch → Done and **185.90 s** bootstrap (`completed in 185.90s`). That is ~15% faster bootstrap and ~7% faster end-to-end boot, with peak working set **7,192 MB**.
6. **Dual-socket / 48-thread hardware does not rescue SDE.** Native `mtbench` scales ~23× from 1 to 48 threads; the same workload under SDE scales only **~6.3×** (87.9 M ops/s single thread → 557.0 M ops/s at 48 threads), and 24 threads can even regress (266.4 M ops/s) due to instrumentation contention. Pinning the real client to socket 0 (`0xFFFFFF`) made it **slower** (bootstrap 191.71 s vs 157.74 s, launch → Done 299.2 s vs 273.6 s). Leave affinity unrestricted.
7. **Playable offline gameplay is not demonstrated and is realistically unlikely under SDE.** The emulated AVX2 workload is 83–124× slower than native AVX1 in synthetic tests and ordinary native code is ~15× slower under Pin. Only menu/startup was reached; no gameplay or FPS was measured, and no FPS is claimed here.
8. **Biggest bottleneck:** SDE's Pin dynamic binary instrumentation plus AVX2/FMA/BMI/F16C emulation cost on the CPU — not the GPU, RAM or disk. Vulkan initialized normally on the 1080 Ti (Vulkan 1.4.312); GPU utilization was not instrumented.

---

## 2. Exact CPU requirements (confirmed)

- `.NET 11` breaking change: JIT baseline x86-64-v2; **ReadyToRun/AOT target x86-64-v3** on Windows and Linux (AVX, AVX2, BMI1, BMI2, F16C, FMA, LZCNT, MOVBE). dotnet/runtime #139475.
- `RustClient.exe` strings:
  - `The current CPU is missing one or more of the following instruction sets: SSE, SSE2, SSE3, SSSE3, SSE4.1, SSE4.2, POPCNT` (pre-AOT v2 check; Ivy Bridge passes)
  - `The current CPU is missing one or more of the required instruction sets.` (NativeAOT v3 check; Ivy Bridge fails)
- Native WER records (18–19 Dec 2026): exception `0xC0000602` (`STATUS_FAIL_FAST_EXCEPTION`), fault module `RustClient.exe` offsets `0x69352e9` / `0x6965a09`; PDB path `...\aot-project-win-x64\artifacts\bin\Ferrite.Client\aot_release_win-x64\native\ferrite-client.pdb`.
- The GPU requirement is satisfied: Vulkan 1.4.312 on GTX 1080 Ti initialized in every client run.
- No official Facepunch x86-64-v2 / AVX2 fallback build was found.

### Static XED instruction profile (IVYBRIDGE chip-check)

`xed.exe -i RustClient.exe -chip-check IVYBRIDGE` via `BENCHMARK_SCRIPTS/analyze-isas.js` (31,327,752 linear-sweep instructions; full data in `rustclient-isas.csv` and `rustclient-isas-summary.txt`):

| ISA set | Count | % |
|---|---:|---:|
| BASE | 29,526,590 | 94.25% |
| AVX | 1,702,554 | 5.43% |
| LONGMODE | 50,517 | 0.16% |
| **AVX2** | **33,505** | **0.11%** |
| BMI2 | 3,514 | 0.01% |
| SSE2 | 3,361 | 0.01% |
| BMI1 | 2,955 | 0.01% |
| SSE | 2,560 | 0.01% |
| FMA | 1,726 | 0.01% |
| F16C | 82 | 0.00% |
| others (PAUSE 77, MOVBE 74, SSE4 72, PCLMULQDQ 71, SSSE3 43, X87 26, MMX 8, AVX512VEX 7, XSAVE 5, SSE3 3, CET 1, 3DNOW_PREFETCH 1) | 388 | — |
| **invalid for Ivy Bridge** | **41,782** | **0.13%** |

Caveat: these are static linear-sweep counts, not a dynamic execution profile. They bound code composition, not where time is spent at runtime.

---

## 3. Intel SDE 10.17.0 — modes, tuning, results

### Documented behavior (official Intel docs in kit, `docs1.txt`, `docs2.txt`, `sde-help-long.txt`)

- SDE = Intel Pin-based dynamic binary instrumentation/translation + XED decoder. **It emulates only instructions that the host lacks or that behave differently (CPUID, XSAVE); instructions supported by the host execute natively**, still inside Pin's instrumented execution.
- Chip-check verifies dynamically executed instructions are legal for the selected chip. Default invocation uses the host CPUID and fails with `SDE-ERROR: Executed instruction not valid for host's cpuid ...`; a chip preset or `-future` is required to emulate >host features and report them via CPUID.
- Relevant documented knobs:
  - `-sync_avx512_state [default 1]` — extra state sync overhead for AVX1/2 instructions on runs that do not use AVX-512.
  - `-chip_check_disable [default 0]` — disables chip-checking mechanism.
  - `-chip_check_jit [default 0]` — check during JIT only, "a little faster".
  - `-emu_mem_fast`, `-emu_fast`, `-emu_fast_amx`, `-fma_style`, `-fp16_fast` etc. — defaults already set for fast paths.
  - No SDE CLI knob for process affinity/thread pinning; CPU presets (`-future`, `-hsw`, …) set chip + CPUID.
- `sde-win.bat` wraps `cmd.exe` so child processes are auto-injected and run under SDE; not tested with Steam/EAC launcher.

### Synthetic validation (original PE test programs via `mkpe.js`)

| Test | Native Ivy | `sde -future` |
|---|---|---|
| `t-ret42.exe` exit code | 42 | 42 |
| `t-avx2.exe` (`vpxor ymm0,ymm0,ymm0`) | exit -1073741795 (`0xC000001D`) | exit 0 |
| `t-cpuid.exe` (leaf 7, BMI2\|AVX2\|BMI1) | exit 1 (not reported) | exit 0 (reported) |
| Default `sde -- t-avx2.exe` | — | exit 1, `SDE-ERROR: Executed instruction not valid for host's cpuid` |

### Tuning matrix — 5M-iteration AVX2 loop (`t-loop5-avx2.exe`), 3 reps each, total process elapsed ms

| Config | Rep 1 | Rep 2 | Rep 3 | Avg |
|---|---:|---:|---:|---:|
| future (default) | 849.4 | 851.1 | 841.7 | 847.4 |
| future + `-sync_avx512_state 0` | 829.1 | 837.1 | 832.9 | 833.0 |
| future + `-chip_check_disable 1` | 840.0 | 841.7 | 840.5 | 840.7 |
| future + `-chip_check_jit 1` | 852.4 | 897.1 | 843.9 | 864.5 |
| future + sync0 + chip_disable | 842.0 | 839.9 | 843.4 | 841.8 |
| `-hsw` | 826.2 | 844.6 | 830.3 | 833.7 |
| `-hsw` + sync0 + chip_disable | 811.9 | 823.4 | 828.5 | **821.3** |

All exit 0. Best config is ~3% faster than default in this synthetic loop; variance is a few percent. (A single-rep exploratory pass had similar ordering but noisy values; the table above is the 3-rep result in `PERFORMANCE_RESULTS.csv`.)

### Startup overhead (`t-ret42.exe`)

- Native: 14.9, 11.2, 11.5 ms (avg ~12.5 ms)
- `sde -future`: 639.0, 632.4, 633.5 ms (avg ~635 ms) → **~50×** startup overhead.

### Why emulation is slow (synthesis)

- SDE already only translates/emulates missing instructions; native-supported instructions execute natively. The cost comes from (a) Pin running every instruction through its DBT/instrumentation layer (~15× slower for ordinary native code in our Phase 1 loop benchmark), and (b) AVX2/FMA/BMI/F16C instructions being software-emulated from multiple AVX1/SSE operations (synthetic loops ~83× slower for 5M AVX2 iterations and ~124× for 50M, vs native AVX1).
- Enabling/disabling chip-check and AVX-512 state sync changes a small fraction of that cost; no documented knob removes Pin instrumentation.

---

## 4. Alternative translation / emulation methods (summary; details in `COMPATIBILITY_MATRIX.md`)

| Approach | Windows 11 PE | AVX2 / FMA3 / BMI1-2 | Performance expectation | Verdict |
|---|---|---|---|---|
| Intel SDE 10.17.0 `-future` | Yes (tested with RustClient.exe) | Yes (CPU-preset/CPUID) | Very slow (~15× native code, ~80–124× emulated AVX2) | PARTIALLY WORKING (only tested path) |
| AVX2_FIX (H1steria) | Requires exe patch + DLL injection | Static list incl. FMA3/BMI/F16C/AVX2 | Theoretically much faster (VEH only on illegal instructions) | INSUFFICIENT EVIDENCE (untested on Rust; violates no-patch; EAC-incompatible) |
| DynamoRIO / drcpusim | Yes | **No** (only checks/records; requires host support) | — | NOT COMPATIBLE |
| Dr.avx | Linux only | AVX-512→lower only | near native on Linux llama.cpp | NOT COMPATIBLE |
| AVXEmu | macOS dylib (Linux experimental) | AVX2/FMA/BMI via AVX1/SSE | unknown | NOT COMPATIBLE (source concept only) |
| fakeavx | Linux kernel module | AVX/AVX2/SSE4.2/POPCNT | — | NOT COMPATIBLE |
| cpueaxh | guest emulator library | subset | — | NOT COMPATIBLE (not a PE runner) |
| QEMU TCG | system emulation only on Windows; no x86 user-mode | TCG has AVX/AVX2/FMA3/F16C | far slower + no practical Vulkan GPU | NOT COMPATIBLE |
| Bochs | full-system only | AVX/AVX2/FMA/BMI supported | interpretive, far slower | NOT COMPATIBLE |
| FEX-Emu / box64 / Rosetta 2 / Win-x64-on-ARM | ARM hosts only | — | — | NOT COMPATIBLE |
| Custom selective VEH emulator | Would need patch/injection + startup check bypass + full ISA semantics | theoretically yes | potentially near-native outside AVX2 hot code | THEORETICALLY POSSIBLE / INSUFFICIENT EVIDENCE |
| Native x86-64-v3 CPU (Haswell+/Xeon v3/v4) | Yes | Yes | Native | CONFIRMED requirement; hardware replacement needed |
| Unity public branch (252490) | Yes | N/A | Native | CONFIRMED WORKING alternative on Ivy Bridge |

No tested alternative beats SDE today for the unmodified Ferrite client on this hardware.

---

## 5. Real client benchmark — SDE runs

Harness: `BENCHMARK_SCRIPTS/bench-client.ps1` (launch hidden, 2 s polling of CPU/working set/threads, log scan for `[Bootstrap] Done` / `completed in Xs`, kill tree at timeout). No Rust/EAC file modified. Logs preserved in `I:\SteamLibrary\steamapps\common\RustStaging\local\logs\`.

| Run | Config | Result | Launch → Done | Bootstrap phase | Peak WS | Threads | Avg CPU (% of 48 logical) | Avg CPU freq perf |
|---|---|---|---:|---:|---:|---:|---:|---:|
| Native | no SDE | fail-fast startup check | ~9.8 s (WER dialog 6.8–9.8 s); exit code not captured; no log | — | 212 MB | 7 | n/a (instant crash sample invalid) | 110.2% |
| Phase 1 baseline | `sde -future` | reached main menu in Phase 1; real log `client-...17-10-56.log` | ~293 s derived (~268 s log→Done + ~25 s SDE pre-log startup) | **185.90 s** (`completed in 185.90s`) | 2886 MB (dump marker) | — | — | — |
| Early-killed tuned run | `-future -sync_avx512_state 0 -chip_check_disable 1` | killed at 134 s right after `[Bootstrap] DONE!` (manifest end, before UI); false positive in early regex; no menu | 134.0 s (killed) | n/a | 3652 MB | 130 | 3.1% | 110.1% |
| **Optimized run 2** | `-future -sync_avx512_state 0 -chip_check_disable 1` | **true main menu reached**, `[Bootstrap] Done` 17:44:39.782 | **273.6 s** (launch 17:40:06; log creation→Done 248.0 s) | **157.74 s** (Startup 17:42:02.040 → Done 17:44:39.782) | **7192 MB** | 159 | **4.9%** (~2.35 logical cores) | 110.4% (~2.97 GHz) |
| Socket-0-pinned tuned run | same SDE args + affinity `0xFFFFFF` (logical 0–23) | reached menu; `[Bootstrap] Done` 17:50:28.171, `completed in 191.71s`; script timeout miss corrected from log; auto-connect later rejected (`Wrong Client Branch: Staging clients can't join release servers!`), no server joined | **299.2 s** (launch 17:45:29) | **191.71 s** | **8738 MB** | 132 | **7.5%** (~3.6 logical cores) | 110.8% |

Key log milestones, optimized run (`client-2026-12-21_17-40-30.log`):
- 17:42:02.040 Bootstrap Startup
- 17:42:07.394 Initializing Steam → 17:42:15.499 done in 8.10 s
- 17:42:22.763 `[Bootstrap] DONE!` → done in 4.01 s
- 17:42:32.240 Bootstrap Tier0 → 17:43:38.048 done in 65.81 s
- 17:43:41.178 Bootstrap Config (9.68 s) → 17:43:50.856 Loading Items (11.93 s)
- 17:43:50→17:44:39 UI/client/system phases; non-fatal `CChromaEditorLibrary64` DllNotFoundException during Sound System
- **17:44:39.782 `[Bootstrap] Done`**

Improvement vs Phase 1 baseline: bootstrap 185.90 → 157.74 s (**−28.16 s, −15.1%**); launch→Done ~293 → 273.6 s (**≈−20 s, −6.9%**); log creation→Done 268 → 248 s. Because Phase 1 launch time was not scripted (estimated ~25 s pre-log SDE startup), treat the launch→Done baseline as approximative; bootstrap values are exact from the game logs.

Affinity result: restricting the real client to socket 0 made everything slower:
- bootstrap 157.74 → 191.71 s (**+34.0 s, +21.5%**)
- launch→Done 273.6 → 299.2 s (**+25.6 s, +9.4%**)
- peak WS 7192 → 8738 MB; average CPU 4.9% → 7.5% of 48 logical (more stalls/retries under Pin).
Synthetic affinity results (whole process ms, `mt_affinity`) are mixed/noisy within ±10%: e.g. SDE 24 threads all 2229.5 vs socket0 2285.8 vs socket1 2116.0; 12 threads all 1759.7 vs socket0 1870.0 vs socket1 1827.8. No affinity configuration gave a reproducible gain; default (all 48 logical) is recommended.

---

## 6. Multithread / dual-socket NUMA measurements

Tool: `mtbench_native.exe` (C, Win32 threads, event-synchronized start, xorshift64 loop, `SetProcessAffinityMask`, QPC). CSV columns record whole-process elapsed as `elapsed_ms`/`ops_per_sec` (includes SDE startup ~1.6 s for SDE) and loop stats in `notes`; use loop throughput from notes for scaling.

| Threads | Native loop ms | Native M ops/s | SDE loop ms | SDE M ops/s | SDE scaling vs 1t |
|---:|---:|---:|---:|---:|---:|
| 1 | 12.4 | 402.1 | 56.9 | 87.9 | 1.00× |
| 2 | 12.5 | 801.1 | 108.7 | 92.0 | 1.05× |
| 4 | n/r | — | 108.4 | 184.5 | 2.10× |
| 8 | n/r | — | 142.3 | 281.1 | 3.20× |
| 12 | n/r | — | 183.5 | 327.1 | 3.72× |
| 24 | n/r | — | 450.5 | 266.4 | 3.03× |
| 48 | n/r | ~9.6 B/s (~23×) | 430.9 | 557.0 | 6.34× |

Native process elapsed: 29.5, 29.2, 29.8, 30.4, 31.2, 33.8, 39.8 ms for 1→48 threads. SDE process elapsed: 1612.8, 1649.9, 1699.5, 1731.9, 1999.0, 2229.3, 2491.8 ms. (`n/r` = not recorded in final notes; 48t native scaling ~23× comes from 5M-iteration loop throughput notes.)

Interpretation:
- Native code on 2× Xeon E5-2697 v2 scales to ~23× at 48 threads for this workload (NUMA remote memory effects cap efficiency; expected).
- SDE's Pin/instrumentation layer severely limits parallel scaling: only **6.3×** at 48 threads, with 24 threads even regressing/noisy. More cores/threads beyond ~8–12 give diminishing or negative returns for emulation-heavy code.
- Therefore the 48-thread dual-Xeon architecture **cannot compensate** for SDE overhead.

---

## 7. GPU / Vulkan observations

- GTX 1080 Ti initialized Vulkan 1.4.312 via NVIDIA 581.57 in every SDE client run; device made on render thread with `VK_EXT_device_fault`.
- Vulkan device setup took ~44 s from launch in an observed tuned run (17:37:13 launch → 17:37:57 device log) — CPU-bound under SDE, not a driver failure.
- Rendering continues natively through the Vulkan driver; SDE does not emulate GPU commands. However, CPU-side submission, synchronization and game logic all run under SDE.
- GPU utilization could not be measured reliably in these runs (no gameplay frame loop was reached; no FPS is reported). No graphics settings were changed (per instructions).
- Biggest synchronization risk in gameplay: slow CPU frame submission under Pin/AVX2 emulation starving the GPU; this is expected from CPU measurements but was not directly measured as frame time.

---

## 8. Answers to required questions

1. **Is there a method faster than Intel SDE?** No ready, verified method for running the unmodified Ferrite client on Windows 11/Ivy Bridge. Among tested/documented approaches, SDE is the only one that can run the Windows PE + AVX2/FMA3/BMI/F16C + Vulkan stack without patching. The only theoretical speedup is a custom selective-VEH/static-rewrite emulator (AVX2_FIX-style), which requires modifying/injecting into the executable and is unproven on Rust; AVXEmu source is macOS-only. Under current no-patch constraints, no.
2. **Can selective AVX2 emulation work?** SDE already performs selective *instruction* emulation, yet is slow due to Pin instrumenting all code. Static XED analysis shows only 0.13% of instructions are Ivy-invalid, so a translator that only traps/emulates those could theoretically run >99.8% of code natively. Whether Ferrite's *dynamic* hot loops fit that is unknown; no dynamic profile exists. A custom selective emulator would still have to bypass the NativeAOT startup CPUID check, reproduce exact AVX2/FMA/BMI/F16C semantics/flags/faults, and handle multithreading — not validated for Ferrite and not allowed without modifying the client.
3. **Can the 48-thread dual-Xeon architecture help?** Not meaningfully under SDE. Native mtbench scaling is ~23× at 48 threads, but SDE scales only ~6.3× and degrades/noise beyond ~12 threads. Pinning the client to one socket made real startup ~9% slower end-to-end (bootstrap +21.5%). Use all logical CPUs; no NUMA tuning benefit found.
4. **Is playable offline gameplay realistically achievable?** Not demonstrated. Only the main menu was reached, after ~274 s startup. Synthetic AVX2 loops are 83–124× slower under SDE and ordinary code ~15× slower. This suggests SDE is not viable for real-time gameplay; no FPS or frame-time claim is made without measurement. An offline benchmark scene would need to be measured to be certain, but expectations are poor.
5. **What is the biggest performance bottleneck?** SDE's Pin dynamic binary instrumentation/translation plus emulation of AVX2/FMA/BMI/F16C instructions on the CPU (including limited multithread scaling under Pin). Not GPU, RAM or disk; Vulkan initializes fine, CPU average utilization is only ~2.35 logical cores (4.9% of 48) during boot, and CPU frequency stays at turbo (~110% perf ≈ 2.97 GHz).
6. **What should be tested next?** See `NEXT_STEPS.md` (per-logical CPU sampling, `-hsw` full client run, offline benchmark scene/frame-time instrumentation if available, evaluate selective-emulation feasibility only on isolated copies with explicit permission, request official x86-64-v2 AOT fallback from Facepunch, or plan an AVX2-capable CPU upgrade). For actual play, stay on the Unity public branch (252490) which works on Ivy Bridge.

---

## 9. Artifacts

- `PERFORMANCE_RESULTS.csv` — unified 65 data rows / 66 lines: `sde_config_matrix`, `startup_overhead`, `mt_scaling`, `mt_affinity`, `rust_client_native`, `rust_client_sde` (including log-derived `future_baseline_phase1`).
- `PERFORMANCE_COMPARISON.md` — comparison tables + chart index.
- `COMPATIBILITY_MATRIX.md` — full matrix of methods with verdicts (plus Phase 2 measured update appended).
- `NEXT_STEPS.md` — prioritized next experiments and limitations.
- `BENCHMARK_SCRIPTS/` — `analyze-isas.js`, `bench-synthetic.ps1`, `bench-client.ps1`, `make-charts.js`, `mtbench.c`, `mtbench.cs`, plus README; `mkpe.js`, `mtbench_native.exe` and logs remain in `compat-research/`.
- `charts/` — SVGs: `sde_config_matrix_loop5.svg`, `startup_overhead.svg`, `mt_scaling.svg`, `mt_affinity.svg`, `client_startup.svg`.
- Raw logs preserved: `I:\SteamLibrary\steamapps\common\RustStaging\local\logs\client-2026-12-21_17-37-13.log` (early-killed tuned run), `...17-40-30.log` (optimized run), `...17-45-53.log` (socket0 affinity), `...17-10-56.log` (Phase 1 baseline); console outputs `bench-client-*-console.txt`, `bench-synthetic-console.txt`.

## 10. Verdicts

- Intel SDE 10.17.0 `-future` (plus tuned flags): **PARTIALLY WORKING** — reproducibly boots unmodified client to main menu offline; not proven for gameplay; ~274 s startup; EAC/online not compatible.
- Intended performance improvement vs Phase 1: measurable but modest on synthetic (~1–3%) and ~15% on bootstrap phase; **not** enough to change usability.
- Selective VEH/AVX2_FIX-style: **THEORETICALLY POSSIBLE / INSUFFICIENT EVIDENCE** (requires patching/injection; no Rust test evidence).
- All other alternative translation/emulation methods: **NOT COMPATIBLE** for Windows x86-64 Ferrite on Ivy Bridge.
- Dual-socket NUMA/48-thread tuning for SDE: **NOT COMPATIBLE / no measurable benefit** (scaling bottleneck is Pin, socket pinning hurts).
- Hardware upgrade or Unity public branch: **CONFIRMED WORKING** alternatives.
