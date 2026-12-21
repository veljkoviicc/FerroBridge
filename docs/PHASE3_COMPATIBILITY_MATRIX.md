# PHASE 3 — Compatibility Matrix: Ferrite (`RustClient.exe` build 27574074) on Ivy Bridge-EP

Target: Windows 11 25H2 (26200) x64, 2× Intel Xeon E5-2697 v2 (SSE4.2, POPCNT, AVX1; **no AVX2, FMA3, BMI1, BMI2, F16C**), 192 GB DDR3 ECC, NVIDIA GTX 1080 Ti (driver 581.57, Vulkan 1.4.312).

Legend: ✅ confirmed/supported · ⚠️ partial/caveated · ❌ not supported · ❓ unverified/insufficient evidence.
Evidence tag: `[M]` Measured on this host · `[D]` Documented upstream/literature · `[T]` Theoretical inference.

| Approach | Win 11 PE Direct | Missing ISA Handled | Vulkan GUI | EAC Safe | Performance vs Native | Ferrite Status | Verdict |
|---|---|---|---|---|---|---|---|
| **Intel SDE 10.17.0** (`-future`/`-hsw -sync_avx512_state 0 -chip_check_disable 1`) | ✅ `[M]` | AVX2, FMA3, BMI1/2, F16C + CPUID `[M]` | ✅ Vulkan 1.4.312 `[M]` | ❌ `[D]` | Startup ~43× (`t-ret42`: 628 vs 14.6 ms); Pin scalar 40M/t **1.48–2.87×**; Pin AVX1 **21.3×**; AVX2 **116.5×**; QWORD mem **5.0×**; byte mem **36.7×** `[M]` | Boots to main menu offline (~273.6 s); gameplay unmeasured `[M]` | **PARTIALLY WORKING** (only no-patch Win11 path) |
| **SDE `-concurrent_callbacks 1`** | ✅ `[M]` | Same as above | ❓ | ❌ | **Regression** on 48t `mtbench` 40M/t: 2.63 B/s vs 4.71 B/s (−44%) `[M]` | Not recommended | **NOT RECOMMENDED** |
| **SDE `-fma_style sloppy`** | ❌ `[M]` | Rejected by SDE 10.17.0 (exit `255`) `[M]` | — | ❌ | N/A (`Invalid FMA style selected model`) `[M]` | Fails to launch `[M]` | **NOT COMPATIBLE** |
| **Dr.avx** (DynamoRIO 10.0.0) | ❌ Linux ELF `[D]` | AVX-512 → AVX2/scalar only `[D]` | ❌ `[D]` | ❌ | 1.44× SPEC CINT2017; 75–99% native DB/LLM (2–4.8× faster than SDE) `[D]` | Wrong OS & wrong ISA direction | **NOT COMPATIBLE** (architectural proof only) |
| **Instrew** (LLVM IR-lifting DBT) | ❌ Linux-focused `[D]` | LLVM IR legalization `[D]` | ❌ | ❌ | Research prototype; LLVM JIT latency `[D]` | Not a Windows PE game runner | **NOT COMPATIBLE** |
| **Elevator / ElevatorII** (static AOT translator) | ❌ Linux/AArch64 `[D]` | Static x86-64 → AArch64 `[D]` | ❌ | ❌ | Static AOT `[D]` | Cross-ISA, no Windows PE | **NOT COMPATIBLE** |
| **AVXEmu** (Mavergreen) | ❌ macOS Mach-O / exp. Linux `[D]` | Claims AVX2/FMA/BMI → AVX1/SSE `[D]` | ❌ | ❌ | Unmeasured | No Windows VEH/loader | **NOT COMPATIBLE** |
| **fakeavx** | ❌ Linux kernel module `[D]` | AVX/AVX2/SSE4.2 `[D]` | ❌ | ❌ | Kernel trap overhead | Wrong OS | **NOT COMPATIBLE** |
| **DynamoRIO / `drcpusim`** | ✅ `[D]` | ❌ Validation/reporting only, no emulation `[D]` | ❓ | ❌ | N/A | Cannot run AVX2 | **NOT COMPATIBLE** |
| **AVX2_FIX** (H1steria, VEH + static patch) | ⚠️ Needs EXE patch + DLL injection `[D]` | Listed AVX2/FMA3/BMI1-2/F16C `[D]` | ❓ | ❌ `[D]` | Unknown on Ferrite; VEH trap cost high on hot AVX2 loops `[T]` | Untested; **violates no-modify rule** | **INSUFFICIENT EVIDENCE** / **EAC-INCOMPATIBLE** |
| **Custom selective VEH / trap-and-emulate** | ⚠️ Needs patch/injection + CPUID bypass `[T]` | Must implement full ISA/flag/fault semantics `[T]` | ❓ | ❌ | Potentially faster on cold code; **worse than inline DBT on hot AVX2 loops** `[T]` | No implementation; violates no-modify rule | **THEORETICALLY POSSIBLE** / **INSUFFICIENT EVIDENCE** |
| **QEMU TCG** (Windows host) | ❌ System emu only (no x86 user-mode on Win) `[D]` | AVX2/FMA/F16C in TCG `[D]` | ❌ No practical GPU passthrough | ❌ | Orders of magnitude slower than SDE `[D]` | Impractical | **NOT COMPATIBLE** |
| **Bochs** | ❌ Full-system only `[D]` | AVX2/FMA/BMI `[D]` | ❌ | ❌ | Interpretive; far slower than SDE `[D]` | Impractical | **NOT COMPATIBLE** |
| **FEX-Emu / box64 / Rosetta 2 / Win Prism** | ❌ ARM64 host only `[D]` | N/A | ❌ | ❌ | N/A | Wrong host CPU | **NOT COMPATIBLE** |
| **Official `.NET 11` `x86-64-v2` NativeAOT build** (Facepunch side) | ✅ Native `[D]` | N/A (compiles to Ivy-valid floor) `[D]` | ✅ Native | ✅ Native | **Near-native / 1.0×** (misses optional AVX2 speedups only) `[T]` | Not published by Facepunch | **THEORETICALLY POSSIBLE** (best software fix; requires Facepunch) |
| **Unity Rust public branch** (App 252490) | ✅ `[M]` | N/A (no AVX2 floor required) `[M]` | ✅ Native | ✅ Native | **1.0× native** `[M]` | Different engine branch | **CONFIRMED WORKING** |
| **Hardware upgrade** (Haswell+ / Xeon v3/v4+, new board) | ✅ `[D]` | Native AVX2/FMA3/BMI1-2/F16C `[D]` | ✅ Native | ✅ Native | **1.0× native** | Not installed (LGA2011 Gen8 cannot take v3/v4) | **CONFIRMED** (long-term fix) |

## Key Phase 3 Verification Note: `.NET 11` NativeAOT vs ReadyToRun
- Upstream `.NET 11` raised the minimum JIT/NativeAOT baseline to **`x86-64-v2`** (Ivy Bridge **passes**) and the ReadyToRun (R2R) default to **`x86-64-v3`** (R2R falls back to JIT per method on older CPUs).
- Because `RustClient.exe` is **NativeAOT** (no JIT) and fails fast with `x86-64-v3` instructions statically present, the client was compiled targeting `x86-64-v3` (consistent with `<IlcInstructionSet>x86-64-v3</IlcInstructionSet>`). An official **`x86-64-v2`** NativeAOT build is directly supported by the `.NET 11` toolchain without requiring any runtime rewrite or emulation layer.
