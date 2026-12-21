# PHASE 3 — Performance Comparison (Phase 2 Baselines vs Phase 3 Measured Results)

All measurements are from the target machine (2× Xeon E5-2697 v2, 192 GB DDR3 ECC, GTX 1080 Ti / driver 581.57, Windows 11 25H2). No FPS or gameplay frame time is reported (only main menu was reached offline; never started with EAC).
Raw CSVs: `PERFORMANCE_RESULTS.csv` (Phase 2, 65 rows), `PHASE3_PERFORMANCE_RESULTS.csv` (115 rows), `PHASE3_SUPPLEMENT_RESULTS.csv` (54 rows), `PHASE3_CPU_PER_LOGICAL.csv` (147 rows).

## 1. SDE Configuration Matrix — Phase 2 (`t-loop5-avx2`) vs Phase 3 (`avx2mix`, 500k iters)

| Config | Phase 2 `t-loop5-avx2` proc (ms) | Phase 3 `avx2mix` QPC loop (ms) | Phase 3 `avx2mix` proc (ms) | Exit |
|---|---:|---:|---:|---:|
| `-future` (default) | 847.4 | 510.5 | 2,084.1 | 0 |
| `-future -sync_avx512_state 0` | 833.0 | 513.0 | 2,045.4 | 0 |
| `-future -chip_check_disable 1` | 840.7 | 511.3 | 2,054.0 | 0 |
| `-future -sync_avx512_state 0 -chip_check_disable 1` | 841.8 | 508.1 | 2,016.6 | 0 |
| `-hsw` | 833.7 | 505.9 | 2,035.2 | 0 |
| **`-hsw -sync_avx512_state 0 -chip_check_disable 1`** | **821.3 (−3.1%)** | **503.8 (−1.3%)** | **2,009.6 (−3.6%)** | **0** |
| `-future -sync_avx512_state 0 -chip_check_disable 1 -fma_style precise` | — | 513.0 | 2,038.3 | 0 |
| `-future -fma_style sloppy` | — | — | — | **255** (rejected) |

Chart: `PHASE3_CHARTS/avx2mix_config_matrix.svg`.

## 2. Startup Overhead & Pin Tax vs AVX2 Emulation Tax (`pin_vs_emulation_tax*`)

| Test | Avg Proc (ms) | Net Loop (ms, minus `t-ret42`) | Ratio vs Native |
|---|---:|---:|---:|
| `t-ret42.exe` native (3 reps) | 14.6 | — | 1.0× |
| `t-ret42.exe` SDE `-future` tuned (3 reps) | 626.3 | — | 42.9× |
| `t-ret42.exe` SDE `-hsw` tuned (3 reps) | 628.2 | — | 43.0× |
| `t-loop5-avx1.exe` (5M) native (3 reps) | 14.8 | 0.2 | — (too short) |
| `t-loop5-avx1.exe` (5M) SDE `-hsw` tuned | 655.7 | 27.5 | — |
| `t-loop5-avx2.exe` (5M) SDE `-hsw` tuned | 823.8 | 195.6 | — |
| **`t-loop-avx1.exe` (50M) native (2 reps)** | **31.6** | **17.0** | **1.0×** |
| **`t-loop-avx1.exe` (50M) SDE `-hsw` tuned (2 reps)** | **989.8** | **361.6** | **21.3× (Pin/VEX tax only)** |
| **`t-loop-avx2.exe` (50M) SDE `-hsw` tuned (2 reps)** | **2,609.0** | **1,980.8** | **116.5× (Pin + AVX2 emu)** |

Pure AVX2 emulation delta on 50M loop: `1,980.8 − 361.6 = 1,619.2 ms` (**81.7%** of total loop time).
Chart: `PHASE3_CHARTS/pin_vs_emulation_tax.svg`.

## 3. Memory Bandwidth: Scalar Byte (`membench`) vs 64-bit QWORD (`membench64`)

| Threads | Scalar Byte Native (GB/s) | Scalar Byte SDE (GB/s) | SDE Slowdown | QWORD 64b Native (GB/s) | QWORD 64b SDE (GB/s) | SDE Slowdown |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 1.46 | 0.16 | 9.1× | 21.23 | 1.05 | 20.2× |
| 4 | 5.55 | 0.44 | 12.6× | 21.52 | 2.99 | 7.2× |
| 8 | 8.58 | 0.64 | 13.4× | 15.23 | 3.66 | 4.2× |
| 12 | 8.97 | 0.53 | 16.9× | 15.60 | 2.93 | 5.3× |
| 24 | 16.11 | 0.66 | 24.4× | 17.47 | 3.90 | 4.5× |
| **48** | **16.52** | **0.45** | **36.7×** | **20.25** | **4.05** | **5.0×** |

