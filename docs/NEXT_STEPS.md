# Next Steps — Rust Ferrite on Ivy Bridge

## 0. Recommended practical path

- **For actual play on this machine:** use the Unity public branch (app 252490, build 27557750), which works natively on Ivy Bridge (confirmed 2026-12-21 16:25). No anti-cheat or client modification is required.
- **For Ferrite on this hardware:** the only measured working offline path is Intel SDE 10.17.0:
  `sde.exe -future -sync_avx512_state 0 -chip_check_disable 1 -- RustClient.exe` run from `I:\SteamLibrary\steamapps\common\RustStaging`.
  It reaches the main menu in ~273.6 s, but is **not** suitable for gameplay or EAC-protected online servers. Do not attempt to join protected servers with an instrumented/SDE client.
- **Long-term fix:** upgrade to an x86-64-v3 CPU (Haswell+ or Xeon E5 v3/v4; ML350p Gen8 is LGA2011 and does not support v3/v4 — requires another board/CPU). Or wait for Facepunch to provide an official x86-64-v2 NativeAOT/fallback build; request it via official channels.

## 1. Experiments worth doing next (offline, no original-file modifications)

1. **Full-client `-hsw` + tuned flags run** (`-hsw -sync_avx512_state 0 -chip_check_disable 1`): synthetic matrix showed 821.3 ms vs 847.4 ms default; verify whether it is faster/more stable than `-future` over a full boot. Keep default all-CPU affinity.
2. **Per-logical CPU utilization sampling** during startup and during SDE 48-thread mtbench (`Get-Counter '\Processor(*)\% Processor Time'` / `typeperf` at 0.5–1 s intervals into CSV). Current runs only logged aggregate `\Processor Information(_Total)` average (~4.9% of 48 logical); confirm whether Pin concentrates on one thread/socket or spreads (NUMA evidence).
3. **Measure a real gameplay/offline benchmark scene frame time** only if a legitimate offline mode can be launched without modifying files or joining servers (the staging client log showed `Opening Scene: BaseRaidBenchmark` after server-browser auto-connect fail; no scene frame time was captured). Instrument externally (e.g., PresentMon/ETW if present) — never use a patched client.
4. **Pin/SDE overhead attribution**: run SDE with `-mix` or lightweight instrumentation on synthetic AVX2 loops vs pure native loops to quantify host-supported-code tax vs emulated-instruction tax; validate that AVX2/FMA/BMI emulation is the dominant per-loop cost and Pin instrumentation dominates normal code.
5. **Selective emulation feasibility (research only, isolated copies):** the XED profile (0.13% invalid instructions) suggests a custom VEH/static-rewriting emulator could theoretically run most code natively. Before any implementation, evaluate only on newly-built test PEs and copies (never on original Rust/EAC): check CPUID gate bypass requirement, exact AVX2/FMA/BMI/F16C semantics, memory-fault/flag behavior, multithreading safety. Existing AVX2_FIX is untested on Rust; AVXEmu is macOS-only. Do not distribute or use such instruments with EAC.
6. **Memory growth tracking**: peak WS rose from 2886 MB (Phase 1 dump marker) to 7192 MB (optimized menu) and 8738 MB with affinity; sample working set every second through all bootstrap phases to distinguish SDE/Pin overhead vs game allocations. 192 GB RAM is ample in practice.
7. **Request official x86-64-v2 AOT build / fallback** from Facepunch; document this report's evidence (fail-fast 0xC0000602, NativeAOT x86-64-v3 target, SDE menu POC ~274 s). Keep Unity public branch as interim.

## 2. Known limitations / open questions

- No gameplay frame time or FPS measured; no offline gameplay reached (menu only).
- Exit code capture for the native fail-fast via `Start-Process` returned blank in the script row; WER reports confirm `0xC0000602` on 18–19 Dec; the 9.8 s native run is the WER dialog duration.
- Phase 1 baseline launch→Done (~293 s) is derived/approximate (log creation→Done 268 s + ~25 s pre-log SDE startup); bootstrap 185.90 s is exact from log.
- `PERFORMANCE_RESULTS.csv` unified schema uses `elapsed_ms` for whole-process time for synthetic mt tests and for launch→Done for client runs; loop throughput is in `mt_scaling` notes. The `mt_scaling.svg` chart plots process-elapsed ops/sec (includes ~1.6 s SDE startup), so use notes/table values for parallel scaling conclusions.
- `bench-client.ps1` post-timeout full-log recovery sets `$notesSuffix` but does not write it into the CSV row yet; socket0 row corrected manually from log evidence. Future runs should wire it in.
- `CChromaEditorLibrary64` DllNotFoundException appears in-client during Sound System init (non-fatal, present in both native-era and SDE logs); unrelated to SDE.

## 3. Evidence files

- Raw CSV: `PERFORMANCE_RESULTS.csv` (65 data rows)
- Client logs: `I:\SteamLibrary\steamapps\common\RustStaging\local\logs\client-2026-12-21_17-10-56.log`, `...17-37-13.log`, `...17-40-30.log`, `...17-45-53.log`
- Static ISA profile: `rustclient-isas-summary.txt`, `rustclient-isas.csv`
- Matrix: `COMPATIBILITY_MATRIX.md`; research narrative: `PHASE2_RESEARCH.md`; comparison tables: `PERFORMANCE_COMPARISON.md`
- Scripts and tools: `BENCHMARK_SCRIPTS/`, `mkpe.js`, `mtbench_native.exe`, SDE kit under `sde-external-10.17.0-2026-12-02-win/`

## 4. Bottom-line answers

| Question | Answer |
|---|---|
| Faster method than SDE? | No verified turnkey method on Windows 11 x86-64 for the unmodified client; selective VEH is theoretical/unproven and requires patching. |
| Selective AVX2 emulation workable? | SDE already selectively emulates only missing instructions; only 0.13% of static instructions are invalid for Ivy, but Pin taxes all code. Custom selective VEH could in theory be near-native outside AVX2 hot loops; no Rust evidence and not allowed on original binaries. |
| Does 48-thread dual-Xeon help? | Native ~23× scaling at 48t; SDE only ~6.3× (regression/noise at 24t). Socket pinning slowed real client ~9% end-to-end / +21.5% bootstrap. Leave affinity default. |
| Playable offline gameplay realistically achievable? | Not demonstrated; only menu reached after ~274 s; synthetic emulated AVX2 83–124× slower. Realistically unlikely under SDE. |
| Biggest bottleneck? | SDE Pin DBT/instrumentation + AVX2/FMA/BMI/F16C CPU emulation; not GPU/RAM/disk. |
| Next? | Per-logical CPU sampling, full `-hsw` tuned run, frame-time capture only via legitimate offline scene/ETW, isolated selective-emulation feasibility study (no original-file patch), request official x86-64-v2 AOT build, or upgrade CPU. |
