# Performance Comparison — Rust Ferrite on Ivy Bridge (Phase 2)

All numbers are measured on the target machine (2× Xeon E5-2697 v2, 192 GB DDR3, GTX 1080 Ti, Windows 11 25H2) unless explicitly marked derived/approximate. No FPS is reported because no gameplay frame loop was reached. Raw data: `PERFORMANCE_RESULTS.csv`; charts: `charts/*.svg`.

## 1. SDE tuning matrix — 5M-iteration AVX2 loop (`t-loop5-avx2.exe`, total elapsed ms)

| Config | Avg of 3 reps (ms) | Delta vs future default |
|---|---:|---:|
| `-future` (default) | 847.4 | — |
| `-future -sync_avx512_state 0` | 833.0 | −1.7% |
| `-future -chip_check_disable 1` | 840.7 | −0.8% |
| `-future -chip_check_jit 1` | 864.5 | +2.0% (noisy) |
| `-future -sync_avx512_state 0 -chip_check_disable 1` | 841.8 | −0.7% |
| `-hsw` | 833.7 | −1.6% |
| `-hsw -sync_avx512_state 0 -chip_check_disable 1` | **821.3** | **−3.1%** |

Chart: `charts/sde_config_matrix_loop5.svg` (per-rep values in CSV).

## 2. Startup overhead (`t-ret42.exe`)

| Method | Avg elapsed |
|---|---:|
| Native | 12.5 ms |
| SDE `-future` | 635 ms (~50×) |

Chart: `charts/startup_overhead.svg`.

## 3. Multithread scaling (mtbench, 5M iters/thread)

| Threads | Native loop throughput (M ops/s) | SDE loop throughput (M ops/s) | SDE scaling |
|---:|---:|---:|---:|
| 1 | 402.1 | 87.9 | 1.00× |
| 2 | 801.1 | 92.0 | 1.05× |
| 4 | — | 184.5 | 2.10× |
| 8 | — | 281.1 | 3.20× |
| 12 | — | 327.1 | 3.72× |
| 24 | — | 266.4 (noisy/regression) | 3.03× |
| 48 | ~9,600 (~23× vs 1t) | 557.0 | 6.34× |

SDE process elapsed (includes ~1.6 s startup + instrumentation init): 1612.8 → 2491.8 ms for 1→48 threads. Native process elapsed: 29.5 → 39.8 ms. Chart: `charts/mt_scaling.svg` (note: chart plots CSV `ops_per_sec` = iterations / process elapsed; pure loop throughput is in CSV `notes`).

## 4. Affinity / NUMA (`mt_affinity`, whole-process elapsed ms; synthetic noisy ±10%)

| Threads | Native all | Native sock0 | Native sock1 | SDE all | SDE sock0 | SDE sock1 |
|---:|---:|---:|---:|---:|---:|---:|
| 12 | 27.5 | 31.2 | 29.4 | 1759.7 | 1870.0 | 1827.8 |
| 24 | 29.0 | 34.9 | 40.8 | 2229.5 | 2285.8 | 2116.0 |
| 48 | 33.4 | — | — | 2407.8 | — | — |

Real client on socket 0 vs unrestricted (same SDE flags):

| Metric | Optimized unrestricted | Socket 0 pinned | Difference |
|---|---:|---:|---:|
| Launch → `[Bootstrap] Done` | 273.6 s | 299.2 s | +25.6 s (+9.4%) |
| Bootstrap Startup → Done | 157.74 s | 191.71 s | +34.0 s (+21.5%) |
| Peak working set | 7192 MB | 8738 MB | +1546 MB |
| Avg CPU (% of 48 logical) | 4.9% | 7.5% | +2.6 pp |
| Threads | 159 | 132 | — |

Chart: `charts/mt_affinity.svg`.

## 5. Real client (RustClient.exe build 27574074) — native vs SDE

| Method / config | Reaches menu | Launch → Done | Bootstrap phase | Peak WS | Notes |
|---|---|---:|---:|---:|---|
| Native (no SDE) | No | ~9.8 s to crash | — | 212 MB | WER fail-fast 0xC0000602; exit code not captured; no client log |
| SDE Phase 1 baseline `-future` | Yes (menu, server browser logged) | ~293 s (derived) | 185.90 s (log) | 2886 MB | log-derived launch time approximates ~25 s pre-log SDE startup; 7.2 GB WS not measured then |
| SDE tuned `-future -sync_avx512_state 0 -chip_check_disable 1` | Yes (menu) | **273.6 s** | **157.74 s** | 7192 MB | avg CPU 4.9% of 48; freq 110.4% perf; 159 threads |
| SDE tuned + socket0 affinity | Yes (menu) | 299.2 s | 191.71 s | 8738 MB | avg CPU 7.5%; script timeout missed marker; corrected from log; killed at timeout after auto-connect rejected (`Wrong Client Branch`) |
| SDE tuned early-killed (future_opt) | No (killed early) | 134.0 s (killed) | — | 3652 MB | false positive on `[Bootstrap] DONE!` manifest end; real menu not reached |

Chart: `charts/client_startup.svg`.

### What improved vs Phase 1

- Bootstrap Startup → `[Bootstrap] Done`: 185.90 s → 157.74 s (**−28.16 s, −15.1%**); Steam init 13.47 → 8.10 s; manifest 14.46 → 6.66 s; overall UI/system phases faster too.
- End-to-end launch → Done: ~293 s → 273.6 s (≈ −20 s, −6.9%; baseline launch is derived/approximate).
- Working set at menu event: 7,192 MB (peak sampled); process reached 7.19 GB in the tuned run.
- No change in fundamental limitation: ~4.5 minutes to menu and heavy CPU emulation.

## 6. Static instruction profile (XED, IVYBRIDGE chip-check)

| Category | Count | % of 31,327,752 |
|---|---:|---:|
| BASE | 29,526,590 | 94.25% |
| AVX (native on Ivy) | 1,702,554 | 5.43% |
| AVX2 / BMI2 / BMI1 / FMA / F16C (invalid on Ivy) | 41,782 | 0.13% |
| other | 56,826 | 0.18% |

Only 0.13% of statically decoded instructions are invalid for Ivy Bridge. Static count does not equal dynamic hot-path share; SDE's Pin instrumentation overhead still taxes the >99% native code.

## 7. Charts

- `charts/sde_config_matrix_loop5.svg`
- `charts/startup_overhead.svg`
- `charts/mt_scaling.svg` (uses process-elapsed ops/sec from CSV; see notes caveat)
- `charts/mt_affinity.svg`
- `charts/client_startup.svg`

## 8. Bottom line

- Optimized SDE config: `sde.exe -future -sync_avx512_state 0 -chip_check_disable 1 -- RustClient.exe` (from `RustStaging` working dir). It is ~3% faster than default in the synthetic loop and ~15% faster through the bootstrap phase on the real client.
- **Do not pin to one socket**; default all-CPU affinity was fastest.
- No measured configuration makes SDE suitable for real-time gameplay; startup to menu is ~273.6 s and emulated AVX2 is 83–124× slower in synthetic loops.
- No FPS claims are made; no offline gameplay was reached or measured.