Chart: `PHASE3_CHARTS/memory_bandwidth_scaling.svg`.

## 4. Multithread Scaling (`mtbench_native.exe`): 5M/t vs 40M/t Correction

| Threads | 5M/t Native (M ops/s) | 5M/t SDE `-hsw` tuned (M ops/s) | 5M/t SDE Scaling | 40M/t Native (M ops/s) | 40M/t SDE `-hsw` tuned (M ops/s) | 40M/t SDE Scaling |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 390.1 | 88.2 | 1.00× | 408.7 | 275.2 | 1.00× |
| 2 | 803.4 | 112.0 | 1.27× | — | — | — |
| 4 | 1,558.2 | 211.8 | 2.40× | — | — | — |
| 8 | 3,094.4 | 308.8 | 3.50× | — | — | — |
| 12 | 4,573.1 | 337.0 | 3.82× | — | — | — |
| 24 | 8,544.3 | 390.2 | 4.43× | — | — | — |
| **48** | **13,273.9** | **405.1** | **4.60×** | **13,548.9** | **4,713.3** | **17.13×** |
| 48 (`-concurrent_callbacks 1`) | — | — | — | — | 2,631.6 | 9.56× (**−44%**) |

**Key correction:** Phase 2's `6.3×` SDE scaling was limited by ~300–400 ms of Pin thread-JIT warmup during short 5M/t loops. At 40M/t, SDE scales **17.1×** across both sockets.
Chart: `PHASE3_CHARTS/mt_scaling_5m_vs_40m.svg` and `PHASE3_CHARTS/cpu_per_logical_sde_48t.svg`.

## 5. Real Client Bootstrap Breakdown (Preserved Logs, No File Changes)

| Stage | Unrestricted 48 LP (`17-40-30`) | Socket-0 Pinned (`17-45-53`) | Delta |
|---|---:|---:|---:|
| Launch → `[Bootstrap] Done` | **273.6 s** | 299.2 s | +25.6 s (+9.4%) |
| Total Bootstrap phase | **157.74 s** | 191.71 s | +33.97 s (+21.5%) |
| `Bootstrap Tier0` | **65.81 s** | 67.51 s | +1.70 s |
| `Loading Items` | 11.93 s | 13.72 s | +1.79 s |
| `Loading Engine UI` | 11.32 s | 10.92 s | −0.40 s |
| `Bootstrap Config` | 9.68 s | 13.04 s | +3.36 s |
| `Loading Manifest Assets` | 6.00 s | 8.66 s | +2.66 s |
| `Loading Menu Background` | 5.52 s | 15.24 s | +9.72 s |
| `[Bootstrap] DONE!` | 4.01 s | 4.64 s | +0.63 s |
| `Loading Menu UI` | 3.11 s | 3.12 s | +0.01 s |

Chart: `PHASE3_CHARTS/client_bootstrap_stages.svg`.

## 6. Static vs Dynamic Instruction Share

- `RustClient.exe` static XED sweep: **41,782 / 31,327,752 (0.13%)** invalid for Ivy Bridge (`AVX2` 0.11%, `BMI2` 0.01%, `BMI1` 0.01%, `FMA` 0.01%, `F16C` 0.00%).
- `avx2mix.exe` dynamic `sde -mix` (100k iters): **600,094 / 4,185,174 (14.34%)** invalid (`AVX2` 4.78%, `BMI2` 4.78%, `BMI1` 2.39%, `FMA` 2.39%).
Chart: `PHASE3_CHARTS/static_vs_dynamic_isa.svg`.

## 7. Phase 3 Chart Index (`PHASE3_CHARTS/`)

1. `avx2mix_config_matrix.svg`
2. `pin_vs_emulation_tax.svg`
3. `memory_bandwidth_scaling.svg`
4. `mt_scaling_5m_vs_40m.svg`
5. `cpu_per_logical_sde_48t.svg`
6. `client_bootstrap_stages.svg`
7. `static_vs_dynamic_isa.svg`
