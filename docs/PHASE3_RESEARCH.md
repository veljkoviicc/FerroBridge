# Phase 3 — Advanced Ferrite Compatibility & Performance Research

**Date:** 2026-12-21
**Hardware:** HP ProLiant ML350p Gen8 — 2× Intel Xeon E5-2697 v2 (Ivy Bridge-EP, 24c/48t, 2.7 GHz base / 3.5 GHz turbo; no AVX2, FMA3, BMI1, BMI2, or F16C), 192 GB DDR3 ECC RAM, NVIDIA GeForce GTX 1080 Ti 11 GB (driver 581.57, Vulkan 1.4.312), Windows 11 25H2 (26200)
**Subject:** `I:\SteamLibrary\steamapps\common\RustStaging\RustClient.exe` (build 27574074, 324,308,816 B, .NET 11 NativeAOT `ferrite-client`, PDB `D991D6EB4A574665A206233D4BC09F4C1`)
**Workspace:** `C:\compat-research\`

> **Safety & integrity compliance:** No original Rust or EAC file was modified. EAC was never started, bypassed, or tampered with. No protected server was contacted or joined. All Phase 1 and Phase 2 files and CSVs (`PERFORMANCE_RESULTS.csv`, `PHASE2_RESEARCH.md`, `charts/`) are preserved untouched. All new benchmarks used isolated synthetic executables (`avx2mix.exe`, `membench.exe`, `membench64.exe`, `mtbench_native.exe`, `t-loop*.exe`, `t-ret42.exe`) and read-only inspection of existing offline logs.

---

## 1. Central Question & Definitive Answer

> **Is there a technically realistic way to execute Rust Ferrite on Ivy Bridge with performance approaching native execution, without modifying the original Rust/EAC client?**

**Answer: NO.**

Without modifying `RustClient.exe` or altering Facepunch's official build target, there is **no technically realistic way** to run Ferrite on Ivy Bridge-EP at performance approaching native execution (let alone with EAC).

### The Exact Technical Limitations That Prevent It

1. **Hard `.NET 11` NativeAOT CPU baseline (`x86-64-v3`)**:
   - Upstream `.NET 11` sets the minimum JIT/NativeAOT baseline to `x86-64-v2` (SSE4.2, POPCNT, CX16 — which Ivy Bridge passes) and ReadyToRun defaults to `x86-64-v3`.
   - Because `RustClient.exe` is NativeAOT (not R2R) and fails fast (`0xC0000602`) with `"The current CPU is missing one or more of the required instruction sets."` while containing **41,782 `x86-64-v3` instructions** statically (AVX2, BMI1, BMI2, FMA, F16C), the binary is compiled ahead of time for `x86-64-v3` (consistent with `<IlcInstructionSet>x86-64-v3</IlcInstructionSet>` in the build pipeline; Facepunch's `.csproj` is closed source).
   - **No runtime flag, environment variable, or Windows compatibility switch can lower an already-compiled NativeAOT binary back to `x86-64-v2`.**

2. **No Windows x86-64 turnkey DBT faster than Intel SDE exists**:
   - Every open-source/academic DBT tool that approaches native speed either targets Linux (`Dr.avx`, `Instrew`, `fakeavx`), targets ARM hosts (`FEX-Emu`, `box64`, `Rosetta 2`, Windows Prism), is static AOT cross-ISA (`Elevator` / `ElevatorII`), or lacks missing-ISA emulation (`DynamoRIO` / `drcpusim`).
   - Full-system emulators (`QEMU TCG`, `Bochs`) cannot provide direct Windows PE execution with practical GTX 1080 Ti Vulkan passthrough and are orders of magnitude slower.
   - Intel SDE 10.17.0 remains the **only** verified, no-patch, Windows-native execution layer capable of booting unmodified `RustClient.exe` to the main menu offline.

3. **Two stacked penalties inside Intel SDE cannot be tuned away**:
   - **Pin DBT / VEX-state tax (measured):** On a 50M-iteration loop executing **only host-supported AVX1** (`t-loop-avx1.exe`, zero emulation), SDE `-hsw -sync_avx512_state 0 -chip_check_disable 1` runs in **361.6 ms net** vs **17.0 ms native** (**21.3× slower** purely from Pin/DBT overhead).
   - **Software ISA emulation tax (measured):** On the matching 50M-iteration **AVX2** loop (`t-loop-avx2.exe`), SDE runs in **1,980.8 ms net** (**116.5× slower** than native AVX1). Pure AVX2 emulation adds **1,619.2 ms (81.7% of loop time)** on top of Pin.
   - **Configuration tuning ceiling (measured):** Across all 7 valid SDE flag combinations on `avx2mix` (500k iterations), QPC loop time spans only **503.8 ms to 513.0 ms (1.8% spread)**. `-fma_style sloppy` is rejected by SDE 10.17.0 (exit `255`, `SDE ERROR: Invalid FMA style selected model`) despite older documentation mentions.

4. **Static `0.13%` invalid instructions does NOT imply low dynamic cost**:
   - While XED linear sweep of `RustClient.exe` found 41,782 / 31,327,752 (`0.13%`) Ivy-invalid instructions statically, hot-loop amplification dominates runtime. In our measured `sde -mix` dynamic profile of `avx2mix.exe`, just a handful of static loop instructions produced **600,094 / 4,185,174 (14.34%) dynamically executed invalid instructions** (`AVX2` 200,000, `BMI2` 200,000, `BMI1` 100,080, `FMA` 100,014).

5. **What would need to change in Ferrite or its official build system**:
   - Because `.NET 11` officially supports `x86-64-v2` as the NativeAOT baseline floor, Facepunch could publish an **official `x86-64-v2` build** (e.g., `<IlcInstructionSet>x86-64-v2</IlcInstructionSet>` with runtime `Avx2.IsSupported` dispatch for hot SIMD kernels) — **no engine rewrite or custom emulator needed** (theoretical capability verified against `.NET 11` documentation; exact build-script effort depends on closed-source native dependencies/C++ libraries).

---

## 2. Summary of Evidence Classes

To maintain strict experimental honesty, every finding below is tagged:
- **Measured:** Directly recorded on this machine in `PERFORMANCE_RESULTS.csv`, `PHASE3_PERFORMANCE_RESULTS.csv`, `PHASE3_SUPPLEMENT_RESULTS.csv`, `PHASE3_CPU_PER_LOGICAL.csv`, `sde-mix-avx2mix.txt`, or preserved offline logs.
- **Documented:** Confirmed from upstream docs/papers/repositories (`microsoft.com`, `github.com/solecnugit/Dr.avx`, `arxiv.org`, NVIDIA R580/R581 release status, Intel SDE 10.17.0 kit help).
- **Theoretical / Unverified:** Architectural inference without a working Ferrite Windows PE measurement.

**No FPS or gameplay frame time is reported anywhere in this report**, because no gameplay frame loop was reached or measured.

---

## 3. Alternative Compatibility Architectures (Documented & Verified)

Full matrix in `PHASE3_COMPATIBILITY_MATRIX.md`. Key findings:

- **Dr.avx (`solecnugit/Dr.avx`, DynamoRIO 10.0.0) [Documented]:**
  - Proves the *architectural concept* that fine-grained dynamic lowering (instruction mirroring + AVX lowering + scalar fallback) can outperform SDE dramatically: **1.44×** geomean overhead on SPEC CINT2017 (17.3% faster than SDE), **75–88%** native MySQL (2.0–2.7× SDE), **86–99%** native MongoDB, **95–99%** native `llama.cpp` (2.5–4.8× SDE).
  - **Cannot run Ferrite:** Linux-only and specifically translates **AVX-512 → AVX2**, not Windows PE **AVX2/FMA/BMI1/BMI2/F16C → AVX1/SSE4.2**.
- **Instrew (TU Munich) & Elevator / ElevatorII [Documented]:**
  - `Instrew` lifts guest machine code to LLVM IR for dynamic JIT recompilation (research/Linux-oriented). `Elevator`/`ElevatorII` are fully-static AOT whole-binary translators (x86-64 → AArch64). Neither supports Windows PE GUI/Vulkan games or anti-cheat.
- **AVXEmu (Mavergreen) [Documented]:**
  - macOS Mach-O dylib prototype (experimental Linux port); no Windows loader/VEH. Conceptually illustrates AVX2/FMA/BMI lowering to AVX1/SSE.
- **AVX2_FIX (H1steria) [Documented; Untested on Ferrite]:**
  - Windows MSVC hybrid VEH trap-and-emulate + offline static hotpatcher (`avx2_fix.dll` IAT injection + CPUID check bypass). Used by community on some non-anti-cheat titles, **not tested on Rust/Ferrite**, **violates no-modify rules**, and **incompatible with EAC**.
- **DynamoRIO / `drcpusim` [Documented]:**
  - `drcpusim` only detects/reports illegal instructions; does not emulate missing AVX2.
- **QEMU TCG / Bochs [Documented]:**
  - QEMU has no x86 user-mode on Windows; full-system TCG/Bochs lack practical GTX 1080 Ti Vulkan passthrough and incur interpretive/soft-MMU overhead far worse than SDE.
- **ARM-host translators (`FEX-Emu`, `box64`, `Rosetta 2`, Windows Prism) [Documented]:**
  - Require ARM64 hosts; inapplicable to x86-64 Ivy Bridge.
- **Compiler-generated software fallbacks / `.NET 11` `x86-64-v2` [Documented]:**
  - `.NET 11` officially keeps `x86-64-v2` as the minimum NativeAOT/JIT floor; projects opt into `x86-64-v3` via `<IlcInstructionSet>`. ReadyToRun (`x86-64-v3` default) falls back to JIT per method on older CPUs, whereas NativeAOT has **no JIT** and must be compiled for `x86-64-v2` at build time.
- **Unity public branch (App 252490, build 27557750) [Measured in Phase 1/2]:**
  - Runs natively on Ivy Bridge without emulation or modification.

---

## 4. Deep-Dive: Intel SDE 10.17.0 Optimization & Hardware Behavior

### 4.1 SDE Configuration Matrix (`avx2mix.exe`, 500k iters, 3 reps) [Measured]

Combined AVX2 + FMA + BMI1 + BMI2 workload (`vpaddd`, `vpxor`, `vfmadd231ps`, `pext`, `pdep`, `tzcnt`; LLVM hoisted `cvtph_ps` out of loop):

| SDE Config | Avg QPC Loop (ms) | Avg Process (ms) | Loop Ops/s | Exit |
|---|---:|---:|---:|---:|
| `-future` (default) | 510.5 | 2,084.1 | 979,512 | 0 |
| `-future -sync_avx512_state 0` | 513.0 | 2,045.4 | 974,598 | 0 |
| `-future -chip_check_disable 1` | 511.3 | 2,054.0 | 977,987 | 0 |
| `-future -sync_avx512_state 0 -chip_check_disable 1` | 508.1 | 2,016.6 | 983,996 | 0 |
| `-hsw` | 505.9 | 2,035.2 | 988,328 | 0 |
| **`-hsw -sync_avx512_state 0 -chip_check_disable 1`** | **503.8** | **2,009.6** | **992,404** | **0** |
| `-future -sync_avx512_state 0 -chip_check_disable 1 -fma_style precise` | 513.0 | 2,038.3 | 974,676 | 0 |
| `-future -fma_style sloppy` | — | — | — | **255** (rejected) |
| Native direct (Ivy Bridge, 1M iters) | — | — | — | **-1073741795** (`0xC000001D`) |

**Takeaway:** Best config (`-hsw -sync_avx512_state 0 -chip_check_disable 1`) is only **1.3% faster** than `-future` default on QPC loop time (**3.6%** faster on process wall time). Tuning SDE knobs hits a hard floor.

### 4.2 Pin DBT Tax vs AVX2 Emulation Tax (50M Single-Instruction Loops) [Measured]

Subtracting measured `t-ret42.exe` startup averages (`native` **14.6 ms**, `SDE -hsw tuned` **628.2 ms**):

| Case | Total Process (ms) | Net Loop (ms) | Slowdown vs Native | Overhead Attribution |
|---|---:|---:|---:|---|
| `t-loop-avx1.exe` native (Ivy Bridge) | 31.6 | **17.0** | 1.0× | Native hardware baseline |
| `t-loop-avx1.exe` under SDE (`-hsw` tuned) | 989.8 | **361.6** | **21.3×** | **Pure Pin/VEX DBT tax** (+344.6 ms; 0 emulated instructions) |
| `t-loop-avx2.exe` under SDE (`-hsw` tuned) | 2,609.0 | **1,980.8** | **116.5×** | Pin tax + **pure AVX2 emulation** (+1,619.2 ms = **81.7%** of loop) |

**Critical nuance:** Compare that 21.3× Pin tax on a tight VEX/AVX1 loop with our `40M mtbench` scalar integer loop below (only **1.48×** slower single-threaded!). Pin executes tight scalar integer blocks inside its code cache near-natively, while VEX/AVX instructions and cross-trace/emulation paths incur massive overhead.

### 4.3 Major Correction to Phase 2 Multithread Scaling (`5M` vs `40M` iters/thread) [Measured]

In Phase 2, `mtbench` with **5M iterations/thread** reported ~6.3× SDE scaling (Phase 3 repeat with `-hsw` tuned: **4.6×**, 88.2 M → 405.1 M ops/s, vs native **34.0×**).
**Phase 3 root-cause check at 40M iterations/thread** (isolated `mtbench_native.exe`):

| Workload | Native 1t | Native 48t | Native Scaling | SDE 1t | SDE 48t | SDE Scaling | SDE vs Native (48t) |
|---|---:|---:|---:|---:|---:|---:|---:|
| `mtbench` 5M/t (Phase 3 avg) | 390.1 M/s (12.9 ms) | 13,273.9 M/s (18.5 ms) | 34.0× | 88.2 M/s (56.8 ms) | 405.1 M/s (596.2 ms) | 4.6× | **32.8× slower** |
| `mtbench` 40M/t (Phase 3) | 408.7 M/s (97.9 ms) | 13,548.9 M/s (141.7 ms) | 33.2× | 275.2 M/s (145.4 ms) | **4,713.3 M/s (407.4 ms)** | **17.1×** | **2.87× slower** |
| `mtbench` 40M/t + `-concurrent_callbacks 1` | — | — | — | — | 2,631.6 M/s (729.6 ms) | 9.6× | **5.15× slower** (regression!) |

**Interpretation:**
- Phase 2's ~6.3× figure was **biased low by ~300–400 ms of one-time Pin thread-startup / JIT contention** inside the short 5M-iteration measurement window.
- On steady-state pure scalar integer work (`40M/t`), **SDE actually scales 17.1× across 48 logical CPUs** and runs within **1.48× (1t) to 2.87× (48t)** of native!
- `-concurrent_callbacks 1` **hurt** 48-thread throughput (4.71 B/s → 2.63 B/s, −44%) and should **not** be enabled.
- **Why does real `RustClient.exe` still take ~273.6 s at only 4.9% avg CPU?** Because Ferrite is NOT a hot 1-block scalar integer loop — it is a 324 MB NativeAOT binary with deep startup serial dependencies (`Bootstrap Tier0`: 65.81 s), continuous JIT translation of new code pages, OS/file/Steam/Vulkan calls (Pin slows `ntdll`/`KERNELBASE` loops), and VEX/AVX2 emulation.

### 4.4 Per-Logical CPU Sampling Across Both Sockets [Measured]

`Get-Counter '\Processor(*)\% Processor Time'` during a 48-thread `mtbench` 40M/t burst (`PHASE3_CPU_PER_LOGICAL.csv`, 1 s interval):

| Sample | `_total` | Socket 0 avg (LP 0–23) | Socket 1 avg (LP 24–47) | Peak single LP |
|---:|---:|---:|---:|---:|
| 1 (startup/ramp) | 6.28% | 5.3% | 7.4% | 62.7% (LP 26) |
| 2 (peak burst) | **15.50%** | **11.2%** | **19.8%** | 52.1% (LP 26) |
| 3 (tail/teardown) | 4.52% | 3.7% | 5.4% | 31.3% (LP 26) |

Windows actively schedules SDE worker threads across **both sockets and all 48 logical processors** (no single-core Pin serialization during pure parallel compute). Note: the real client log (`17-40-30`) averaged only **4.9%** (`~2.35` logical cores), showing real-client boot is **limited by serial/game-thread work and Pin translation, not socket scheduling**.

### 4.5 Memory Bandwidth & Cache Behavior: Scalar Byte vs 64-bit QWORD [Measured]

Two separate first-touch per-thread benchmarks isolate **true DRAM/L3 bandwidth** from **Pin per-instruction loop overhead**:

| Benchmark | Native 1t | Native 4t | Native 8t | Native 12t | Native 24t | Native 48t |
|---|---:|---:|---:|---:|---:|---:|
| Scalar byte RMW (`membench.c`, 4 MB/t) | 1.46 GB/s | 5.55 GB/s | 8.58 GB/s | 8.97 GB/s | 16.11 GB/s | 16.52 GB/s |
| **QWORD 64b 4×-unrolled (`membench64.c`, 8 MB/t)** | **21.23 GB/s** | **21.52 GB/s** | 15.23 GB/s | 15.60 GB/s | 17.47 GB/s | **20.25 GB/s** |

| Benchmark (SDE `-hsw` tuned) | SDE 1t | SDE 4t | SDE 8t | SDE 12t | SDE 24t | SDE 48t | Slowdown (48t) |
|---|---:|---:|---:|---:|---:|---:|---:|
| Scalar byte RMW (`membench.c`, 4 MB/t) | 0.16 GB/s | 0.44 GB/s | 0.64 GB/s | 0.53 GB/s | 0.66 GB/s | **0.45 GB/s** | **36.7×** |
| **QWORD 64b 4×-unrolled (`membench64.c`, 8 MB/t)** | **1.05 GB/s** | **2.99 GB/s** | 3.66 GB/s | 2.93 GB/s | 3.90 GB/s | **4.05 GB/s** | **5.0×** |

**Insights:**
- **Cache-vs-DRAM transition (native QWORD):** 1–4 threads (8–32 MB total) hit the Xeon E5-2697 v2's 30 MB L3 cache (~21.2–21.5 GB/s); at 8 threads (64 MB) traffic spills to DDR3 ECC (15.2 GB/s), then recovers to 20.25 GB/s across both sockets' memory controllers at 48t (384 MB).
- **Instruction-count dominates memory throughput under SDE:** Switching from scalar byte loops (8× more instructions per byte) to 64-bit QWORD 4×-unrolled loops jumped SDE 48t throughput **9.0×** (0.45 → 4.05 GB/s). The bottleneck is **Pin loop/instruction overhead, not DDR3 hardware bandwidth**.
- **NUMA / Affinity (`membench_affinity`):** Native `socket1` (10.60 / 14.05 GB/s) beat `socket0` (7.37 / 7.19 GB/s), likely due to OS/background activity on socket 0. Under SDE, affinity differences were noisy and tiny (24t `socket0` 0.91 GB/s, `socket1` 0.91 GB/s, `all` 0.80 GB/s; real client `socket0` pinning was **+21.5% slower** in bootstrap). **Keep affinity unrestricted.**

---

## 5. Selective Emulation Analysis (`0.13%` Static vs Dynamic Reality)

From `rustclient-isas-summary.txt` (static XED sweep) and `sde-mix-avx2mix.txt` (dynamic Pin mix):

- **Static (`RustClient.exe`, 31,327,752 instrs):** `AVX2` 33,505 (0.11%), `BMI2` 3,514 (0.01%), `BMI1` 2,955 (0.01%), `FMA` 1,726 (0.01%), `F16C` 82 (0.00%) → **41,782 invalid (0.13%)**. `AVX1` is **1,702,554 (5.43%)** and host-valid.
- **Dynamic (`avx2mix.exe` 100k, 4,185,174 instrs):** **600,094 invalid (14.34%)** — over **100× higher** share than the static binary count!
- **Estimated potential of selective native+emulation (Theoretical):**
  - If a legitimate architecture ran host-valid code natively (eliminating Pin's **21.3×** AVX1 tax and **1.5–5.0×** scalar/mem tax) and only trapped/rewrote the invalid `x86-64-v3` sites:
    - On **cold/scalar-dominant paths** (like `Bootstrap` / OS I/O), speedup could theoretically approach native (~10–20× faster than SDE).
    - On **tight AVX2/FMA/BMI hot loops**, trap-and-emulate via VEH/exception (`~1,000+ cycles` per exception!) would actually be **slower** than SDE's inline emulation unless statically rewritten/binary-patched in place (which violates no-modify rules and EAC integrity).
  - **Bottom line:** Without modifying `RustClient.exe` (or receiving an official `x86-64-v2` build from Facepunch), selective emulation cannot be deployed legitimately.

---

## 6. GPU & Vulkan Investigation (Read-Only Log Evidence + Driver Analysis)

From preserved offline logs `client-2026-12-21_17-40-30.log` (unrestricted) and `17-45-53.log` (socket 0):

### 6.1 Measured Findings
- **Device initialization:** `NVIDIA GeForce GTX 1080 Ti (discrete, NVIDIA 581.57, Vulkan 1.4.312), the device made on the render thread, VK_EXT_device_fault on`
  - Unrestricted launch `17:40:06` → device line `17:41:15.526` (~**69.5 s** from launch; ~45 s after log creation) → `3D Noise` shader check `17:41:58.749` (+43.2 s) → `Bootstrap Startup` `17:42:02.040`.
- **NEW FINDING — Implicit Vulkan Capture Layer:**
  ```
  implicit Vulkan layers, wrapping every Vulkan call: VK_LAYER_NV_optimus, VK_LAYER_NV_present, VK_LAYER_MEDAL_CAPTURE_V2
  ```
  **`VK_LAYER_MEDAL_CAPTURE_V2`** (Medal TV capture hook) is wrapping **every Vulkan API call** inside the process. Under SDE/Pin, every Vulkan dispatch also traverses Medal's capture layer under instrumentation. Disabling Medal's overlay/hook (user setting, zero file edits) removes an unnecessary per-call CPU wrapper.
- **Shader capability warning:** `3D Noise requires higher shader capabilities (Shader Model 3.5 / OpenGL ES 3.0), which are not available on the current platform: graphicsShaderLevel (current/required) = 30 / 35` — engine-reported capability mismatch in staging build; non-fatal.
- **Non-fatal staging warnings:** `Failed to set RenderPipelineGlobalSettings!`, `CChromaEditorLibrary64` `DllNotFoundException`, and two cooked prefab archive compression exceptions (`SteamInventoryItem`, `WaterInteraction`).
- **Bootstrap stage timing breakdown (`17-40-30` vs `17-45-53`):**
  - **`Bootstrap Tier0` dominates** at **65.81 s** (unrestricted, **41.7%** of 157.74 s bootstrap) and **67.51 s** (socket 0).
  - Socket-0 pinning slowed `Loading Menu Background` (**5.52 s → 15.24 s**, +176%), `Bootstrap Config` (**9.68 s → 13.04 s**), `Manifest Assets` (**6.00 s → 8.66 s**), and `Loading Items` (**11.93 s → 13.72 s**).

### 6.2 Driver Status [Documented]
- NVIDIA R580/R581 (including **581.57**) transitioned **Maxwell, Pascal (GTX 1080 Ti), and Volta** to **legacy status** — security updates continue, but mainstream Game Ready feature/optimization updates have ended. Core Vulkan 1.4.312 remains functional on the 1080 Ti.

### 6.3 Can GTX 1080 Ti Stay Utilized? [Theoretical / Unverified]
- **Hardware capability:** GTX 1080 Ti (11 GB VRAM) is fully capable of Vulkan 1.4 initialization; there is no driver crash blocking boot.
- **Bottleneck:** Under SDE, **CPU-side Vulkan command recording, synchronization, and game logic** are heavily bottlenecked by Pin/AVX2 emulation (+ Medal implicit layer). Therefore, once CPU overhead is removed (e.g., native `x86-64-v2` build or `x86-64-v3` CPU), the GTX 1080 Ti should cease to be starved by emulation — **actual gameplay utilization and FPS were NOT measured and are NOT claimed.**

---

## 7. Deliverables Index

- `PHASE3_RESEARCH.md` — this report
- `PHASE3_PERFORMANCE_RESULTS.csv` — 115 rows (`avx2mix_config_matrix`, `avx2mix_config_rejected`, `avx2mix_native_failure`, `membench_scaling`, `membench_affinity`, `mt_scaling_phase3`)
- `PHASE3_SUPPLEMENT_RESULTS.csv` — 54 rows (`pin_vs_emulation_tax`, `pin_vs_emulation_tax_50m`, `membench64_scaling`)
- `PHASE3_CPU_PER_LOGICAL.csv` — 147 rows (48 logical CPUs + `_total`, 3 samples during 48t SDE `mtbench` 40M/t)
- `PHASE3_COMPATIBILITY_MATRIX.md` — expanded architecture & OS/ISA compatibility matrix
- `PHASE3_PERFORMANCE_COMPARISON.md` — side-by-side Phase 2 vs Phase 3 tables & chart index
- `PHASE3_NEXT_STEPS.md` — actionable next steps (no-EAC, no-patch) & upgrade/build-system path
- `PHASE3_BENCHMARK_SCRIPTS/` — `avx2mix.c`, `membench.c`, `membench64.c`, `run-phase3-synth.ps1`, `run-phase3-supplement.ps1`, `make-phase3-charts.js`, `sde-mix-avx2mix.txt`
- `PHASE3_CHARTS/` — 7 new SVG charts
